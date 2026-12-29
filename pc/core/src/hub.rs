//! The hub: what phones and the PC say to each other once a phone is signed in.
//!
//! It holds the deck, the live state and the runner, and turns each phone message into
//! OBS work and answers, and each OBS event into news for the phones. It never holds
//! anything up while a key runs, so Panic can always cut in.
//!
//! | From | Message | Answer |
//! | --- | --- | --- |
//! | Phone | `press` (`id`, `deck`, `key`, `checked`) | `progress` for keys with steps, then `ack` |
//! | Phone | `panic`, `undo` | `ack`, and `state` with `canUndo`; Panic's `ack` has `items`, one per step, `{item, words, ok, problem?}` |
//! | Phone | `bring_back` (`item`), `panic_again` (`items`) | `ack` (with `items` for `panic_again`) and `state` |
//! | Phone | `mic_guard` (`answer`: "meant_it") | `ack`, and `alert_clear` |
//! | Phone | `profile` (`name`) | `ack`, `deck` and `state` |
//! | Phone | `level` (`which`: mic or desktop, `volume` 0 to 100 or `mute`) | `ack`; the slider moves when OBS confirms |
//! | Phone | `mic` | `ack`: the bar's Mic mutes or unmutes the mic Mic Guard watches |
//! | Phone | `go_live` (`vertical`) | `ack`: the stream starts after the person saw the check |
//! | Phone | `fix` (`what`: unmute, replay, micguard, or safe for all of those at once) | `ack` with `check`: what's still in the way, and `passed` |
//! | Phone | `mic_test` | after 5 seconds of listening to OBS's mic level, `ack` with `ok` and `text`: how the mic sounded (flow review item 44). Only levels are read, nothing is recorded |
//! | Phone | `picture` (`which`: program or preview) | `ack` with `scene` and `image`, a 320-wide JPEG, to that phone only |
//! | Phone | `preview_first` (`on`), `preview_scene` (`scene`), `on_air` | `ack` and `state`: Studio Mode on or off, a scene into Preview, Preview out on air |
//! | Phone | `scene` (`scene`) | `ack` and `state`: the show plan's Next puts a scene OBS has on air |
//! | Phone | `numbers` | `ack` with `numbers`: `liveFor`, `dropped`, `frames` and `kbps`, as OBS's stream status gives them, `cpu` from OBS's stats, and `clips` saved this stream; empty while off. `pcProcessor`, `pcGraphics` and `pcMemory` in percent, from Windows, live or not, when the deck has a key showing one |
//! | PC | `deck`, `state`, `alert`, `alert_clear`, `toast` | To every phone, as things change; `alert` kinds are Mic Guard's (`mic_guard`, `silent_mic`, `loud_mic`) and the stream's health (`stream_dropped`, `stream_speed`, `stream_reconnecting`) |
//!
//! A phone sees labels, icons and kinds only: what a key runs stays on the PC.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use deck_obs::Event;
use serde_json::{json, Map, Value};
use tokio::sync::mpsc;

use crate::actions::action_type;
use crate::deck::{
    new_id, Action, Body, Key, PhoneJob, Settings, DESK_SIGNS, DOUBLE_TAP, LONG_PRESS, SHIFT,
};
use crate::levels::fader_db;
use crate::live::{Alert, Live, TALKING_WHILE_MUTED};
use crate::micguard::{to_db, MicGuard, TalkDetector};
use crate::precheck::{self, Check};
use crate::recap::Recap;
use crate::runner::{Outcome, Runner};

// One subject a file; this one holds the state, what OBS says, and who answers what
mod guard;
mod keys;
mod messages;
mod show;
mod sounds;

pub use messages::*;

/// A message for one phone or for every phone, or news for the PC app.
#[derive(Clone, Debug, PartialEq)]
pub enum Outgoing {
    To(String, Value),
    All(Value),
    /// The settings changed (a phone switched decks, or turned Mic Guard on from the
    /// check): the app saves them. Never sent to a phone.
    Settings(Box<Settings>),
    /// The stream's recap changed (After the stream): the app keeps it on this PC.
    /// Never sent to a phone.
    Recap(Box<Recap>),
    /// A real press worked (a phone, the Deck page, Ctrl+K or the mini deck; never Try
    /// this key): the app counts it for favourites (deck id, key id). Never sent to a phone.
    Pressed(String, String),
    /// Panic worked, from getting it to OBS confirming every step, in milliseconds: for
    /// the test report (plan 8.14). Never sent to a phone.
    PanicTook(u32),
    /// A phone passed chat on for the chat overlay (plan 7.4): its id and its `chat`
    /// message, new lines and any trouble. Never sent to a phone.
    Chat(String, Value),
    /// The giveaway changed (plan 7.8): the app keeps it on this PC and shows it. Never
    /// sent to a phone.
    Giveaway(Box<crate::giveaway::Giveaway>),
    /// The check's mic test needs OBS's mic levels (true) or is done with them (false):
    /// the app asks OBS for its meters only while something reads them. Never sent to a
    /// phone.
    Meters(bool),
    /// A phone's mode banner said Stay on (final design): that mode by id, or none, picked
    /// by hand. Never sent to a phone.
    PickMode(Option<String>),
}

struct State {
    settings: Settings,
    /// Changes whenever the deck does, so a phone with an old view is told.
    deck_id: String,
    live: Option<Live>,
    /// Why OBS isn't connected, in plain words.
    obs_problem: String,
    /// Other streaming apps that say they're live (plan 6.69): "vMix", "Streamlabs Desktop".
    other_live: Vec<&'static str>,
    /// Keys that take turns (plan 9.14) and what their next tap runs: 1 is their second
    /// job. A key not here runs its first.
    turn: BTreeMap<String, usize>,
    /// On the stand-in OBS, not the real one: the check says so.
    practice: bool,
    /// Free space where OBS records, in MB, as OBS's stats last said (off air only).
    disk_free_mb: Option<f64>,
    /// Mic Guard while OBS is closed: Windows' own mute and meter count then
    /// (decisions, 3 December 2026).
    windows: WindowsGuard,
    /// Mic Guard paused until then (Pause for 10 minutes), in seconds since 1970 on
    /// this PC; it turns back on by itself.
    guard_paused_until: Option<u64>,
    /// The board sound played last through OBS: its id and name, shown while OBS says
    /// the board's source is playing.
    now_playing: Option<(String, String)>,
    /// Quieter music: OBS's desktop sound and its volume before the board turned it down.
    ducked: Option<(String, f64)>,
    /// The last sound tapped and when: a second tap on it within the short wait plays
    /// once (a double tap).
    last_play: Option<(String, std::time::Instant)>,
    /// Counts plays on each board source, so a trimmed sound's stop only stops its own play.
    plays: [u64; 2],
    /// Test mode: board sounds go to the streamer's headphones only. Kept in memory,
    /// so a restart always puts sounds back on stream.
    sound_test: bool,
    /// The check's mic test is listening now (flow review item 44).
    mic_testing: bool,
    /// The stream going on now, for After the stream: from OBS's live time.
    recap: Option<Recap>,
    /// Every stream start seen while the recap runs (plan 6.68): the recap goes on while
    /// any of them is still live, even after the first one stops.
    recap_starts: BTreeSet<i64>,
    /// A show the app kept open when it last quit (it was live then): picked up again
    /// if OBS is still live with it, ended at its last moment otherwise.
    resumable: Option<Recap>,
    /// When OBS went away while a show was open: if it comes back not live, the show
    /// ended by then, not when OBS came back.
    recap_away_since: Option<i64>,
    /// Push to talk held down, by phone: the mute that runs when it's let go, or when
    /// that phone's link drops (a lost phone never leaves the mic on).
    talking: BTreeMap<String, Action>,
    /// Shortcuts held down by Hold a shortcut keys: the phone, its key and the shortcut.
    /// Let go when the finger lifts, or when that phone's link drops.
    holding: Vec<(String, String, String)>,
    /// Restart or Shut down, waiting; and how long it waits (shorter in tests).
    turning_off: Option<tokio::task::AbortHandle>,
    shutdown_wait: Duration,
    /// The time Clock keys last showed, and the board sound played last at random.
    clock_words: String,
    last_random: String,
    /// The show plan's part and a break, counted here so every phone and key agrees.
    show: crate::plan::Show,
    /// A tick a second runs while the show counts, so keys' words stay true.
    ticking: bool,
    /// The song Windows says is playing (title, artist), for Now playing keys (plan 6.49).
    song: Option<(String, String)>,
    /// A newer version the PC's update check found, and its first three changes, for the
    /// phones' What's new card (final design). None while the check is off.
    update: Option<(String, Vec<String>)>,
    /// The mode on now, for the phones' status bar and banner (final design): its name,
    /// why it came on by itself (empty when picked by hand), the mode before by name and
    /// id, and a count that grows with each change.
    mode: (String, String, String, String, u64),
    /// The banner offers a switch to that mode before (a call while live), not Stay on.
    mode_offer: bool,
    /// PC slider keys' volumes as Windows read them (plan 9.13), by program ("" is
    /// Windows' own volume): level 0 to 100 and mute. A program that plays nothing is out.
    pc_volumes: BTreeMap<String, (u8, bool)>,
    /// The lights as last read, for light bar keys.
    lights: Vec<crate::runner::Light>,
    /// The values by name that phones last heard (plan 6.51 and 9.18): a copy of the
    /// runner's, which Set words and Add to a value steps change as they run.
    words: BTreeMap<String, String>,
    /// The stream's health while live (owner's pick, 16 Dec): dropped frames, a falling
    /// speed, nothing sent, reconnecting, from OBS's stream status.
    health: crate::health::Health,
    /// The giveaway open now, or the one that ended last (plan 7.8).
    giveaway: Option<crate::giveaway::Giveaway>,
}

