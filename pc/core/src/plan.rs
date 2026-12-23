//! The show plan (module 52), kept on the PC so every phone and every key sees the same
//! plan and the same part running: its parts, each with a name, minutes and maybe a scene.

use std::time::{Duration, Instant};

use serde_json::{json, Value};

/// A plan has at most this many parts.
pub const MAX_PARTS: usize = 30;
/// A part lasts 1 to this many minutes.
pub const MAX_MINUTES: u32 = 240;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub name: String,
    pub minutes: u32,
    /// The scene Next puts on air when this part starts; empty for none.
    pub scene: String,
}

impl Part {
    pub fn to_json(&self) -> Value {
        let mut part = json!({"name": self.name, "minutes": self.minutes});
        if !self.scene.is_empty() {
            part["scene"] = json!(self.scene);
        }
        part
    }
}

/// A plan as a deck file or a phone sends it: bad parts are left out, never guessed at.
/// Names are cut to 40 characters, minutes kept between 1 and 240.
pub fn read(raw: Option<&Value>) -> Vec<Part> {
    raw.and_then(Value::as_array)
        .map(|parts| {
            parts
                .iter()
                .filter_map(|part| {
                    let name: String = part
                        .get("name")?
                        .as_str()?
                        .trim()
                        .chars()
                        .take(40)
                        .collect();
                    let minutes =
                        part.get("minutes")?.as_u64()?.clamp(1, MAX_MINUTES as u64) as u32;
                    let scene = part
                        .get("scene")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .trim()
                        .chars()
                        .take(200)
                        .collect();
                    (!name.is_empty()).then_some(Part {
                        name,
                        minutes,
                        scene,
                    })
                })
                .take(MAX_PARTS)
                .collect()
        })
        .unwrap_or_default()
}

/// Ready-made plans (plan 6.71): parts with minutes. One tap, then editable.
pub const TEMPLATES: [(&str, &[(&str, u32)]); 3] = [
    ("Just chatting", &[("Intro", 5), ("Chat", 40), ("Outro", 5)]),
    (
        "Gaming night",
        &[
            ("Starting soon", 5),
            ("Game", 90),
            ("Break", 10),
            ("Game", 60),
            ("Outro", 5),
        ],
    ),
    (
        "Podcast",
        &[
            ("Intro", 3),
            ("Topic one", 20),
            ("Topic two", 20),
            ("Questions", 15),
            ("Outro", 2),
        ],
    ),
];

/// The words that say a scene is for this part, the surest first.
fn words_for(part: &str) -> &'static [&'static str] {
    match part {
        "Intro" | "Starting soon" => &["starting", "intro", "start", "soon", "countdown"],
        "Break" => &["brb", "right back", "break", "pause", "away"],
        "Outro" => &["outro", "ending", "end", "bye", "goodbye", "thanks"],
        "Game" => &["gameplay", "game", "gaming", "play"],
        "Chat" => &[
            "chatting", "chat", "talk", "talking", "cam", "camera", "facecam",
        ],
        "Topic one" | "Topic two" | "Questions" => &[
            "podcast",
            "interview",
            "guest",
            "talk",
            "talking",
            "chatting",
            "cam",
            "camera",
        ],
        _ => &[],
    }
}

/// OBS's scene for a part of a ready-made plan: the one with its name, else the first whose
/// name has one of the part's words, whole ("Game" finds "Gameplay", never "Weekend" for
/// "end"). Empty when none fits: the person picks it.
fn scene_for(part: &str, scenes: &[String]) -> String {
    let words = |scene: &str| {
        let lower = scene.to_lowercase();
        let split: Vec<&str> = lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .collect();
        format!(" {} ", split.join(" "))
    };
    scenes
        .iter()
        .find(|scene| scene.eq_ignore_ascii_case(part))
        .or_else(|| {
            words_for(part).iter().find_map(|word| {
                scenes
                    .iter()
                    .find(|scene| words(scene).contains(&format!(" {word} ")))
            })
        })
        .cloned()
        .unwrap_or_default()
}

