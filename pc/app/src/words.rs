//! The window's words, worked out from the engine's view. Plain data, so every word is
//! tested without a window (`tests/words.rs`). The voice is `docs/brand.md`'s: short,
//! plain, and only what OBS and the phones confirmed.

use chrono::{DateTime, Local, TimeZone, Timelike};
use deck_core::precheck::Check;
use serde_json::Value;

use crate::engine::seen_words_at;
use crate::view::View;

/// How many phones, and lines of "What happened", Home shows.
pub const HOME_PHONES: usize = 3;
pub const HOME_LOG: usize = 6;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SideWords {
    pub chip: String,
    pub tone: &'static str,
    pub obs: String,
    pub obs_ok: bool,
    pub phones: String,
    pub phones_ok: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatWords {
    pub label: String,
    pub value: String,
    pub sub: String,
    pub tone: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CheckWords {
    pub label: String,
    pub words: String,
    pub ok: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhoneWords {
    pub id: String,
    pub name: String,
    pub connected: bool,
    pub seen: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeckWords {
    pub name: String,
    pub detail: String,
    pub in_use: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogWords {
    pub time: String,
    pub what: String,
    pub who: String,
    pub tone: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HomeWords {
    pub greeting: String,
    pub headline: String,
    pub live: bool,
    pub obs_connected: bool,
    pub uses_obs: bool,
    pub can_undo: bool,
    pub stats: Vec<StatWords>,
    pub check_title: String,
    pub check_summary: String,
    pub check_done: i32,
    pub check_total: i32,
    pub checks_left: Vec<CheckWords>,
    pub checks_right: Vec<CheckWords>,
    pub problems: Vec<CheckWords>,
    pub fix: String,
    pub fix_words: String,
    pub mic: String,
    pub mic_name: String,
    pub mic_guard: bool,
    pub phones: Vec<PhoneWords>,
    pub more_phones: String,
    pub decks: Vec<DeckWords>,
    pub log: Vec<LogWords>,
}

/// The status at the top of the sidebar.
pub fn side(view: &View) -> SideWords {
    let live = view.state["live"] == true;
    let uses_obs = view.settings.use_obs;
    let (chip, tone) = if live {
        ("On air", "live")
    } else if view.obs.connected {
        ("Off air", "neutral")
    } else if !uses_obs {
        ("Work", "neutral")
    } else {
        ("No OBS", "neutral")
    };
    let obs = if view.obs.connected && view.obs.practice {
        "Practice OBS".to_string()
    } else if view.obs.connected {
        "OBS Studio connected".to_string()
    } else if !uses_obs {
        "OBS isn't needed".to_string()
    } else {
        short_obs_words(&view.obs.words)
    };
    let online = view.phones.iter().filter(|phone| phone.connected).count();
    let phones = match (view.phones.len(), online) {
        (0, _) => "No phone paired".to_string(),
        (_, 0) => "No phone online".to_string(),
        (_, 1) => "1 phone online".to_string(),
        (_, online) => format!("{online} phones online"),
    };
    SideWords {
        chip: chip.into(),
        tone,
        obs,
        obs_ok: view.obs.connected,
        phones,
        phones_ok: online > 0,
    }
}

/// OBS's long words, cut to fit the sidebar.
fn short_obs_words(words: &str) -> String {
    let short = if words.starts_with("OBS is closed") || words.starts_with("OBS closed") {
        "OBS is closed"
    } else if words.starts_with("Remote control is off") {
        "OBS remote control is off"
    } else if words.contains("password") {
        "OBS needs its password"
    } else if words.contains("too old") {
        "OBS needs an update"
    } else {
        "Looking for OBS"
    };
    short.into()
}

/// "Good evening, Sanket", by the hour on this PC.
pub fn greeting(name: &str, hour: u32) -> String {
    let part = match hour {
        5..=11 => "Good morning",
        12..=16 => "Good afternoon",
        _ => "Good evening",
    };
    let name = name.trim();
    if name.is_empty() {
        part.into()
    } else {
        format!("{part}, {name}")
    }
}

/// Time on air: "4:05", "1:03:22".
pub fn clock(seconds: i64) -> String {
    let seconds = seconds.max(0);
    let (hours, minutes, rest) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{rest:02}")
    } else {
        format!("{minutes}:{rest:02}")
    }
}

/// When something happened, as the person reads a clock: "10:41 PM", "Yesterday",
/// "26 Nov".
pub fn when(at: i64, now: DateTime<Local>) -> String {
    let Some(then) = Local.timestamp_opt(at, 0).single() else {
        return String::new();
    };
    let days = now
        .date_naive()
        .signed_duration_since(then.date_naive())
        .num_days();
    match days {
        0 => then.format("%-I:%M %p").to_string(),
        1 => "Yesterday".into(),
        _ => then.format("%-d %b").to_string(),
    }
}

/// "6,012" for 6012.
fn thousands(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// What each line of the check is about.
fn check_label(id: &str) -> &'static str {
    match id {
        "obs" => "OBS Studio",
        "live" => "Live",
        "practice" => "OBS",
        "mic" => "Mic",
        "sound" => "Mic sound",
        "scene" => "Scene",
        "replay" => "Replay buffer",
        "micguard" => "Mic Guard",
        _ => "Check",
    }
}

fn check_words(check: &Check) -> CheckWords {
    CheckWords {
        label: check_label(check.id).into(),
        words: check.words.trim_end_matches('.').to_string(),
        ok: check.ok,
    }
}

fn plural(count: usize, one: &str, many: &str) -> String {
    if count == 1 {
        format!("1 {one}")
    } else {
        format!("{count} {many}")
    }
}

/// Everything Home shows.
pub fn home(view: &View, now: DateTime<Local>) -> HomeWords {
    let state = &view.state;
    let live = state["live"] == true;
    let uses_obs = view.settings.use_obs;
    let connected = view.obs.connected;
    let problems: Vec<&Check> = view.check.iter().filter(|check| !check.ok).collect();
    let done = view.check.iter().filter(|check| check.ok).count();
    let total = view.check.len();

    let headline = if !uses_obs {
        "Your deck is ready. It doesn't need OBS.".to_string()
    } else if !connected {
        view.obs.words.clone()
    } else if live {
        "You're live. Everything here comes from OBS.".to_string()
    } else if problems.is_empty() {
        "Off air. Everything is ready when you are.".to_string()
    } else if problems.len() == 1 {
        "Off air. Good to go, with one thing to check.".to_string()
    } else {
        format!(
            "Off air. Good to go, with {} things to check.",
            problems.len()
        )
    };

    let (check_title, check_summary) = if !connected {
        (
            "Waiting for OBS".to_string(),
            "The check runs as soon as OBS is open.".to_string(),
        )
    } else if live {
        (
            "Live now".to_string(),
            "All fine. Problems show here the moment OBS reports them.".to_string(),
        )
    } else if let Some(first) = problems.first() {
        (
            "Ready to go live?".to_string(),
            format!("{done} of {total} ready. {}", first.words),
        )
    } else {
        (
            "Ready to go live?".to_string(),
            format!("All {total} ready. Go live when you like."),
        )
    };
    let rows: Vec<CheckWords> = view.check.iter().map(check_words).collect();
    let (mut checks_left, mut checks_right) = (Vec::new(), Vec::new());
    for (index, row) in rows.into_iter().enumerate() {
        if index.is_multiple_of(2) {
            checks_left.push(row);
        } else {
            checks_right.push(row);
        }
    }
    let first_fix = problems.iter().find(|check| !check.fix.is_empty());

    let mut stats = Vec::new();
    if live {
        let since = state["liveSince"].as_i64();
        let scene = state["scene"].as_str().unwrap_or_default();
        stats.push(StatWords {
            label: "On air".into(),
            value: clock(since.map(|since| now.timestamp() - since).unwrap_or(0)),
            sub: match since {
                Some(since) => format!("{scene}, since {}", when(since, now)),
                None => scene.to_string(),
            },
            tone: "live",
        });
        match &view.stream {
            Some(stream) => {
                stats.push(StatWords {
                    label: "Dropped frames".into(),
                    value: format!("{:.1}%", stream.dropped_percent),
                    sub: "From OBS, this stream".into(),
                    tone: if stream.dropped_percent < 1.0 {
                        "ok"
                    } else {
                        "warn"
                    },
                });
                stats.push(StatWords {
                    label: "Sending".into(),
                    value: format!("{} kbps", thousands(stream.kbps)),
                    sub: "From OBS, every 2 seconds".into(),
                    tone: if stream.kbps > 0 { "ok" } else { "warn" },
                });
            }
            None => {
                for label in ["Dropped frames", "Sending"] {
                    stats.push(StatWords {
                        label: label.into(),
                        value: "…".into(),
                        sub: "Waiting for OBS's figures".into(),
                        tone: "neutral",
                    });
                }
            }
        }
        let guard = view.settings.mic_guard.on;
        stats.push(StatWords {
            label: "Mic Guard".into(),
            value: if guard { "Watching" } else { "Off" }.into(),
            sub: if guard {
                "Reads a sound level only"
            } else {
                "Turn it on in the check"
            }
            .into(),
            tone: if guard { "ok" } else { "warn" },
        });
    }

    let mut phones: Vec<_> = view.phones.iter().collect();
    phones.sort_by_key(|phone| (!phone.connected, -phone.seen));
    let more = phones.len().saturating_sub(HOME_PHONES);
    let phones: Vec<PhoneWords> = phones
        .into_iter()
        .take(HOME_PHONES)
        .map(|phone| PhoneWords {
            id: phone.id.clone(),
            name: phone.name.clone(),
            connected: phone.connected,
            seen: if phone.connected {
                "Online".into()
            } else {
                seen_words_at(phone.seen, false, now.timestamp())
            },
        })
        .collect();

    let decks = view
        .settings
        .profiles
        .iter()
        .enumerate()
        .map(|(index, profile)| DeckWords {
            name: profile.name.clone(),
            detail: plural(profile.every_key().len(), "key", "keys"),
            in_use: index
                == view
                    .settings
                    .active
                    .min(view.settings.profiles.len().saturating_sub(1)),
        })
        .collect();

    let log = view
        .log
        .iter()
        .take(HOME_LOG)
        .map(|entry| LogWords {
            time: when(entry.at, now),
            what: entry.what.clone(),
            who: entry.who.clone(),
            tone: entry.tone,
        })
        .collect();

    HomeWords {
        greeting: greeting(&view.settings.me_name, now.hour()),
        headline,
        live,
        obs_connected: connected,
        uses_obs,
        can_undo: state["canUndo"] == true,
        stats,
        check_title,
        check_summary,
        check_done: done as i32,
        check_total: total as i32,
        checks_left,
        checks_right,
        problems: problems.iter().map(|check| check_words(check)).collect(),
        fix: first_fix
            .map(|check| check.fix.to_string())
            .unwrap_or_default(),
        fix_words: first_fix
            .map(|check| check.fix_words.to_string())
            .unwrap_or_default(),
        mic: match state["mic"].as_str() {
            Some("on") => "on",
            Some("muted") => "muted",
            _ => "none",
        }
        .into(),
        mic_name: text(&state["micName"]),
        mic_guard: view.settings.mic_guard.on,
        phones,
        more_phones: if more > 0 {
            format!("And {more} more on the Phones page")
        } else {
            String::new()
        },
        decks,
        log,
    }
}

/// One paired phone on the Phones screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhoneItemWords {
    pub id: String,
    pub name: String,
    pub connected: bool,
    /// "Online", or "Seen 5 minutes ago".
    pub status: String,
    /// "Paired today", "Paired 3 Nov".
    pub detail: String,
}

/// Every paired phone, online ones first, then the most recently seen.
pub fn phones(view: &View, now: DateTime<Local>) -> Vec<PhoneItemWords> {
    let mut phones: Vec<_> = view.phones.iter().collect();
    phones.sort_by_key(|phone| (!phone.connected, -phone.seen));
    phones
        .into_iter()
        .map(|phone| PhoneItemWords {
            id: phone.id.clone(),
            name: phone.name.clone(),
            connected: phone.connected,
            status: if phone.connected {
                "Online".into()
            } else {
                seen_words_at(phone.seen, false, now.timestamp())
            },
            detail: match when(phone.paired, now).as_str() {
                time if time.contains(':') => "Paired today".into(),
                "Yesterday" => "Paired yesterday".into(),
                "" => String::new(),
                day => format!("Paired {day}"),
            },
        })
        .collect()
}

/// Where phones reach this PC, for when the camera can't: "This PC: 192.168.1.23, port
/// 8780".
pub fn pair_where(view: &View) -> String {
    match view.link.addresses.as_slice() {
        [] => {
            "This PC isn't on a home network right now. Connect it to your Wi-Fi or router.".into()
        }
        [one] => format!("This PC: {one}, port {}", view.link.port),
        many => format!("This PC: {}, port {}", many.join(" or "), view.link.port),
    }
}

/// The six digits both screens show, in two groups: "482 913".
pub fn code_words(code: &str) -> String {
    if code.len() == 6 && code.is_ascii() {
        format!("{} {}", &code[..3], &code[3..])
    } else {
        code.to_string()
    }
}

/// The strip every screen shows while the app is in a mode: practice on the stand-in.
pub fn mode(view: &View) -> String {
    if view.obs.practice {
        "Practice: this is the stand-in OBS, not your real one. Nothing here reaches your stream."
            .into()
    } else {
        String::new()
    }
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}