/// The Now playing key: the song on its face, play/pause when pressed (plan 6.49).
pub const NOW_PLAYING: &str = "media.now";

/// Longest words a Set words step keeps, so a key stays readable.
pub const MOST_WORDS: usize = 60;

/// The slider key: its sound's volume on its face, a slider on the phone (plan 6.50).
pub const SLIDER: &str = "volume.slider";

/// The sound a slider key sets, from the key itself.
fn slider_source(key: &Key) -> Option<String> {
    match key.steps() {
        [step] if step.id == SLIDER => step.field("source").map(str::to_string),
        _ => None,
    }
}

/// The PC's own slider keys (plan 9.13): Windows' volume, and one program's volume.
pub const PC_SLIDER: &str = "pc.volume.slider";
/// Light bar keys (final design, "What a bar key can control"): a lamp's level and
/// warmth, for the Elgato light and Hue rooms.
pub const LIGHT_BARS: [&str; 4] = ["elgato.level", "elgato.warmth", "hue.level", "hue.warmth"];

/// A light bar key's light: its app, its Hue room, and whether it sets warmth.
fn light_bar(key: &Key) -> Option<(&'static str, String, bool)> {
    let [step] = key.steps() else { return None };
    let app = match step.id.as_str() {
        "elgato.level" | "elgato.warmth" => "elgato",
        "hue.level" | "hue.warmth" => "hue",
        _ => return None,
    };
    Some((
        app,
        step.field("room").unwrap_or_default().trim().to_string(),
        step.id.ends_with(".warmth"),
    ))
}

/// The light a light bar key sets, among those last read.
fn light_for<'a>(
    lights: &'a [crate::runner::Light],
    app: &str,
    room: &str,
) -> Option<&'a crate::runner::Light> {
    lights.iter().find(|light| {
        light.app == app
            && light.problem.is_empty()
            && (app != "hue" || light.room.eq_ignore_ascii_case(room))
    })
}
pub const APP_SLIDER: &str = "app.volume.slider";
/// The transition bar key (final design, "What a bar key can control"): how long OBS's
/// scene transition lasts, from 50 ms at the bottom to 2.05 s at the top.
pub const TRANSITION_BAR: &str = "transition.slider";

/// Every bar key's kind: a sound's, Windows' and a program's volume, the lights', and the
/// transition's. The watch shows none of them, as the phone works it out.
pub fn is_bar(kind: &str) -> bool {
    [SLIDER, PC_SLIDER, APP_SLIDER, TRANSITION_BAR, STEPS_BAR].contains(&kind)
        || LIGHT_BARS.contains(&kind)
}

/// The up and down bar (final design: "a value the app can't report shows a dash and
/// works as − and +"), like an editor's timeline zoom: it always sits in the middle, and
/// each 5 dragged or turned from there presses its down or up shortcut once.
pub const STEPS_BAR: &str = "keys.steps";
/// Where an up and down bar rests, and how far one step is.
pub const STEPS_REST: u8 = 50;
const STEP_SIZE: i32 = 5;
/// After this long without a step, the next drag starts again from the middle.
const STEPS_SETTLE: std::time::Duration = std::time::Duration::from_millis(1500);
/// The most shortcut presses one message makes, so a wild drag can't run away.
const MOST_STEPS: i32 = 10;

/// How many steps a bar's new place is from where it was, and where that leaves it: the
/// steps keep the part of a step not yet reached, so a slow drag still steps.
pub fn steps_between(was: u8, now: u8) -> (i32, u8) {
    let steps = (now as i32 - was as i32) / STEP_SIZE;
    let steps = steps.clamp(-MOST_STEPS, MOST_STEPS);
    (steps, (was as i32 + steps * STEP_SIZE).clamp(0, 100) as u8)
}

/// Where a transition length sits on its bar, 0 to 100.
pub fn transition_level(ms: u64) -> u8 {
    (ms.saturating_sub(50) / 20).min(100) as u8
}

/// The transition length a place on the bar asks for.
pub fn transition_ms(level: u8) -> u64 {
    50 + u64::from(level.min(100)) * 20
}

/// How a transition length reads on its key: "300 ms", or "1.2 s" from a second up.
pub fn transition_words(ms: u64) -> String {
    if ms < 1000 {
        format!("{ms} ms")
    } else {
        let tenths = (ms + 50) / 100;
        if tenths.is_multiple_of(10) {
            format!("{} s", tenths / 10)
        } else {
            format!("{}.{} s", tenths / 10, tenths % 10)
        }
    }
}

/// The program a PC slider key sets ("" for Windows' own volume), from the key itself.
fn pc_slider(key: &Key) -> Option<String> {
    match key.steps() {
        [step] if step.id == PC_SLIDER => Some(String::new()),
        [step] if step.id == APP_SLIDER => step
            .field("program")
            .map(|p| p.trim().to_lowercase())
            .filter(|p| !p.is_empty()),
        _ => None,
    }
}

/// A full path on this PC that isn't there any more (final design: an app that's gone
/// says Not found, and the editor offers to replace it). Names and links aren't checked.
pub fn path_gone(path: &str) -> bool {
    let path = path.trim();
    !path.is_empty()
        && std::path::Path::new(path).is_absolute()
        && !std::path::Path::new(path).exists()
}

/// Actions the hub runs, not the runner: they change the deck, the board or the phones.
/// As a key of their own, a step or in a routine, they come here (`Runner::set_elsewhere`).
pub const RUN_BY_THE_HUB: [&str; 11] = [
    "sign.set",
    "message.show",
    NOTES_MARK,
    "board.play",
    "board.random",
    "board.stop",
    "deck.open",
    "scene.back",
    "transition.set",
    "pc.restart",
    "pc.shutdown",
];

/// How long after Restart or Shut down a second press still stops it.
pub const SHUTDOWN_WAIT: Duration = Duration::from_secs(15);

/// The Notes key: the time on a new line in Home's Notes.
pub const NOTES_MARK: &str = "notes.mark";

/// Hold a shortcut: the PC keeps the keys down while the key is held.
pub const HOLD_KEYS: &str = "hotkey.hold";

/// The push to talk action: unmutes while held, mutes when let go.
pub const PUSH_TO_TALK: &str = "mic.push_to_talk";

/// How long Pause keeps Mic Guard quiet.
pub const GUARD_PAUSE_SECONDS: u64 = 600;
/// How wide the Preview page's picture is, in pixels.
pub const PICTURE_WIDTH: u32 = 320;

/// The fixes "Fix the safe ones" makes together: none of them can put anything on air.
pub const SAFE_FIXES: [&str; 3] = ["unmute", "replay", "micguard"];

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Mic Guard on Windows' own mic, for when OBS is closed.
struct WindowsGuard {
    guard: MicGuard,
    /// A pause waiting for the next reading's clock.
    pause_for: Option<f64>,
    alert: bool,
    /// The latest level in dB, for the Mic Guard bar in Settings.
    level: Option<f64>,
    /// A call program open on the PC (Teams, Zoom), so the alert says "in your call".
    call: Option<String>,
    /// When that call program opened (seconds since 1970), for the tablet's call time.
    call_since: u64,
    /// The next call on your calendar (final design, "Tablet: Meetings"): its title and
    /// start in unix seconds; None without a calendar or a call in the next 12 hours.
    next_call: Option<(String, i64)>,
    /// The programs running on this PC, lower case, read every 5 seconds; empty until
    /// read, so no key is dimmed on a guess.
    running: Vec<String>,
}

/// Web browsers: a key for an app in a browser tab (Meet, Slides) is never dimmed, as
/// the browser running doesn't say the tab is open.
pub const BROWSERS: [&str; 6] = [
    "chrome.exe",
    "msedge.exe",
    "firefox.exe",
    "brave.exe",
    "opera.exe",
    "vivaldi.exe",
];

