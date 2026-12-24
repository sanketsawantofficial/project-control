//! The window's words, worked out from the engine's view. Plain data, so every word is
//! tested without a window (`tests/words.rs`). The voice is `docs/brand.md`'s: short,
//! plain, and only what OBS and the phones confirmed.

use chrono::{DateTime, Local, TimeZone, Timelike};
use deck_core::actions::{action_type, FieldKind, MEDIA_KEYS};
use deck_core::deck::{Action, Key, PhoneJob, DESK_SIGNS};
use deck_core::precheck::Check;
use serde_json::Value;

use crate::editor::APP_MODE_WORDS;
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
    /// The mic as OBS last said it ("Mic on"), or empty when it hasn't, and its dot
    pub mic: &'static str,
    pub mic_tone: &'static str,
    /// The island's last part: how much of the stream arrived on air, OBS's state off air,
    /// or empty; and its dot ("" for none)
    pub last: String,
    pub last_tone: &'static str,
    pub phones: String,
    pub phones_ok: bool,
    /// How many phones are online now: the sidebar's count beside Phones
    pub phones_online: usize,
    /// The mode on now by name (final design, Settings › Modes), or empty
    pub mode: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatWords {
    pub label: String,
    pub value: String,
    pub sub: String,
    pub tone: &'static str,
}

/// One ring of the stream's health (plan 6.56): how full it is, 0 to 100, and its words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RingWords {
    pub label: String,
    pub value: String,
    pub part: u8,
    /// "sent", "drawn" or "cpu": each ring keeps its own colour; the words say if it's fine
    pub kind: &'static str,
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
    /// Under the Phones page's low-battery line and not charging: Home shows it amber.
    pub low: bool,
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
    /// The season's line under the greeting (plan 4.34), empty outside it
    pub season: String,
    pub headline: String,
    pub live: bool,
    pub obs_connected: bool,
    pub uses_obs: bool,
    pub can_undo: bool,
    pub stats: Vec<StatWords>,
    pub rings: Vec<RingWords>,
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
    /// The last stream, for After the stream: "Yesterday · 2:14:08 · 3 clips, 5 marks".
    /// Empty when none is kept.
    pub last_stream: String,
    /// Home's Last stream card: "Yesterday · 2 h 14 min", the scenes in order with
    /// their share of the stream, where the marks, clips and catches fell, and counts.
    pub last_when: String,
    pub stretches: Vec<StretchWords>,
    /// The vertical stream's bar, when the show had both streams.
    pub vertical_stretches: Vec<StretchWords>,
    /// What the first bar is: "Horizontal" with both, "Vertical" for the vertical
    /// stream alone; empty for the horizontal stream alone.
    pub stretch_label: String,
    /// The first bar is the vertical stream's (the show had no horizontal one).
    pub stretch_vertical: bool,
    pub ticks: Vec<TickWords>,
    pub last_counts: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StretchWords {
    pub scene: String,
    /// Its part of the whole stream, in thousandths.
    pub share: u32,
    pub length: String,
    /// When it started, timed from when that stream went live: "08:12".
    pub from: String,
    /// Its scene change's place in the stream, to leave it out of the chapters.
    pub index: usize,
    /// Left out of the chapters by hand: drawn hollow, its name struck through.
    pub left_out: bool,
}