/// A ready-made plan, each part with the scene OBS has for it (beta.10's hand test: every
/// part said "No scene" with the scenes right there).
pub fn from_template(name: &str, scenes: &[String]) -> Option<Vec<Part>> {
    let (_, parts) = TEMPLATES.iter().find(|(each, _)| *each == name)?;
    Some(
        parts
            .iter()
            .map(|(part, minutes)| Part {
                name: part.to_string(),
                minutes: *minutes,
                scene: scene_for(part, scenes),
            })
            .collect(),
    )
}

/// Add a part at the end: "Part 3", 5 minutes, no scene.
pub fn add_part(plan: &mut Vec<Part>) -> Result<(), String> {
    if plan.len() >= MAX_PARTS {
        return Err(format!("A plan has {MAX_PARTS} parts at most"));
    }
    plan.push(Part {
        name: format!("Part {}", plan.len() + 1),
        minutes: 5,
        scene: String::new(),
    });
    Ok(())
}

/// Change one part's name, minutes or scene, as typed on the PC.
pub fn change_part(
    plan: &mut [Part],
    index: usize,
    field: &str,
    value: &str,
) -> Result<(), String> {
    let part = plan
        .get_mut(index)
        .ok_or("That part isn't there any more")?;
    match field {
        "name" => {
            let name: String = value.trim().chars().take(40).collect();
            if name.is_empty() {
                return Err("A part needs a name".into());
            }
            part.name = name;
        }
        "minutes" => {
            let minutes = value
                .trim()
                .parse::<u32>()
                .ok()
                .filter(|m| (1..=MAX_MINUTES).contains(m));
            part.minutes =
                minutes.ok_or(format!("Minutes: a whole number from 1 to {MAX_MINUTES}"))?;
        }
        "scene" => part.scene = value.trim().chars().take(200).collect(),
        _ => return Err("That isn't part of a part".into()),
    }
    Ok(())
}

/// "4:05" or "1:02:00".
pub fn clock(seconds: u64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// The part running now, and since when.
#[derive(Clone, Debug)]
pub struct Run {
    pub index: usize,
    pub since: Instant,
}

/// A break running now: the key that started it, when it ends, and the scene to come
/// back to.
#[derive(Clone, Debug)]
pub struct Break {
    pub key: String,
    pub until: Instant,
    pub back_to: String,
}

/// What the PC counts for the show: the plan's part and a break.
#[derive(Clone, Debug, Default)]
pub struct Show {
    pub run: Option<Run>,
    pub brb: Option<Break>,
    /// Counter, stopwatch and countdown keys, by key id (plan 9.5). Kept while the app
    /// runs; a restart starts them again from 0.
    pub clocks: std::collections::BTreeMap<String, KeyClock>,
}

impl Show {
    /// Whether keys' words change by the second.
    pub fn ticking(&self) -> bool {
        self.run.is_some() || self.brb.is_some() || self.clocks.values().any(|c| c.since.is_some())
    }
}

/// Keys that count on the key itself: a tap adds one, starts or stops; a long press
/// with no job of its own resets.
pub const CLOCK_KEYS: [&str; 3] = ["counter", "stopwatch", "countdown"];

/// What a counter, stopwatch or countdown key holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyClock {
    /// A counter's count.
    pub count: i64,
    /// When a stopwatch or countdown was started; None while stopped.
    pub since: Option<Instant>,
    /// A stopwatch's time from before its last pause.
    pub banked: Duration,
    /// A countdown's length picked from its list on a phone (final design, the timer
    /// key: 5 to 120 minutes), in place of the key's own minutes until it's stopped.
    pub picked: Option<u32>,
}

/// The lengths a timer key lists (final design), in minutes.
pub const TIMER_LENGTHS: [u32; 9] = [5, 10, 15, 20, 30, 45, 60, 90, 120];