/// The programs an app's key needs, and the app's name, for "Open Teams" (final design,
/// the Meetings, Editing and Gaming decks). None for a key that works in whatever is in
/// front, or for an app in a browser tab.
pub fn app_needed(id: &str) -> Option<(Vec<&'static str>, &'static str)> {
    if id.starts_with("discord.") {
        return Some((vec!["discord.exe"], "Discord"));
    }
    // A Call key works in any call app, or a Meet tab in any browser
    if id.starts_with("call.") {
        let mut programs = vec!["zoom.exe", "ms-teams.exe", "teams.exe", "discord.exe"];
        programs.extend(BROWSERS);
        return Some((programs, "a call app"));
    }
    let kind = crate::actions::action_type(id)?;
    if kind.app.is_empty() || kind.focus.is_empty() {
        return None;
    }
    let programs: Vec<&'static str> = kind
        .focus
        .iter()
        .map(|focus| focus.split('|').next().unwrap_or_default())
        .collect();
    if programs.iter().any(|program| BROWSERS.contains(program)) {
        return None;
    }
    Some((programs, kind.app))
}

/// "Open Teams" for a key whose app isn't running, when the programs have been read.
fn app_closed(id: &str, running: &[String]) -> Option<&'static str> {
    if running.is_empty() {
        return None;
    }
    let (programs, app) = app_needed(id)?;
    (!programs
        .iter()
        .any(|program| running.iter().any(|r| r == program)))
    .then_some(app)
}

/// The apps the deck's keys need that are open now, to tell when that changes.
fn needed_apps_open<'a>(settings: &crate::deck::Settings, running: &'a [String]) -> Vec<&'a str> {
    let mut open: Vec<&str> = Vec::new();
    for key in all_keys(settings.profile()) {
        let [step] = key.steps() else { continue };
        if let Some((programs, _)) = app_needed(&step.id) {
            for program in programs {
                if let Some(found) = running.iter().find(|r| *r == program) {
                    if !open.contains(&found.as_str()) {
                        open.push(found.as_str());
                    }
                }
            }
        }
    }
    open.sort_unstable();
    open
}

/// The call programs (file names only): Mic Guard names them when Windows' mic is muted, and
/// a deck of Call keys can come up with them.
pub const CALL_APPS: [&str; 3] = ["ms-teams.exe", "teams.exe", "zoom.exe"];

/// The first call program in a list of running ones, by its screen name.
pub fn call_app(running: &[String]) -> Option<String> {
    CALL_APPS.iter().find_map(|call| {
        running
            .iter()
            .any(|program| program.eq_ignore_ascii_case(call))
            .then(|| crate::autoswitch::app_name(call))
    })
}

/// What Mic Guard says when Windows' mic is muted, in a call or not.
pub const TALKING_IN_CALL: &str = "You're talking while muted in your call";

fn windows_alert(call: &Option<String>) -> Value {
    match call {
        Some(app) => {
            json!({"type": "alert", "kind": "mic_guard", "text": TALKING_IN_CALL, "app": app})
        }
        None => json!({"type": "alert", "kind": "mic_guard", "text": TALKING_WHILE_MUTED}),
    }
}

struct Inner {
    state: Mutex<State>,
    /// The sound board, once the app has opened it (`set_sounds`).
    sounds: Mutex<Option<crate::sounds::Library>>,
    /// The app's own folder, where key pictures are kept (`set_pictures`), and the
    /// pictures every phone has had since it connected.
    pictures: Mutex<(Option<std::path::PathBuf>, BTreeSet<String>)>,
    runner: Arc<Runner>,
    out: mpsc::UnboundedSender<Outgoing>,
    /// Each up and down bar's place since its last step, and when that was.
    steps: Mutex<BTreeMap<String, (u8, std::time::Instant)>>,
}

/// The hub. Cheap to clone: every clone is the same hub.
#[derive(Clone)]
pub struct Hub {
    inner: Arc<Inner>,
}

impl Hub {
    /// A hub with this deck and runner. Its messages come out of the receiver.
    pub fn new(
        settings: Settings,
        runner: Arc<Runner>,
    ) -> (Hub, mpsc::UnboundedReceiver<Outgoing>) {
        let (out, receiver) = mpsc::unbounded_channel();
        runner.set_connections(settings.connections.clone());
        let state = State {
            settings,
            deck_id: new_id(),
            live: None,
            obs_problem: "Looking for OBS".into(),
            other_live: Vec::new(),
            turn: BTreeMap::new(),
            practice: false,
            disk_free_mb: None,
            windows: WindowsGuard {
                guard: MicGuard::new(TalkDetector::new(-40.0), false),
                pause_for: None,
                alert: false,
                level: None,
                call: None,
                call_since: 0,
                next_call: None,
                running: Vec::new(),
            },
            guard_paused_until: None,
            now_playing: None,
            ducked: None,
            last_play: None,
            plays: [0; 2],
            sound_test: false,
            mic_testing: false,
            recap: None,
            recap_starts: BTreeSet::new(),
            resumable: None,
            recap_away_since: None,
            talking: BTreeMap::new(),
            holding: Vec::new(),
            turning_off: None,
            shutdown_wait: SHUTDOWN_WAIT,
            clock_words: String::new(),
            last_random: String::new(),
            show: Default::default(),
            ticking: false,
            song: None,
            update: None,
            mode: Default::default(),
            mode_offer: false,
            pc_volumes: BTreeMap::new(),
            lights: Vec::new(),
            words: BTreeMap::new(),
            health: crate::health::Health::new(),
            giveaway: None,
        };
        let inner = Arc::new(Inner {
            state: Mutex::new(state),
            sounds: Mutex::new(None),
            pictures: Mutex::new((None, BTreeSet::new())),
            runner,
            out,
            steps: Mutex::new(BTreeMap::new()),
        });
        // A key that starts the stream asks the check first (a weak link: the runner
        // lives inside the hub)
        let hub: Weak<Inner> = Arc::downgrade(&inner);
        let weak = hub.clone();
        inner.runner.set_elsewhere(Arc::new(move |action| {
            if !RUN_BY_THE_HUB.contains(&action.id.as_str()) {
                return None;
            }
            let (hub, action) = (
                Hub {
                    inner: weak.upgrade()?,
                },
                action.clone(),
            );
            Some(Box::pin(async move { hub.run_here(&action).await }))
        }));
        inner.runner.set_before_live(Arc::new(move |vertical| {
            let Some(inner) = hub.upgrade() else {
                return Vec::new();
            };
            let found = Hub { inner }.check(vertical);
            precheck::problems(&found)
                .iter()
                .map(Check::to_json)
                .collect()
        }));
        (Hub { inner }, receiver)
    }

    /// Where key pictures are kept: the app's own folder. Phones then get each picture
    /// their deck shows, once.
    pub fn set_pictures(&self, folder: std::path::PathBuf) {
        self.inner
            .pictures
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .0 = Some(folder);
        self.send_pictures(None);
    }

    /// The pictures the deck in use shows, each as a `picture` message: to one phone
    /// that just connected (all of them), or to every phone (only ones not sent yet).
    fn send_pictures(&self, phone: Option<&str>) {
        let ids = pictures_shown(&self.state().settings);
        let messages: Vec<Value> = {
            let mut pictures = self
                .inner
                .pictures
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let Some(folder) = pictures.0.clone() else {
                return;
            };
            ids.into_iter()
                .filter(|id| phone.is_some() || pictures.1.insert(id.clone()))
                .filter_map(|id| {
                    let png = crate::pictures::png(&folder, &id)?;
                    let mut message =
                        json!({"type": "key_picture", "id": id, "png": B64.encode(png)});
                    // A moving picture (plan 9.16): the phone plays its strip
                    if let Some(motion) = crate::pictures::motion(&folder, &id) {
                        message["frames"] = json!(motion.frames);
                        message["ms"] = json!(motion.ms);
                    }
                    Some(message)
                })
                .collect()
        };
        for message in messages {
            self.send(match phone {
                Some(phone) => Outgoing::To(phone.to_string(), message),
                None => Outgoing::All(message),
            });
        }
    }

    /// Pick OBS's transition to on air: only one OBS has. The state shows it once OBS
    /// says it changed.
    async fn transition(&self, name: &str) -> Outcome {
        let known = self.state().live.as_ref().map(|live| {
            live.state()
                .transitions
                .iter()
                .any(|transition| transition == name)
        });
        match known {
            None => Outcome::failed("OBS is closed"),
            Some(false) => Outcome::failed("That transition isn't in OBS any more"),
            Some(true) => match self.inner.runner.use_transition(name).await {
                Ok(_) => Outcome::done(format!("Transition: {name}")),
                Err(error) => Outcome::failed(error.to_string()),
            },
        }
    }

    /// The app runs on the stand-in OBS ("practice"), or the real one.
    pub fn set_practice(&self, practice: bool) {
        self.state().practice = practice;
    }