/// A stream's scenes as a bar's segments, each its share of `length` seconds.
pub fn stretch_words(found: Vec<deck_core::recap::Stretch>, length: i64) -> Vec<StretchWords> {
    let length = length.max(1);
    found
        .into_iter()
        .map(|stretch| StretchWords {
            share: (stretch.seconds * 1000 / length).clamp(0, 1000) as u32,
            length: crate::engine::duration_words(stretch.seconds),
            from: deck_core::recap::clock(stretch.at),
            index: stretch.index,
            left_out: stretch.left_out,
            scene: stretch.scene,
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TickWords {
    /// Where it fell, in thousandths: 0 the start, 1000 the end.
    pub at: u32,
    /// "mark", "clip" or "catch".
    pub kind: String,
}

/// Any stream on air, OBS's own or the vertical one (plan 6.68). An older state without
/// `liveAny` falls back to OBS's own stream.
pub fn live_any(state: &serde_json::Value) -> bool {
    match state.get("liveAny") {
        Some(serde_json::Value::Bool(any)) => *any,
        _ => state["live"] == true,
    }
}

/// Since when any stream has been on air.
pub fn live_any_since(state: &serde_json::Value) -> Option<i64> {
    state["liveAnySince"]
        .as_i64()
        .or_else(|| state["liveSince"].as_i64())
}

/// The status at the top of the sidebar.
pub fn side(view: &View) -> SideWords {
    let live = live_any(&view.state);
    // Streaming off hides OBS from sight; the link itself stays (plan 6.35)
    let uses_obs = deck_core::modules::shows(&view.settings, "obs");
    let (chip, tone) = if live {
        ("On air", "live")
    } else if !uses_obs && !view.obs.connected {
        // Without OBS nothing is on or off air: the deck, whichever it is, is ready
        ("Ready", "neutral")
    } else {
        ("Off air", "neutral")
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
    let mode = mode_name(view);
    // Off air, the island names the mode on (final design: "Evening mode")
    let mode_chip = format!("{mode} mode");
    let chip = if !live && !mode.is_empty() {
        mode_chip.as_str()
    } else {
        chip
    };
    let (mic, mic_tone) = match mic_state(&view.state) {
        _ if !uses_obs && !live => ("", ""),
        "on" => ("Mic on", "ok"),
        // Muted on air is worth a look; muted while nobody watches is not
        "muted" => ("Mic muted", if live { "warn" } else { "neutral" }),
        _ => ("", ""),
    };
    let (last, last_tone) = if live {
        // Only OBS's own stream shares this; the vertical one alone says nothing
        match &view.stream {
            Some(stream) if view.state["live"] == true => (
                format!("Sent {}", sent_words(stream)),
                if stream.dropped_percent < 1.0 {
                    ""
                } else {
                    "warn"
                },
            ),
            _ => (String::new(), ""),
        }
    } else if !uses_obs {
        (String::new(), "")
    } else if view.obs.connected && view.obs.practice {
        ("Practice OBS".to_string(), "ok")
    } else if view.obs.connected {
        ("OBS connected".to_string(), "ok")
    } else {
        (island_obs_words(&obs).to_string(), "neutral")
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
        mic,
        mic_tone,
        last,
        last_tone,
        phones,
        phones_ok: online > 0,
        phones_online: online,
        mode,
    }
}

/// How much of the stream arrived, from OBS's dropped frames: "100%", or "99.4%" once any
/// loss shows.
fn sent_words(stream: &crate::view::StreamStats) -> String {
    let sent = (100.0 - stream.dropped_percent).clamp(0.0, 100.0);
    if sent >= 99.95 {
        "100%".into()
    } else {
        format!("{sent:.1}%")
    }
}

/// The figures that need a look now, for the Deck page's one line: the bar at the top
/// already says on air, the mic and what is sent, so a healthy stream shows nothing. Mic
/// Guard turned off is a choice, not a fault: Home says it.
pub fn needs_look(stats: &[StatWords]) -> Vec<&StatWords> {
    stats
        .iter()
        .filter(|stat| stat.tone == "warn" && stat.label != "Mic Guard")
        .collect()
}

/// What is wrong with the stream going out now, by the same limits as Stream health's own
/// figures; None while all three are good.
pub fn stream_worry(stream: &crate::view::StreamStats) -> Option<&'static str> {
    let part = |kind: &str| {
        stream_rings(stream)
            .iter()
            .find(|ring| ring.kind == kind)
            .map_or(100, |ring| ring.part)
    };
    if part("drawn") < 99 {
        Some("OBS is skipping frames: this PC is working too hard. Close what you don't need.")
    } else if part("sent") < 99 {
        Some("Some frames aren't reaching the server. Check your internet.")
    } else if part("cpu") >= 80 {
        Some("OBS is using most of this PC. Close what you don't need.")
    } else {
        None
    }
}

/// The same worry in the few words the check's Stream row has room for.
fn short_worry(worry: &str) -> &str {
    worry.split([':', '.']).next().unwrap_or(worry)
}

/// OBS's state in the few words the island has room for.
fn island_obs_words(short: &str) -> &str {
    match short {
        "OBS remote control is off" => "OBS is locked",
        "Looking for OBS" => "OBS not found",
        other => other,
    }
}

/// The mode on now by name, or empty for none.
pub fn mode_name(view: &View) -> String {
    view.mode
        .as_deref()
        .and_then(|id| view.settings.modes.iter().find(|mode| mode.id == id))
        .map(|mode| mode.name.clone())
        .unwrap_or_default()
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

/// Home's line in Evening mode (final design, Home in Evening): tomorrow's first event
/// when a calendar is set up, otherwise a quiet line; never OBS's check while not live.
pub fn evening_line(view: &View, now: DateTime<Local>) -> String {
    use chrono::TimeZone;
    if view.settings.calendar_link.is_empty() {
        return "Your evening. The deck, lights and music are below.".to_string();
    }
    let tomorrow = deck_core::calendar::tomorrow(&view.calendar, now);
    match tomorrow.iter().find(|event| !event.all_day) {
        Some(first) => {
            let at = Local
                .timestamp_opt(first.start, 0)
                .single()
                .map(|at| deck_core::times::of(&at))
                .unwrap_or_default();
            format!("Tomorrow starts with {} at {at}.", first.title)
        }
        None if !tomorrow.is_empty() => "Tomorrow has only all-day events.".to_string(),
        None => "Nothing on your calendar tomorrow.".to_string(),
    }
}

/// "Good evening, Riya", by the hour on this PC.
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

/// Festive touches (plan 4.34): "Merry Christmas from" and the app's name, from 1 December to
/// 6 January while the switch is on; nothing otherwise.
pub fn season(festive: bool, today: chrono::NaiveDate) -> String {
    if deck_core::season::on(festive, today) {
        format!("Merry Christmas from {}", deck_core::APP_NAME)
    } else {
        String::new()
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

/// The time of something that goes on or has just happened: "11:05 PM" also past midnight,
/// when a stream runs into the next day. Older than half a day, it is [`when`]'s words.
pub fn clock_time(at: i64, now: DateTime<Local>) -> String {
    match Local.timestamp_opt(at, 0).single() {
        Some(then) if (now - then).num_hours() < 12 => deck_core::times::of(&then),
        _ => when(at, now),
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
        0 => deck_core::times::of(&then),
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
        "live" => "Stream",
        "practice" => "OBS",
        "mic" => "Mic",
        "sound" => "Mic sound",
        "scene" => "Scene",
        "replay" => "Replay buffer",
        "micguard" => "Mic Guard",
        "note" => "Your note",
        "disk" => "Disk space",
        _ => "Check",
    }
}

/// One line of the check. Live, the stream's own line says what is wrong with it, or that
/// nothing is: never a tick beside "Needs a look".
fn check_words(check: &Check, worry: Option<&str>) -> CheckWords {
    let live = check.id == "live";
    CheckWords {
        label: check_label(check.id).into(),
        // The card's title already says you're live: the row says what that means here
        words: match worry {
            Some(worry) if live => short_worry(worry).to_string(),
            _ if live => "Nothing to fix".to_string(),
            _ => check.words.trim_end_matches('.').to_string(),
        },
        ok: check.ok && !(live && worry.is_some()),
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
    let live = live_any(state);
    // Streaming off hides OBS from sight; the link itself stays (plan 6.35)
    let uses_obs = deck_core::modules::shows(&view.settings, "obs");
    let connected = view.obs.connected;
    let problems: Vec<&Check> = view.check.iter().filter(|check| !check.ok).collect();
    // Never "All fine" over a figure or a check that isn't (beta.10's hand test)
    let worry = view.stream.as_ref().filter(|_| live).and_then(stream_worry);
    let rows: Vec<CheckWords> = view
        .check
        .iter()
        .map(|check| check_words(check, worry))
        .collect();
    let done = rows.iter().filter(|row| row.ok).count();
    let total = rows.len();

    let headline = if view.mode.as_deref() == Some("evening") && !live {
        evening_line(view, now)
    } else if !uses_obs {
        "Your deck is ready. It doesn't need OBS.".to_string()
    } else if !connected {
        view.obs.words.clone()
    } else if live {
        "Everything here comes from OBS as it happens.".to_string()
    } else if problems.is_empty() {
        "Off air. Everything is ready when you are.".to_string()
    } else {
        format!(
            "Off air. {} before you go live.",
            plural(problems.len(), "thing to check", "things to check")
        )
    };

    let (check_title, check_summary) = if !connected {
        (
            "Waiting for OBS".to_string(),
            "The check runs as soon as OBS is open.".to_string(),
        )
    } else if live {
        match (worry, problems.first()) {
            (Some(worry), _) => ("Needs a look".to_string(), worry.to_string()),
            (None, Some(first)) => ("Needs a look".to_string(), first.words.clone()),
            (None, None) => (
                "Watching for problems".to_string(),
                "All fine. Problems show here the moment OBS reports them.".to_string(),
            ),
        }
    } else if let Some(first) = problems.first() {
        (
            "Ready to go live?".to_string(),
            format!("{done} of {total} ready. {}", first.words),
        )
    } else {
        (
            "Ready to go live?".to_string(),
            if total == 1 {
                "Ready. Go live when you like.".to_string()
            } else {
                format!("All {total} ready. Go live when you like.")
            },
        )
    };
    let (mut checks_left, mut checks_right) = (Vec::new(), Vec::new());
    for (index, row) in rows.into_iter().enumerate() {
        if index.is_multiple_of(2) {
            checks_left.push(row);
        } else {
            checks_right.push(row);
        }
    }
    let first_fix = problems.iter().find(|check| !check.fix.is_empty());
    // Two or more problems with a safe fix: one button fixes them all.
    let safe = problems
        .iter()
        .filter(|check| deck_core::hub::SAFE_FIXES.contains(&check.fix))
        .count();
    let (fix, fix_words) = if safe >= 2 {
        ("safe".to_string(), "Fix the safe ones".to_string())
    } else {
        (
            first_fix
                .map(|check| check.fix.to_string())
                .unwrap_or_default(),
            first_fix
                .map(|check| check.fix_words.to_string())
                .unwrap_or_default(),
        )
    };

    // OBS's live numbers only on a deck that streams (plan 9.2): one with a key that needs
    // OBS. A work or gaming deck keeps its own numbers while OBS happens to be live.
    let streams = view
        .settings
        .profile()
        .every_key()
        .iter()
        .flat_map(|key| key.steps())
        .any(|step| action_type(&step.id).is_some_and(|kind| kind.needs_obs));
    let mut stats = Vec::new();
    let mut rings = Vec::new();
    if live && streams {
        let since = live_any_since(state);
        // The scene on air: the vertical stream's when it is the only one live
        let scene = if state["live"] != true && state["vertical"]["live"] == true {
            state["vertical"]["scene"].as_str().unwrap_or_default()
        } else {
            state["scene"].as_str().unwrap_or_default()
        };
        stats.push(StatWords {
            label: "On air".into(),
            value: clock(since.map(|since| now.timestamp() - since).unwrap_or(0)),
            sub: match since {
                Some(since) => format!("{scene}, since {}", clock_time(since, now)),
                None => scene.to_string(),
            },
            tone: "live",
        });
        // Each stream's own figures (owner, 12 Dec, plan 6.68). OBS gives speed and dropped
        // frames for its own (horizontal) stream only; the vertical plugin shares on or off,
        // nothing more, so its line says that instead of a number we don't have
        let own_live = state["live"] == true;
        let vertical_live = state["vertical"]["live"] == true;
        let which = if vertical_live {
            "horizontal stream"
        } else {
            "this stream"
        };
        match &view.stream {
            _ if !own_live => {}
            Some(stream) => {
                rings = stream_rings(stream);
                stats.push(StatWords {
                    label: "Dropped frames".into(),
                    value: format!("{:.1}%", stream.dropped_percent),
                    sub: format!("From OBS, {which}"),
                    tone: if stream.dropped_percent < 1.0 {
                        "ok"
                    } else {
                        "warn"
                    },
                });
                stats.push(StatWords {
                    label: "Sending".into(),
                    value: format!("{} kbps", thousands(stream.kbps)),
                    sub: if vertical_live {
                        "From OBS, horizontal stream".into()
                    } else {
                        "From OBS, every 2 seconds".into()
                    },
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
        if vertical_live {
            stats.push(StatWords {
                label: "Vertical stream".into(),
                value: "On air".into(),
                sub: "Its plugin shares no speed or dropped frames".into(),
                tone: "live",
            });
        }
        let guard = view.settings.mic_guard.on;
        let paused = guard.then(|| paused_until(view)).flatten();
        stats.push(StatWords {
            label: "Mic Guard".into(),
            value: match (&paused, guard) {
                (Some(_), _) => "Paused".into(),
                (None, true) => "Watching".into(),
                (None, false) => "Off".into(),
            },
            sub: match (&paused, guard) {
                (Some(until), _) => format!("Back on by itself at {until}"),
                (None, true) => "Reads a sound level only".into(),
                (None, false) => "Turn it on in the check".into(),
            },
            tone: if guard && paused.is_none() {
                "ok"
            } else {
                "warn"
            },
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
            low: phone.connected && battery_low(phone.health.as_ref()),
            seen: if phone.connected {
                // Online, with its battery and how fast it answers, once it said
                let health = phone.health.as_ref();
                let battery = health.and_then(|h| match (h.battery, h.charging) {
                    (Some(level), true) => Some(format!("charging {level}%")),
                    (Some(level), false) => Some(format!("battery {level}%")),
                    (None, true) => Some("charging".into()),
                    (None, false) => None,
                });
                let answers = health
                    .and_then(|h| h.answers_ms)
                    .map(|ms| format!("{ms} ms"));
                std::iter::once("Online".to_string())
                    .chain(battery)
                    .chain(answers)
                    .collect::<Vec<_>>()
                    .join(" · ")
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
            time: clock_time(entry.at, now),
            what: entry.what.clone(),
            who: entry.who.clone(),
            tone: entry.tone,
        })
        .collect();

    // Home shows a last stream only once one has ended (plan 6.4): a stream still
    // running is the Live now tiles, not a last stream
    let recap = view.recaps.iter().find(|recap| recap.length().is_some());
    let last_stream = recap
        .map(|recap| {
            let length = recap.length().map_or("live now".to_string(), clock);
            let counts: Vec<String> = [
                (recap.clips.len(), "clip", "clips"),
                (recap.marks.len(), "mark", "marks"),
            ]
            .into_iter()
            .filter(|(n, _, _)| *n > 0)
            .map(|(n, one, many)| plural(n, one, many))
            .collect();
            let mut line = format!("{} · {length}", when(recap.started, now));
            if !counts.is_empty() {
                line = format!("{line} · {}", counts.join(", "));
            }
            line
        })
        .unwrap_or_default();

    let length = recap
        .map(|recap| {
            recap
                .length()
                .unwrap_or_else(|| recap.offset(now.timestamp()))
        })
        .unwrap_or_default()
        .max(1);
    let last_when = recap
        .map(|recap| match recap.length() {
            Some(seconds) => format!(
                "{} · {}",
                when(recap.started, now),
                crate::engine::duration_words(seconds)
            ),
            None => "Live now".to_string(),
        })
        .unwrap_or_default();
    // Each stream of the show as its own bar (owner, 17 Dec): the horizontal one, the
    // vertical one, or both, one above the other
    let bar = |found| stretch_words(found, length);
    let (stretches, vertical_stretches) = match recap {
        Some(recap) if recap.had_main() => (
            bar(recap.stretches(now.timestamp())),
            bar(recap.vertical_stretches(now.timestamp())),
        ),
        Some(recap) => (bar(recap.vertical_stretches(now.timestamp())), Vec::new()),
        None => (Vec::new(), Vec::new()),
    };
    let stretch_label = match recap {
        Some(recap) if recap.had_main() && recap.had_vertical() => "Horizontal",
        Some(recap) if recap.had_vertical() => "Vertical",
        _ => "",
    }
    .to_string();
    let stretch_vertical = recap.is_some_and(|recap| !recap.had_main());
    let ticks = recap
        .map(|recap| {
            [
                ("mark", &recap.marks),
                ("clip", &recap.clips),
                ("catch", &recap.catches),
            ]
            .into_iter()
            .flat_map(|(kind, moments)| {
                moments.iter().map(move |moment| TickWords {
                    at: (moment.at * 1000 / length).clamp(0, 1000) as u32,
                    kind: kind.to_string(),
                })
            })
            .collect()
        })
        .unwrap_or_default();
    let last_counts = recap
        .map(|recap| {
            // Counts of nothing are left out: "0 clips" is noise (plan 6.4)
            [
                (
                    recap.clips.len(),
                    plural(recap.clips.len(), "clip", "clips"),
                ),
                (
                    recap.marks.len(),
                    plural(recap.marks.len(), "mark", "marks"),
                ),
                (
                    recap.catches.len(),
                    plural(recap.catches.len(), "Mic Guard catch", "Mic Guard catches"),
                ),
            ]
            .into_iter()
            .filter(|(n, _)| *n > 0)
            .map(|(_, words)| words)
            .collect()
        })
        .unwrap_or_default();

    HomeWords {
        last_when,
        stretches,
        vertical_stretches,
        stretch_label,
        stretch_vertical,
        ticks,
        last_counts,
        last_stream,
        greeting: greeting(&view.settings.me_name, now.hour()),
        season: season(view.settings.festive, deck_core::season::today()),
        headline,
        live,
        obs_connected: connected,
        uses_obs,
        can_undo: state["canUndo"] == true,
        stats,
        rings,
        check_title,
        check_summary,
        check_done: done as i32,
        check_total: total as i32,
        checks_left,
        checks_right,
        problems: problems
            .iter()
            .map(|check| check_words(check, worry))
            .collect(),
        fix,
        fix_words,
        mic: mic_state(state).into(),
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
    /// What it opens on: "deck", "chat", "tally" or "sign", and the tally's scene or the
    /// sign's words.
    pub job: String,
    pub job_part: String,
    /// "Android 14 · app 0.56.0", once the phone said.
    pub meta: String,
    /// Its own news while connected, each a short chip: "Wi-Fi, same network",
    /// "Battery 18%" or "Charging", "Answers in 28 ms right now". Empty: not known.
    pub network: String,
    pub battery: String,
    pub battery_low: bool,
    pub answers: String,
    /// "Battery is low. Plug the phone in before you go live."
    pub warn: String,
    /// Look › Effects on the phone, and what Auto picked.
    pub effects: String,
    pub effects_note: String,
}

/// Below this, a phone that isn't charging is warned about on the Phones page.
pub const LOW_PHONE_BATTERY: u8 = 20;

/// The one battery rule Home and the Phones page share: under [LOW_PHONE_BATTERY] and
/// not charging.
pub fn battery_low(health: Option<&crate::view::PhoneHealth>) -> bool {
    health.is_some_and(|h| !h.charging && h.battery.is_some_and(|b| b < LOW_PHONE_BATTERY))
}

/// A phone's own news, in words: (network, battery, low, answers, warn, meta, effects,
/// effects note). All empty while it's away or hasn't said.
fn health_words(
    health: Option<&crate::view::PhoneHealth>,
) -> (String, String, bool, String, String, String, String, String) {
    let Some(h) = health else {
        return Default::default();
    };
    let network = match h.network.as_str() {
        "wifi" => "Wi-Fi, same network",
        "cable" => "Cable",
        _ => "Connected",
    }
    .to_string();
    let battery = match (h.battery, h.charging) {
        (Some(level), true) => format!("Charging, {level}%"),
        (None, true) => "Charging".to_string(),
        (Some(level), false) => format!("Battery {level}%"),
        (None, false) => String::new(),
    };
    let low = battery_low(Some(h));
    let answers = h
        .answers_ms
        .map(|ms| format!("Answers in {ms} ms right now"))
        .unwrap_or_default();
    let warn = if low {
        "Battery is low. Plug the phone in before you go live.".to_string()
    } else {
        String::new()
    };
    let meta = [
        (!h.android.is_empty()).then(|| format!("Android {}", h.android)),
        (!h.app.is_empty()).then(|| format!("app {}", h.app)),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ");
    let note = if h.effects == "Auto" && h.light {
        "Balanced is saving on this slow phone.".to_string()
    } else {
        String::new()
    };
    (
        network,
        battery,
        low,
        answers,
        warn,
        meta,
        h.effects.clone(),
        note,
    )
}

/// Every paired phone, online ones first, then the most recently seen.
pub fn phones(view: &View, now: DateTime<Local>) -> Vec<PhoneItemWords> {
    let mut phones: Vec<_> = view.phones.iter().collect();
    phones.sort_by_key(|phone| (!phone.connected, -phone.seen));
    phones
        .into_iter()
        .map(|phone| {
            let (network, battery, battery_low, answers, warn, meta, effects, effects_note) =
                health_words(phone.health.as_ref());
            PhoneItemWords {
                network,
                battery,
                battery_low,
                answers,
                warn,
                meta,
                effects,
                effects_note,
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
                job: match view.settings.phone_jobs.get(&phone.id) {
                    None | Some(PhoneJob::Deck) => "deck",
                    Some(PhoneJob::Chat) => "chat",
                    Some(PhoneJob::Tally(_)) => "tally",
                    Some(PhoneJob::Sign(_)) => "sign",
                    Some(PhoneJob::Clock) => "clock",
                    Some(PhoneJob::Helper) => "helper",
                    Some(PhoneJob::Talk) => "talk",
                }
                .into(),
                job_part: match view.settings.phone_jobs.get(&phone.id) {
                    Some(PhoneJob::Tally(part) | PhoneJob::Sign(part)) => part.clone(),
                    _ => String::new(),
                },
            }
        })
        .collect()
}

/// A phone's job from the Phones page: "deck", "chat" (once a chat name is set), "tally"
/// with a scene OBS lists (the one shown first when none is given), or "sign" with one of
/// the desk signs.
pub fn phone_job(view: &View, job: &str, part: &str) -> Result<Option<PhoneJob>, String> {
    let settings = &view.settings;
    match job {
        "deck" => Ok(Some(PhoneJob::Deck)),
        "chat"
            if [
                &settings.chat_twitch,
                &settings.chat_youtube,
                &settings.chat_kick,
            ]
            .iter()
            .all(|name| name.trim().is_empty()) =>
        {
            Err("Add your Twitch, YouTube or Kick name in Streaming › Chat first".into())
        }
        "chat" => Ok(Some(PhoneJob::Chat)),
        "clock" => Ok(Some(PhoneJob::Clock)),
        "helper" => Ok(Some(PhoneJob::Helper)),
        "talk" => Ok(Some(PhoneJob::Talk)),
        "tally" => {
            let scenes = &view.names.scenes;
            let scene = if part.is_empty() {
                scenes
                    .first()
                    .cloned()
                    .ok_or("Open OBS first: the tally light follows one of its scenes")?
            } else if scenes.iter().any(|scene| scene == part) {
                part.to_string()
            } else {
                return Err(format!("OBS has no scene called {part}"));
            };
            Ok(Some(PhoneJob::Tally(scene)))
        }
        "sign" => {
            let sign = if part.is_empty() { DESK_SIGNS[0] } else { part };
            if DESK_SIGNS.contains(&sign) {
                Ok(Some(PhoneJob::Sign(sign.to_string())))
            } else {
                Err("That isn't one of the desk signs".into())
            }
        }
        _ => Err("That isn't a job a phone can do".into()),
    }
}

/// Where phones reach this PC, for when the camera can't: "This PC: 192.168.1.23, port
/// 8780". Empty with no network: [`pair_warning`] says so above the code.
pub fn pair_where(view: &View) -> String {
    match view.link.addresses.as_slice() {
        [] => String::new(),
        [one] => format!("This PC: {one}, port {}", view.link.port),
        many => format!("This PC: {}, port {}", many.join(" or "), view.link.port),
    }
}

/// Why no phone can scan its way in yet, and what to do: the PC is on no network, or
/// Windows hides it from phones (plan 6.47). Empty when neither. Shown above the code.
pub fn pair_warning(view: &View) -> String {
    if view.link.addresses.is_empty() {
        "This PC isn't on a home network, so no phone can reach it. Connect it to your Wi-Fi or router, then close this and choose Add a phone again.".into()
    } else if view.link.public_network {
        "Windows calls this Wi-Fi a public network, so it hides this PC from your phone. Make it private: Windows Settings › Network & internet › Wi-Fi › your Wi-Fi's name › Private network. Then scan again.".into()
    } else {
        String::new()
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

/// A key as the Deck screen draws it, like the phone: its name, icon, colour, and its
/// state in words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyTileWords {
    pub id: String,
    pub label: String,
    /// The icon's path on the 24-unit grid.
    pub icon: &'static str,
    /// "On air", "Showing", "Muted"…; empty when the key has no state to show.
    pub state: String,
    /// "live", "ok", "off" or "neutral".
    pub tone: &'static str,
    /// The key's own colour, if it has one.
    pub color: Option<(u8, u8, u8)>,
    pub folder: bool,
    /// A scene key's scene, when its picture is shown (Settings › Effects).
    pub picture: Option<std::sync::Arc<deck_core::ppm::Picture>>,
    /// The key's own picture (yours, or its program's icon), by id, in place of the icon.
    pub own_picture: Option<String>,
    /// A scene key: its name alone, centred and strong, with no icon.
    pub scene: bool,
    /// Held to use: a small hand in the corner.
    pub hold: bool,
    /// Its state in words under the name: only a number or a clock (the minimal key shows
    /// every other state as a dot).
    pub words: bool,
    /// Where it shows, in [`deck_core::deck::PLACES`]' order (the key menu's Show on).
    pub shown: [bool; 6],
    /// Picked for the watch (the key menu's On the watch).
    pub on_watch: bool,
    /// "Kept off the phone and the watch": said on the key in Edit deck; empty when it
    /// shows everywhere.
    pub kept_off: String,
    /// A bar key (final design): a sound's level the PC can read, 0 to 100, drawn as a
    /// fill and dragged; None for any other key, or while the level can't be read.
    pub level: Option<u8>,
    pub muted: bool,
    /// A light's warmth bar, drawn in its own colour.
    pub warmth: bool,
    /// An up and down bar: a dash, stepped a notch at a time.
    pub steps: bool,
    /// A running countdown's time left, 0 to 100, drawn as a bar that empties (final
    /// design, "Bar keys: every state"); None for any other key.
    pub timer_fill: Option<u8>,
    /// A bar's step a wheel notch or drag snap (its Steps option, or 5), and how far a drag
    /// from bottom to top goes, in hundredths of the key's height (Finger travel).
    pub bar_step: u8,
    pub bar_travel: u8,
    /// What the key does, in a few words, for its menu's quick edit: the action's name, a
    /// folder, or how many steps.
    pub does: String,
}

/// What a key does, in a few words: its action's name, "A folder" or "3 steps".
pub fn key_does(key: &Key) -> String {
    if key.is_folder() {
        return "A folder".into();
    }
    match key.steps() {
        [] => "Nothing yet".into(),
        [step] => deck_core::actions::action_type(&step.id)
            .map_or_else(|| step.id.clone(), |kind| kind.label.to_string()),
        steps => format!("{} steps", steps.len()),
    }
}

/// A bar key's finger travel in hundredths of the key's height: Short 60, Normal 100,
/// Long 160.
pub fn bar_travel(key: &Key) -> u8 {
    match deck_core::hub::bar_feel(key)
        .as_ref()
        .and_then(|feel| feel["travel"].as_str())
    {
        Some("short") => 60,
        Some("long") => 160,
        _ => 100,
    }
}

/// A slider key's level and mute, as the PC last read them; None for any other key.
pub fn bar_level(key: &Key, view: &View) -> Option<(u8, bool)> {
    let [step] = key.steps() else { return None };
    if !deck_core::hub::is_bar(&step.id) {
        return None;
    }
    let words = &view.state["keyWords"][&key.id];
    let level = words["level"].as_u64().filter(|level| *level <= 100)?;
    Some((level as u8, words["muted"].as_bool().unwrap_or(false)))
}

/// A screen of [`deck_core::deck::PLACES`] as the key menu names it.
pub fn place_name(place: &str) -> &'static str {
    match place {
        "phone" => "Phone",
        "tablet" => "Tablet",
        "mini" => "Mini deck",
        "watch" => "Watch",
        "pc" => "PC deck",
        "widgets" => "Widgets",
        _ => "",
    }
}

/// "Kept off the phone and the watch", for a key with screens it doesn't show on.
pub fn kept_off(key: &Key) -> String {
    let names: Vec<&str> = deck_core::deck::PLACES
        .iter()
        .filter(|place| !key.shows_on(place))
        .map(|place| match *place {
            "phone" => "the phone",
            "tablet" => "tablets",
            "mini" => "the mini deck",
            "watch" => "the watch",
            "widgets" => "the phone's widgets",
            _ => "this PC's deck",
        })
        .collect();
    match names.as_slice() {
        [] => String::new(),
        [one] => format!("Kept off {one}"),
        [rest @ .., last] => format!("Kept off {} and {last}", rest.join(", ")),
    }
}

/// A key colour's look (brand.md: lilac, sky, mint, tangerine, bubblegum, sand). Never
/// red or green, which mean live and on.
pub fn key_colour(name: &str) -> Option<(u8, u8, u8)> {
    Some(match name {
        "purple" => (0xB4, 0x9C, 0xFF),
        "indigo" => (0x7F, 0xAE, 0xFF),
        "teal" => (0x4F, 0xD8, 0xC8),
        "orange" => (0xFF, 0xA2, 0x66),
        "pink" => (0xFF, 0x8F, 0xCF),
        "sand" => (0xE0, 0xC4, 0x8F),
        _ => return None,
    })
}

/// What a key's light says, from OBS's confirmed state only. A key never lights up from
/// its own press.
pub fn key_state(key: &Key, view: &View) -> (String, &'static str) {
    if key.is_folder() {
        return ("Folder".into(), "neutral");
    }
    let steps = key.steps();
    if steps.len() > 1 {
        return (format!("{} steps", steps.len()), "neutral");
    }
    let Some(action) = steps.first() else {
        return (String::new(), "neutral");
    };
    let state = &view.state;
    // The show's clocks, as the PC counts them: a plan key's part, a break's time left
    if let Some(words) = state["keyWords"][&key.id]["text"].as_str() {
        let tone = match state["keyWords"][&key.id]["tone"].as_str() {
            Some("on") => "ok",
            Some("over") => "live",
            // Its app isn't open ("Open Teams"): dimmed
            Some("off") => "off",
            _ => "neutral",
        };
        return (words.to_string(), tone);
    }
    let connected = state["obs"] == "connected";
    if action_type(&action.id).is_some_and(|kind| kind.needs_obs) && !connected {
        return ("OBS is closed".into(), "off");
    }
    let live = state["live"] == true;
    let said = |words: &str, tone| (words.to_string(), tone);
    match action.id.as_str() {
        "scene" if action.field("name") == state["scene"].as_str() => {
            if live {
                said("On air", "live")
            } else {
                said("Showing", "ok")
            }
        }
        // The vertical stream's scene, from its own state (plan 6.33)
        "vertical.scene"
            if !state["vertical"].is_null()
                && action.field("name") == state["vertical"]["scene"].as_str() =>
        {
            if state["vertical"]["live"] == true {
                said("On air", "live")
            } else {
                said("Showing", "ok")
            }
        }
        "mute" | "unmute" | "mute.toggle" => match source_muted(action, state) {
            Some(true) => said("Muted", "live"),
            Some(false) => said("On", "ok"),
            None => said("", "neutral"),
        },
        "record.start" | "record.stop" | "record.toggle" if state["recording"] == true => {
            if state["recordPaused"] == true {
                said("Paused", "neutral")
            } else {
                said("Recording", "live")
            }
        }
        "record.pause.toggle" if state["recordPaused"] == true => said("Paused", "live"),
        "studio.toggle" if state["studio"] == true => said("On", "ok"),
        "stream.start" | "stream.stop" if live => said("Live", "live"),
        _ => said("", "neutral"),
    }
}

/// Whether OBS says this key's sound source is muted: the mic and desktop audio are the
/// two OBS reports on.
fn source_muted(action: &Action, state: &Value) -> Option<bool> {
    let source = action.field("source")?;
    if state["micName"].as_str() == Some(source) {
        return Some(state["mic"] == "muted");
    }
    state["levels"]
        .as_array()?
        .iter()
        .find(|level| level["name"].as_str() == Some(source))
        .and_then(|level| level["muted"].as_bool())
}

/// A label of only dashes (or lines like them) and spaces is drawn as a divider (plan 5.15).
pub fn is_divider(label: &str) -> bool {
    let line = |c: char| matches!(c, '-' | '—' | '–' | '_' | '=');
    label.chars().filter(|c| line(*c)).count() >= 2
        && label.chars().all(|c| line(c) || c.is_whitespace())
}

/// The longest part of a name that is drawn on one line: a name wraps at spaces, and after
/// "/" and "-" ("on/off").
pub fn longest_word(name: &str) -> &str {
    name.split_inclusive(|c: char| c.is_whitespace() || c == '/' || c == '-')
        .map(str::trim)
        .max_by_key(|word| word.chars().count())
        .unwrap_or_default()
}

/// A long label shrinks a step before it ends in … (plan 5.15).
pub fn is_long(label: &str) -> bool {
    label.chars().count() > 16
}

/// The keys of a page as tiles.
pub fn tiles(keys: &[Key], view: &View) -> Vec<KeyTileWords> {
    keys.iter()
        .map(|key| {
            let own_picture = deck_core::pictures::id_of(&key.icon).map(str::to_string);
            let icon_name = if !key.icon.is_empty() && own_picture.is_none() {
                key.icon.as_str()
            } else if key.is_folder() {
                "folder"
            } else if key.steps().len() > 1 {
                "steps"
            } else {
                key.steps()
                    .first()
                    .map(deck_core::actions::icon_of)
                    .filter(|icon| !icon.is_empty())
                    .unwrap_or("app")
            };
            let (mut state, mut tone) = key_state(key, view);
            let first = key.steps().first().map(|action| action.id.as_str());
            // A module switched off (plan 6.35): the key stays, and says so
            let off = module_off(key, &view.settings);
            if let Some(off) = off {
                state = deck_core::modules::key_off_words(off);
                tone = "neutral";
            }
            // A scene key, horizontal or vertical: its name alone, no icon, unless you gave it one
            // (owner, 11 Dec)
            let scene = key.steps().len() == 1
                && match first {
                    Some("scene") => key.icon.is_empty() || key.icon == "scene",
                    Some("vertical.scene") => key.icon.is_empty() || key.icon == "vertical",
                    _ => false,
                };
            let words = off.is_some()
                || (!state.is_empty()
                    && tone != "off"
                    && (view.state["keyWords"][&key.id]["text"].is_string()
                        || first.is_some_and(|id| id.starts_with("number."))));
            let picture = match key.steps() {
                [only] if only.id == "scene" => only
                    .field("name")
                    .and_then(|scene| view.scene_pictures.get(scene))
                    .cloned(),
                _ => None,
            };
            KeyTileWords {
                picture,
                own_picture,
                id: key.id.clone(),
                label: key.label.clone(),
                icon: crate::icons::icon(icon_name),
                state,
                tone,
                color: key_colour(&key.color),
                folder: key.is_folder(),
                scene,
                hold: key.holds(),
                words,
                shown: deck_core::deck::PLACES.map(|place| key.shows_on(place)),
                on_watch: key.on_watch,
                kept_off: kept_off(key),
                level: bar_level(key, view).map(|(level, _)| level),
                muted: bar_level(key, view).is_some_and(|(_, muted)| muted),
                warmth: matches!(key.steps(), [step] if step.id.ends_with(".warmth")),
                steps: matches!(key.steps(), [step] if step.id == deck_core::hub::STEPS_BAR),
                timer_fill: view.state["keyWords"][&key.id]["timeLeft"]
                    .as_u64()
                    .map(|share| share.min(100) as u8),
                bar_step: deck_core::hub::bar_step(key),
                bar_travel: bar_travel(key),
                does: key_does(key),
            }
        })
        .collect()
}

/// The switched-off module a key needs (plan 6.35), by name: the first of its steps' (and
/// a folder's none). Core and Safety are never off.
pub fn module_off(key: &Key, settings: &deck_core::deck::Settings) -> Option<&'static str> {
    deck_core::modules::key_off(key, settings)
}

/// One field of an action in the editor: what it asks for and how.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldWords {
    pub name: String,
    pub label: String,
    /// "text", "choice" or "switch".
    pub kind: &'static str,
    pub value: String,
    /// What a "choice" offers: OBS's own names, or the media keys.
    pub choices: Vec<String>,
    pub required: bool,
    pub hint: String,
}

/// The fields of an action for the editor, with OBS's names where it has them. A name
/// OBS doesn't list (renamed, or OBS closed) stays offered, so nothing is lost.
pub fn fields(action: &Action, view: &View) -> Vec<FieldWords> {
    let Some(kind) = action_type(&action.id) else {
        return Vec::new();
    };
    let mode = action.field("mode").unwrap_or("open");
    let mut shown: Vec<FieldWords> = Vec::new();
    if action.id == "app" && !view.apps.is_empty() {
        // The Start menu's apps and games: picking one fills in the path below
        shown.push(FieldWords {
            name: APP_PICK.to_string(),
            label: "Apps and games on this PC".to_string(),
            kind: "choice",
            value: String::new(),
            choices: view.apps.iter().map(|app| app.name.clone()).collect(),
            required: false,
            hint: "From your Start menu. Nothing is sent anywhere.".to_string(),
        });
    }
    let fields = crate::editor::visible_fields(kind)
        .filter(|field| action.id != "app" || field.name != "scene" || mode == "scene")
        .map(|field| {
            let value = action.field(field.name).unwrap_or_default().to_string();
            let with_value = |mut list: Vec<String>| {
                if !value.is_empty() && !list.contains(&value) {
                    list.insert(0, value.clone());
                }
                list
            };
            let (kind_word, choices, hint) = match field.kind {
                FieldKind::VerticalScene => (
                    "choice",
                    with_value(view.names.vertical.clone()),
                    if view.names.vertical.is_empty() {
                        "Its scenes show here while OBS is open with the Aitum Vertical plugin"
                    } else {
                        ""
                    },
                ),
                FieldKind::Filter => {
                    let source = action.field("source").unwrap_or_default();
                    let filters = view.names.filters.get(source).cloned().unwrap_or_default();
                    let hint = if view.names.sources.is_empty() {
                        "Open OBS to pick from its filters"
                    } else if source.is_empty() {
                        "Pick the source first"
                    } else if filters.is_empty() {
                        "OBS has no filter on this source: right-click it in OBS › Filters"
                    } else {
                        ""
                    };
                    ("choice", with_value(filters), hint)
                }
                FieldKind::Transition => (
                    "choice",
                    with_value(view.names.transitions.clone()),
                    if view.names.transitions.is_empty() {
                        "Open OBS to pick from its transitions"
                    } else {
                        ""
                    },
                ),
                FieldKind::Turn | FieldKind::MediaJob => (
                    "choice",
                    crate::editor::choice_words(field.kind)
                        .iter()
                        .map(|(_, words)| words.to_string())
                        .collect(),
                    "",
                ),
                FieldKind::Level => ("text", Vec::new(), "A whole number, 0 to 100"),
                FieldKind::BoardSound => (
                    "choice",
                    with_value(view.sounds.iter().map(|sound| sound.name.clone()).collect()),
                    if view.sounds.is_empty() {
                        "Add a sound on the Sounds page first"
                    } else {
                        ""
                    },
                ),
                FieldKind::SoundGroup => {
                    let mut groups: Vec<String> = Vec::new();
                    for sound in view.sounds.iter().filter(|sound| !sound.group.is_empty()) {
                        if !groups.contains(&sound.group) {
                            groups.push(sound.group.clone());
                        }
                    }
                    let hint = if view.sounds.is_empty() {
                        "Add sounds on the Sounds page first"
                    } else if groups.is_empty() {
                        "Give sounds a group on the Sounds page to pick from one"
                    } else {
                        ""
                    };
                    ("choice", with_value(groups), hint)
                }
                FieldKind::Deck => (
                    "choice",
                    with_value(
                        view.settings
                            .profiles
                            .iter()
                            .map(|deck| deck.name.clone())
                            .collect(),
                    ),
                    "",
                ),
                FieldKind::Scene => (
                    "choice",
                    with_value(view.names.scenes.clone()),
                    if view.names.scenes.is_empty() {
                        "Open OBS to pick from its scenes"
                    } else {
                        ""
                    },
                ),
                FieldKind::Source => (
                    "choice",
                    with_value(sources_for(&action.id, &view.names)),
                    if view.names.sources.is_empty() {
                        "Open OBS to pick from its sources"
                    } else {
                        ""
                    },
                ),
                FieldKind::Media => (
                    "choice",
                    MEDIA_KEYS.iter().map(|key| key.to_string()).collect(),
                    "",
                ),
                FieldKind::Sign => (
                    "choice",
                    DESK_SIGNS.iter().map(|sign| sign.to_string()).collect(),
                    "",
                ),
                FieldKind::Cut => (
                    "switch",
                    Vec::new(),
                    "Cut straight away, not the usual transition",
                ),
                FieldKind::Private => (
                    "switch",
                    Vec::new(),
                    "Private: phones show Private snippet, never its name",
                ),
                // A bar key's options (final design, "Edit deck: a bar key")
                FieldKind::BarOption => match field.name {
                    "saved" => ("text", Vec::new(), "Empty for none"),
                    "letGo" => (
                        "switch",
                        Vec::new(),
                        "Send only when I let go, for an app that can't keep up",
                    ),
                    name => (
                        "choice",
                        with_value(
                            deck_core::actions::bar_option_values(name)
                                .iter()
                                .map(|value| value.to_string())
                                .collect(),
                        ),
                        "",
                    ),
                },
                FieldKind::Seconds => ("text", Vec::new(), "Seconds, up to 30"),
                FieldKind::Minutes => ("text", Vec::new(), "Whole minutes, up to 120"),
                FieldKind::Name => ("text", Vec::new(), ""),
                FieldKind::Channel => (
                    "choice",
                    deck_core::actions::VOICEMEETER_CHANNELS
                        .iter()
                        .map(|c| c.to_string())
                        .collect(),
                    "",
                ),
                FieldKind::Times => ("text", Vec::new(), "How many times in all, 2 to 20"),
                FieldKind::Program => (
                    "text",
                    Vec::new(),
                    "The program's file name, like zoom.exe or chrome.exe",
                ),
                FieldKind::When => (
                    "choice",
                    deck_core::actions::ONLY_IF
                        .iter()
                        .map(|w| w.to_string())
                        .collect(),
                    "",
                ),
                FieldKind::Compare => (
                    "choice",
                    deck_core::actions::COMPARE
                        .iter()
                        .map(|c| c.to_string())
                        .collect(),
                    "",
                ),
                FieldKind::Amount => ("text", Vec::new(), "A number; empty adds 1"),
                FieldKind::Keys => ("text", Vec::new(), "Like ctrl+shift+m"),
                FieldKind::Url => ("text", Vec::new(), "A web address"),
                // A program or file that's gone (final design, Editing a key): said, and
                // Browse… replaces it
                FieldKind::Path if deck_core::hub::path_gone(&value) => (
                    "path",
                    Vec::new(),
                    "Not found on this PC any more: replace it with Browse…",
                ),
                FieldKind::Path => ("path", Vec::new(), "A program, file or folder on this PC"),
                FieldKind::File => ("path", Vec::new(), "A sound file on this PC"),
                FieldKind::Text => ("text", Vec::new(), "The words to type"),
                FieldKind::Hidden => ("text", Vec::new(), ""),
                FieldKind::AppMode => (
                    "choice",
                    APP_MODE_WORDS
                        .iter()
                        .map(|(_, words)| words.to_string())
                        .collect(),
                    match mode {
                        "front" => "Only if it's open. Never starts it.",
                        "scene" => "Opens it, waits for its window, then switches scene.",
                        _ => "Starts it. If it's open already, brings it to the front.",
                    },
                ),
                FieldKind::Routine => (
                    "choice",
                    with_value(
                        view.settings
                            .routines
                            .iter()
                            .map(|r| r.name.clone())
                            .collect(),
                    ),
                    if view.settings.routines.is_empty() {
                        "Make a routine on the Routines page first"
                    } else {
                        ""
                    },
                ),
            };
            // A choice kept as an id shows its words; left out, what it does then
            let choices_said = crate::editor::choice_words(field.kind);
            let value = choices_said
                .iter()
                .find(|(id, _)| *id == value)
                .or(choices_said.first().filter(|_| value.is_empty()))
                .map_or(value, |(_, words)| words.to_string());
            FieldWords {
                name: field.name.to_string(),
                label: field.label.to_string(),
                kind: kind_word,
                value,
                choices,
                required: field.required,
                hint: hint.to_string(),
            }
        });
    shown.extend(fields);
    shown
}

/// The sources worth offering for an action: a refresh needs a browser source, words on
/// stream a text source, a volume something that makes a sound.
fn sources_for(action: &str, names: &crate::view::ObsNames) -> Vec<String> {
    match action {
        "source.refresh" => names.sources_of(&["browser_source"]),
        "source.text" => names.sources_of(&["text_"]),
        "media.source" => names.sources_of(&["ffmpeg_source", "vlc_source"]),
        "filter.toggle" if !names.filters.is_empty() => names.filters.keys().cloned().collect(),
        "mute" | "unmute" | "mute.toggle" | deck_core::hub::PUSH_TO_TALK => names.with_sound(),
        volume if volume.starts_with("volume.") => names.with_sound(),
        _ => names.sources.clone(),
    }
}

/// The editor's list of the Start menu's apps: not a field of the key, but picking from
/// it fills in the app's path.
pub const APP_PICK: &str = "pick-app";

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

/// "9:40 PM", while Mic Guard is paused (the hub's `guardPausedUntil`, on this PC's clock).
pub fn paused_until(view: &View) -> Option<String> {
    let until = view.state["guardPausedUntil"].as_i64()?;
    let at = chrono::DateTime::from_timestamp(until, 0)?;
    if at <= chrono::Utc::now() {
        return None;
    }
    Some(deck_core::times::of(&at.with_timezone(&chrono::Local)))
}

/// The countdown before going live, as the Settings list says it.
pub fn countdown_words(seconds: u32) -> String {
    if seconds == 0 {
        "Off".to_string()
    } else {
        format!("{seconds} seconds")
    }
}

/// The other way round: "5 seconds" is 5; anything else is Off.
pub fn countdown_seconds(words: &str) -> u32 {
    words
        .split(' ')
        .next()
        .and_then(|number| number.parse().ok())
        .filter(|seconds| deck_core::deck::COUNTDOWNS.contains(seconds))
        .unwrap_or(0)
}

/// Whether the window draws Light effects: the person's choice, or on Auto what the PC
/// asks for (Windows' animations off, or 4 GB of memory or less).
pub fn effects_light(choice: &str, pc_asks: bool) -> bool {
    match choice {
        "light" => true,
        "full" => false,
        _ => pc_asks,
    }
}

/// Battery and speed (final design): "Best look", "Balanced" (picks for this PC) or
/// "Saver", and back. Taps, Panic, the mic and warnings are never slowed by any of them.
pub fn effects_words(choice: &str) -> &'static str {
    match choice {
        "light" => "Saver",
        "full" => "Best look",
        _ => "Balanced",
    }
}

pub fn effects_choice(words: &str) -> &'static str {
    match words {
        "Saver" => "light",
        "Best look" => "full",
        _ => "auto",
    }
}

/// Settings › When you close the window: the list's words, and back.
pub fn close_words(choice: &str) -> &'static str {
    match choice {
        "tray" => "Keep running",
        "quit" => "Quit",
        _ => "Ask me",
    }
}

pub fn close_choice(words: &str) -> &'static str {
    match words {
        "Keep running" => "tray",
        "Quit" => "quit",
        _ => "ask",
    }
}

/// Under Battery and speed: what each choice does, and on Balanced what this PC got.
pub fn effects_note(choice: &str, pc_asks: bool) -> String {
    let saver = "Saver turns off shadows and movement. Taps, Panic and the mic stay as fast.";
    match choice {
        "light" => saver.to_string(),
        "full" => "Best look: every shadow and movement, whatever the PC.".to_string(),
        _ if pc_asks => format!(
            "{saver} Balanced picked Saver: Windows' animations are off, or this PC has 4 GB of memory or less."
        ),
        _ => format!("{saver} Balanced picked Best look on this PC."),
    }
}

/// Saver on battery (final design): on its battery, with the switch on, the window draws
/// Saver whatever is picked, until the PC is plugged in again.
pub fn battery_saver(view: &View) -> bool {
    view.on_battery && view.settings.saver_on_battery
}

/// Under Saver on battery: what it does, and whether it's doing it now.
pub fn battery_note(view: &View) -> &'static str {
    if battery_saver(view) {
        "On battery now: Saver is on until this PC is plugged in again"
    } else {
        "On its battery, this PC uses Saver until it's plugged in again"
    }
}

/// What a job does, in a few words: its action, or "3 steps".
fn job_said(job: &Key) -> String {
    match job.steps() {
        [] => "nothing".into(),
        [one] => action_type(&one.id)
            .map(|kind| kind.label.to_string())
            .unwrap_or_else(|| "something".into()),
        several => format!("{} steps", several.len()),
    }
}

/// The key editor's line under Tap, Long press, Two taps: what the other jobs do.
/// Empty when the key does only one thing.
pub fn slots_said(key: &Key) -> String {
    let mut said = Vec::new();
    if let Some(job) = &key.long_press {
        said.push(format!("Long press: {}", job_said(job)));
    }
    if let Some(job) = &key.double_tap {
        said.push(format!("Two taps: {}", job_said(job)));
    }
    if let Some(job) = &key.shift {
        said.push(format!("Shift: {}", job_said(job)));
    }
    said.join(". ")
}

// After the stream (module 70)

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarkWords {
    pub index: usize,
    pub time: String,
    pub name: String,
    pub from: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MomentWords {
    pub time: String,
    pub name: String,
    /// A clip with a file to show; the vertical plugin's clips name none.
    pub file: bool,
}

/// One stream's chapters on the Streaming page: the horizontal stream's or the vertical
/// one's, one box each, only for the streams the show had (owner, 17 Dec).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChapterGroupWords {
    /// "Your stream", "Your vertical stream", or "Horizontal stream" and "Vertical
    /// stream" when the show had both.
    pub title: String,
    pub vertical: bool,
    pub chapters: String,
    pub notes: Vec<String>,
    /// Scene changes too quick to be chapters, in words, with their own Copy; empty when
    /// the chapters already hold every scene change (then there's one list, not two).
    pub left_out: String,
    /// That stream's scenes as a bar, each name a button that leaves it out of the
    /// chapters or puts it back.
    pub stretches: Vec<StretchWords>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AfterWords {
    /// No stream kept yet.
    pub empty: bool,
    /// Its id: when OBS said it went live.
    pub started: i64,
    pub live: bool,
    /// "After the stream: 4 Dec, 9:30 PM to 11:44 PM · kept on this PC only", or
    /// "This stream: Today, 9:30 PM, live now · …" while live.
    pub title: String,
    pub chips: Vec<String>,
    pub marks: Vec<MarkWords>,
    /// Each stream's chapters (plan 6.23, 6.46): horizontal, vertical, or both.
    pub groups: Vec<ChapterGroupWords>,
    pub clips: Vec<MomentWords>,
    pub catches: Vec<MomentWords>,
    /// The streams kept, for the picker: "Today, 9:30 PM · 1:02:05 · Vertical".
    pub streams: Vec<String>,
    pub chosen: usize,
    /// Make it a key: what the deck in use has no key for yet.
    pub make: Vec<deck_core::recap::Suggestion>,
    /// Next time: the note the check before going live shows.
    pub next_time: String,
}

fn day_and_time(at: i64, now: DateTime<Local>) -> String {
    let Some(then) = Local.timestamp_opt(at, 0).single() else {
        return String::new();
    };
    let time = deck_core::times::of(&then);
    match now
        .date_naive()
        .signed_duration_since(then.date_naive())
        .num_days()
    {
        0 => format!("Today, {time}"),
        1 => format!("Yesterday, {time}"),
        _ => format!("{}, {time}", then.format("%-d %b")),
    }
}

/// The page for the stream `chosen` of those kept (0: the newest).
pub fn after(view: &View, chosen: usize, now: DateTime<Local>) -> AfterWords {
    let Some(recap) = view.recaps.get(chosen).or(view.recaps.first()) else {
        return AfterWords {
            empty: true,
            ..AfterWords::default()
        };
    };
    let chosen = chosen.min(view.recaps.len() - 1);
    let live = recap.ended.is_none();
    let end = match recap
        .ended
        .and_then(|at| Local.timestamp_opt(at, 0).single())
    {
        Some(ended) => format!(" to {}", deck_core::times::of(&ended)),
        None => ", live now".into(),
    };
    // No running clock here: the page is drawn again only when the stream's record changes
    let mut chips = vec![
        recap.length().map_or("Live now".to_string(), |length| {
            format!("Was live {}", clock(length))
        }),
        plural(recap.marks.len(), "mark", "marks"),
        plural(recap.clips.len(), "clip", "clips"),
    ];
    chips.push(match recap.catches.len() {
        0 => "No Mic Guard catches".into(),
        n => plural(n, "Mic Guard catch", "Mic Guard catches"),
    });
    let moment = |m: &deck_core::recap::Moment| MomentWords {
        time: clock(m.at),
        name: m.name.clone(),
        file: !m.from.is_empty(),
    };
    let both = recap.had_main() && recap.had_vertical();
    let mut groups = Vec::new();
    for vertical in [false, true] {
        let had = if vertical {
            recap.had_vertical()
        } else {
            recap.had_main()
        };
        if !had {
            continue;
        }
        let found = if vertical {
            recap.vertical_chapters()
        } else {
            recap.chapters()
        };
        let left_out = recap.left_out(vertical);
        // The bar is drawn when the page changes, so a stream still live runs to now
        let found_stretches = if vertical {
            recap.vertical_stretches(now.timestamp())
        } else {
            recap.stretches(now.timestamp())
        };
        let stream_length = found_stretches.iter().map(|s| s.seconds).sum();
        groups.push(ChapterGroupWords {
            stretches: stretch_words(found_stretches, stream_length),
            title: match (both, vertical) {
                (true, false) => "Horizontal stream",
                (true, true) => "Vertical stream",
                (false, false) => "Your stream",
                (false, true) => "Your vertical stream",
            }
            .into(),
            vertical,
            chapters: found.text(),
            notes: found.notes,
            left_out: match left_out {
                0 => String::new(),
                1 => "1 quick scene change (under 10 seconds) isn't a chapter.".into(),
                n => format!("{n} quick scene changes (under 10 seconds) aren't chapters."),
            },
        });
    }
    if groups.is_empty() {
        groups.push(ChapterGroupWords {
            title: "Your stream".into(),
            ..ChapterGroupWords::default()
        });
    }
    AfterWords {
        empty: false,
        started: recap.started,
        live,
        // While live it's this stream, not one that's over (plan 6.100)
        title: format!(
            "{}: {}{end} · kept on this PC only",
            if live {
                "This stream"
            } else {
                "After the stream"
            },
            day_and_time(recap.started, now)
        ),
        chips,
        marks: recap
            .marks
            .iter()
            .enumerate()
            .map(|(index, mark)| MarkWords {
                index,
                time: deck_core::recap::clock(mark.at),
                name: mark.name.clone(),
                from: mark.from.clone(),
            })
            .collect(),
        groups,
        clips: recap.clips.iter().map(moment).collect(),
        catches: recap.catches.iter().map(moment).collect(),
        streams: view
            .recaps
            .iter()
            .map(|kept| {
                let mut words = day_and_time(kept.started, now);
                match kept.length() {
                    Some(length) => words = format!("{words} · {}", clock(length)),
                    None => words.push_str(" · live now"),
                }
                if kept.had_vertical() {
                    words = format!("{words} · {}", kept.kind_words());
                }
                words
            })
            .collect(),
        chosen,
        make: deck_core::recap::make_it_a_key(recap, &view.settings),
        next_time: view.settings.next_time.clone(),
    }
}

/// The mic as OBS last confirmed it: "on", "muted", or "none" when OBS hasn't said. Home's
/// Mic card and the mic light both read it here, so they can't disagree.
pub fn mic_state(state: &serde_json::Value) -> &'static str {
    match state["mic"].as_str() {
        Some("on") => "on",
        Some("muted") => "muted",
        _ => "none",
    }
}

/// First run's Try it step: what to tap, and how the tap went (title, words), only as
/// this PC answered it.
pub fn first_tap_words(view: &View) -> (String, String) {
    match &view.first_tap {
        None => {
            let key = view
                .settings
                .profile()
                .pages
                .iter()
                .flat_map(|page| page.keys.iter())
                .find(|key| !key.is_folder())
                .map(|key| key.label.clone());
            (
                "Waiting for your tap".into(),
                match key {
                    Some(label) => format!("Tap {label} on your phone and watch it happen."),
                    None => "Tap any key on your phone and watch it happen.".into(),
                },
            )
        }
        Some(tap) => {
            let answers = tap
                .answers_ms
                .map(|ms| format!(" The phone answers in {ms} ms."))
                .unwrap_or_default();
            if tap.ok {
                let did = if tap.words.is_empty() {
                    format!("{} ran.", tap.key)
                } else {
                    format!("{}: {}.", tap.key, tap.words.trim_end_matches('.'))
                };
                ("It worked".into(), format!("{did}{answers}"))
            } else {
                (
                    "Your tap reached this PC".into(),
                    format!(
                        "{} didn't run: {}. Fix that and tap again, or finish now.",
                        tap.key,
                        tap.words.trim_end_matches('.')
                    ),
                )
            }
        }
    }
}

/// Settings › Privacy: how long "What happened" keeps, in words.
pub fn log_keep_words(days: u32) -> &'static str {
    match days {
        0 => "Until I quit",
        1 => "1 day",
        _ => "7 days",
    }
}

/// The days for those words.
pub fn log_keep_days(words: &str) -> u32 {
    match words {
        "Until I quit" => 0,
        "1 day" => 1,
        _ => 7,
    }
}

/// Settings › Forget the counts: how much is counted, in plain words.
pub fn counted(usage: &deck_core::usage::Usage) -> String {
    let presses: u32 = usage.decks.values().map(|deck| deck.total()).sum();
    match presses {
        0 => "Nothing counted".into(),
        1 => "1 press counted, on this PC only".into(),
        n => format!("{n} presses counted, on this PC only"),
    }
}

/// The stream's health as three rings (plan 6.56), each from OBS's own figures: frames
/// sent, frames drawn in time, and OBS's share of the processor. Words say each one.
pub fn stream_rings(stream: &crate::view::StreamStats) -> Vec<RingWords> {
    let share = |percent: f64| percent.round().clamp(0.0, 100.0) as u8;
    let sent = (100.0 - stream.dropped_percent).clamp(0.0, 100.0);
    vec![
        RingWords {
            label: "Frames sent".into(),
            value: format!("{sent:.1}%"),
            part: share(sent),
            kind: "sent",
        },
        RingWords {
            label: "Frames drawn".into(),
            value: format!("{:.1}%", stream.drawn_percent),
            part: share(stream.drawn_percent),
            kind: "drawn",
        },
        RingWords {
            label: "OBS's CPU".into(),
            value: format!("{:.0}%", stream.cpu),
            part: share(stream.cpu),
            kind: "cpu",
        },
    ]
}

/// Streaming › Giveaway (plan 7.8): everything the page says, in plain words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GiveawayWords {
    /// A giveaway is open: entries may still come, or its time is up and it waits for End.
    pub open: bool,
    /// "1:23 left", "No time limit", "Time's up: no new entries".
    pub left: String,
    pub count: usize,
    /// "23 entries".
    pub count_words: String,
    pub keyword: String,
    /// The time limit as Select shows it: "None", "1 minute", "2 minutes"…
    pub minutes: String,
    /// Which sites a new giveaway takes entries from.
    pub twitch: bool,
    pub youtube: bool,
    pub kick: bool,
    /// What the streamer can say or paste before starting.
    pub announcement: String,
    /// Why entries can't come in, or have stopped; empty when chat is coming in.
    pub waiting: String,
    /// The one button that fixes `waiting`: "channel", "phone", or empty.
    pub fix: String,
    /// The names in, newest first, matching the search: (name, site's name, site id).
    pub entries: Vec<(String, String, String)>,
    /// More entries than the list shows: "and 1,204 more".
    pub more: String,
    /// The latest winner: name, site, "1 of 23 entries", and what they said since.
    pub winner: String,
    pub winner_site: String,
    pub winner_of: String,
    pub winner_answer: String,
    /// Draw is greyed out, and why: "No one has entered yet".
    pub can_draw: bool,
    pub draw_note: String,
    /// The Never pick list.
    pub never: Vec<String>,
    /// A note on the open giveaway, such as the stream having ended.
    pub note: String,
    /// The past giveaways: when, keyword, entries, winner.
    pub past: Vec<(String, String, String, String)>,
    /// Who wins, as Select shows it: "First name picked" or "Last one left".
    pub mode: String,
    /// Who wins is Last one left.
    pub last: bool,
    /// How long the wheel spins, as Select shows it: "3 seconds"…
    pub spin: String,
    /// The stream page ticks as the wheel turns.
    pub ticks: bool,
    /// Spin to the end is running.
    pub auto: bool,
    /// Last one left: "12 names still in", and who is out this round.
    pub still_in: String,
    pub out: String,
    /// Last one left is under way: names are out and nobody has won this round yet.
    pub round: bool,
}

/// Who wins, as the giveaway's Select says it.
pub fn giveaway_mode_words(mode: &str) -> &'static str {
    if mode == "last" {
        "Last one left"
    } else {
        "First name picked"
    }
}

/// How long the wheel spins, as the giveaway's Select says it.
pub fn giveaway_spin_words(seconds: u32) -> String {
    format!("{seconds} seconds")
}

/// How many names the page lists at once; the search finds the rest.
pub const GIVEAWAY_LIST: usize = 200;

/// The page for the giveaway open now (or ended last), and the ones before it.
pub fn giveaway(view: &View, search: &str, now: DateTime<Local>) -> GiveawayWords {
    use deck_core::giveaway::Giveaway;
    let settings = &view.settings;
    let at = now.timestamp();
    let platforms = deck_core::hub::giveaway_platforms(settings);
    let never = deck_core::hub::never_pick(settings);
    let current = view.giveaways.first().filter(|g| g.open());
    let entries_words = |count: usize| match count {
        1 => "1 entry".to_string(),
        n => format!("{} entries", thousands(n as u64)),
    };
    let minutes_words = |minutes: u32| match minutes {
        0 => "None".to_string(),
        1 => "1 minute".to_string(),
        n => format!("{n} minutes"),
    };
    let mut words = GiveawayWords {
        keyword: settings.giveaway_keyword.clone(),
        minutes: minutes_words(settings.giveaway_minutes),
        twitch: platforms.iter().any(|p| p == "twitch"),
        youtube: platforms.iter().any(|p| p == "youtube"),
        kick: platforms.iter().any(|p| p == "kick"),
        announcement: Giveaway::announcement(
            &settings.giveaway_keyword,
            settings.giveaway_minutes,
            platforms.iter().any(|p| p == "twitch"),
            if settings.me_name.trim().is_empty() {
                &settings.chat_twitch
            } else {
                &settings.me_name
            },
        ),
        never: never.clone(),
        mode: giveaway_mode_words(&settings.giveaway_mode).into(),
        last: settings.giveaway_mode == "last",
        spin: giveaway_spin_words(settings.giveaway_spin),
        ticks: settings.giveaway_ticks,
        auto: view.giveaway_auto,
        ..GiveawayWords::default()
    };

    // Why entries can't come in, with the one fix
    let channels = [
        &settings.chat_twitch,
        &settings.chat_youtube,
        &settings.chat_kick,
    ]
    .iter()
    .any(|c| !c.trim().is_empty());
    let phones = view.phones.iter().any(|p| p.connected);
    let reading = view
        .chat_heard
        .is_some_and(|heard| heard.elapsed() < deck_core::chat::QUIET_FOR);
    (words.waiting, words.fix) = if !channels {
        (
            "Giveaways take entries from chat. Add your channel in Streaming › Chat first.".into(),
            "channel".into(),
        )
    } else if !phones {
        (
            if current.is_some() {
                "Entries paused: no chat from your phone. They carry on when it's back.".into()
            } else {
                "Giveaways take entries from chat, which comes through your phone. Connect it first.".into()
            },
            "phone".into(),
        )
    } else if current.is_some() && !reading {
        (
            format!(
                "Entries paused: no chat from your phone. Open {} there and they carry on.",
                deck_core::APP_NAME
            ),
            String::new(),
        )
    } else {
        (String::new(), String::new())
    };

    let Some(shown) = view.giveaways.first() else {
        words.draw_note = "Start a giveaway first".into();
        return words;
    };
    words.open = shown.open();
    words.count = shown.entries.len();
    words.count_words = entries_words(shown.entries.len());
    if words.open {
        words.keyword = shown.keyword.clone();
        words.left = match shown.left(at) {
            None => "No time limit".into(),
            Some(0) => "Time's up: no new entries".into(),
            Some(left) => format!("{} left", clock(left)),
        };
    }
    let search = search.trim().to_lowercase();
    let matching: Vec<_> = shown
        .entries
        .iter()
        .rev()
        .filter(|e| search.is_empty() || e.name.to_lowercase().contains(&search))
        .collect();
    words.entries = matching
        .iter()
        .take(GIVEAWAY_LIST)
        .map(|e| {
            (
                e.name.clone(),
                deck_core::hub::site_name(&e.platform).to_string(),
                e.platform.clone(),
            )
        })
        .collect();
    if matching.len() > GIVEAWAY_LIST {
        words.more = format!(
            "and {} more. Search to find a name.",
            thousands((matching.len() - GIVEAWAY_LIST) as u64)
        );
    }
    if let Some(winner) = shown.winners.last() {
        words.winner = winner.entry.name.clone();
        words.winner_site = deck_core::hub::site_name(&winner.entry.platform).into();
        words.winner_of = format!("1 of {}", entries_words(shown.entries.len()));
        words.winner_answer = match winner.answers.first() {
            Some((after, text)) => format!(
                "Answered {} after the draw: {text}",
                match after {
                    0 | 1 => "1 second".to_string(),
                    s if *s < 120 => format!("{s} seconds"),
                    s => format!("{} minutes", s / 60),
                }
            ),
            None => "Nothing in chat from them since the draw yet".into(),
        };
    }
    let drawable = shown.drawable(&never).count();
    words.can_draw = drawable > 0;
    if words.last && drawable > 0 {
        let still = shown.still_in(&never).count();
        words.still_in = match still {
            1 => "1 name still in".into(),
            n => format!("{} names still in", thousands(n as u64)),
        };
        words.round = !shown.out.is_empty();
        if !shown.out.is_empty() {
            let names: Vec<&str> = shown
                .out
                .iter()
                .rev()
                .take(5)
                .map(|e| e.name.as_str())
                .collect();
            words.out = match shown.out.len() {
                n if n > 5 => format!("Out: {} and {} more", names.join(", "), n - 5),
                _ => format!("Out: {}", names.join(", ")),
            };
        }
    }
    words.draw_note = if shown.entries.is_empty() {
        "No one has entered yet".into()
    } else if drawable == 0 {
        "Everyone who entered has been drawn".into()
    } else {
        String::new()
    };
    // The stream ended while it was open: it stays open until you end it
    if words.open {
        let ended_after = view
            .recaps
            .first()
            .and_then(|recap| recap.ended)
            .is_some_and(|ended| ended >= shown.started);
        if ended_after {
            words.note = "Your stream has ended. The giveaway stays open until you end it.".into();
        }
    }
    words.past = view
        .giveaways
        .iter()
        .filter(|g| !g.open())
        .map(|g| {
            (
                day_and_time(g.started, now),
                g.keyword.clone(),
                entries_words(g.entries.len()),
                g.winners
                    .iter()
                    .map(|w| w.entry.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            )
        })
        .collect();
    words
}

/// Settings › About's line on the update check (final design): when it last heard from the
/// website, and "No internet" when the newest try got no answer; nothing while it's off or
/// before its first try.
pub fn update_checked_words(
    on: bool,
    checked: Option<i64>,
    unreached: bool,
    now: chrono::DateTime<chrono::Local>,
) -> String {
    use chrono::TimeZone;
    if !on {
        return String::new();
    }
    let when = checked
        .and_then(|secs| chrono::Local.timestamp_opt(secs, 0).single())
        .map(|at| {
            if at.date_naive() == now.date_naive() {
                format!("today at {}", deck_core::times::of(&at))
            } else {
                format!("{} at {}", at.format("%-d %b"), deck_core::times::of(&at))
            }
        });
    match (unreached, when) {
        (false, Some(when)) => format!("Last checked {when}"),
        (true, Some(when)) => format!("Couldn't check: no internet. Last checked {when}"),
        (true, None) => "Couldn't check: no internet. Not checked yet".to_string(),
        (false, None) => String::new(),
    }
}

/// Settings › OBS Studio's test of the connection (final design, "Settings: OBS
/// connection"): what the app found in OBS, read from OBS's own answers; empty while OBS
/// isn't connected.
pub fn obs_found(state: &serde_json::Value, connected: bool) -> String {
    if !connected {
        return String::new();
    }
    let scenes = state["scenes"].as_array().map_or(0, Vec::len);
    let scenes = plural(scenes, "scene", "scenes");
    let mic = match state["micName"].as_str().filter(|name| !name.is_empty()) {
        Some(name) => format!("your mic is {name}"),
        None => "no mic found".to_string(),
    };
    let replay = match state["replay"].as_bool() {
        Some(true) => "the replay buffer is on",
        Some(false) => "the replay buffer is off",
        None => "no replay buffer set up",
    };
    format!("Connected: {scenes}, {mic}, {replay}.")
}