impl KeyClock {
    /// A tap: a counter adds one, a stopwatch starts or pauses, a countdown starts or
    /// stops (and is reset).
    pub fn tap(&mut self, kind: &str, now: Instant) -> String {
        match (kind, self.since) {
            ("counter", _) => {
                self.count += 1;
                format!("Count: {}", self.count)
            }
            ("stopwatch", Some(since)) => {
                self.banked += now.saturating_duration_since(since);
                self.since = None;
                format!("Paused at {}", clock(self.banked.as_secs()))
            }
            (_, Some(_)) => {
                *self = KeyClock::default();
                "Countdown stopped".into()
            }
            (_, None) => {
                self.since = Some(now);
                if kind == "stopwatch" {
                    "Stopwatch running"
                } else {
                    "Countdown running"
                }
                .into()
            }
        }
    }

    /// A running countdown's time left as a share of its length, 0 to 100, for the key's
    /// bar (final design, "Bar keys: every state"); 0 once it's over; None while stopped.
    pub fn share_left(&self, minutes: u32, now: Instant) -> Option<u8> {
        let since = self.since?;
        let length = Duration::from_secs(u64::from(self.picked.unwrap_or(minutes)) * 60);
        let left = seconds_left(length, since, now).max(0) as u64;
        Some(((left * 100) / length.as_secs().max(1)).min(100) as u8)
    }

    /// What the key says, and its tone ("on" while running, "over" once a countdown is past 0).
    pub fn words(&self, kind: &str, minutes: u32, now: Instant) -> (String, &'static str) {
        match kind {
            "counter" => (self.count.to_string(), "neutral"),
            "stopwatch" => {
                let gone = self.banked
                    + self
                        .since
                        .map_or(Duration::ZERO, |s| now.saturating_duration_since(s));
                (
                    clock(gone.as_secs()),
                    if self.since.is_some() {
                        "on"
                    } else {
                        "neutral"
                    },
                )
            }
            _ => {
                let length = Duration::from_secs(u64::from(self.picked.unwrap_or(minutes)) * 60);
                match self.since {
                    Some(since) => {
                        let left = seconds_left(length, since, now);
                        (key_clock(left), if left > 0 { "on" } else { "over" })
                    }
                    None => (clock(length.as_secs()), "neutral"),
                }
            }
        }
    }
}

/// Seconds left (below zero: over) as words: "4:12 left" or "Over by 0:30".
pub fn left_words(left: i64) -> String {
    if left > 0 {
        format!("{} left", clock(left as u64))
    } else {
        format!("Over by {}", clock(left.unsigned_abs()))
    }
}

/// The short clock a key shows: "4:12", or "Over 0:30" past its time.
pub fn key_clock(left: i64) -> String {
    if left > 0 {
        clock(left as u64)
    } else {
        format!("Over {}", clock(left.unsigned_abs()))
    }
}

/// Seconds left of something that lasts `length` and started at `since` (rounded up,
/// so a fresh 5 minutes reads 5:00).
pub fn seconds_left(length: Duration, since: Instant, now: Instant) -> i64 {
    let gone = now.saturating_duration_since(since).as_millis() as i64;
    let left = length.as_millis() as i64 - gone;
    if left > 0 {
        (left + 999) / 1000
    } else {
        left / 1000
    }
}

/// What a show plan key says, and its tone ("" plain, "on" counting, "over" past its time).
pub fn plan_key_words(plan: &[Part], run: Option<&Run>, now: Instant) -> (String, &'static str) {
    let Some(first) = plan.first() else {
        return ("No plan yet".into(), "");
    };
    let Some(run) = run else {
        return (format!("Start: {}", first.name), "");
    };
    let Some(part) = plan.get(run.index) else {
        return ("Plan done".into(), "");
    };
    let left = seconds_left(
        Duration::from_secs(part.minutes as u64 * 60),
        run.since,
        now,
    );
    // The time first: on a small key the part's name is what gets cut
    (
        format!("{} · {}", key_clock(left), part.name),
        if left > 0 { "on" } else { "over" },
    )
}