    /// Free space where OBS records, in MB, from OBS's stats (`availableDiskSpace`).
    pub fn set_disk_free(&self, megabytes: Option<f64>) {
        self.state().disk_free_mb = megabytes.filter(|mb| mb.is_finite() && *mb >= 0.0);
    }

    /// A look at OBS's stream status while live (every 2 s): the stream health
    /// warnings it raises or clears go to every phone.
    pub fn stream_status(&self, look: crate::health::Sample) {
        let changes = self.state().health.feed(look);
        self.health_news(changes);
    }

    /// Off air, or OBS gone: the stream's warnings go.
    pub fn stream_ended(&self) {
        let changes = self.state().health.stop();
        self.health_news(changes);
    }

    fn health_news(&self, changes: Vec<Alert>) {
        for alert in changes {
            self.send(Outgoing::All(alert_message(&alert)));
        }
    }

    /// The check before going live, every line passed or not (for the PC's Home).
    pub fn check(&self, vertical: bool) -> Vec<Check> {
        let state = self.state();
        let mut checks = precheck::before_live(
            state.live.as_ref(),
            &state.settings,
            state.practice,
            vertical,
        );
        if let Some(disk) = precheck::disk_space(&checks, &state.settings, state.disk_free_mb) {
            let at = checks.len().saturating_sub(1); // before Mic Guard, the last line
            checks.insert(at, disk);
        }
        if let Some(left) = paused_left(&state) {
            for check in checks.iter_mut().filter(|c| c.id == "micguard" && c.ok) {
                let minutes = left.div_ceil(60);
                let words = if minutes == 1 { "minute" } else { "minutes" };
                *check = Check::fixable(
                    "micguard",
                    format!("Mic Guard is paused for {minutes} more {words}."),
                    "micguard",
                    "Turn on now",
                );
            }
        }
        checks
    }

    /// The call program open on the PC now (from its running programs, read every few
    /// seconds while Windows' mic is watched), or None.
    /// Whether the deck has a Now playing key, so the PC reads the song only then.
    pub fn wants_song(&self) -> bool {
        let state = self.state();
        all_keys(state.settings.profile())
            .iter()
            .any(|key| matches!(key.steps(), [step] if step.id == NOW_PLAYING))
    }

    /// The programs the deck's PC slider keys set ("" for Windows' own volume), so the
    /// PC reads them only while such a key is on the deck (plan 9.13).
    pub fn wants_pc_volumes(&self) -> Vec<String> {
        let state = self.state();
        let mut programs: Vec<String> = all_keys(state.settings.profile())
            .iter()
            .filter_map(|key| pc_slider(key))
            .collect();
        programs.sort();
        programs.dedup();
        programs
    }

    /// Read the PC slider keys' volumes from Windows; everyone hears the state only when
    /// one changed. A program that plays nothing shows "Not playing".
    pub async fn read_pc_volumes(&self) {
        let mut read = BTreeMap::new();
        for program in self.wants_pc_volumes() {
            if let Ok(Some(level)) = self.inner.runner.pc_volume(&program, "read").await {
                read.insert(program, level);
            }
        }
        self.set_pc_volumes(read);
    }

    fn set_pc_volumes(&self, read: BTreeMap<String, (u8, bool)>) {
        {
            let mut state = self.state();
            if state.pc_volumes == read {
                return;
            }
            state.pc_volumes = read;
        }
        self.send_state();
    }

    /// Windows' sound outputs as OBS lists them for its desktop audio (Sounds › Into my
    /// mic looks for a virtual cable among them). None while OBS is closed or has no
    /// desktop audio to ask about.
    pub async fn sound_outputs(&self) -> Option<Vec<String>> {
        let desktop = {
            let state = self.state();
            state
                .live
                .as_ref()
                .and_then(|live| live.state().desktop.clone())
        }?;
        let answer = self
            .inner
            .runner
            .call_obs(
                "GetInputPropertiesListPropertyItems",
                json!({"inputName": desktop, "propertyName": "device_id"}),
            )
            .await
            .ok()?;
        Some(
            answer["propertyItems"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|item| item["itemName"].as_str())
                .map(str::to_string)
                .collect(),
        )
    }

    /// A newer version and its three changes, or None; phones hear it only when it changed.
    pub fn set_update(&self, update: Option<(String, Vec<String>)>) {
        {
            let mut state = self.state();
            if state.update == update {
                return;
            }
            state.update = update;
        }
        self.send_state();
    }

    /// The song playing now; everyone hears the state only when it changed.
    pub fn set_song(&self, song: Option<(String, String)>) {
        {
            let mut state = self.state();
            if state.song == song {
                return;
            }
            state.song = song;
        }
        self.send_state();
    }

    /// A mode came on or went off (final design, Settings › Modes): every phone hears it
    /// in its state, and shows a banner when it came on by itself.
    pub fn set_mode(&self, name: &str, why: &str, before: &str, before_id: &str) {
        self.set_mode_banner(name, why, before, before_id, false);
    }

    /// A call while live (final design): the mode stays, and the phones' banner offers the
    /// other mode with Switch to, once.
    pub fn offer_mode(&self, on: &str, why: &str, offer: &str, offer_id: &str) {
        self.set_mode_banner(on, why, offer, offer_id, true);
    }

    fn set_mode_banner(&self, name: &str, why: &str, before: &str, before_id: &str, offer: bool) {
        {
            let mut state = self.state();
            state.mode_offer = offer;
            let serial = state.mode.4 + 1;
            state.mode = (
                name.to_string(),
                why.to_string(),
                before.to_string(),
                before_id.to_string(),
                serial,
            );
        }
        self.send_state();
    }

    /// The programs running on this PC (every 5 seconds): a key for an app that isn't
    /// open says "Open Teams" and is dimmed, on the phones and the PC's deck.
    pub fn set_running(&self, running: &[String]) {
        let running: Vec<String> = running.iter().map(|p| p.to_lowercase()).collect();
        let changed = {
            let mut state = self.state();
            let before: Vec<String> = needed_apps_open(&state.settings, &state.windows.running)
                .into_iter()
                .map(str::to_string)
                .collect();
            let after: Vec<String> = needed_apps_open(&state.settings, &running)
                .into_iter()
                .map(str::to_string)
                .collect();
            // The first read always counts: keys may need dimming
            let first = state.windows.running.is_empty();
            state.windows.running = running;
            // A Clock key's minute, looked at here too: no timer of its own
            let time = crate::times::of(&chrono::Local::now());
            let new_minute = state.clock_words != time
                && all_keys(state.settings.profile())
                    .iter()
                    .any(|key| matches!(key.steps(), [step] if step.id == "clock.now"));
            state.clock_words = time;
            first || before != after || new_minute
        };
        // Only a change the keys show is sent
        if changed {
            self.send_state();
        }
    }

    /// The next call on the calendar, for the tablet's Meetings panel.
    pub fn set_next_call(&self, call: Option<(String, i64)>) {
        {
            let mut state = self.state();
            if state.windows.next_call == call {
                return;
            }
            state.windows.next_call = call;
        }
        self.send_state();
    }

    /// The talk timer's slide buttons (final design, "Phone: talk timer"): PowerPoint's
    /// own Start, Next, Previous and Black screen, as the deck's present keys run them.
    async fn present(&self, which: &str) -> Outcome {
        if !matches!(which, "start" | "next" | "previous" | "black") {
            return Outcome::failed("The talk timer can't do that");
        }
        let step = Action::new(&format!("present.{which}"), &[]);
        self.inner.runner.run(&step, false).await
    }

    /// Whether OBS is recording, as it says; false while OBS is closed.
    pub fn recording(&self) -> bool {
        let state = self.state();
        state
            .live
            .as_ref()
            .is_some_and(|live| live.state().recording)
    }

    /// The scene on air in OBS; empty while OBS is closed.
    pub fn scene_on_air(&self) -> String {
        let state = self.state();
        let live = state.live.as_ref();
        live.map(|live| live.state().scene.clone())
            .unwrap_or_default()
    }

    /// OBS's scenes, top to bottom as OBS lists them (none while OBS is closed).
    pub fn scenes(&self) -> Vec<String> {
        self.state()
            .live
            .as_ref()
            .map(|live| live.state().scenes.clone())
            .unwrap_or_default()
    }

    /// The vertical canvas's own scenes, and OBS's transitions, for the deck editor's lists.
    pub fn vertical_scenes_and_transitions(&self) -> (Vec<String>, Vec<String>) {
        self.state()
            .live
            .as_ref()
            .map_or_else(Default::default, |live| {
                let state = live.state();
                let vertical = state.vertical.as_ref();
                (
                    vertical.map(|v| v.scenes.clone()).unwrap_or_default(),
                    state.transitions.clone(),
                )
            })
    }

