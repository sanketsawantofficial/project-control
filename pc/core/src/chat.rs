//! Chat on top of your games (plan 7.4). The PC never reads chat sites: a phone that
//! already reads the deck's Twitch, YouTube and Kick chat passes its new lines on while
//! the PC asks for them (`chatOnPc` in the deck message). Lines are plain text, cut to a
//! sane length, and kept in memory only.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use serde_json::Value;

/// How many lines the PC keeps for the overlay.
pub const KEEP: usize = 60;
/// A name or a message longer than this is cut (a phone is trusted, but chat isn't).
const NAME_MAX: usize = 40;
const TEXT_MAX: usize = 500;
/// A phone that passes chat on says so at least this often, even when chat is quiet.
pub const HEARTBEAT: Duration = Duration::from_secs(15);
/// After this long without a word from the phone that passed chat on, another phone may.
pub const QUIET_FOR: Duration = Duration::from_secs(40);

/// One chat line, as a phone read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub name: String,
    pub text: String,
    /// The name's own colour from the site, "#RRGGBB", or empty.
    pub color: String,
    /// "twitch", "youtube" or "kick".
    pub platform: String,
    /// Twitch Bits or a YouTube Super Chat.
    pub paid: bool,
}

impl Line {
    /// Read one line of a phone's `chat` message; None when it has no words.
    pub fn read(raw: &Value) -> Option<Line> {
        let name = clean(raw["name"].as_str().unwrap_or_default(), NAME_MAX);
        let text = clean(raw["text"].as_str().unwrap_or_default(), TEXT_MAX);
        if text.is_empty() {
            return None;
        }
        let color = raw["color"]
            .as_str()
            .filter(|c| {
                c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|d| d.is_ascii_hexdigit())
            })
            .unwrap_or_default()
            .to_string();
        let platform = raw["platform"]
            .as_str()
            .filter(|site| matches!(*site, "youtube" | "kick"))
            .unwrap_or("twitch")
            .to_string();
        Some(Line {
            name,
            text,
            color,
            platform,
            paid: raw["paid"].as_bool() == Some(true),
        })
    }
}

/// Plain text on one line: control characters out, spaces squeezed, cut to `max` letters.
fn clean(text: &str, max: usize) -> String {
    let mut out = String::new();
    let mut space = false;
    for c in text.chars() {
        if c.is_whitespace() {
            space = !out.is_empty();
            continue;
        }
        if c.is_control() {
            continue;
        }
        if space {
            out.push(' ');
            space = false;
        }
        out.push(c);
        if out.chars().count() >= max {
            out.push('…');
            break;
        }
    }
    out
}

/// What the overlay shows: lines from one phone at a time, and why chat may be missing.
#[derive(Debug, Default)]
pub struct Chat {
    pub lines: VecDeque<Line>,
    /// The phone passing chat on, and when it last spoke.
    from: Option<(String, Instant)>,
    /// A chat that stopped working, by site, in the phone's words.
    pub trouble: Vec<(String, String)>,
}

impl Chat {
    /// A phone's `chat` message: its new lines, and any chat that stopped working. Lines
    /// from a second phone reading the same chat are left out, so nothing shows twice.
    /// True when the overlay has something new to show.
    pub fn heard(&mut self, phone: &str, message: &Value, now: Instant) -> bool {
        let taken = self
            .from
            .as_ref()
            .is_some_and(|(from, at)| from != phone && now.duration_since(*at) < QUIET_FOR);
        if taken {
            return false;
        }
        self.from = Some((phone.to_string(), now));
        let mut changed = false;
        if let Some(lines) = message["lines"].as_array() {
            for line in lines.iter().filter_map(Line::read) {
                self.lines.push_back(line);
                changed = true;
            }
            while self.lines.len() > KEEP {
                self.lines.pop_front();
            }
        }
        if let Some(trouble) = message["trouble"].as_object() {
            let before = self.trouble.clone();
            self.trouble = trouble
                .iter()
                .filter_map(|(site, words)| {
                    let words = clean(words.as_str()?, 160);
                    (!words.is_empty()).then(|| (site.clone(), words))
                })
                .collect();
            changed |= before != self.trouble;
        }
        changed
    }

    /// Whether a phone passed chat on lately.
    pub fn reading(&self, now: Instant) -> bool {
        self.from
            .as_ref()
            .is_some_and(|(_, at)| now.duration_since(*at) < QUIET_FOR)
    }

