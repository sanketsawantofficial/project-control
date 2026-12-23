//! Routines (module 76): When something happens, Then run some steps. The steps are the
//! same as a key's, run one after another through the runner, so each waits for OBS to
//! confirm, Panic stops a routine before its next step, and only one set of steps runs at
//! a time. Routines are made on the PC only and never travel in a deck file.
//!
//! The watcher is edge-triggered: its first look only records what it sees, so opening
//! the app while OBS is live, or while Zoom is open, runs nothing. Only the file name of
//! a program is read, never a window title, and nothing leaves the PC.

use std::collections::HashSet;

use serde_json::{json, Value};

use crate::autoswitch::app_name;
use crate::deck::Action;
use crate::times;

/// At most this many steps in one routine, and routines on one PC.
pub const MAX_STEPS: usize = 20;
pub const MAX_ROUTINES: usize = 50;
/// How many runs Recent runs keeps (in its own file, so they outlast a restart).
pub const RECENT_RUNS: usize = 20;

/// What starts a routine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum When {
    /// A time of day, in minutes from midnight, on these weekdays (0 is Monday; none:
    /// every day).
    Time {
        minute: u32,
        days: Vec<u8>,
    },
    /// Every so many minutes, counted from midnight, so every 30 is on the hour and half past.
    Every(u32),
    /// A program starts ("zoom.exe").
    AppOpens(String),
    /// A program's last window closes.
    AppCloses(String),
    /// A program comes to the front.
    AppFront(String),
    GoLive,
    StreamEnds,
    RecordingStarts,
    RecordingStops,
    /// This scene goes on air in OBS.
    SceneOnAir(String),
    PhoneConnects,
    /// Only Try it now, the palette or its key.
    KeyOnly,
}

/// The shortest and longest an every-so-many-minutes routine waits.
pub const EVERY: std::ops::RangeInclusive<u32> = 1..=720;

impl When {
    pub fn to_json(&self) -> Value {
        match self {
            When::Time { minute, days } => {
                let mut data = json!({"on": "time", "at": times::stored(*minute)});
                if !days.is_empty() {
                    data["days"] = json!(days);
                }
                data
            }
            When::Every(minutes) => json!({"on": "every", "minutes": minutes}),
            When::AppOpens(app) => json!({"on": "app-opens", "app": app}),
            When::AppCloses(app) => json!({"on": "app-closes", "app": app}),
            When::AppFront(app) => json!({"on": "app-front", "app": app}),
            When::GoLive => json!({"on": "go-live"}),
            When::StreamEnds => json!({"on": "stream-ends"}),
            When::RecordingStarts => json!({"on": "recording-starts"}),
            When::RecordingStops => json!({"on": "recording-stops"}),
            When::SceneOnAir(scene) => json!({"on": "scene", "scene": scene}),
            When::PhoneConnects => json!({"on": "phone-connects"}),
            When::KeyOnly => json!({"on": "key"}),
        }
    }

    pub fn from_json(data: &Value) -> Option<When> {
        let app = || {
            data.get("app")
                .and_then(Value::as_str)
                .map(|app| app.trim().to_lowercase())
                .filter(|app| !app.is_empty() && app.chars().count() <= 100)
        };
        Some(match data.get("on")?.as_str()? {
            "time" => {
                let minute = times::parse(data.get("at")?.as_str()?)?;
                let days = match data.get("days") {
                    None => Vec::new(),
                    Some(days) => {
                        let mut list: Vec<u8> = days
                            .as_array()?
                            .iter()
                            .map(|day| day.as_u64().filter(|day| *day < 7).map(|d| d as u8))
                            .collect::<Option<_>>()?;
                        list.sort_unstable();
                        list.dedup();
                        if list.len() == 7 {
                            list.clear();
                        }
                        list
                    }
                };
                When::Time { minute, days }
            }
            "every" => {
                let minutes = data.get("minutes")?.as_u64()?;
                When::Every(u32::try_from(minutes).ok().filter(|m| EVERY.contains(m))?)
            }
            "app-opens" => When::AppOpens(app()?),
            "app-closes" => When::AppCloses(app()?),
            "app-front" => When::AppFront(app()?),
            "go-live" => When::GoLive,
            "stream-ends" => When::StreamEnds,
            "recording-starts" => When::RecordingStarts,
            "recording-stops" => When::RecordingStops,
            "scene" => {
                let scene = data.get("scene")?.as_str()?.trim();
                if scene.is_empty() || scene.chars().count() > 200 {
                    return None;
                }
                When::SceneOnAir(scene.to_string())
            }
            "phone-connects" => When::PhoneConnects,
            "key" => When::KeyOnly,
            _ => return None,
        })
    }