    /// OBS's own mic and desktop sound, by name, once it's connected.
    pub fn sound_names(&self) -> (Option<String>, Option<String>) {
        self.state().live.as_ref().map_or((None, None), |live| {
            let state = live.state();
            (state.mic.clone(), state.desktop.clone())
        })
    }

    /// Why OBS isn't connected, in plain words (empty while it is).
    pub fn obs_problem(&self) -> String {
        let state = self.state();
        if state.live.is_some() {
            String::new()
        } else {
            state.obs_problem.clone()
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.inner
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn send(&self, message: Outgoing) {
        let _ = self.inner.out.send(message);
    }

    /// OBS is connected: this is what it says now.
    pub fn attach(&self, live: Live) {
        self.inner
            .runner
            .set_vertical(live.state().vertical.clone());
        let mut live = live;
        let (was_windows, before) = {
            let mut state = self.state();
            if let Some(left) = paused_left(&state) {
                live.pause_guard(left as f64);
            }
            let before = state.live.replace(live);
            state.windows.guard.reset();
            (std::mem::take(&mut state.windows.alert), before)
        };
        self.forget_alerts(before);
        self.follow_recap();
        if was_windows {
            // OBS is open again: its mute counts now, and its own alert takes over
            self.send(Outgoing::All(alert_message(&Alert::Cleared {
                kind: "mic_guard",
            })));
        }
        self.send_state();
        self.read_slider_volumes();
    }

    /// Values that steps set or added to (plan 6.51 and 9.18) go on every Words on a
    /// key with that name: the runner keeps them as each step runs, and phones hear
    /// once any changed.
    fn set_words(&self) {
        let values = self.inner.runner.values();
        let changed = {
            let mut state = self.state();
            if state.words == values {
                false
            } else {
                state.words = values;
                true
            }
        };
        if changed {
            self.send_state();
        }
    }

    /// Slider keys show their sound's volume: OBS is asked once for any it hasn't told
    /// us yet, then its own volume events keep them true (plan 6.50).
    fn read_slider_volumes(&self) {
        let names: Vec<String> = {
            let state = self.state();
            let Some(live) = state.live.as_ref() else {
                return;
            };
            let mut names: Vec<String> = all_keys(state.settings.profile())
                .iter()
                .filter_map(|key| slider_source(key))
                .filter(|name| !live.state().volumes.contains_key(name))
                .collect();
            names.sort();
            names.dedup();
            names
        };
        if names.is_empty() {
            return;
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let hub = self.clone();
        runtime.spawn(async move {
            for name in names {
                let asked = json!({"inputName": name});
                let runner = &hub.inner.runner;
                let Ok(answer) = runner.call_obs("GetInputVolume", asked.clone()).await else {
                    continue;
                };
                let muted = runner
                    .call_obs("GetInputMute", asked)
                    .await
                    .is_ok_and(|said| said["inputMuted"].as_bool() == Some(true));
                if let Some(live) = hub.state().live.as_mut() {
                    live.note_volume(&name, &answer, muted);
                }
            }
            hub.send_state();
        });
    }

    /// Mic Guard's warnings from the OBS connection that's over: nothing it says later
    /// would clear them.
    fn forget_alerts(&self, before: Option<Live>) {
        for kind in before.iter().flat_map(|live| live.alerts().keys().copied()) {
            self.send(Outgoing::All(alert_message(&Alert::Cleared { kind })));
        }
    }

    /// OBS went away, and why.
    pub fn detach(&self, problem: &str) {
        let before = {
            let mut state = self.state();
            let before = state.live.take();
            state.obs_problem = problem.to_string();
            if state.recap.is_some() && state.recap_away_since.is_none() {
                state.recap_away_since = Some(unix_now() as i64);
            }
            before
        };
        self.forget_alerts(before);
        self.inner.runner.set_vertical(None);
        self.stream_ended();
        self.send_state();
    }

    /// A mic or the PC's sound came or went in OBS: whoever follows OBS asks it again.
    pub fn mic_came_or_went(&self, event: &Event) -> bool {
        let state = self.state();
        state
            .live
            .as_ref()
            .is_some_and(|live| live.mic_came_or_went(event))
    }

    /// One event from OBS: the phones hear only what changed.
    pub fn obs_event(&self, event: &Event) {
        let changes = {
            let mut state = self.state();
            let plays = state.plays;
            let Some(live) = state.live.as_mut() else {
                return;
            };
            let was_playing = live.state().board_playing;
            let was_sources = live.state().board_sources;
            let changes = live.handle(event);
            let board_stopped = was_playing && !live.state().board_playing;
            let now_sources = live.state().board_sources;
            let ended: Vec<(usize, u64)> = (0..2)
                .filter(|&i| was_sources[i] && !now_sources[i])
                .map(|i| (i, plays[i]))
                .collect();
            if changes.state {
                self.inner
                    .runner
                    .set_vertical(live.state().vertical.clone());
            }
            (changes, board_stopped, ended)
        };
        let (changes, board_stopped, ended) = changes;
        if board_stopped {
            self.unduck_when_quiet();
        }
        for (which, play) in ended {
            self.empty_board_source(which, play);
        }
        if changes.clip_saved {
            self.inner.runner.clip_saved();
            // The vertical canvas's Backtrack clip counts in the show's clips too
            self.record(|recap, now| recap.vertical_clip(now));
        }
        if changes.state {
            self.follow_recap();
        }
        if let Some(path) = &changes.replay_saved {
            self.record(|recap, now| recap.clip(now, path));
        }
        for alert in changes.alerts {
            self.note_catch(&alert);
            self.send(Outgoing::All(alert_message(&alert)));
        }
        if changes.state {
            self.send_state();
        }
        let on = crate::runner::turned_on(&event.kind, &event.data);
        if let Some(mic) = on.filter(|_| self.inner.runner.is_quiet()) {
            let runner = self.inner.runner.clone();
            tokio::spawn(async move { runner.heard_again(&mic).await });
        }
    }

    /// A show the app kept open when it last quit: picked up again by the next look at
    /// OBS if the same stream is still live, so its marks aren't lost to a restart.
    pub fn resume_recap(&self, recap: Recap) {
        if recap.ended.is_none() {
            self.state().resumable = Some(recap);
        }
    }

    /// Start, follow and end the stream's recap, from OBS's confirmed live time. OBS
    /// closing ends nothing: only OBS saying the stream stopped does. Each stream of the
    /// show (horizontal, vertical) is kept with its own start, end and scenes.
    fn follow_recap(&self) {
        let changed = {
            let mut state = self.state();
            let Some(live) = state.live.as_ref() else {
                return;
            };
            // From the first stream that started to the last that ended (plan 6.68)
            let since = live.state().live_any_since();
            let scene = live.state().scene.clone();
            // The vertical stream's scene, while it is live (plan 6.23)
            let vertical = live
                .state()
                .vertical
                .as_ref()
                .filter(|v| v.streaming)
                .and_then(|v| v.live_since.map(|at| (at, v.scene.clone())));
            let own_since = live.state().live_since.filter(|_| live.state().live());
            let now = unix_now() as i64;
            let state = &mut *state;
            let away = state.recap_away_since.take();
            let mut sent = Vec::new();
            // The app quit while live: the same show if OBS still has one of its streams
            if let Some(kept) = state.resumable.take() {
                let same = state.recap.is_none()
                    && since.is_some()
                    && (own_since.is_some_and(|own| {
                        near(kept.started, own) || kept.main_started.is_some_and(|m| near(m, own))
                    }) || vertical.as_ref().is_some_and(|(at, _)| {
                        near(kept.started, *at)
                            || kept.vertical_started.is_some_and(|v| near(v, *at))
                            || kept.vertical_ended.is_none() && kept.vertical_started.is_some()
                    }));
                if same {
                    state.recap_starts =
                        [Some(kept.started), kept.main_started, kept.vertical_started]
                            .into_iter()
                            .flatten()
                            .collect();
                    state.recap = Some(kept);
                } else {
                    sent.push(close(kept, None));
                }
            }
            // A start seen during this show means it goes on. The vertical plugin can't say
            // when it started, so after OBS reconnects a vertical stream still open goes on
            let goes_on = since.is_some_and(|since| {
                state.recap.as_ref().is_some_and(|recap| {
                    near(recap.started, since)
                        || state.recap_starts.iter().any(|&seen| near(seen, since))
                        || own_since.is_some_and(|own| {
                            state.recap_starts.iter().any(|&seen| near(seen, own))
                        })
                        || vertical.is_some()
                            && recap.vertical_started.is_some()
                            && recap.vertical_ended.is_none()
                })
            });
            if since.is_some() {
                if !goes_on {
                    state.recap_starts.clear();
                }
                state.recap_starts.extend(own_since);
                state
                    .recap_starts
                    .extend(vertical.as_ref().map(|(at, _)| *at));
            } else {
                state.recap_starts.clear();
            }
            match (since, state.recap.as_mut()) {
                (Some(_), Some(recap)) if goes_on => {
                    let before = recap.clone();
                    follow_streams(recap, now, own_since, &scene, vertical.as_ref());
                    if *recap != before {
                        sent.push(recap.clone());
                    }
                }
                (Some(since), _) => {
                    // A new show: one still open (OBS went away mid-show) ends first
                    if let Some(open) = state.recap.take() {
                        sent.push(close(open, away));
                    }
                    // With Chapters off, a new show keeps no record; old ones stay (plan 6.108)
                    if crate::modules::shows(&state.settings, "chapters") {
                        let mut recap = Recap::new(since);
                        follow_streams(&mut recap, now, own_since, &scene, vertical.as_ref());
                        sent.push(recap.clone());
                        state.recap = Some(recap);
                    }
                }
                (None, Some(_)) => {
                    // OBS was away and came back not live: the show ended by then
                    let open = state.recap.take().expect("matched Some");
                    sent.push(close(open, Some(away.unwrap_or(now))));
                }
                (None, None) => {}
            }
            sent
        };
        for recap in changed {
            self.send(Outgoing::Recap(Box::new(recap)));
        }
    }

    /// Change the stream's recap, if a stream is on.
    fn record(&self, change: impl FnOnce(&mut Recap, i64)) {
        let changed = {
            let mut state = self.state();
            state.recap.as_mut().map(|recap| {
                change(recap, unix_now() as i64);
                recap.clone()
            })
        };
        if let Some(recap) = changed {
            self.send(Outgoing::Recap(Box::new(recap)));
        }
    }

    /// Mic Guard's warnings while live go in the recap.
    fn note_catch(&self, alert: &Alert) {
        let what = match alert {
            Alert::Raised {
                kind: "mic_guard", ..
            } => "Talking while muted",
            Alert::Raised {
                kind: "silent_mic", ..
            } => "The mic went silent",
            Alert::Raised {
                kind: "loud_mic", ..
            } => "The mic was too loud",
            _ => return,
        };
        self.record(|recap, now| recap.catch(now, what));
    }

    /// Rename a mark of the stream going on now. False if that stream has ended.
    pub fn rename_mark(&self, started: i64, index: usize, name: &str) -> bool {
        self.change_live_recap(started, |recap| recap.rename(index, name))
    }

    /// Leave a scene change of the stream still running out of its chapters, or put it
    /// back. False when that stream isn't the one running (the caller saves its file).
    pub fn leave_out_scene(&self, started: i64, vertical: bool, index: usize, out: bool) -> bool {
        self.change_live_recap(started, |recap| recap.leave_out(vertical, index, out))
    }

    /// Change the recap of the stream still running, and send it on when it changed.
    fn change_live_recap(&self, started: i64, change: impl FnOnce(&mut Recap) -> bool) -> bool {
        let mut changed = false;
        let sent = {
            let mut state = self.state();
            match state.recap.as_mut() {
                Some(recap) if recap.started == started => {
                    changed = change(recap);
                    Some(recap.clone())
                }
                _ => None,
            }
        };
        if let (true, Some(recap)) = (changed, sent) {
            self.send(Outgoing::Recap(Box::new(recap)));
        }
        changed
    }

    /// A phone signed in: everything it needs to show the deck.
    pub fn welcome(&self, phone: &str) {
        let (deck, state, alerts, job) = {
            let state = self.state();
            let job = state
                .settings
                .phone_jobs
                .get(phone)
                .map(|job| job_message(Some(job)));
            let mut alerts: Vec<Value> = state
                .live
                .iter()
                .flat_map(|live| live.alerts().iter())
                .map(|(kind, text)| json!({"type": "alert", "kind": kind, "text": text}))
                .collect();
            if state.windows.alert {
                alerts.push(windows_alert(&state.windows.call));
            }
            alerts.extend(
                state
                    .health
                    .alerts()
                    .iter()
                    .map(|(kind, text)| json!({"type": "alert", "kind": kind, "text": text})),
            );
            (
                deck_message(&state),
                state_message(&state, &self.inner.runner),
                alerts,
                job,
            )
        };
        self.send(Outgoing::To(phone.to_string(), deck));
        self.send(Outgoing::To(
            phone.to_string(),
            self.with_sounds_level(state),
        ));
        // Only a phone with a job hears one: the others keep what they chose themselves
        if let Some(job) = job {
            self.send(Outgoing::To(phone.to_string(), job));
        }
        if let Some(sounds) = self.sounds_message() {
            self.send(Outgoing::To(phone.to_string(), sounds));
        }
        self.send_pictures(Some(phone));
        for alert in alerts {
            self.send(Outgoing::To(phone.to_string(), alert));
        }
    }

    /// The deck and settings as they are now.
    pub fn settings(&self) -> Settings {
        self.state().settings.clone()
    }

    /// The deck changed on the PC: every phone gets it anew. (The PC saved it itself.)
    pub fn change_settings(&self, settings: Settings) {
        // A phone whose job changed hears it now; one back on the deck hears that too
        let mut jobs = Vec::new();
        {
            let state = self.state();
            let before = &state.settings.phone_jobs;
            let after = &settings.phone_jobs;
            for phone in before.keys().chain(after.keys()) {
                if before.get(phone) != after.get(phone) && !jobs.iter().any(|(p, _)| p == phone) {
                    jobs.push((phone.clone(), job_message(after.get(phone))));
                }
            }
        }
        let deck = {
            let mut state = self.state();
            if let Some(live) = state.live.as_mut() {
                for alert in live.retune(settings.mic_guard.clone()) {
                    self.send(Outgoing::All(alert_message(&alert)));
                }
            }
            if state
                .show
                .run
                .as_ref()
                .is_some_and(|run| run.index >= settings.plan.len())
                || !crate::modules::shows(&settings, "plan")
            {
                state.show.run = None;
            }
            self.inner
                .runner
                .set_connections(settings.connections.clone());
            // A deleted counter, stopwatch or countdown key stops counting
            let kept: std::collections::HashSet<&str> = settings
                .profiles
                .iter()
                .flat_map(all_keys)
                .map(|key| key.id.as_str())
                .collect();
            state.show.clocks.retain(|id, _| kept.contains(id.as_str()));
            // Giveaway or Chat switched off while one is open: it ends (the app asks first)
            let ended = if giveaway_off(&settings).is_some() {
                state
                    .giveaway
                    .as_mut()
                    .filter(|g| g.open())
                    .map(|giveaway| {
                        giveaway.end(unix_now() as i64);
                        giveaway.clone()
                    })
            } else {
                None
            };
            if let Some(giveaway) = ended {
                self.send(Outgoing::Giveaway(Box::new(giveaway)));
            }
            state.settings = settings;
            state.deck_id = new_id();
            state.turn.clear();
            deck_message(&state)
        };
        self.send(Outgoing::All(deck));
        self.send_pictures(None);
        self.send_state();
        self.read_slider_volumes();
        for (phone, job) in jobs {
            self.send(Outgoing::To(phone, job));
        }
    }

    /// Show or hide the chat overlay or the mini deck on this PC (plan 7.4), from a key.
    fn toggle_float(&self, which: &str) -> Outcome {
        let mut settings = self.settings();
        let shown = if which == "float.chat" {
            settings.chat_overlay = if settings.chat_overlay == "off" {
                "always".into()
            } else {
                "off".into()
            };
            settings.chat_overlay != "off"
        } else {
            settings.mini_deck = !settings.mini_deck;
            settings.mini_deck
        };
        let what = if which == "float.chat" {
            "Chat on screen"
        } else {
            "Mini deck"
        };
        self.change_and_save(settings);
        Outcome::done(format!("{what} {}", if shown { "shown" } else { "hidden" }))
    }

    /// A change made from a phone: the same, and the app is asked to save it.
    fn change_and_save(&self, settings: Settings) {
        self.change_settings(settings.clone());
        self.send(Outgoing::Settings(Box::new(settings)));
    }

    /// What the phones get as `state`.
    pub fn state_message(&self) -> Value {
        let state = state_message(&self.state(), &self.inner.runner);
        self.with_sounds_level(state)
    }

    /// Ask the other streaming apps whether they're live (plan 6.69), and tell the
    /// phones when that changed. Live from any of them counts as live.
    pub async fn check_other_apps(&self) {
        let live = self.inner.runner.other_apps_live().await;
        let changed = {
            let mut state = self.state();
            let changed = state.other_live != live;
            state.other_live = live;
            changed
        };
        if changed {
            self.send_state();
        }
    }

    /// What the phones get as `deck`.
    pub fn deck_message(&self) -> Value {
        deck_message(&self.state())
    }

    fn send_state(&self) {
        let state = self.state_message();
        self.send(Outgoing::All(state));
    }

    /// Act on one message from a signed-in phone. Answers go out as they come; a key
    /// with steps sends its progress first.
    pub async fn handle(&self, phone: &str, message: &Value) {
        let started = std::time::Instant::now();
        let id = message.get("id").cloned().unwrap_or(Value::Null);
        // The key a phone tapped, by its label, so the PC's first run can say it worked
        let pressed = (message["type"] == "press")
            .then(|| {
                let key_id = message["key"].as_str().unwrap_or_default();
                find_key(self.settings().profile(), key_id).map(|key| key.label.clone())
            })
            .flatten();
        // Favourites: a press that worked, counted only once its answer is on its way,
        // so counting never slows a tap
        let mut counted: Option<(String, String)> = None;
        let kind = message["type"].as_str().unwrap_or_default().to_string();
        let outcome = match message["type"].as_str().unwrap_or_default() {
            "press" => {
                let outcome = self.press(phone, message, &id).await;
                // Push to talk's let go is the same press: counted once, when held
                if outcome.ok && message["try"] != json!(true) && message["ptt"] != json!("up") {
                    let key = message["key"].as_str().unwrap_or_default();
                    let state = self.state();
                    let profile = state.settings.profile();
                    counted = find_key(profile, key)
                        .filter(|key| crate::usage::counts(key))
                        .map(|key| (profile.id.clone(), key.id.clone()));
                }
                outcome
            }
            "panic" => {
                let (steps, mic) = {
                    let state = self.state();
                    let mic = state
                        .live
                        .as_ref()
                        .and_then(|live| live.state().mic.clone());
                    (state.settings.panic.clone(), mic)
                };
                // Ask first lets the phone pick one part of Panic: only Panic's own steps
                match panic_only(&steps, message["only"].as_str(), mic.as_deref()) {
                    Ok(steps) => {
                        let outcome = self.inner.runner.panic(&steps).await;
                        // The runner waits for OBS's word on each step: this is all hidden
                        if outcome.ok {
                            let ms = started.elapsed().as_millis().min(u32::MAX as u128) as u32;
                            self.send(Outgoing::PanicTook(ms));
                        }
                        self.send_state();
                        outcome
                    }
                    Err(why) => Outcome::failed(why),
                }
            }
            "undo" => {
                let outcome = self.inner.runner.undo().await;
                self.send_state();
                outcome
            }
            "bring_back" => {
                let item = message["item"].as_u64().unwrap_or(u64::MAX) as usize;
                let outcome = self.inner.runner.bring_back(item).await;
                self.send_state();
                outcome
            }
            "panic_again" => {
                let items: Vec<usize> = message["items"]
                    .as_array()
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(Value::as_u64)
                            .map(|n| n as usize)
                            .collect()
                    })
                    .unwrap_or_default();
                let outcome = self.inner.runner.panic_again(&items).await;
                self.send_state();
                outcome
            }
            // Chat's held Draw on a phone (plan 7.8); starting and ending stay on the PC
            "giveaway" => match message["what"].as_str() {
                Some("draw") => self.draw_winner(),
                _ => Outcome::failed("A phone can only draw a winner"),
            },
            "mic_guard" => self.mic_guard(message).await,
            "profile" => self.use_profile(message["name"].as_str().unwrap_or_default()),
            "level" => self.level(message).await,
            // A timer key's list on a phone (final design): start its countdown for one of
            // the listed lengths
            "timer" => self.timer_pick(message),
            "mic" => self.mic().await,
            // The phone's Quick Settings tiles and live notification (module 53): a fixed
            // name for one built-in action, never an action id from the phone
            // The Next song tile: Windows' own next-track key, as a media key does
            "quick" if message["what"] == "next_song" => {
                self.inner
                    .runner
                    .run(&Action::new("media", &[("key", "next")]), true)
                    .await
            }
            "quick" => match quick_action(message["what"].as_str().unwrap_or_default()) {
                Some(id) => {
                    let outcome = self.inner.runner.run(&Action::new(id, &[]), true).await;
                    self.send_state();
                    outcome
                }
                None => Outcome::failed("That isn't something a tile can do"),
            },
            "go_live" if self.state().live.is_none() => Outcome::failed("OBS is closed"),
            "go_live" => {
                let id = if message["vertical"].as_bool() == Some(true) {
                    "vertical.stream.start"
                } else {
                    "stream.start"
                };
                let outcome = self.inner.runner.run(&Action::new(id, &[]), true).await;
                self.send_state();
                outcome
            }
            "sound" => {
                self.play_sound(message["sound"].as_str().unwrap_or_default())
                    .await
            }
            "sound_stop" => self.inner.runner.stop_board_sound().await,
            "transition" => {
                self.transition(message["name"].as_str().unwrap_or_default())
                    .await
            }
            "sound_test" => {
                let on = message["on"].as_bool() == Some(true);
                self.state().sound_test = on;
                self.send_state();
                if on {
                    Outcome::done("Test mode on: only you hear sounds")
                } else {
                    Outcome::done("Test mode off: viewers hear sounds")
                }
            }
            "fix" => self.fix(message["what"].as_str().unwrap_or_default()).await,
            "mic_test" => self.mic_test().await,
            "opened" => return, // the phone says how fast it opened: nothing to answer
            // Chat for the chat overlay (plan 7.4): no answer, so a busy chat costs one way
            "chat" => {
                self.hear_giveaway(message);
                self.send(Outgoing::Chat(phone.to_string(), message.clone()));
                return;
            }
            "picture" => {
                let ack = self.picture(message, &id).await;
                self.send(Outgoing::To(phone.to_string(), ack));
                return;
            }
            "preview_first" => {
                let on = message["on"].as_bool() == Some(true);
                let outcome = match self
                    .inner
                    .runner
                    .call_obs("SetStudioModeEnabled", json!({"studioModeEnabled": on}))
                    .await
                {
                    Ok(_) if on => Outcome::done("Preview first on"),
                    Ok(_) => Outcome::done("Preview first off"),
                    Err(error) => Outcome::failed(error.to_string()),
                };
                self.send_state();
                outcome
            }
            "preview_scene" => self.preview_scene(message).await,
            "scene" => {
                let scene = message["scene"].as_str().unwrap_or_default().to_string();
                let known = self
                    .state()
                    .live
                    .as_ref()
                    .map(|live| live.state().scenes.contains(&scene));
                let outcome = match known {
                    None => Outcome::failed("OBS is closed"),
                    Some(false) => Outcome::failed("That scene isn't in OBS any more"),
                    Some(true) => {
                        let action = Action::new("scene", &[("name", &scene)]);
                        self.inner.runner.run(&action, false).await
                    }
                };
                self.send_state();
                outcome
            }
            "numbers" => {
                let from_obs = if self.state().live.is_some() {
                    let numbers = self.inner.runner.numbers().await;
                    numbers.map_err(|error| error.to_string())
                } else {
                    Err("OBS is closed".to_string())
                };
                // The PC's own load needs no OBS, and is read only for a deck that shows it
                let load = if self.deck_shows_load() {
                    self.inner.runner.pc_load().await
                } else {
                    None
                };
                let ack = match (from_obs, load) {
                    (Err(toast), None) => {
                        json!({"type": "ack", "id": id, "ok": false, "toast": toast})
                    }
                    (from_obs, load) => {
                        let mut numbers = from_obs.unwrap_or_else(|_| json!({}));
                        self.add_clips(&mut numbers);
                        add_load(&mut numbers, load.unwrap_or_default());
                        json!({"type": "ack", "id": id, "ok": true, "toast": "", "numbers": numbers})
                    }
                };
                self.send(Outgoing::To(phone.to_string(), ack));
                return;
            }
            "desk_sign" => self.set_desk_sign(message["sign"].as_str().unwrap_or_default()),
            // The mode banner's Stay on: the mode before, by hand (final design)
            "mode" => {
                let pick = message["pick"].as_str().filter(|id| !id.is_empty());
                self.send(Outgoing::PickMode(pick.map(String::from)));
                Outcome::done(String::new())
            }
            "plan" => self.set_plan(crate::plan::read(message.get("parts"))),
            "call_both" => self.call_both().await,
            "call_step" => {
                self.call_step(message["what"].as_str().unwrap_or_default())
                    .await
            }
            "present" => {
                self.present(message["which"].as_str().unwrap_or_default())
                    .await
            }
            "mark" => {
                let steps = [Action::new("chapter.add", &[])];
                if !self.streaming() {
                    Outcome::failed("Not live: a mark needs a stream")
                } else {
                    let outcome = self.inner.runner.run(&steps[0], false).await;
                    self.mark_moments(&steps, outcome)
                }
            }
            "plan_start" => self.plan_start().await,
            "plan_next" => self.plan_next().await,
            "plan_stop" => self.plan_stop(),
            "break" => self.break_toggle("", None).await,
            "on_air" => {
                let outcome = self
                    .inner
                    .runner
                    .run(&Action::new("studio.transition", &[]), false)
                    .await;
                self.send_state();
                outcome
            }
            _ => Outcome::failed("The PC app doesn't know that yet. Update it."),
        };
        // Our own tone once it worked, when turned on (plan 4.29)
        if outcome.ok && message["try"] != json!(true) && self.settings().tones {
            match kind.as_str() {
                "panic" => self.inner.runner.play_tone(crate::tones::Tone::Panic),
                "press" if message["ptt"] != json!("up") => {
                    self.inner.runner.play_tone(crate::tones::Tone::Press)
                }
                _ => {}
            }
        }
        let mut ack = json!({"type": "ack", "id": id, "ok": outcome.ok, "toast": outcome.text});
        if let Some(label) = pressed {
            ack["pressed"] = json!(label);
        }
        if let Some(check) = outcome.check {
            // What still stands between you and going live,
            ack["check"] = json!(check);
            // and what passed, folded away on the phone (the same for both canvases:
            // they differ only once on air, when there is no check)
            let passed: Vec<String> = self
                .check(false)
                .into_iter()
                .filter(|check| check.ok)
                .map(|check| check.words)
                .collect();
            ack["passed"] = json!(passed);
        }
        if let Some(items) = outcome.items {
            ack["items"] = json!(items); // Panic's sheet: each step, as OBS answered it
        }
        self.send(Outgoing::To(phone.to_string(), ack));
        if let Some((deck, key)) = counted {
            self.send(Outgoing::Pressed(deck, key));
        }
    }

    /// The Preview page's picture: what's on air, or what's in Preview with Preview
    /// first on. Small (320 wide) and only when the phone asks, about every 2 s while
    /// the page is open; it goes only to the phone that asked.
    async fn picture(&self, message: &Value, id: &Value) -> Value {
        let scene = {
            let state = self.state();
            let Some(live) = state.live.as_ref() else {
                return json!({"type": "ack", "id": id, "ok": false, "toast": "OBS is closed"});
            };
            let live = live.state();
            match (message["which"].as_str(), &live.preview) {
                (Some("preview"), Some(preview)) if !preview.is_empty() => preview.clone(),
                (Some("preview"), _) => {
                    return json!({"type": "ack", "id": id, "ok": false, "toast": "Preview first is off"});
                }
                _ => live.scene.clone(),
            }
        };
        let request = json!({
            "sourceName": scene,
            "imageFormat": "jpg",
            "imageWidth": PICTURE_WIDTH,
            "imageCompressionQuality": 60,
        });
        match self
            .inner
            .runner
            .call_obs("GetSourceScreenshot", request)
            .await
        {
            Ok(reply) => {
                let image = reply["imageData"].as_str().unwrap_or_default();
                json!({"type": "ack", "id": id, "ok": true, "toast": "", "scene": scene, "image": image})
            }
            Err(error) => json!({"type": "ack", "id": id, "ok": false, "toast": error.to_string()}),
        }
    }

    /// Put a scene in Preview (Preview first must be on); On air sends it out.
    async fn preview_scene(&self, message: &Value) -> Outcome {
        let scene = message["scene"].as_str().unwrap_or_default().to_string();
        {
            let state = self.state();
            let Some(live) = state.live.as_ref() else {
                return Outcome::failed("OBS is closed");
            };
            let live = live.state();
            if live.preview.is_none() {
                return Outcome::failed("Turn on Preview first");
            }
            if !live.scenes.contains(&scene) {
                return Outcome::failed("That scene isn't in OBS any more");
            }
        }
        let request = json!({"sceneName": scene});
        match self
            .inner
            .runner
            .call_obs("SetCurrentPreviewScene", request)
            .await
        {
            Ok(_) => Outcome::done(format!("{scene} in Preview")),
            Err(error) => Outcome::failed(error.to_string()),
        }
    }

    /// Try this key from the key panel before it's saved (plan 6.63): its steps run as
    /// they are in the panel. Keys whose job lives in the saved deck (push to talk, a
    /// routine, a counter, the show plan) are tried once saved; see [`can_try_unsaved`].
    /// Home's Lights card: every light set up, as each says it is now.
    pub async fn lights(&self) -> Vec<crate::runner::Light> {
        self.inner.runner.lights().await
    }

    pub fn has_lights(&self) -> bool {
        self.inner.runner.has_lights()
    }

    /// The lights as read, for light bar keys' levels.
    pub fn set_lights(&self, lights: Vec<crate::runner::Light>) {
        {
            let mut state = self.state();
            if state.lights == lights {
                return;
            }
            state.lights = lights;
        }
        self.send_state();
    }

    /// Whether the deck in use has a light bar key, so the lights are read for it.
    pub fn has_light_bars(&self) -> bool {
        all_keys(self.settings().profile())
            .iter()
            .any(|key| light_bar(key).is_some())
    }

    /// A press on the Lights card: one light's toggle, brighter or dimmer.
    pub async fn light(&self, app: &str, room: &str, job: &str) -> Outcome {
        self.inner.runner.light(app, room, job).await
    }

    pub fn set_desk_sign(&self, sign: &str) -> Outcome {
        if !DESK_SIGNS.contains(&sign) {
            return Outcome::failed("That isn't one of the desk signs.");
        }
        let mut settings = self.settings();
        let mut any = false;
        for job in settings.phone_jobs.values_mut() {
            if let PhoneJob::Sign(words) = job {
                *words = sign.to_string();
                any = true;
            }
        }
        if !any {
            return Outcome::failed("No phone is a desk sign. Pick one on Phones.");
        }
        self.change_and_save(settings);
        Outcome::done(format!("Desk sign: {sign}"))
    }

    /// A phone's link dropped: if it was holding push to talk, the mic mutes now, and a
    /// shortcut it held down comes up.
    pub fn phone_gone(&self, phone: &str) {
        let held: Vec<String> = {
            let mut state = self.state();
            let (gone, still) = std::mem::take(&mut state.holding)
                .into_iter()
                .partition(|(by, _, _)| by == phone);
            state.holding = still;
            gone.into_iter().map(|(_, _, keys)| keys).collect()
        };
        for keys in held {
            self.inner.runner.hold_keys(&keys, false);
        }
        let Some(mute) = self.state().talking.remove(phone) else {
            return;
        };
        let runner = self.inner.runner.clone();
        tokio::spawn(async move {
            runner.run(&mute, false).await;
        });
    }

    /// Run a routine's steps (module 76), one after another like a key's: each waits for
    /// OBS, Panic stops it before its next step, and it doesn't start while other steps
    /// run. The outcome says where it stopped and why.
    pub async fn run_routine(&self, id: &str) -> Outcome {
        self.routine_with(id, |_, _, _| {}).await
    }

    async fn routine_with(&self, id: &str, on_step: impl FnMut(usize, usize, f64)) -> Outcome {
        let Some(routine) = self.settings().routines.into_iter().find(|r| r.id == id) else {
            return Outcome::failed("That routine isn't there any more.");
        };
        let outcome = self
            .inner
            .runner
            .run_steps(&routine.name, &routine.steps, on_step)
            .await;
        let outcome = self.mark_moments(&routine.steps, outcome);
        if outcome.ok {
            Outcome::done("Done")
        } else {
            outcome
        }
    }

    /// Whether the deck on the phones has a key showing how busy the PC is.
    fn deck_shows_load(&self) -> bool {
        all_keys(self.settings().profile()).iter().any(|key| {
            key.steps()
                .iter()
                .any(|step| step.id.starts_with("number.pc."))
        })
    }

    /// Put this deck on the phones (and keep it on the PC), as if a phone chose it.
    pub fn use_deck(&self, name: &str) -> Outcome {
        self.use_profile(name)
    }

    /// Whether any stream is live, as OBS confirmed: OBS's own, or the vertical one
    /// (plan 6.68). False while OBS is closed.
    pub fn streaming(&self) -> bool {
        let state = self.state();
        !state.other_live.is_empty()
            || state.live.as_ref().is_some_and(|live| {
                matches!(live.state().stream, "live" | "reconnecting") || live.state().live_any()
            })
    }

    fn use_profile(&self, name: &str) -> Outcome {
        let (deck, settings) = {
            let mut state = self.state();
            let Some(index) = state.settings.profiles.iter().position(|p| p.name == name) else {
                return Outcome::failed(format!("There's no deck called {name}"));
            };
            state.settings.active = index;
            state.deck_id = new_id();
            state.turn.clear();
            (deck_message(&state), state.settings.clone())
        };
        self.send(Outgoing::All(deck));
        self.send_pictures(None);
        self.send_state();
        self.send(Outgoing::Settings(Box::new(settings))); // the PC keeps the deck in use
        Outcome::done(format!("Showing {name}"))
    }
}

impl Hub {}