    /// The deck's channels changed: what was read for the old ones goes.
    pub fn clear(&mut self) {
        self.lines.clear();
        self.trouble.clear();
    }
}

/// What the overlay says when there are no lines to show, in plain words; None when it
/// shows chat. Checked in this order, so the person always gets the one thing to do next.
pub fn waiting_words(
    channels: bool,
    phones_connected: bool,
    reading: bool,
    lines: usize,
) -> Option<String> {
    if !channels {
        Some("Add your channel in Settings › Chat on your phone, and its chat shows here.".into())
    } else if !phones_connected && lines == 0 {
        Some("Chat comes through your phone. Connect it to see chat here.".into())
    } else if !reading && lines == 0 {
        Some(format!(
            "Open {} on your phone: it reads chat while it's open.",
            crate::APP_NAME
        ))
    } else if lines == 0 {
        Some("Waiting for chat…".into())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_line_is_plain_short_text() {
        let line = Line::read(&json!({
            "name": "  sam\u{7}ple ", "text": "hi\nthere   you", "color": "#FF00aa",
            "platform": "kick", "paid": true
        }))
        .unwrap();
        assert_eq!(line.name, "sample");
        assert_eq!(line.text, "hi there you");
        assert_eq!(line.color, "#FF00aa");
        assert_eq!(line.platform, "kick");
        assert!(line.paid);
        let long = "x".repeat(900);
        let cut = Line::read(&json!({"name": "a", "text": long})).unwrap();
        assert_eq!(cut.text.chars().count(), TEXT_MAX + 1);
        assert!(cut.text.ends_with('…'));
        // A bad colour or site falls back; no words, no line
        let odd = Line::read(&json!({"text": "ok", "color": "red", "platform": "x"})).unwrap();
        assert_eq!((odd.color.as_str(), odd.platform.as_str()), ("", "twitch"));
        assert!(Line::read(&json!({"name": "a", "text": "  "})).is_none());
    }

    #[test]
    fn one_phone_at_a_time_and_only_the_last_lines() {
        let mut chat = Chat::default();
        let now = Instant::now();
        let batch: Vec<Value> = (0..70)
            .map(|n| json!({"name": "a", "text": format!("{n}")}))
            .collect();
        assert!(chat.heard("p1", &json!({"lines": batch}), now));
        assert_eq!(chat.lines.len(), KEEP);
        assert_eq!(chat.lines.back().unwrap().text, "69");
        // A second phone reading the same chat is left out while the first speaks
        assert!(!chat.heard("p2", &json!({"lines": [{"text": "twice"}]}), now));
        assert!(chat.lines.iter().all(|l| l.text != "twice"));
        // Once the first has been quiet a while, the second takes over
        let later = now + QUIET_FOR + Duration::from_secs(1);
        assert!(!chat.reading(later));
        assert!(chat.heard("p2", &json!({"lines": [{"text": "now me"}]}), later));
        assert!(chat.reading(later));
    }

    #[test]
    fn trouble_is_kept_until_the_phone_clears_it() {
        let mut chat = Chat::default();
        let now = Instant::now();
        assert!(chat.heard("p", &json!({"trouble": {"kick": "Kick chat stopped"}}), now));
        assert_eq!(
            chat.trouble,
            vec![("kick".into(), "Kick chat stopped".into())]
        );
        assert!(chat.heard("p", &json!({"trouble": {}}), now));
        assert!(chat.trouble.is_empty());
        // A heartbeat with nothing new changes nothing
        assert!(!chat.heard("p", &json!({"lines": []}), now));
    }

    #[test]
    fn the_overlay_says_the_one_thing_to_do_next() {
        assert!(waiting_words(false, true, true, 0)
            .unwrap()
            .contains("Chat on your phone"));
        assert!(waiting_words(true, false, false, 0)
            .unwrap()
            .contains("Connect"));
        assert!(waiting_words(true, true, false, 0)
            .unwrap()
            .contains(&format!("Open {}", crate::APP_NAME)));
        assert_eq!(
            waiting_words(true, true, true, 0).as_deref(),
            Some("Waiting for chat…")
        );
        assert_eq!(waiting_words(true, true, true, 3), None);
        // Lines already read stay on screen when the phone drops
        assert_eq!(waiting_words(true, false, false, 3), None);
    }
}