    /// The When line, for people: "At 9:00 AM on weekdays", "When Zoom opens".
    pub fn words(&self) -> String {
        match self {
            When::Time { minute, days } => {
                format!("At {}{}", times::minute(*minute), days_words(days))
            }
            When::Every(1) => "Every minute".into(),
            When::Every(60) => "Every hour".into(),
            When::Every(minutes) => format!("Every {minutes} minutes"),
            When::AppOpens(app) => format!("When {} opens", app_name(app)),
            When::AppCloses(app) => format!("When {} closes", app_name(app)),
            When::AppFront(app) => format!("When {} comes to the front", app_name(app)),
            When::GoLive => "When you go live".into(),
            When::StreamEnds => "When the stream ends".into(),
            When::RecordingStarts => "When recording starts".into(),
            When::RecordingStops => "When recording stops".into(),
            When::SceneOnAir(scene) => format!("When {scene} goes on air"),
            When::PhoneConnects => "When a phone connects".into(),
            When::KeyOnly => "Only when you run it".into(),
        }
    }
}

const DAY_NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

fn days_words(days: &[u8]) -> String {
    match days {
        [] => String::new(),
        [0, 1, 2, 3, 4] => " on weekdays".into(),
        [5, 6] => " at weekends".into(),
        days => {
            let names: Vec<&str> = days
                .iter()
                .filter_map(|day| DAY_NAMES.get(*day as usize).copied())
                .collect();
            format!(" on {}", names.join(", "))
        }
    }
}

/// One routine: When, Then, and whether it waits while live.
#[derive(Clone, Debug, PartialEq)]
pub struct Routine {
    pub id: String,
    pub name: String,
    pub on: bool,
    pub when: When,
    pub steps: Vec<Action>,
    /// Not for streaming: if it's due while live, it waits for the stream to end.
    pub waits_while_live: bool,
}

impl Routine {
    pub fn to_json(&self) -> Value {
        let mut data = json!({
            "id": self.id,
            "name": self.name,
            "when": self.when.to_json(),
            "steps": self.steps.iter().map(Action::to_json).collect::<Vec<_>>(),
        });
        if !self.on {
            data["on"] = json!(false);
        }
        if self.waits_while_live {
            data["waitWhileLive"] = json!(true);
        }
        data
    }

    /// Whether any step runs a program, a shortcut, typing or a website.
    pub fn runs_laptop_things(&self) -> bool {
        self.steps.iter().any(Action::laptop_only)
    }
}

/// Why a routine is due, for Recent runs: "At 9:00 AM", "Zoom opened".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Due {
    pub id: String,
    pub why: String,
    /// It waits: the stream is live and it isn't for streaming.
    pub held: bool,
}

/// What the PC looks like now, once a second.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    /// Days since 1970 on this PC's clock, and minutes after midnight.
    pub day: i64,
    pub minute: u32,
    /// 0 is Monday.
    pub weekday: u8,
    /// The program in front, by file name ("" when unknown).
    pub front: String,
    /// The programs running, by file name; None when they weren't read this time.
    pub running: Option<Vec<String>>,
    pub live: bool,
    /// OBS is recording, and the scene on air there ("" while OBS is closed).
    pub recording: bool,
    pub scene: String,
    /// The phones signed in now, by id.
    pub phones: Vec<String>,
}

/// Decides which routines are due. Pure: the engine feeds it what it sees.
#[derive(Debug, Default)]
pub struct Watcher {
    looked: bool,
    front: String,
    running: Option<HashSet<String>>,
    live: bool,
    recording: bool,
    scene: String,
    phones: HashSet<String>,
    minute: (i64, u32),
    /// Routines due while live that wait for the stream to end.
    waiting: Vec<Due>,
}

impl Watcher {
    pub fn new() -> Watcher {
        Watcher::default()
    }

    /// Whether any routine needs the list of running programs.
    pub fn wants_running(routines: &[Routine]) -> bool {
        routines
            .iter()
            .any(|r| r.on && matches!(r.when, When::AppOpens(_) | When::AppCloses(_)))
    }

    /// Whether any routine needs the program in front.
    pub fn wants_front(routines: &[Routine]) -> bool {
        routines
            .iter()
            .any(|r| r.on && matches!(r.when, When::AppFront(_)))
    }