/// What a break key says while its break runs.
pub fn break_key_words(brb: &Break, now: Instant) -> (String, &'static str) {
    let left = if now < brb.until {
        seconds_left(brb.until - now, now, now)
    } else {
        -(now.duration_since(brb.until).as_secs() as i64)
    };
    (
        format!("Break {}", key_clock(left)),
        if left > 0 { "on" } else { "over" },
    )
}

/// The first OBS scene that looks like a break scene: BRB, Break, Be right back.
pub fn break_scene(scenes: &[String]) -> Option<&String> {
    scenes.iter().find(|scene| {
        let name = scene.to_lowercase();
        name.contains("brb") || name.contains("break") || name.contains("be right back")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_parts_are_left_out_and_numbers_kept_in_range() {
        let parts = read(Some(&json!([
            {"name": " Intro ", "minutes": 5, "scene": "Starting soon"},
            {"name": "", "minutes": 5},
            {"name": "Q&A", "minutes": 999},
            {"name": "Outro"},
            "nonsense"
        ])));
        assert_eq!(
            parts,
            [
                Part {
                    name: "Intro".into(),
                    minutes: 5,
                    scene: "Starting soon".into()
                },
                Part {
                    name: "Q&A".into(),
                    minutes: 240,
                    scene: String::new()
                },
            ]
        );
        assert_eq!(clock(245), "4:05");
        assert_eq!(clock(3720), "1:02:00");
    }

    #[test]
    fn keys_say_the_part_and_time_left() {
        let plan = read(Some(
            &json!([{"name": "Intro", "minutes": 5}, {"name": "Games", "minutes": 60}]),
        ));
        let now = Instant::now();
        assert_eq!(plan_key_words(&[], None, now), ("No plan yet".into(), ""));
        assert_eq!(
            plan_key_words(&plan, None, now),
            ("Start: Intro".into(), "")
        );
        let run = Run {
            index: 0,
            since: now,
        };
        assert_eq!(
            plan_key_words(&plan, Some(&run), now),
            ("5:00 · Intro".into(), "on")
        );
        let later = now + Duration::from_secs(5 * 60 + 30);
        assert_eq!(
            plan_key_words(&plan, Some(&run), later),
            ("Over 0:30 · Intro".into(), "over")
        );
        let brb = Break {
            key: "k".into(),
            until: now + Duration::from_secs(252),
            back_to: "Main".into(),
        };
        assert_eq!(break_key_words(&brb, now), ("Break 4:12".into(), "on"));
        assert_eq!(
            break_key_words(&brb, now + Duration::from_secs(262)),
            ("Break Over 0:10".into(), "over")
        );
        let scenes = ["Main".to_string(), "Be Right Back".to_string()];
        assert_eq!(
            break_scene(&scenes).map(String::as_str),
            Some("Be Right Back")
        );
    }

    #[test]
    fn parts_are_added_and_changed_within_limits() {
        let mut plan = Vec::new();
        add_part(&mut plan).unwrap();
        assert_eq!(plan[0].name, "Part 1");
        change_part(&mut plan, 0, "name", " Intro ").unwrap();
        change_part(&mut plan, 0, "minutes", "12").unwrap();
        change_part(&mut plan, 0, "scene", "Starting soon").unwrap();
        assert_eq!(
            plan[0],
            Part {
                name: "Intro".into(),
                minutes: 12,
                scene: "Starting soon".into()
            }
        );
        assert!(change_part(&mut plan, 0, "minutes", "0").is_err());
        assert!(change_part(&mut plan, 0, "name", "  ").is_err());
        assert!(change_part(&mut plan, 3, "name", "x").is_err());
        for _ in 1..MAX_PARTS {
            add_part(&mut plan).unwrap();
        }
        assert!(add_part(&mut plan).is_err());
    }
}