    /// The routines due now, in the order they're listed; held ones are said once.
    pub fn tick(&mut self, routines: &[Routine], seen: &Seen) -> Vec<Due> {
        let front = seen.front.to_lowercase();
        let running: Option<HashSet<String>> = seen
            .running
            .as_ref()
            .map(|list| list.iter().map(|app| app.to_lowercase()).collect());
        let phones: HashSet<String> = seen.phones.iter().cloned().collect();
        let minute = (seen.day, seen.minute);
        if !self.looked {
            self.looked = true;
            self.front = front;
            self.running = running;
            self.live = seen.live;
            self.recording = seen.recording;
            self.scene = seen.scene.clone();
            self.phones = phones;
            self.minute = minute;
            return Vec::new();
        }
        let mut due = Vec::new();
        let went_live = seen.live && !self.live;
        let ended = !seen.live && self.live;
        let new_minute = minute != self.minute;
        let new_phone = phones.iter().any(|phone| !self.phones.contains(phone));
        let front_changed = !front.is_empty() && front != self.front;
        // OBS opening shows a scene too: only a change from one scene to another counts
        let scene_changed = !self.scene.is_empty() && seen.scene != self.scene;
        for routine in routines.iter().filter(|r| r.on) {
            let why = match &routine.when {
                When::Time { minute, days } => (new_minute
                    && seen.minute == *minute
                    && (days.is_empty() || days.contains(&seen.weekday)))
                .then(|| format!("At {}", times::minute(*minute))),
                When::Every(minutes) => {
                    let now = seen.day * 24 * 60 + i64::from(seen.minute);
                    (new_minute && *minutes > 0 && now % i64::from(*minutes) == 0)
                        .then(|| self::When::Every(*minutes).words())
                }
                When::AppCloses(app) => match (&self.running, &running) {
                    (Some(before), Some(now)) => (before.contains(app) && !now.contains(app))
                        .then(|| format!("{} closed", app_name(app))),
                    _ => None,
                },
                When::AppOpens(app) => match (&self.running, &running) {
                    (Some(before), Some(now)) => (now.contains(app) && !before.contains(app))
                        .then(|| format!("{} opened", app_name(app))),
                    _ => None,
                },
                When::AppFront(app) => (front_changed && front == *app)
                    .then(|| format!("{} came to the front", app_name(app))),
                When::GoLive => went_live.then(|| "You went live".to_string()),
                When::StreamEnds => ended.then(|| "The stream ended".to_string()),
                When::RecordingStarts => {
                    (seen.recording && !self.recording).then(|| "Recording started".to_string())
                }
                When::RecordingStops => {
                    (!seen.recording && self.recording).then(|| "Recording stopped".to_string())
                }
                When::SceneOnAir(scene) => {
                    (scene_changed && seen.scene == *scene).then(|| format!("{scene} went on air"))
                }
                When::PhoneConnects => new_phone.then(|| "A phone connected".to_string()),
                When::KeyOnly => None,
            };
            let Some(why) = why else { continue };
            // A routine for going live runs as you go live, whatever the wait says, and one
            // for a scene as it goes on air
            let held = seen.live
                && routine.waits_while_live
                && !matches!(routine.when, When::GoLive | When::SceneOnAir(_));
            if held {
                if self.waiting.iter().any(|w| w.id == routine.id) {
                    continue; // already waiting: it runs once when the stream ends
                }
                self.waiting.push(Due {
                    id: routine.id.clone(),
                    why: why.clone(),
                    held: false,
                });
            }
            due.push(Due {
                id: routine.id.clone(),
                why,
                held,
            });
        }
        if ended {
            // The ones that waited run now, before anything the stream's end started
            let waited: Vec<Due> = std::mem::take(&mut self.waiting)
                .into_iter()
                .filter(|w| routines.iter().any(|r| r.on && r.id == w.id))
                .map(|w| Due {
                    why: format!("{}; waited for the stream to end", w.why),
                    ..w
                })
                .collect();
            due.splice(0..0, waited);
        }
        if !front.is_empty() {
            self.front = front;
        }
        if running.is_some() {
            self.running = running;
        }
        self.live = seen.live;
        self.recording = seen.recording;
        if !seen.scene.is_empty() {
            self.scene = seen.scene.clone();
        }
        self.phones = phones;
        self.minute = minute;
        due
    }

    /// Routines waiting for the stream to end, by id.
    pub fn waiting(&self) -> Vec<String> {
        self.waiting.iter().map(|w| w.id.clone()).collect()
    }
}

/// One line of Recent runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub name: String,
    pub why: String,
    /// Seconds since 1970.
    pub at: i64,
    pub ok: bool,
    /// "Done", "Step 2 of 4: OBS didn't answer in time", "Waiting: you're live".
    pub text: String,
}

/// The file, in the app's folder, that keeps Recent runs.
pub const RUNS_FILE: &str = "recent-runs.json";

impl Run {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({"name": self.name, "why": self.why, "at": self.at, "ok": self.ok, "text": self.text})
    }
}

/// Recent runs as kept in [`RUNS_FILE`]: lines that don't read are left out.
pub fn read_runs(text: &str) -> Vec<Run> {
    let Ok(serde_json::Value::Array(items)) = serde_json::from_str::<serde_json::Value>(text)
    else {
        return Vec::new();
    };
    let words = |item: &serde_json::Value, name: &str| -> Option<String> {
        Some(item.get(name)?.as_str()?.chars().take(200).collect())
    };
    items
        .iter()
        .filter_map(|item| {
            Some(Run {
                name: words(item, "name")?,
                why: words(item, "why")?,
                at: item.get("at")?.as_i64()?,
                ok: item.get("ok")?.as_bool()?,
                text: words(item, "text")?,
            })
        })
        .take(RECENT_RUNS)
        .collect()
}

/// Recent runs, for [`RUNS_FILE`].
pub fn write_runs(runs: &[Run]) -> String {
    serde_json::Value::Array(runs.iter().map(Run::to_json).collect()).to_string()
}

/// Recent runs, newest first, the last [`RECENT_RUNS`] only.
pub fn remember(runs: &mut Vec<Run>, run: Run) {
    runs.insert(0, run);
    runs.truncate(RECENT_RUNS);
}
