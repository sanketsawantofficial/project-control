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
//! | PC | `deck`, `state`, `alert`, `alert_clear`, `toast` | To every phone, as things change; `alert` kinds are Mic Guard's (`mic_guard`, `silent_mic`) and the stream's health (`stream_dropped`, `stream_speed`, `stream_reconnecting`) |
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

/// The call programs Mic Guard names when Windows' mic is muted (file names only).
const CALL_APPS: [&str; 3] = ["ms-teams.exe", "teams.exe", "zoom.exe"];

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

    /// Open the sound board; every phone hears its list.
    pub fn set_sounds(&self, library: crate::sounds::Library) {
        *self.inner.sounds.lock().unwrap_or_else(|e| e.into_inner()) = Some(library);
        self.sounds_changed();
    }

    /// Change the board (add, rename, volume, remove) and tell every phone.
    pub fn change_sounds<T>(
        &self,
        change: impl FnOnce(&mut crate::sounds::Library) -> T,
    ) -> Option<T> {
        let result = {
            let mut sounds = self.inner.sounds.lock().unwrap_or_else(|e| e.into_inner());
            sounds.as_mut().map(change)
        };
        self.sounds_changed();
        result
    }

    /// Read the board (for the PC's Sounds page).
    pub fn with_sounds<T>(&self, read: impl FnOnce(&crate::sounds::Library) -> T) -> Option<T> {
        self.inner
            .sounds
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .map(read)
    }

    fn sounds_message(&self) -> Option<Value> {
        self.with_sounds(|library| json!({"type": "sounds", "sounds": library.info()}))
    }

    fn sounds_changed(&self) {
        if let Some(message) = self.sounds_message() {
            self.send(Outgoing::All(message));
        }
        // The board's level rides on the state
        self.send_state();
    }

    /// Play a board sound, for a phone or the PC's own Sounds page.
    pub async fn play_sound(&self, id: &str) -> Outcome {
        self.play_sound_as(id, false).await
    }

    /// Hear a sound before using it: into OBS for the streamer's headphones only, as in
    /// the phone's test mode, so viewers never hear a preview (or on the PC when OBS is
    /// closed, when nothing is going out).
    pub async fn listen_to_sound(&self, id: &str) -> Outcome {
        self.play_sound_as(id, true).await
    }

    async fn play_sound_as(&self, id: &str, preview: bool) -> Outcome {
        let found = self.with_sounds(|library| {
            library.get(id).map(|sound| {
                (
                    library.path(sound),
                    sound.name.clone(),
                    library.loudness(sound),
                    sound.start_ms,
                    sound.plays_for_ms(),
                    library.both,
                    sound.fade,
                    library.duck,
                )
            })
        });
        let Some((path, name, loudness, start_ms, plays_for, both, fade, duck)) = found.flatten()
        else {
            return Outcome::failed("That sound isn't on the board any more");
        };
        // A double tap plays once
        let now = std::time::Instant::now();
        // A second tap on the sound that's playing stops it (plan 5.17)
        let playing_this = {
            let mut state = self.state();
            let recent = state.last_play.as_ref().is_some_and(|(last, at)| {
                last == id
                    && now.duration_since(*at)
                        < std::time::Duration::from_millis(crate::sounds::SHORT_WAIT_MS)
            });
            let playing = !recent
                && state.now_playing.as_ref().is_some_and(|(now, _)| now == id)
                && state
                    .live
                    .as_ref()
                    .is_some_and(|live| live.state().board_playing);
            if playing {
                state.last_play = None;
            }
            playing
        };
        if playing_this {
            let outcome = self.inner.runner.stop_board_sound().await;
            return if outcome.ok {
                Outcome::done(format!("Stopped {name}"))
            } else {
                outcome
            };
        }
        let (on_laptop, test, source, play, desktop) = {
            let mut state = self.state();
            let again = state.last_play.as_ref().is_some_and(|(last, at)| {
                last == id
                    && now.duration_since(*at)
                        < std::time::Duration::from_millis(crate::sounds::SHORT_WAIT_MS)
            });
            if again {
                return Outcome::done(format!("Playing {name}"));
            }
            state.last_play = Some((id.to_string(), now));
            // Play both: while the first source plays, the next sound goes to the second
            let first_busy = state
                .live
                .as_ref()
                .is_some_and(|live| live.state().board_sources[0]);
            let [first, second] = crate::sounds::board_sources();
            let which = usize::from(both && first_busy);
            let source = if which == 1 { second } else { first };
            state.plays[which] += 1;
            let play = (which, state.plays[which]);
            let desktop = state
                .live
                .as_ref()
                .and_then(|live| live.state().desktop.clone());
            (
                state.settings.sounds_on_laptop,
                state.sound_test || preview,
                source,
                play,
                desktop,
            )
        };
        // Into OBS, a fading sound starts silent and comes up
        let into_obs = !on_laptop || test;
        let fades = fade && into_obs;
        let first = if fades { 0.0 } else { loudness };
        let outcome = self
            .inner
            .runner
            .play_board_sound(&path, &name, first, on_laptop, test, &source, start_ms)
            .await;
        if outcome.ok {
            // Shown as playing only once OBS says the board's source started
            self.state().now_playing = Some((id.to_string(), name));
            if duck && into_obs && !test {
                if let Some(desktop) = desktop {
                    self.duck(&desktop).await;
                }
            }
            if fades || plays_for.is_some() {
                let hub = self.clone();
                tokio::spawn(async move {
                    hub.follow_sound(play, source, loudness, fades, plays_for)
                        .await;
                });
            }
        }
        outcome
    }

    /// While a sound plays: fade it in, then fade it out and stop it at its trimmed end
    /// (or, untrimmed, fade it out at the file's end, as OBS says). Each step first checks
    /// that no newer play took the source.
    async fn follow_sound(
        &self,
        play: (usize, u64),
        source: String,
        loudness: f64,
        fades: bool,
        plays_for: Option<u64>,
    ) {
        use crate::sounds::{FADE_MS, FADE_STEPS};
        use std::time::Duration;
        let step = Duration::from_millis(FADE_MS / FADE_STEPS);
        let still = |hub: &Hub| hub.state().plays[play.0] == play.1;
        let obs = || self.inner.runner.obs_client();
        let mut played = 0;
        if fades {
            for n in 1..=FADE_STEPS {
                tokio::time::sleep(step).await;
                let (Some(obs), true) = (obs(), still(self)) else {
                    return;
                };
                let mul = loudness * n as f64 / FADE_STEPS as f64;
                let _ = crate::sounds::set_volume(&obs, &source, mul).await;
            }
            played = FADE_MS;
        }
        // How long it plays: the trim, or the file's length from where it started
        let length = match plays_for {
            Some(ms) => Some(ms),
            None if fades => match obs() {
                Some(obs) => crate::sounds::length_of(&obs, &source).await,
                None => None,
            },
            None => None,
        };
        let Some(length) = length else {
            return;
        };
        let fade_out = if fades { FADE_MS.min(length) } else { 0 };
        let wait = length.saturating_sub(played + fade_out);
        tokio::time::sleep(Duration::from_millis(wait)).await;
        if fades {
            for n in (0..FADE_STEPS).rev() {
                let (Some(obs), true) = (obs(), still(self)) else {
                    return;
                };
                let mul = loudness * n as f64 / FADE_STEPS as f64;
                let _ = crate::sounds::set_volume(&obs, &source, mul).await;
                tokio::time::sleep(step).await;
            }
        }
        if plays_for.is_some() && still(self) {
            self.inner.runner.stop_board_source(&source).await;
        }
    }

    /// Quieter music: turn OBS's desktop sound down while the board plays, once.
    async fn duck(&self, desktop: &str) {
        if self.state().ducked.is_some() {
            return;
        }
        let Some(obs) = self.inner.runner.obs_client() else {
            return;
        };
        let Some(before) = crate::sounds::volume_of(&obs, desktop).await else {
            return;
        };
        {
            let mut state = self.state();
            if state.ducked.is_some() {
                return;
            }
            state.ducked = Some((desktop.to_string(), before));
        }
        let _ = crate::sounds::set_volume(&obs, desktop, before * crate::sounds::DUCK_TO).await;
    }

    /// Once the board is quiet, put the desktop sound back where it was.
    fn unduck_when_quiet(&self) {
        let back = {
            let mut state = self.state();
            let playing = state
                .live
                .as_ref()
                .is_some_and(|live| live.state().board_playing);
            if playing {
                return;
            }
            state.ducked.take()
        };
        let (Some((desktop, before)), Some(obs)) = (back, self.inner.runner.obs_client()) else {
            return;
        };
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(async move {
                let _ = crate::sounds::set_volume(&obs, &desktop, before).await;
            });
        }
    }

    /// A board source that finished forgets its file (plan 6.32): OBS keeps a media
    /// source's file and plays it when it next opens, so the last sound would play by
    /// itself. Skipped when a newer sound already took the source.
    fn empty_board_source(&self, which: usize, play: u64) {
        let Some(obs) = self.inner.runner.obs_client() else {
            return;
        };
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let hub = self.clone();
        runtime.spawn(async move {
            let still = {
                let state = hub.state();
                state.plays[which] == play
                    && !state
                        .live
                        .as_ref()
                        .is_some_and(|live| live.state().board_sources[which])
            };
            if still {
                let source = crate::sounds::board_sources()[which].clone();
                let _ = obs
                    .call(
                        "SetInputSettings",
                        json!({"inputName": source, "inputSettings": {"local_file": ""}, "overlay": true}),
                    )
                    .await;
            }
        });
    }

    /// Stop the board's sound.
    pub async fn stop_sound(&self) -> Outcome {
        self.inner.runner.stop_board_sound().await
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

    /// The mic's latest level in dB: OBS's meter while OBS is open, Windows' otherwise.
    pub fn mic_level(&self) -> Option<f64> {
        let state = self.state();
        match &state.live {
            Some(live) => live.mic_level(),
            None => state.windows.level,
        }
    }

    /// Whether Windows' mic should be read now: OBS is closed and Mic Guard is on.
    pub fn wants_windows_mic(&self) -> bool {
        let state = self.state();
        state.live.is_none() && state.settings.mic_guard.on
    }

    /// One reading of Windows' own mic while OBS is closed: its level (0 to 1) and
    /// whether Windows has it muted, or `None` when there is no mic. Only a number:
    /// nothing is recorded. Talking while Windows has the mic muted raises Mic Guard's
    /// alert; unmuting clears it. While OBS is open, OBS's mute counts instead.
    pub fn windows_mic(&self, now: f64, reading: Option<(f64, bool)>) {
        let alert = {
            let mut state = self.state();
            let on = state.live.is_none() && state.settings.mic_guard.on;
            let threshold = state.settings.mic_guard.threshold_db;
            let windows = &mut state.windows;
            windows.guard.detector.threshold_db = threshold;
            windows.level = reading.map(|(level, _)| to_db(level));
            match reading {
                Some((level, muted)) if on => {
                    if let Some(seconds) = windows.pause_for.take() {
                        windows.guard.pause_until(now + seconds);
                    }
                    windows.guard.set_muted(muted);
                    let heard = windows.guard.feed(now, to_db(level)).is_some();
                    if heard && !windows.alert {
                        windows.alert = true;
                        Some(windows_alert(&windows.call))
                    } else if !muted && windows.alert {
                        windows.alert = false;
                        Some(alert_message(&Alert::Cleared { kind: "mic_guard" }))
                    } else {
                        None
                    }
                }
                _ => {
                    windows.guard.reset();
                    if std::mem::take(&mut windows.alert) {
                        Some(alert_message(&Alert::Cleared { kind: "mic_guard" }))
                    } else {
                        None
                    }
                }
            }
        };
        if let Some(alert) = alert {
            self.send(Outgoing::All(alert));
        }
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

    /// The call program open on the PC, looked at every few seconds. A change goes to
    /// the phones: the tablet's Work panel shows the call, its time and call notes.
    pub fn set_call(&self, call: Option<String>) {
        {
            let mut state = self.state();
            if state.windows.call == call {
                return;
            }
            state.windows.call_since = if call.is_some() { unix_now() } else { 0 };
            state.windows.call = call;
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

    /// The tablet's Mic and camera (final design, "Tablet: Meetings"): the open call
    /// program's own mute and camera shortcuts, one after the other. The call apps don't
    /// tell other programs whether either is on, so both turn the other way.
    /// One of the call app's own shortcuts, for Home's This call (final design, Home in a
    /// meeting): raise hand or leave, in whichever call program is open.
    async fn call_step(&self, what: &str) -> Outcome {
        let call = self.state().windows.call.clone();
        let Some(app) = call else {
            return Outcome::failed("No call is open on the PC");
        };
        let prefix = match app.as_str() {
            "Zoom" => "zoom",
            "Google Meet" | "Meet" => "meet",
            _ => "teams",
        };
        if !matches!(what, "hand" | "leave") {
            return Outcome::failed("That isn't something This call can do");
        }
        if what == "leave" && prefix == "meet" {
            return Outcome::failed("Meet has no shortcut to leave: use its red button");
        }
        let outcome = self
            .inner
            .runner
            .run(&Action::new(&format!("{prefix}.{what}"), &[]), false)
            .await;
        if !outcome.ok {
            return outcome;
        }
        Outcome::done(match what {
            "hand" => format!("Hand raised or lowered in {app}"),
            _ => format!("Asked {app} to leave the call"),
        })
    }

    async fn call_both(&self) -> Outcome {
        let call = self.state().windows.call.clone();
        let Some(app) = call else {
            return Outcome::failed("No call is open on the PC");
        };
        let prefix = match app.as_str() {
            "Zoom" => "zoom",
            "Google Meet" | "Meet" => "meet",
            _ => "teams",
        };
        for what in ["mute", "camera"] {
            let step = Action::new(&format!("{prefix}.{what}"), &[]);
            let outcome = self.inner.runner.run(&step, false).await;
            if !outcome.ok {
                return outcome;
            }
        }
        Outcome::done(format!("Mic and camera switched in {app}"))
    }

    /// While Mic Guard's talking alert shows, the phones get "your voice right now": a
    /// level in dB, about five times a second, so the meter moves as you speak. A
    /// number only; nothing is recorded.
    pub fn voice_tick(&self) {
        let level = {
            let state = self.state();
            let obs_alert = state
                .live
                .as_ref()
                .is_some_and(|live| live.alerts().contains_key("mic_guard"));
            if !obs_alert && !state.windows.alert {
                return;
            }
            match state.live.as_ref() {
                Some(live) if obs_alert => live.mic_level(),
                _ => state.windows.level,
            }
        };
        if let Some(db) = level {
            self.send(Outgoing::All(
                json!({"type": "voice", "db": (db * 10.0).round() / 10.0}),
            ));
        }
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
        let was_windows = {
            let mut state = self.state();
            if let Some(left) = paused_left(&state) {
                live.pause_guard(left as f64);
            }
            state.live = Some(live);
            state.windows.guard.reset();
            std::mem::take(&mut state.windows.alert)
        };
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

    /// OBS went away, and why.
    pub fn detach(&self, problem: &str) {
        {
            let mut state = self.state();
            state.live = None;
            state.obs_problem = problem.to_string();
            if state.recap.is_some() && state.recap_away_since.is_none() {
                state.recap_away_since = Some(unix_now() as i64);
            }
        }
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
                live.retune(settings.mic_guard.clone());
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

    /// The sound board's own level (final design, Sounds sideways): the phones' bar for
    /// every sound at once, as the PC's Sounds page sets it.
    fn with_sounds_level(&self, mut state: Value) -> Value {
        if let Some(level) = self.with_sounds(|library| library.master) {
            state["soundsLevel"] = json!(level);
        }
        state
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

    pub async fn try_unsaved(&self, key: &Key) -> Outcome {
        if !can_try_unsaved(key) {
            return Outcome::failed("Save first to try this key");
        }
        if let Some(off) = crate::modules::key_off(key, &self.settings()) {
            return Outcome::failed(format!("{off} is off: turn it on in Settings › Modules"));
        }
        let steps = key.steps().to_vec();
        let outcome = match steps.as_slice() {
            [] => Outcome::failed("That key does nothing yet."),
            [step] => self.inner.runner.run(step, false).await,
            _ => {
                self.inner
                    .runner
                    .run_steps(&key.label, &steps, |_, _, _| {})
                    .await
            }
        };
        self.send_state();
        outcome
    }

    async fn press(&self, phone: &str, message: &Value, id: &Value) -> Outcome {
        // Letting go counts whatever happened to the deck meanwhile: nothing stays held
        if message["ptt"].as_str() == Some("up") {
            let key = message["key"].as_str().unwrap_or_default();
            if let Some(keys) = self.no_longer_held(phone, key) {
                return self.inner.runner.hold_keys(&keys, false);
            }
            if message["deck"].as_str() != Some(self.state().deck_id.as_str()) {
                self.phone_gone(phone);
                return Outcome::done("");
            }
        }
        let found = {
            let state = self.state();
            if message["deck"].as_str() != Some(state.deck_id.as_str()) {
                return Outcome::failed("The deck changed. Try again.");
            }
            let key_id = message["key"].as_str().unwrap_or_default();
            let Some(key) = find_key(state.settings.profile(), key_id) else {
                return Outcome::failed("That key isn't on the deck any more.");
            };
            if key.is_folder() {
                return Outcome::failed("That's a folder: it opens on the phone.");
            }
            // A module or page switched off (plans 6.35, 6.108): the key stays, and does
            // nothing until it's on
            if let Some(off) = crate::modules::key_off(key, &state.settings) {
                return Outcome::failed(format!(
                    "{off} is off: turn it on in Settings › Modules on your PC."
                ));
            }
            let turn = state.turn.get(&key.id).copied().unwrap_or(0);
            (key.clone(), turn.min(key.turns.len()))
        };
        let (key, turn) = found;
        // A long press, two taps or Shift run their own job; only a tap flips a two-way key
        let slot = message["slot"].as_str();
        // A counter, stopwatch or countdown: a tap counts, a long press with no job resets
        if let [step] = key.steps() {
            if crate::plan::CLOCK_KEYS.contains(&step.id.as_str())
                && (slot.is_none() || (slot == Some(LONG_PRESS) && key.long_press.is_none()))
            {
                return self.key_clock(&key.id, &step.id, slot.is_some());
            }
        }
        let doing: &Key = match slot {
            Some(name) => match key.slot(name) {
                Some(job) => job,
                None => {
                    return Outcome::failed(match name {
                        LONG_PRESS => "This key does nothing on a long press.",
                        DOUBLE_TAP => "This key does nothing on two taps.",
                        SHIFT => "This key does nothing on Shift.",
                        _ => "The phone asked for something this PC doesn't know.",
                    })
                }
            },
            None => match turn {
                0 => &key,
                turn => &key.turns[turn - 1],
            },
        };
        let steps = doing.steps().to_vec();
        let checked = message["checked"].as_bool() == Some(true);
        let outcome = if steps.len() == 1 && steps[0].id == PUSH_TO_TALK {
            self.push_to_talk(phone, &steps[0], message["ptt"].as_str())
                .await
        } else if steps.len() == 1 && steps[0].id == HOLD_KEYS {
            let keys = steps[0].field("keys").unwrap_or_default();
            self.hold_shortcut(phone, &key.id, keys, message["ptt"].as_str())
                .await
        } else if steps.len() == 1 && steps[0].id == "clock.now" {
            Outcome::done(crate::times::of(&chrono::Local::now()))
        } else if steps.len() == 1 && steps[0].id == "number.clips" {
            // The app's own count, from the stream's recap: only while OBS says it's live
            match (self.streaming(), self.state().recap.as_ref()) {
                (true, Some(recap)) => Outcome::done(match recap.clips.len() {
                    1 => "1 clip saved this stream".to_string(),
                    clips => format!("{clips} clips saved this stream"),
                }),
                _ => Outcome::done("Not live"),
            }
        } else if steps.len() == 1 && steps[0].id == "plan.next" {
            self.plan_next().await
        } else if steps.len() == 1 && steps[0].id.starts_with("giveaway.") {
            match steps[0].id.as_str() {
                "giveaway.start" => self.start_giveaway(),
                "giveaway.draw" => self.draw_winner(),
                _ => self.end_giveaway(),
            }
        } else if steps.len() == 1 && steps[0].id.starts_with("float.") {
            self.toggle_float(&steps[0].id)
        } else if steps.len() == 1 && steps[0].id == "break.timer" {
            let minutes = steps[0]
                .field("minutes")
                .and_then(|m| m.trim().parse().ok());
            let scene = steps[0].field("scene").filter(|s| !s.is_empty());
            self.break_toggle(&key.id, Some((minutes.unwrap_or(5), scene)))
                .await
        } else if steps.len() == 1 && steps[0].runs_routine() {
            let name = steps[0].field("name").unwrap_or_default();
            let routine = self
                .settings()
                .routines
                .into_iter()
                .find(|r| r.name == name);
            match routine {
                Some(routine) => {
                    // The key shows "Step 2 of 4" as the routine runs, like a key's own steps
                    let out = self.inner.out.clone();
                    let (phone, id) = (phone.to_string(), id.clone());
                    self.routine_with(&routine.id, move |step, of, wait| {
                        let mut news =
                            json!({"type": "progress", "id": id, "step": step, "of": of});
                        if wait > 0.0 {
                            news["wait"] = json!(wait);
                        }
                        let _ = out.send(Outgoing::To(phone.clone(), news));
                    })
                    .await
                }
                None => Outcome::failed("That routine isn't there any more."),
            }
        } else if steps.len() > 1 {
            let out = self.inner.out.clone();
            let (phone, id) = (phone.to_string(), id.clone());
            self.inner
                .runner
                .run_steps(&doing.label, &steps, move |step, of, wait| {
                    let mut news = json!({"type": "progress", "id": id, "step": step, "of": of});
                    if wait > 0.0 {
                        news["wait"] = json!(wait);
                    }
                    let _ = out.send(Outgoing::To(phone.clone(), news));
                })
                .await
        } else if let Some(step) = steps.first() {
            self.inner.runner.run(step, checked).await
        } else {
            Outcome::failed("That key does nothing yet.")
        };
        let outcome = self.mark_moments(&steps, outcome);
        if outcome.ok && slot.is_none() && !key.turns.is_empty() {
            {
                // The next job next time, then round to the first again
                let mut state = self.state();
                match (turn + 1) % key.ways() {
                    0 => state.turn.remove(&key.id),
                    next => state.turn.insert(key.id.clone(), next),
                };
            }
            self.send_state();
        }
        outcome
    }

    /// Push to talk: the mic is on while the key is held (`down`), muted again when let
    /// go (`up`). A plain tap does nothing, so the mic is never left on by mistake.
    async fn push_to_talk(&self, phone: &str, step: &Action, ptt: Option<&str>) -> Outcome {
        let with = |id: &str| Action {
            id: id.into(),
            fields: step.fields.clone(),
        };
        match ptt {
            Some("down") => {
                let outcome = self.inner.runner.run(&with("unmute"), false).await;
                if outcome.ok {
                    self.state().talking.insert(phone.to_string(), with("mute"));
                }
                outcome
            }
            Some("up") => {
                self.state().talking.remove(phone);
                self.inner.runner.run(&with("mute"), false).await
            }
            _ => Outcome::failed("Hold to talk: the mic is on only while you hold the key."),
        }
    }

    /// Hold a shortcut: its keys are down while the key is held. A plain tap (a watch, or
    /// a phone app from before this key) presses them once.
    async fn hold_shortcut(
        &self,
        phone: &str,
        key: &str,
        keys: &str,
        ptt: Option<&str>,
    ) -> Outcome {
        let runner = &self.inner.runner;
        match ptt {
            // Its shortcut changed while it was held: what was held is let go already
            Some("up") => Outcome::done(""),
            Some("down") => {
                if let Some(before) = self.no_longer_held(phone, key) {
                    runner.hold_keys(&before, false);
                }
                let outcome = runner.hold_keys(keys, true);
                if outcome.ok {
                    let held = (phone.to_string(), key.to_string(), keys.to_string());
                    self.state().holding.push(held);
                }
                outcome
            }
            _ => {
                let outcome = runner.hold_keys(keys, true);
                if outcome.ok {
                    tokio::time::sleep(Duration::from_millis(80)).await;
                    runner.hold_keys(keys, false);
                    return Outcome::done(format!("Pressed {keys}"));
                }
                outcome
            }
        }
    }

    /// The shortcut this phone's key was holding down, which it holds no more.
    fn no_longer_held(&self, phone: &str, key: &str) -> Option<String> {
        let mut state = self.state();
        let at = state
            .holding
            .iter()
            .position(|(by, held, _)| by == phone && held == key)?;
        Some(state.holding.remove(at).2)
    }

    /// An action of [`RUN_BY_THE_HUB`]: as a key, a step, or in a routine.
    async fn run_here(&self, action: &Action) -> Outcome {
        let field = |name: &str| action.field(name).unwrap_or_default().trim().to_string();
        match action.id.as_str() {
            "sign.set" => self.set_desk_sign(&field("sign")),
            NOTES_MARK => self.mark_notes(chrono::Local::now()),
            "message.show" => {
                let words = self.inner.runner.fill_values(&field("text"));
                if words.trim().is_empty() {
                    return Outcome::failed("This key has no words to show");
                }
                self.send(Outgoing::All(json!({"type": "toast", "text": words})));
                Outcome::done(words)
            }
            "deck.open" => self.use_profile(&field("name")),
            "pc.restart" => self.turn_off("restart").await,
            "pc.shutdown" => self.turn_off("shutdown").await,
            "transition.set" => self.transition(&field("name")).await,
            "scene.back" => {
                let before = self
                    .state()
                    .live
                    .as_ref()
                    .map(|live| live.state().scene_before.clone());
                match before {
                    None => Outcome::failed("OBS is closed"),
                    Some(scene) if scene.is_empty() => {
                        Outcome::failed("No scene was on air before this one yet")
                    }
                    Some(scene) => {
                        let back = Action::new("scene", &[("name", &scene)]);
                        self.inner.runner.run(&back, false).await
                    }
                }
            }
            "board.stop" => {
                self.inner.runner.stop_sound_file();
                self.stop_sound().await
            }
            "board.play" => {
                let name = field("sound");
                match self.sound_named(&name) {
                    Some(id) => self.play_sound(&id).await,
                    None => Outcome::failed(format!("{name} isn't on the sound board any more")),
                }
            }
            _ => match self.random_sound(&field("group")) {
                Some(id) => self.play_sound(&id).await,
                None => Outcome::failed("No sounds yet: add some on the Sounds page"),
            },
        }
    }

    /// Restart or shut down in 15 seconds. Every phone and the PC say so, and a second
    /// press of either key, on any of them, stops it.
    async fn turn_off(&self, what: &'static str) -> Outcome {
        let say = |words: &str| self.send(Outgoing::All(json!({"type": "toast", "text": words})));
        let waiting = self.state().turning_off.take();
        if let Some(waiting) = waiting.filter(|task| !task.is_finished()) {
            waiting.abort();
            say("Stopped: the PC stays on");
            return Outcome::done("Stopped: the PC stays on");
        }
        if let Some(busy) = self.inner.runner.busy().await {
            return Outcome::failed(format!("Not now: {busy}"));
        }
        let (hub, wait) = (self.clone(), self.state().shutdown_wait);
        let task = tokio::spawn(async move {
            tokio::time::sleep(wait).await;
            // A stream may have started in those seconds: it asks again
            let outcome = hub.inner.runner.power(what).await;
            if !outcome.ok {
                hub.send(Outgoing::All(
                    json!({"type": "toast", "text": outcome.text}),
                ));
            }
        });
        self.state().turning_off = Some(task.abort_handle());
        let words = match what {
            "restart" => "Restarting in 15 seconds. Press again to stop it.",
            _ => "Shutting down in 15 seconds. Press again to stop it.",
        };
        say(words);
        Outcome::done(words)
    }

    /// Restart and Shut down wait this long instead: for the tests.
    #[doc(hidden)]
    pub fn set_shutdown_wait(&self, wait: Duration) {
        self.state().shutdown_wait = wait;
    }

    /// The board sound with this name, by its id.
    fn sound_named(&self, name: &str) -> Option<String> {
        self.with_sounds(|library| {
            let found = library.sounds.iter().find(|sound| sound.name == name);
            found.map(|sound| sound.id.clone())
        })
        .flatten()
    }

    /// One of the board's sounds at random, from this group (or all of them), and not the
    /// one picked last while there's another.
    fn random_sound(&self, group: &str) -> Option<String> {
        let last = self.state().last_random.clone();
        let mut ids: Vec<String> = self.with_sounds(|library| {
            library
                .sounds
                .iter()
                .filter(|sound| group.is_empty() || sound.group.eq_ignore_ascii_case(group))
                .map(|sound| sound.id.clone())
                .collect()
        })?;
        if ids.len() > 1 {
            ids.retain(|id| *id != last);
        }
        let mut bytes = [0u8; 8];
        getrandom::fill(&mut bytes).ok()?;
        if ids.is_empty() {
            return None;
        }
        let picked = ids.swap_remove(crate::giveaway::pick(u64::from_le_bytes(bytes), ids.len()));
        self.state().last_random = picked.clone();
        Some(picked)
    }

    /// Every desk sign phone shows this sign now, and keeps it after a restart: from a
    /// key, or from a phone's focus timer starting and ending a block.
    /// The Meetings deck's Notes key (final design): the time on a new line in Home's
    /// Notes, ready to type after on the PC. Notes stay on this PC.
    pub fn mark_notes(&self, now: chrono::DateTime<chrono::Local>) -> Outcome {
        let mut settings = self.settings();
        let time = now.format("%H:%M").to_string();
        let mut notes = settings.notes.trim_end().to_string();
        if !notes.is_empty() {
            notes.push('\n');
        }
        notes.push_str(&format!("{time} · "));
        // Home's Notes keeps 2000 characters: the oldest go first
        let extra = notes.chars().count().saturating_sub(2000);
        settings.notes = notes.chars().skip(extra).collect();
        self.change_and_save(settings);
        Outcome::done(format!("Marked {time} in Home's Notes"))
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

    /// The app is closing: Windows would keep a shortcut held down for ever.
    pub fn let_shortcuts_go(&self) {
        let held = std::mem::take(&mut self.state().holding);
        for (_, _, keys) in held {
            self.inner.runner.hold_keys(&keys, false);
        }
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

    /// Mark moment while live goes in After the stream, even when OBS can't add a
    /// chapter to a recording (it isn't recording, or records a kind without
    /// chapters): the mark is the app's own, timed from OBS's live time.
    fn mark_moments(&self, steps: &[Action], outcome: Outcome) -> Outcome {
        self.set_words();
        let marks = steps.iter().filter(|step| step.id == "chapter.add").count();
        if marks == 0 || !self.streaming() || self.state().recap.is_none() {
            return outcome;
        }
        let only_a_mark = steps.len() == 1;
        if !outcome.ok && !only_a_mark {
            return outcome; // the steps stopped: which ran is unclear, so no mark
        }
        for _ in 0..marks {
            self.record(|recap, now| recap.mark(now, "Mark key"));
        }
        if outcome.ok {
            outcome
        } else {
            Outcome::done("Moment marked for Chapters")
        }
    }

    async fn mic_guard(&self, message: &Value) -> Outcome {
        match message["answer"].as_str().unwrap_or_default() {
            "meant_it" => self.meant_it(),
            "quiet" => {
                let cleared = match self.state().live.as_mut() {
                    Some(live) => live.quiet_on_purpose(),
                    None => Vec::new(),
                };
                for alert in cleared {
                    self.send(Outgoing::All(alert_message(&alert)));
                }
                Outcome::done("Mic Guard asks again in 5 minutes")
            }
            "unmute" => self.guard_unmute().await,
            "pause" => self.pause_guard(),
            "resume" => self.resume_guard(),
            "mic_settings" => self.open_mic_settings().await,
            _ => Outcome::failed("The PC app doesn't know that answer yet. Update it."),
        }
    }

    fn meant_it(&self) -> Outcome {
        let cleared = {
            let mut state = self.state();
            match state.live.as_mut() {
                Some(live) => live.meant_it(),
                None => {
                    // OBS is closed: the alert came from Windows' mic
                    let windows = &mut state.windows;
                    windows.guard.meant_it();
                    if std::mem::take(&mut windows.alert) {
                        vec![Alert::Cleared { kind: "mic_guard" }]
                    } else {
                        Vec::new()
                    }
                }
            }
        };
        for alert in cleared {
            self.send(Outgoing::All(alert_message(&alert)));
        }
        Outcome::done("")
    }

    /// A silent mic: open the mic's own settings window in OBS, on the PC, to pick the
    /// right device. Nothing on the stream changes.
    async fn open_mic_settings(&self) -> Outcome {
        let mic = {
            let state = self.state();
            state.live.as_ref().map(|live| live.state().mic.clone())
        };
        match mic {
            None => Outcome::failed("OBS is closed"),
            Some(None) => Outcome::failed("OBS has no mic set up"),
            Some(Some(mic)) => match self
                .inner
                .runner
                .call_obs("OpenInputPropertiesDialog", json!({"inputName": mic}))
                .await
            {
                Ok(_) => Outcome::done("The mic's settings are open in OBS, on your PC"),
                Err(error) => Outcome::failed(error.to_string()),
            },
        }
    }

    /// Unmute from the warning. Done only once OBS (or Windows) says the mic is on.
    async fn guard_unmute(&self) -> Outcome {
        let mic = {
            let state = self.state();
            state.live.as_ref().map(|live| live.state().mic.clone())
        };
        match mic {
            Some(Some(mic)) => {
                let outcome = self
                    .inner
                    .runner
                    .run(&Action::new("unmute", &[("source", &mic)]), false)
                    .await;
                if !outcome.ok {
                    return outcome;
                }
                self.settled(|live| !live.state().mic_muted).await;
                let still = self
                    .state()
                    .live
                    .as_ref()
                    .is_some_and(|live| live.state().mic_muted);
                if still {
                    Outcome::failed("Didn't work: OBS still has your mic muted")
                } else {
                    Outcome::done("Unmuted")
                }
            }
            Some(None) => Outcome::failed("OBS has no mic to unmute"),
            // OBS is closed: Windows' own mute
            None => {
                self.inner
                    .runner
                    .run(&Action::new("mic.all.unmute", &[]), false)
                    .await
            }
        }
    }

    /// Mic Guard says nothing for 10 minutes, then turns back on by itself.
    pub fn pause_guard(&self) -> Outcome {
        let cleared = {
            let mut state = self.state();
            state.guard_paused_until = Some(unix_now() + GUARD_PAUSE_SECONDS);
            let mut cleared = match state.live.as_mut() {
                Some(live) => live.pause_guard(GUARD_PAUSE_SECONDS as f64),
                None => Vec::new(),
            };
            let windows = &mut state.windows;
            windows.pause_for = Some(GUARD_PAUSE_SECONDS as f64);
            windows.guard.reset();
            if std::mem::take(&mut windows.alert) {
                cleared.push(Alert::Cleared { kind: "mic_guard" });
            }
            cleared
        };
        for alert in cleared {
            self.send(Outgoing::All(alert_message(&alert)));
        }
        self.send_state();
        Outcome::done("Mic Guard paused for 10 minutes")
    }

    /// Mic Guard back on now.
    pub fn resume_guard(&self) -> Outcome {
        {
            let mut state = self.state();
            state.guard_paused_until = None;
            if let Some(live) = state.live.as_mut() {
                live.resume_guard();
            }
            state.windows.pause_for = None;
            state.windows.guard.resume();
        }
        self.send_state();
        Outcome::done("Mic Guard is on")
    }

    /// Seconds Mic Guard stays paused, if it is.
    pub fn guard_paused_left(&self) -> Option<u64> {
        paused_left(&self.state())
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

    /// A new show plan, from a phone or the PC's Settings: kept in the deck file.
    pub fn set_plan(&self, plan: Vec<crate::plan::Part>) -> Outcome {
        let mut settings = self.settings();
        if settings.plan == plan {
            return Outcome::done("Plan saved");
        }
        settings.plan = plan;
        self.change_and_save(settings);
        Outcome::done("Plan saved")
    }

    /// Start the show plan from its first part.
    pub async fn plan_start(&self) -> Outcome {
        self.state().show.run = None;
        self.plan_next().await
    }

    /// The plan's next part (or its first, when it isn't running), with its scene on
    /// air. After the last part the plan stops.
    /// Start a giveaway with Streaming › Giveaway's keyword, time limit and sites
    /// (plan 7.8). One at a time: an open one is kept.
    pub fn start_giveaway(&self) -> Outcome {
        let settings = self.settings();
        if let Some(off) = giveaway_off(&settings) {
            return Outcome::failed(off);
        }
        if self.state().giveaway.as_ref().is_some_and(|g| g.open()) {
            return Outcome::failed("A giveaway is already open: end it first");
        }
        let platforms = giveaway_platforms(&settings);
        let giveaway = crate::giveaway::Giveaway::start(
            &settings.giveaway_keyword,
            settings.giveaway_minutes,
            &platforms,
            unix_now() as i64,
        );
        let words = format!("Giveaway open: type {} in chat to enter", giveaway.keyword);
        self.set_giveaway(giveaway, true);
        Outcome::done(words)
    }

    /// Turn the wheel (plan 7.8): an even pick from the computer's random source, never
    /// someone drawn before or on the Never pick list. With Who wins set to First name
    /// picked, that name wins; with Last one left, it's out, and the last one left wins.
    pub fn draw_winner(&self) -> Outcome {
        let settings = self.settings();
        if let Some(off) = giveaway_off(&settings) {
            return Outcome::failed(off);
        }
        let never = never_pick(&settings);
        let Some(mut giveaway) = self.state().giveaway.clone() else {
            return Outcome::failed("Start a giveaway first: Streaming › Giveaway");
        };
        if giveaway.entries.is_empty() {
            return Outcome::failed("No one has entered yet");
        }
        if giveaway.drawable(&never).next().is_none() {
            return Outcome::failed("Everyone who entered has been drawn");
        }
        let now = unix_now() as i64;
        if giveaway.spinning(settings.giveaway_spin, now) {
            return Outcome::failed("The wheel is still spinning");
        }
        let was_open = giveaway.open();
        match giveaway.spin(&never, &settings.giveaway_mode, now) {
            Some(turn) => {
                let words = match &turn {
                    crate::giveaway::Turn::Won(winner) => {
                        format!("Winner: {} ({})", winner.name, site_name(&winner.platform))
                    }
                    crate::giveaway::Turn::Out(out, 1) => {
                        format!("{} is out. 1 name left", out.name)
                    }
                    crate::giveaway::Turn::Out(out, left) => {
                        format!("{} is out. {left} names left", out.name)
                    }
                    crate::giveaway::Turn::OutAndWon(out, winner) => format!(
                        "{} is out. Winner: {} ({})",
                        out.name,
                        winner.name,
                        site_name(&winner.platform)
                    ),
                };
                let reach = was_open != giveaway.open();
                self.set_giveaway(giveaway, reach);
                Outcome::done(words)
            }
            None => Outcome::failed("Everyone who entered has been drawn"),
        }
    }

    /// Whether another spin can go now: a giveaway with someone left to land on, and
    /// the wheel stopped. For Spin to the end, which stops once someone wins.
    pub fn can_spin(&self) -> bool {
        let settings = self.settings();
        let never = never_pick(&settings);
        let state = self.state();
        state.giveaway.as_ref().is_some_and(|giveaway| {
            !giveaway.spinning(settings.giveaway_spin, unix_now() as i64)
                && giveaway.still_in(&never).next().is_some()
        })
    }

    /// Close the giveaway's entries (plan 7.8). Its winners stay.
    pub fn end_giveaway(&self) -> Outcome {
        let Some(mut giveaway) = self.state().giveaway.clone().filter(|g| g.open()) else {
            return Outcome::failed("No giveaway is open");
        };
        giveaway.end(unix_now() as i64);
        let count = giveaway.entries.len();
        self.set_giveaway(giveaway, true);
        Outcome::done(match count {
            1 => "Giveaway ended with 1 entry".to_string(),
            n => format!("Giveaway ended with {n} entries"),
        })
    }

    /// Take a name out of the open giveaway by hand.
    pub fn remove_entry(&self, name: &str, platform: &str) -> bool {
        let Some(mut giveaway) = self.state().giveaway.clone() else {
            return false;
        };
        if !giveaway.remove(name, platform) {
            return false;
        }
        self.set_giveaway(giveaway, false);
        true
    }

    /// The giveaway open now or ended last.
    pub fn giveaway(&self) -> Option<crate::giveaway::Giveaway> {
        self.state().giveaway.clone()
    }

    /// A giveaway kept on this PC that was open when the app last quit (plan 7.8): it
    /// carries on taking entries.
    pub fn resume_giveaway(&self, giveaway: crate::giveaway::Giveaway) {
        let open = giveaway.open();
        self.state().giveaway = Some(giveaway);
        if open {
            let deck = deck_message(&self.state());
            self.send(Outgoing::All(deck));
        }
        self.send_state();
    }

    /// Keep a changed giveaway, tell the app, and the phones. `reach` also sends the deck
    /// again: whether phones pass chat on changes when one opens or ends.
    fn set_giveaway(&self, giveaway: crate::giveaway::Giveaway, reach: bool) {
        self.state().giveaway = Some(giveaway.clone());
        self.send(Outgoing::Giveaway(Box::new(giveaway)));
        if reach {
            let deck = deck_message(&self.state());
            self.send(Outgoing::All(deck));
        }
        self.send_state();
    }

    /// A phone's chat lines, for the open giveaway (plan 7.8).
    fn hear_giveaway(&self, message: &Value) {
        let settings = self.settings();
        if giveaway_off(&settings).is_some() {
            return;
        }
        let never = never_pick(&settings);
        let now = unix_now() as i64;
        let changed = {
            let mut state = self.state();
            let Some(giveaway) = state.giveaway.as_mut().filter(|g| g.open()) else {
                return;
            };
            let mut changed = false;
            for line in message["lines"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(crate::chat::Line::read)
            {
                changed |= giveaway.hear(&line, &never, now);
            }
            changed.then(|| giveaway.clone())
        };
        if let Some(giveaway) = changed {
            self.send(Outgoing::Giveaway(Box::new(giveaway)));
            self.send_state();
        }
    }

    pub async fn plan_next(&self) -> Outcome {
        if !crate::modules::shows(&self.settings(), "plan") {
            return Outcome::failed("Show plan is off: turn it on in Settings › Modules");
        }
        let plan = self.settings().plan;
        if plan.is_empty() {
            return Outcome::failed("Make a show plan first: Streaming › Show plan");
        }
        let next = self
            .state()
            .show
            .run
            .as_ref()
            .map_or(0, |run| run.index + 1);
        let Some(part) = plan.get(next).cloned() else {
            self.state().show.run = None;
            self.send_state();
            return Outcome::done("The show plan is done");
        };
        self.state().show.run = Some(crate::plan::Run {
            index: next,
            since: Instant::now(),
        });
        let mut outcome = Outcome::done(format!("Now: {}", part.name));
        if !part.scene.is_empty() {
            let known = self
                .state()
                .live
                .as_ref()
                .map(|live| live.state().scenes.contains(&part.scene));
            let switched = match known {
                None => Outcome::failed("OBS is closed, so the scene stays as it is"),
                Some(false) => Outcome::failed(format!("{} isn't in OBS any more", part.scene)),
                Some(true) => {
                    let action = Action::new("scene", &[("name", &part.scene)]);
                    self.inner.runner.run(&action, false).await
                }
            };
            if !switched.ok {
                outcome = Outcome::failed(format!("Now: {}. {}", part.name, switched.text));
            }
        }
        self.send_state();
        self.keep_ticking();
        outcome
    }

    /// Stop the show plan's clock.
    pub fn plan_stop(&self) -> Outcome {
        self.state().show.run = None;
        self.send_state();
        Outcome::done("Plan stopped")
    }

    /// A break: puts the break scene on air and counts down; the next press (or the
    /// phone's Back) brings back the scene that was on air. `start` is the key's minutes
    /// and scene; without it (the phone's Back) a break only ends.
    async fn break_toggle(&self, key: &str, start: Option<(u32, Option<&str>)>) -> Outcome {
        let running = self.state().show.brb.clone();
        if let Some(brb) = running {
            let action = Action::new("scene", &[("name", &brb.back_to)]);
            let outcome = self.inner.runner.run(&action, false).await;
            if outcome.ok {
                self.state().show.brb = None;
                self.send_state();
                return Outcome::done(format!("Back to {}", brb.back_to));
            }
            return outcome;
        }
        let Some((minutes, scene)) = start else {
            return Outcome::failed("No break is running");
        };
        let (on_air, scene) = {
            let state = self.state();
            let Some(live) = state.live.as_ref() else {
                return Outcome::failed("OBS is closed");
            };
            let live = live.state();
            let scene = match scene {
                Some(name) if live.scenes.iter().any(|s| s == name) => name.to_string(),
                Some(name) => return Outcome::failed(format!("{name} isn't in OBS any more")),
                None => match crate::plan::break_scene(&live.scenes) {
                    Some(name) => name.clone(),
                    None => {
                        return Outcome::failed(
                            "Add a scene named BRB in OBS, or pick the break scene on the key",
                        )
                    }
                },
            };
            (live.scene.clone(), scene)
        };
        if on_air == scene {
            return Outcome::failed(format!("{scene} is already on air"));
        }
        let minutes = minutes.clamp(1, crate::actions::MAX_BREAK_MINUTES);
        let outcome = self
            .inner
            .runner
            .run(&Action::new("scene", &[("name", &scene)]), false)
            .await;
        if !outcome.ok {
            return outcome;
        }
        self.state().show.brb = Some(crate::plan::Break {
            key: key.to_string(),
            until: Instant::now() + Duration::from_secs(minutes as u64 * 60),
            back_to: on_air,
        });
        self.send_state();
        self.keep_ticking();
        Outcome::done(format!("Break: {minutes} min"))
    }

    /// A tap (or a reset) of a counter, stopwatch or countdown key.
    fn key_clock(&self, key: &str, kind: &str, reset: bool) -> Outcome {
        let said = {
            let mut state = self.state();
            let clock = state.show.clocks.entry(key.to_string()).or_default();
            if reset {
                *clock = crate::plan::KeyClock::default();
                "Back to 0".to_string()
            } else {
                clock.tap(kind, Instant::now())
            }
        };
        self.send_state();
        self.keep_ticking();
        Outcome::done(said)
    }

    /// A countdown key started for a length picked from its list: only a listed length,
    /// only a countdown key on the deck.
    fn timer_pick(&self, message: &Value) -> Outcome {
        let key = message["key"].as_str().unwrap_or_default();
        let minutes = message["minutes"]
            .as_u64()
            .and_then(|m| u32::try_from(m).ok())
            .filter(|m| crate::plan::TIMER_LENGTHS.contains(m));
        let Some(minutes) = minutes else {
            return Outcome::failed("Pick a length from the list");
        };
        let is_timer = {
            let state = self.state();
            all_keys(state.settings.profile()).iter().any(|each| {
                each.id == key && matches!(each.steps(), [step] if step.id == "countdown")
            })
        };
        if !is_timer {
            return Outcome::failed("That key isn't a timer any more");
        }
        {
            let mut state = self.state();
            let clock = state.show.clocks.entry(key.to_string()).or_default();
            *clock = crate::plan::KeyClock {
                since: Some(Instant::now()),
                picked: Some(minutes),
                ..crate::plan::KeyClock::default()
            };
        }
        self.send_state();
        self.keep_ticking();
        Outcome::done(format!("Timer: {minutes} min"))
    }

    /// While the show counts, everyone hears the state once a second, so keys' words
    /// ("Intro: 4:12 left") stay true. Stops by itself once nothing counts.
    fn keep_ticking(&self) {
        {
            let mut state = self.state();
            if state.ticking || !state.show.ticking() {
                return;
            }
            state.ticking = true;
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            self.state().ticking = false;
            return;
        };
        let hub = Arc::downgrade(&self.inner);
        runtime.spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(1)).await;
                let Some(inner) = hub.upgrade() else { return };
                let hub = Hub { inner };
                let still = {
                    let mut state = hub.state();
                    let still = state.show.ticking();
                    state.ticking = still;
                    still
                };
                hub.send_state();
                if !still {
                    return;
                }
            }
        });
    }

    /// Whether the deck on the phones has a key showing how busy the PC is.
    fn deck_shows_load(&self) -> bool {
        all_keys(self.settings().profile()).iter().any(|key| {
            key.steps()
                .iter()
                .any(|step| step.id.starts_with("number.pc."))
        })
    }

    /// Clips saved this stream, from the stream's recap: only while OBS says it's live.
    fn add_clips(&self, numbers: &mut Value) {
        if numbers.get("liveFor").is_none() {
            return;
        }
        if let Some(recap) = self.state().recap.as_ref() {
            numbers["clips"] = json!(recap.clips.len());
        }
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

    /// The Mic button on the phone's bar: mute or unmute the mic Mic Guard watches.
    async fn mic(&self) -> Outcome {
        let mic = {
            let state = self.state();
            let Some(live) = state.live.as_ref() else {
                return Outcome::failed("OBS is closed");
            };
            live.state().mic.clone()
        };
        let Some(mic) = mic else {
            return Outcome::failed("No mic found in OBS");
        };
        let action = Action::new("mute.toggle", &[("source", &mic)]);
        self.inner.runner.run(&action, false).await
    }

    /// The check's mic test (flow review item 44): listen to OBS's mic level for
    /// [`precheck::MIC_TEST_SECONDS`] while the person says a few words, then say how it
    /// sounded. Only levels are read, nothing is recorded.
    pub async fn mic_test(&self) -> Outcome {
        if let Err(stopped) = self.start_mic_test() {
            return stopped;
        }
        tokio::time::sleep(Duration::from_secs(precheck::MIC_TEST_SECONDS)).await;
        self.finish_mic_test()
    }

    /// The mic test's start: `Err` says why it can't run now.
    pub fn start_mic_test(&self) -> Result<(), Outcome> {
        {
            let mut state = self.state();
            if state.mic_testing {
                return Err(Outcome::failed("Already testing your mic"));
            }
            let Some(live) = state.live.as_mut() else {
                return Err(Outcome::failed("OBS is closed"));
            };
            match (&live.state().mic, live.state().mic_muted) {
                (None, _) => return Err(Outcome::failed("OBS has no mic set up")),
                (Some(_), true) => {
                    return Err(Outcome::failed("Your mic is muted. Unmute it first."))
                }
                (Some(_), false) => live.listen(),
            }
            state.mic_testing = true;
        }
        self.send(Outgoing::Meters(true));
        Ok(())
    }

    /// The mic test's end: what it heard, in plain words.
    pub fn finish_mic_test(&self) -> Outcome {
        let heard = {
            let mut state = self.state();
            state.mic_testing = false;
            state.live.as_mut().map(Live::heard)
        };
        self.send(Outgoing::Meters(false));
        let Some(heard) = heard else {
            return Outcome::failed("OBS closed during the test");
        };
        match precheck::mic_test_result(&heard) {
            (true, words) => Outcome::done(words),
            (false, words) => Outcome::failed(words),
        }
    }

    /// One tap from the check: put one problem right, then say what's left. `safe`: Fix
    /// the safe ones, every fix in [`SAFE_FIXES`] the check asks for, all at once.
    async fn fix(&self, what: &str) -> Outcome {
        if self.state().live.is_none() {
            return Outcome::failed("OBS is closed");
        }
        let mut outcome = if what == "safe" {
            let wanted: Vec<&'static str> = precheck::problems(&self.check(false))
                .iter()
                .map(|check| check.fix)
                .filter(|fix| SAFE_FIXES.contains(fix))
                .collect();
            let want = |fix: &str| wanted.contains(&fix);
            let (unmute, replay, guard) = tokio::join!(
                self.fix_one_if(want("unmute"), "unmute"),
                self.fix_one_if(want("replay"), "replay"),
                self.fix_one_if(want("micguard"), "micguard"),
            );
            let done: Vec<Outcome> = [unmute, replay, guard].into_iter().flatten().collect();
            let fixed = done.iter().filter(|o| o.ok).count();
            match done.iter().find(|o| !o.ok) {
                _ if done.is_empty() => Outcome::failed("Nothing here can be fixed from the phone"),
                None => Outcome::done(format!("Fixed {fixed} of {}", done.len())),
                Some(failed) => {
                    Outcome::failed(format!("Fixed {fixed} of {}. {}", done.len(), failed.text))
                }
            }
        } else {
            self.fix_one(what).await
        };
        let left = precheck::problems(&self.check(false));
        outcome.check = Some(left.iter().map(Check::to_json).collect());
        outcome
    }

    async fn fix_one_if(&self, wanted: bool, what: &str) -> Option<Outcome> {
        if wanted {
            Some(self.fix_one(what).await)
        } else {
            None
        }
    }

    /// Put one problem right, waiting for OBS to confirm it.
    async fn fix_one(&self, what: &str) -> Outcome {
        let mic = self
            .state()
            .live
            .as_ref()
            .and_then(|live| live.state().mic.clone());
        match (what, mic) {
            ("unmute", Some(mic)) => {
                let action = Action::new("unmute", &[("source", &mic)]);
                let outcome = self.inner.runner.run(&action, false).await;
                self.settled(|live| !live.state().mic_muted).await;
                outcome
            }
            ("replay", _) => {
                let outcome = match self
                    .inner
                    .runner
                    .call_obs("StartReplayBuffer", Value::Null)
                    .await
                {
                    Ok(_) => Outcome::done("Replay buffer on"),
                    Err(_) => Outcome::failed("OBS couldn't start the replay buffer"),
                };
                self.settled(|live| live.state().replay == Some(true)).await;
                outcome
            }
            ("micguard", _) => {
                let mut settings = self.settings();
                if !settings.mic_guard.on {
                    settings.mic_guard.on = true;
                    self.change_and_save(settings);
                }
                self.resume_guard()
            }
            _ => Outcome::failed("That can't be fixed from here"),
        }
    }

    /// Wait a moment for OBS's own report of a change: it can follow the answer.
    async fn settled(&self, done: impl Fn(&Live) -> bool) {
        let deadline = Instant::now() + Duration::from_millis(500);
        loop {
            let finished = self.state().live.as_ref().is_none_or(&done);
            if finished || Instant::now() >= deadline {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// The phone's Levels: the mic's or desktop audio's volume (0 to 100, where OBS's
    /// fader sits) or its mute. Only those two: the phone never names a source.
    /// A light bar key dragged or its button pressed: the light sets it, then the lights
    /// are read again so the bar shows what they say.
    async fn light_level(&self, key: &Key, message: &Value) -> Outcome {
        let Some((app, room, warmth)) = light_bar(key) else {
            return Outcome::failed("That key isn't a light bar any more");
        };
        let which = if warmth { "warmth" } else { "level" };
        let outcome = if let Value::Bool(mute) = message["mute"] {
            self.inner
                .runner
                .set_light(app, &room, which, None, Some(!mute))
                .await
        } else {
            match message["volume"].as_u64().filter(|v| *v <= 100) {
                Some(value) => {
                    self.inner
                        .runner
                        .set_light(app, &room, which, Some(value as u8), None)
                        .await
                }
                None => Outcome::failed("The PC couldn't read that. Try again."),
            }
        };
        let lights = self.inner.runner.lights().await;
        self.set_lights(lights);
        if outcome.ok {
            Outcome::done("")
        } else {
            outcome
        }
    }

    /// An up and down bar moved: press its down or up shortcut once a step.
    async fn step_bar(&self, id: &str, step: &Action, message: &Value) -> Outcome {
        // − and + on a phone: one step, with no place to track
        let one = message["step"]
            .as_i64()
            .filter(|step| *step == 1 || *step == -1);
        let now = message["volume"].as_u64().filter(|v| *v <= 100);
        let steps = if let Some(one) = one {
            one as i32
        } else if let Some(now) = now {
            let mut places = self
                .inner
                .steps
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let was = match places.get(id) {
                Some((place, when)) if when.elapsed() < STEPS_SETTLE => *place,
                _ => STEPS_REST,
            };
            let (steps, place) = steps_between(was, now as u8);
            places.insert(id.to_string(), (place, std::time::Instant::now()));
            steps
        } else {
            return Outcome::done("");
        };
        if steps == 0 {
            return Outcome::done("");
        }
        let field = if steps > 0 { "up" } else { "down" };
        let keys = step.field(field).unwrap_or_default().to_string();
        if keys.is_empty() {
            return Outcome::failed("This bar has no shortcut for that way yet");
        }
        let press = Action::new("hotkey", &[("keys", keys.as_str())]);
        for _ in 0..steps.abs() {
            let outcome = self.inner.runner.run(&press, false).await;
            if !outcome.ok {
                return outcome;
            }
        }
        Outcome::done("")
    }

    async fn level(&self, message: &Value) -> Outcome {
        let light = message["key"].as_str().and_then(|id| {
            let state = self.state();
            all_keys(state.settings.profile())
                .into_iter()
                .find(|key| key.id == id && light_bar(key).is_some())
                .cloned()
        });
        if let Some(key) = light {
            return self.light_level(&key, message).await;
        }
        // The sound board's level, from a phone's Sounds bar
        if message["which"] == "sounds" {
            let Some(level) = message["volume"].as_u64().filter(|v| *v <= 100) else {
                return Outcome::done("");
            };
            return match self.change_sounds(|library| library.set_master(level as f64)) {
                Some(Ok(())) => Outcome::done(""),
                Some(Err(error)) => Outcome::failed(error),
                None => Outcome::failed("The sound board isn't open"),
            };
        }
        let stepper = message["key"].as_str().and_then(|id| {
            let state = self.state();
            all_keys(state.settings.profile())
                .into_iter()
                .find_map(|key| match key.steps() {
                    [step] if key.id == id && step.id == STEPS_BAR => {
                        Some((key.id.clone(), step.clone()))
                    }
                    _ => None,
                })
        });
        if let Some((id, step)) = stepper {
            return self.step_bar(&id, &step, message).await;
        }
        let transition = message["key"].as_str().is_some_and(|id| {
            let state = self.state();
            all_keys(state.settings.profile()).into_iter().any(|key| {
                key.id == id && matches!(key.steps(), [step] if step.id == TRANSITION_BAR)
            })
        });
        if transition {
            // Mute means nothing for a length: only a place on the bar
            let Some(level) = message["volume"].as_u64().filter(|v| *v <= 100) else {
                return Outcome::done("");
            };
            if self.state().live.is_none() {
                return Outcome::failed("OBS is closed");
            }
            let request = json!({"transitionDuration": transition_ms(level as u8)});
            return match self
                .inner
                .runner
                .call_obs("SetCurrentSceneTransitionDuration", request)
                .await
            {
                Ok(_) => Outcome::done(""), // the key shows what OBS confirms, from its event
                Err(_) => Outcome::failed("OBS didn't change the transition length"),
            };
        }
        // A PC slider key (plan 9.13): Windows' volume or one program's, never OBS
        let pc = message["key"].as_str().and_then(|id| {
            let state = self.state();
            all_keys(state.settings.profile())
                .into_iter()
                .find(|key| key.id == id)
                .and_then(pc_slider)
        });
        if let Some(program) = pc {
            return self.pc_level(&program, message).await;
        }
        let name = {
            let state = self.state();
            let Some(live) = state.live.as_ref() else {
                return Outcome::failed("OBS is closed");
            };
            match (message["which"].as_str(), message["key"].as_str()) {
                (Some("mic"), _) => live.state().mic.clone(),
                (Some("desktop"), _) => live.state().desktop.clone(),
                // A slider key: only the sound that key names, never one the phone picks
                (_, Some(id)) => all_keys(state.settings.profile())
                    .into_iter()
                    .find(|key| key.id == id)
                    .and_then(slider_source),
                _ => None,
            }
        };
        let Some(name) = name else {
            return Outcome::failed("That sound isn't in OBS any more");
        };
        if let Some(mute) = message["mute"].as_bool() {
            let action = Action::new(if mute { "mute" } else { "unmute" }, &[("source", &name)]);
            return self.inner.runner.run(&action, false).await;
        }
        let volume = match &message["volume"] {
            Value::Number(volume) => volume.as_u64().filter(|v| *v <= 100),
            _ => None,
        };
        let Some(volume) = volume else {
            return Outcome::failed("The PC couldn't read that. Try again.");
        };
        let request = json!({"inputName": name, "inputVolumeDb": fader_db(volume as u8)});
        match self.inner.runner.call_obs("SetInputVolume", request).await {
            Ok(_) => Outcome::done(""), // the slider shows what OBS confirms, from its event
            Err(_) => Outcome::failed(format!("OBS didn't change {name}")),
        }
    }
}

impl Hub {
    /// A PC slider key moved or muted on the phone: Windows sets it, and the key shows
    /// what Windows read back, never what was asked.
    async fn pc_level(&self, program: &str, message: &Value) -> Outcome {
        let change = match (&message["mute"], &message["volume"]) {
            (Value::Bool(_), _) => "mute".to_string(),
            (_, Value::Number(volume)) => match volume.as_u64().filter(|v| *v <= 100) {
                Some(volume) => format!("set:{volume}"),
                None => return Outcome::failed("The PC couldn't read that. Try again."),
            },
            _ => return Outcome::failed("The PC couldn't read that. Try again."),
        };
        // Mute is a switch on Windows' side: flip it only when the phone asks for the
        // other state than the one Windows has
        if let Value::Bool(want) = message["mute"] {
            let now = self.state().pc_volumes.get(program).map(|level| level.1);
            if now == Some(want) {
                return Outcome::done("");
            }
        }
        let named = if program.is_empty() {
            "The PC"
        } else if program == crate::runner::FRONT_PROGRAM {
            "The program in front"
        } else {
            program
        };
        match self.inner.runner.pc_volume(program, &change).await {
            Ok(Some(level)) => {
                let mut read = self.state().pc_volumes.clone();
                read.insert(program.to_string(), level);
                self.set_pc_volumes(read);
                Outcome::done("")
            }
            Ok(None) if program.is_empty() => Outcome::failed("No speakers on this PC"),
            Ok(None) => Outcome::failed(format!("{named} isn't playing sound")),
            Err(error) => Outcome::failed(error),
        }
    }
}

fn alert_message(alert: &Alert) -> Value {
    match alert {
        Alert::Raised { kind, text } => json!({"type": "alert", "kind": kind, "text": text}),
        Alert::Cleared { kind } => json!({"type": "alert_clear", "kind": kind}),
    }
}

fn state_message(state: &State, runner: &Runner) -> Value {
    let body = match &state.live {
        Some(live) => live.state().to_json(),
        None => json!({"obs": "closed", "text": state.obs_problem}),
    };
    let mut message = json!({"type": "state"});
    if let (Value::Object(message), Value::Object(body)) = (&mut message, body) {
        message.extend(body);
    }
    // Another streaming app live counts as live (plan 6.69); its start time isn't known
    if !state.other_live.is_empty() {
        message["otherLive"] = json!(state.other_live);
        message["liveAny"] = json!(true);
    }
    message["canUndo"] = json!(runner.can_undo());
    // A call program open on the PC (final design, "Tablet: Meetings"): its name and
    // when it opened
    if let Some(app) = &state.windows.call {
        message["call"] = json!({"app": app, "since": state.windows.call_since});
    }
    // The next call on the calendar: its title and start; hidden without one
    if let Some((title, at)) = &state.windows.next_call {
        message["nextCall"] = json!({"title": title, "at": at});
    }
    // The mode on now (final design): the status bar's words, and a banner on a change
    if state.mode.4 > 0 {
        let (name, why, before, before_id, serial) = &state.mode;
        message["mode"] = json!({
            "name": name,
            "why": why,
            "before": before,
            "beforeId": before_id,
            "serial": serial,
            "offer": state.mode_offer,
        });
    }
    // Older phones read "second"; newer ones which way each key's next tap goes
    message["second"] = json!(state.turn.keys().collect::<Vec<_>>());
    message["turns"] = json!(state.turn);
    message["profile"] = json!(state.settings.profile().name);
    message["usesObs"] = json!(state.settings.use_obs);
    message["soundTest"] = json!(state.sound_test);
    if paused_left(state).is_some() {
        message["guardPausedUntil"] = json!(state.guard_paused_until);
    }
    // The board's sound, while OBS says it's playing
    if let (Some((id, name)), Some(live)) = (&state.now_playing, &state.live) {
        if live.state().board_playing {
            message["nowPlaying"] = json!({"id": id, "name": name});
        }
    }
    // So the phone can run the live clock on the PC's time
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    message["now"] = json!(now);
    // A newer version (final design, phone's What's new): its number and three changes
    if let Some((version, changes)) = &state.update {
        message["update"] = json!({"version": version, "changes": changes});
    }
    // The giveaway for phones (plan 7.8): the count and the winner, never the names
    if crate::modules::shows(&state.settings, "giveaway") {
        if let Some(giveaway) = &state.giveaway {
            let never = never_pick(&state.settings);
            message["giveaway"] =
                giveaway.phone_json(&never, &state.settings.giveaway_mode, now as i64);
        }
    }
    show_words(state, &mut message);
    message
}

/// The show's clocks: the plan's part ("planRun", with ms since it began, so a phone
/// counts on its own clock), a break, and what each plan or break key says ("keyWords").
fn show_words(state: &State, message: &mut Value) {
    let now = Instant::now();
    let show = &state.show;
    if let Some(run) = &show.run {
        message["planRun"] = json!({
            "index": run.index,
            "for": now.saturating_duration_since(run.since).as_millis() as u64,
        });
    }
    if let Some(brb) = &show.brb {
        message["breakFrom"] = json!(brb.back_to);
        message["breakLeft"] = json!(brb.until.saturating_duration_since(now).as_millis() as u64);
    }
    let mut words = Map::new();
    let profile = state.settings.profile();
    for key in all_keys(profile) {
        let [step] = key.steps() else { continue };
        // Its app isn't open: the key says so and is dimmed, never pressed into nothing
        if let Some(app) = app_closed(&step.id, &state.windows.running) {
            words.insert(
                key.id.clone(),
                json!({"text": format!("Open {app}"), "tone": "off"}),
            );
            continue;
        }
        // Its app isn't set up yet: said before anyone presses it
        if let Some(app) = needs_setting_up(&step.id, &state.settings) {
            words.insert(key.id.clone(), json!({"text": app, "tone": ""}));
            continue;
        }
        let live = state.live.as_ref().map(|live| live.state());
        let said = match step.id.as_str() {
            "clock.now" => Some((crate::times::of(&chrono::Local::now()), "")),
            "value.random" => state
                .words
                .get(&crate::runner::random_name(step))
                .map(|picked| (picked.clone(), "on")),
            "replay.toggle" => live.map(|live| match live.replay {
                Some(true) => ("On".to_string(), "on"),
                Some(false) => ("Off".to_string(), ""),
                None => ("Set it up in OBS".to_string(), ""),
            }),
            "scene.back" => live
                .filter(|live| !live.scene_before.is_empty())
                .map(|live| (live.scene_before.clone(), "")),
            "transition.set" => live
                .filter(|live| step.field("name") == Some(live.transition.as_str()))
                .map(|_| ("In use".to_string(), "on")),
            "deck.open" => (step.field("name") == Some(profile.name.as_str()))
                .then(|| ("On now".to_string(), "on")),
            "board.play" => state
                .now_playing
                .as_ref()
                .filter(|(_, name)| {
                    step.field("sound") == Some(name.as_str())
                        && live.is_some_and(|live| live.board_playing)
                })
                .map(|_| ("Playing".to_string(), "on")),
            "plan.next" => Some(crate::plan::plan_key_words(
                &state.settings.plan,
                show.run.as_ref(),
                now,
            )),
            "break.timer" => show
                .brb
                .as_ref()
                .map(|brb| crate::plan::break_key_words(brb, now)),
            kind if crate::plan::CLOCK_KEYS.contains(&kind) => {
                let minutes = step
                    .field("minutes")
                    .and_then(|m| m.parse().ok())
                    .unwrap_or(5);
                let clock = show.clocks.get(&key.id).cloned().unwrap_or_default();
                let (text, tone) = clock.words(kind, minutes, now);
                // A running countdown also sends how much is left, for its bar
                match clock
                    .share_left(minutes, now)
                    .filter(|_| kind == "countdown")
                {
                    Some(share) => {
                        words.insert(
                            key.id.clone(),
                            json!({"text": text, "tone": tone, "timeLeft": share}),
                        );
                        None
                    }
                    None => Some((text, tone)),
                }
            }
            NOW_PLAYING => Some(song_words(state.song.as_ref())),
            // A program, file or folder that's gone: Not found, never a silent key
            "app" | "file" | "folder" if path_gone(step.field("path").unwrap_or_default()) => {
                Some(("Not found".to_string(), "off"))
            }
            "words.show" => {
                let name = step.field("name").unwrap_or_default().trim().to_lowercase();
                Some(match state.words.get(&name) {
                    Some(text) => (text.clone(), "on"),
                    None => ("Not set yet".to_string(), ""),
                })
            }
            kind if LIGHT_BARS.contains(&kind) => {
                let (app, room, warmth) = light_bar(key).unwrap_or(("", String::new(), false));
                match light_for(&state.lights, app, &room) {
                    Some(light) => {
                        let level = if warmth {
                            light.warmth
                        } else {
                            Some(light.level)
                        };
                        match level {
                            Some(level) => {
                                let text = if !light.on {
                                    "Off".to_string()
                                } else if warmth {
                                    match level {
                                        0..=33 => "Warm",
                                        34..=66 => "Neutral",
                                        _ => "Cool",
                                    }
                                    .to_string()
                                } else {
                                    format!("{level}%")
                                };
                                words.insert(
                                    key.id.clone(),
                                    json!({"text": text, "tone": if light.on { "" } else { "over" }, "level": level, "muted": !light.on}),
                                );
                                None
                            }
                            // A light without white tones: a dash, as the design says
                            None => Some(("—".to_string(), "")),
                        }
                    }
                    // No light of that app at all: it isn't set up yet (final design's
                    // Everyday deck: "the Lamp bar becomes Set up a light")
                    None if !state.settings.connections.contains_key(app) => {
                        Some(("Set up a light".to_string(), ""))
                    }
                    None => Some(("No answer".to_string(), "")),
                }
            }
            // Nothing to read: a dash in the middle of the bar
            STEPS_BAR => {
                words.insert(
                    key.id.clone(),
                    json!({"text": "—", "tone": "", "level": STEPS_REST, "muted": false}),
                );
                None
            }
            TRANSITION_BAR => {
                match state.live.as_ref().map(|live| live.state().transition_ms) {
                    Some(Some(ms)) => {
                        words.insert(
                            key.id.clone(),
                            json!({"text": transition_words(ms), "tone": "", "level": transition_level(ms), "muted": false}),
                        );
                        None
                    }
                    // Cut, and any transition OBS gives no length
                    Some(None) => Some(("No length".to_string(), "")),
                    None => Some(("OBS is closed".to_string(), "")),
                }
            }
            PC_SLIDER | APP_SLIDER => {
                match pc_slider(key).and_then(|program| state.pc_volumes.get(&program)) {
                    Some(&(volume, muted)) => {
                        let (text, tone) = if muted {
                            ("Muted".to_string(), "over")
                        } else {
                            (format!("{volume}%"), "")
                        };
                        words.insert(
                            key.id.clone(),
                            json!({"text": text, "tone": tone, "level": volume, "muted": muted}),
                        );
                        None
                    }
                    None => Some(("Not playing".to_string(), "")),
                }
            }
            SLIDER => {
                let found = state.live.as_ref().and_then(|live| {
                    let name = step.field("source")?;
                    let volume = live.state().volumes.get(name).copied()?;
                    Some((volume, live.state().muted_sources.contains(name)))
                });
                if let Some((volume, muted)) = found {
                    let (text, tone) = if muted {
                        ("Muted".to_string(), "over")
                    } else {
                        (format!("{volume}%"), "")
                    };
                    words.insert(
                        key.id.clone(),
                        json!({"text": text, "tone": tone, "level": volume, "muted": muted}),
                    );
                    None
                } else if state.live.is_some() {
                    // OBS is open but hasn't this sound (final design): a dash, never a guess
                    Some(("—".to_string(), ""))
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some((text, tone)) = said {
            words.insert(key.id.clone(), json!({"text": text, "tone": tone}));
        }
    }
    if !words.is_empty() {
        message["keyWords"] = Value::Object(words);
    }
}

/// "Set up vMix" for a key of an app that isn't set up in Settings › Other apps; None once
/// it is, for a light's bar (it says so itself), and for every other key.
fn needs_setting_up(id: &str, settings: &Settings) -> Option<String> {
    if LIGHT_BARS.contains(&id) {
        return None;
    }
    let app = deck_apps::app(action_type(id)?.pack)?;
    if settings.connections.contains_key(app.id) {
        return None;
    }
    Some(match app.id {
        "elgato" | "hue" => "Set up a light".to_string(),
        "streamlabs" => "Set up Streamlabs".to_string(),
        _ => format!("Set up {}", app.name),
    })
}

/// The website's three changes for the newest version: words only, each cut to 140
/// characters, at most three; anything else is left out.
pub fn update_changes(data: &Value) -> Vec<String> {
    data.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|line| line.trim().chars().take(140).collect::<String>())
        .filter(|line| !line.is_empty())
        .take(3)
        .collect()
}

/// What a Now playing key says: the song and its artist, or that nothing plays.
pub fn song_words(song: Option<&(String, String)>) -> (String, &'static str) {
    match song {
        Some((title, artist)) if artist.is_empty() => (title.clone(), "on"),
        Some((title, artist)) => (format!("{title} · {artist}"), "on"),
        None => ("Nothing playing".into(), ""),
    }
}

fn paused_left(state: &State) -> Option<u64> {
    state
        .guard_paused_until
        .and_then(|until| until.checked_sub(unix_now()))
        .filter(|left| *left > 0)
}

/// The built-in action behind each of the phone's quick buttons (tiles and the live
/// notification). Only these: a phone can never name an action of its own.
/// One part of Panic, picked on the phone when Panic asks first: `mic` (its mute of the
/// mic OBS uses), `camera` (the sources it hides), `scene` (its safe scene) or `sound`
/// (every mute). None: all of it. Only Panic's own steps, never a new one.
pub fn panic_only(
    steps: &[Action],
    only: Option<&str>,
    mic: Option<&str>,
) -> Result<Vec<Action>, &'static str> {
    let keep = |step: &Action| match only {
        None => true,
        Some("mic") => step.id == "mute" && mic.is_some() && step.field("source") == mic,
        Some("camera") => step.id == "hide",
        Some("scene") => step.id == "scene",
        Some("sound") => step.id == "mute",
        Some(_) => false,
    };
    let picked: Vec<Action> = steps.iter().filter(|step| keep(step)).cloned().collect();
    match (only, picked.is_empty()) {
        (Some("mic" | "camera" | "scene" | "sound"), true) => {
            Err("Panic doesn't do that yet. Add it in Settings › Panic on the PC.")
        }
        (Some("mic" | "camera" | "scene" | "sound") | None, _) => Ok(picked),
        _ => Err("The PC app doesn't know that part of Panic. Update it."),
    }
}

pub fn quick_action(what: &str) -> Option<&'static str> {
    match what {
        "clip" => Some("replay.save"),
        "mute_everywhere" => Some("mic.all.toggle"),
        // The Mark tile and the notification's Mark: this moment, for After the stream
        "mark" => Some("chapter.add"),
        // Panic's sheet: held until its bar fills, never a tap
        "end_stream" => Some("stream.stop"),
        _ => None,
    }
}

/// What a phone opens on: `{"type": "job", "job": "deck"}`, or chat, a tally light for a
/// scene, or a desk sign. A phone no longer listed (removed) goes back to its keys.
fn job_message(job: Option<&crate::deck::PhoneJob>) -> Value {
    let mut message = job.map_or_else(|| json!({"job": "deck"}), |job| job.to_json());
    message["type"] = json!("job");
    message
}

fn deck_message(state: &State) -> Value {
    let settings = &state.settings;
    let profile = settings.profile();
    let mut pages: Vec<Value> = profile
        .pages
        .iter()
        .map(|page| json!({"id": page.id, "name": page.name, "icon": page.icon, "keys": page_keys(&page.keys)}))
        .collect();
    for page in &mut pages {
        mark_modules_off(page, profile, settings);
    }
    // The bar (plan 6.61): links go as the whole key they point at, with its own id, so
    // its state words match. A page with pins of its own carries them; phones use
    // `page.bar` and else the deck's
    let bar_info = |keys: Vec<Key>| {
        let mut bar = json!({"keys": keys.iter().map(key_info).collect::<Vec<_>>()});
        mark_modules_off(&mut bar, profile, settings);
        bar["keys"].take()
    };
    if profile.bar_per_page {
        for (page, info) in profile.pages.iter().zip(&mut pages) {
            if let Some(own) = &page.bar {
                info["bar"] = bar_info(profile.resolve(own));
            }
        }
    }
    let bar = json!({"keys": bar_info(profile.resolve(&profile.bar))});
    let bar_keys: Vec<Key> = profile
        .resolve(&profile.bar)
        .into_iter()
        .chain(profile.own_bar_keys().into_iter().cloned())
        .collect();
    let vertical = settings
        .profile()
        .pages
        .iter()
        .flat_map(|p| &p.keys)
        .chain(&bar_keys)
        .any(|key| {
            let mut all = vec![key];
            if let Body::Folder(pages) = &key.body {
                all.extend(pages.iter().flat_map(|p| &p.keys));
            }
            all.iter()
                .flat_map(|k| k.steps())
                .any(|step| step.id.starts_with("vertical."))
        });
    json!({
        "type": "deck",
        "id": state.deck_id,
        "app": crate::APP_NAME,
        "profile": profile.name,
        "profiles": settings.profiles.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
        "profileIcons": settings.profiles.iter().map(|p| p.icon.as_str()).collect::<Vec<_>>(),
        "pages": pages,
        "bar": bar["keys"],
        "plan": settings.plan.iter().map(crate::plan::Part::to_json).collect::<Vec<_>>(),
        "showBar": profile.show_bar,
        "tabs": {"order": profile.tab_order, "hide": hidden_tabs(settings)},
        // The watch's own order (final design, "Edit keys for every device"); empty
        // follows the phone's
        "watchOrder": profile.watch_order,
        "tabletOrder": profile.tablet_order,
        // Modules switched off (plan 6.35): the phone hides their tabs, tools and jobs
        "modulesOff": settings.modules_off,
        // Page switches off inside modules that are on (plan 6.108): Show plan off hides
        // the phone's Plan tool. An older phone ignores this and keeps today's tools.
        "switchesOff": crate::modules::switches_off(settings),
        // The picture by its id only: the phone gets its pixels as a key picture
        "me": {"name": settings.me_name, "color": settings.me_color, "picture": settings.me_picture},
        // With OBS in use Panic is always there, as on the PC: with no steps it says so
        "panic": settings.use_obs || !settings.panic.is_empty(),
        "panicAskFirst": settings.panic_ask_first,
        "usesObs": settings.use_obs,
        // Channel names only: the phone reads public chat itself, never through the PC
        // Chat switched off (plan 6.108): no channels, so the phone stops reading chat, the
        // older phone apps too
        "chat": if crate::modules::shows(settings, "chat") {
            json!({"twitch": settings.chat_twitch, "youtube": settings.chat_youtube, "kick": settings.chat_kick})
        } else {
            json!({})
        },
        // The PC shows chat on top of games (plan 7.4): the phone passes its new lines on
        // A giveaway open needs chat's lines too (plan 7.8)
        "chatOnPc": (settings.chat_overlay != "off" && crate::modules::shows(settings, "overlay"))
            || (crate::modules::shows(settings, "chat") && giveaway_open(state)),
        // Any key for the vertical canvas: then the phone shows the vertical stream too
        "vertical": vertical,
        // Settings › Look on phones too: the accent and link, after the contrast guard
        "look": phone_look(settings),
    })
}

/// Whether a giveaway is open now (plan 7.8).
fn giveaway_open(state: &State) -> bool {
    crate::modules::shows(&state.settings, "giveaway")
        && state.giveaway.as_ref().is_some_and(|g| g.open())
}

/// Why a giveaway can't run now, or None: its switch, or Chat's, is off.
fn giveaway_off(settings: &Settings) -> Option<&'static str> {
    if !crate::modules::shows(settings, "giveaway") {
        Some("Giveaway is off: turn it on in Settings › Modules")
    } else if !crate::modules::shows(settings, "chat") {
        Some("Giveaways take entries from chat: turn Chat on in Settings › Modules")
    } else {
        None
    }
}

/// The sites a new giveaway takes entries from: those picked, else every site with a
/// channel.
pub fn giveaway_platforms(settings: &Settings) -> Vec<String> {
    if !settings.giveaway_platforms.is_empty() {
        return settings.giveaway_platforms.clone();
    }
    [
        ("twitch", &settings.chat_twitch),
        ("youtube", &settings.chat_youtube),
        ("kick", &settings.chat_kick),
    ]
    .into_iter()
    .filter(|(_, channel)| !channel.trim().is_empty())
    .map(|(site, _)| site.to_string())
    .collect()
}

/// The Never pick list as it stands: changed by hand, or your channels and common bots.
pub fn never_pick(settings: &Settings) -> Vec<String> {
    settings
        .giveaway_never
        .clone()
        .unwrap_or_else(|| crate::giveaway::first_never(settings))
}

/// A chat site's name as people say it.
pub fn site_name(platform: &str) -> &'static str {
    match platform {
        "youtube" => "YouTube",
        "kick" => "Kick",
        _ => "Twitch",
    }
}

/// The deck's hidden tabs, and those of modules switched off (plan 6.35).
fn hidden_tabs(settings: &Settings) -> Vec<String> {
    let mut hide = settings.profile().hide_tabs.clone();
    for tab in ["sounds", "chat"] {
        if !crate::modules::shows_tab(settings, tab) && !hide.iter().any(|h| h == tab) {
            hide.push(tab.to_string());
        }
    }
    hide
}

/// Marks each key of a page (and its folders' pages) whose module is off with that
/// module's name (plan 6.35): the phone shows "Module off" and doesn't send the tap.
fn mark_modules_off(page: &mut Value, profile: &crate::deck::Profile, settings: &Settings) {
    let Some(keys) = page.get_mut("keys").and_then(Value::as_array_mut) else {
        return;
    };
    for info in keys {
        if let Some(pages) = info.get_mut("pages").and_then(Value::as_array_mut) {
            for inner in pages {
                mark_modules_off(inner, profile, settings);
            }
        }
        let id = info["id"].as_str().unwrap_or_default().to_string();
        if let Some(off) =
            find_key(profile, &id).and_then(|key| crate::modules::key_off(key, settings))
        {
            info["moduleOff"] = json!(off);
            // What the key says (plan 6.108); an older phone says "Module off" for both
            info["offSays"] = json!(crate::modules::key_off_words(off));
        }
    }
}

/// The pictures the deck in use shows on its keys (folders, the bar, second taps too).
fn pictures_shown(settings: &Settings) -> BTreeSet<String> {
    fn add(key: &Key, ids: &mut BTreeSet<String>) {
        if let Some(id) = crate::pictures::id_of(&key.icon) {
            ids.insert(id.to_string());
        }
        for turn in &key.turns {
            add(turn, ids);
        }
        if let Body::Folder(pages) = &key.body {
            for key in pages.iter().flat_map(|page| &page.keys) {
                add(key, ids);
            }
        }
    }
    let profile = settings.profile();
    let mut ids = BTreeSet::new();
    let own = profile.own_bar_keys();
    for key in profile.pages.iter().flat_map(|p| &p.keys).chain(own) {
        add(key, &mut ids);
    }
    // The person's own picture (plan 5.3) travels the same way
    if let Some(id) = crate::pictures::id_of(&settings.me_picture) {
        ids.insert(id.to_string());
    }
    ids
}

/// The key with this id on a deck: its pages, its folders' pages, its bottom bar. A
/// linked pin has its key's id, so it finds the key itself.
fn find_key<'a>(profile: &'a crate::deck::Profile, id: &str) -> Option<&'a Key> {
    all_keys(profile).into_iter().find(|key| key.id == id)
}

/// How busy the PC is, in whole percent, each only when Windows says it.
fn add_load(numbers: &mut Value, load: crate::laptop::PcLoad) {
    for (name, figure) in [
        ("pcProcessor", load.processor),
        ("pcGraphics", load.graphics),
        ("pcMemory", load.memory),
    ] {
        if let Some(percent) = figure.filter(|figure| figure.is_finite()) {
            numbers[name] = json!(percent.clamp(0.0, 100.0).round() as u64);
        }
    }
}

/// Every key of a deck: its pages, its folders' pages and its bar.
fn all_keys(profile: &crate::deck::Profile) -> Vec<&Key> {
    let mut keys: Vec<&Key> = Vec::new();
    for page in &profile.pages {
        for key in &page.keys {
            keys.push(key);
            if let Body::Folder(pages) = &key.body {
                keys.extend(pages.iter().flat_map(|page| &page.keys));
            }
        }
    }
    keys.extend(
        profile
            .bar
            .iter()
            .chain(
                profile
                    .pages
                    .iter()
                    .flat_map(|page| page.bar.iter().flatten()),
            )
            .filter_map(|pin| match pin {
                crate::deck::Pin::Key(key) => Some(key),
                crate::deck::Pin::Link(_) => None,
            }),
    );
    keys
}

/// What the phone needs to draw a key: never what it runs.
/// A page's keys for the phones. Two keys with the same icon on one page (Teams mute and
/// Zoom mute) both keep their names: an icon alone would make them look the same.
fn page_keys(keys: &[Key]) -> Vec<Value> {
    let mut infos: Vec<Value> = keys.iter().map(key_info).collect();
    let icons: Vec<Value> = infos.iter().map(|info| info["icon"].clone()).collect();
    for info in infos.iter_mut() {
        let twins = icons.iter().filter(|icon| **icon == info["icon"]).count();
        if twins > 1 {
            if let Value::Object(info) = info {
                info.remove("iconOnly");
            }
        }
    }
    infos
}

fn key_info(key: &Key) -> Value {
    let mut info = key_kind(key);
    // A private snippet (final design, Work deck): its name stays on the PC
    if matches!(key.steps(), [step] if step.id == "text" && step.field("private").is_some_and(|on| !on.is_empty()))
    {
        info["label"] = json!("Private snippet");
        info["icon"] = json!("lock");
    }
    if !key.color.is_empty() {
        info["color"] = json!(key.color);
    }
    if let Some(second) = key.turns.first() {
        // Taking turns: the phone shows what the next tap does, each way's name and icon
        let other = key_kind(second);
        info["second"] = json!({"label": other["label"], "icon": other["icon"]});
        let ways: Vec<Value> = std::iter::once(key)
            .chain(&key.turns)
            .map(|job| {
                let kind = key_kind(job);
                json!({"label": kind["label"], "icon": kind["icon"]})
            })
            .collect();
        info["ways"] = json!(ways);
        let needs_obs = key
            .turns
            .iter()
            .any(|job| key_kind(job)["needsObs"] == true);
        // Its name says which way the next tap goes
        if let Value::Object(info) = &mut info {
            info.remove("iconOnly");
        }
        info["needsObs"] = json!(info["needsObs"] == true || needs_obs);
    }
    // The other jobs: that they're there, and their names, never what they run
    let mut slots = Map::new();
    for name in [LONG_PRESS, DOUBLE_TAP, SHIFT] {
        if let Some(job) = key.slot(name) {
            let other = key_kind(job);
            slots.insert(
                name.into(),
                json!({"label": other["label"], "icon": other["icon"]}),
            );
            info["needsObs"] = json!(info["needsObs"] == true || other["needsObs"] == true);
        }
    }
    if key.long_press.is_none() {
        if let [step] = key.steps() {
            if crate::plan::CLOCK_KEYS.contains(&step.id.as_str()) && step.id != "countdown" {
                slots.insert(LONG_PRESS.into(), json!({"label": "Reset", "icon": "undo"}));
            }
        }
    }
    if !slots.is_empty() {
        info["slots"] = Value::Object(slots);
    }
    // Where it doesn't show (the key menu's Show on): the phone leaves its place empty
    if key.hidden != 0 {
        info["hideOn"] = json!(key.hidden_on());
    }
    if key.on_watch {
        info["onWatch"] = json!(true);
    }
    if let Some(feel) = bar_feel(key) {
        info["bar"] = feel;
    }
    info
}

/// How a bar key feels on the phones (final design, "Edit deck: a bar key"), from the
/// options set in Edit deck; None for any other key, or a bar with none set.
pub fn bar_feel(key: &Key) -> Option<Value> {
    let [step] = key.steps() else { return None };
    if !is_bar(&step.id) {
        return None;
    }
    let mut feel = Map::new();
    let number = |name: &str| {
        step.field(name)
            .and_then(|text| text.trim().parse::<u8>().ok())
    };
    if let Some(size) = number("barStep") {
        feel.insert("step".into(), json!(size));
    }
    if let Some(travel) = step.field("travel") {
        feel.insert("travel".into(), json!(travel.to_lowercase()));
    }
    if let Some(level) = number("saved").filter(|level| *level <= 100) {
        feel.insert("saved".into(), json!(level));
    }
    if step.field("letGo") == Some("on") {
        feel.insert("letGo".into(), json!(true));
    }
    if let Some(tall) = number("tall").filter(|tall| (2..=3).contains(tall)) {
        feel.insert("tall".into(), json!(tall));
    }
    if step.field("tap") == Some("Mute or unmute") {
        feel.insert("tap".into(), json!("mute"));
    }
    (!feel.is_empty()).then_some(Value::Object(feel))
}

/// A bar key's step on the PC's deck and the mini deck's wheel: its Steps option, or 5.
pub fn bar_step(key: &Key) -> u8 {
    bar_feel(key)
        .and_then(|feel| feel["step"].as_u64())
        .map_or(5, |step| step as u8)
}

fn key_kind(key: &Key) -> Value {
    match &key.body {
        Body::Folder(pages) => {
            let pages: Vec<Value> = pages
                .iter()
                .map(
                    |page| json!({"id": page.id, "name": page.name, "icon": page.icon, "keys": page_keys(&page.keys)}),
                )
                .collect();
            json!({
                "id": key.id,
                "label": key.label,
                "icon": if key.icon.is_empty() { "folder" } else { key.icon.as_str() },
                "kind": "group",
                "needsObs": false,
                "hold": false,
                "pages": pages,
            })
        }
        Body::Steps(steps) if steps.len() > 1 => {
            let doing: Vec<&Action> = steps.iter().filter(|step| step.id != "wait").collect();
            json!({
                "id": key.id,
                "label": key.label,
                "icon": if key.icon.is_empty() { "steps" } else { key.icon.as_str() },
                "kind": "steps",
                "needsObs": doing.iter().any(|step| needs_obs(step)),
                "hold": doing.iter().any(|step| hold(step)), // ends a stream: must be held
                "steps": steps.len(), // waits count: the phone says "Step 2 of 4"
            })
        }
        Body::Steps(steps) => {
            let Some(action) = steps.first() else {
                return json!({"id": key.id, "label": key.label, "icon": key.icon, "kind": "none", "needsObs": false, "hold": false});
            };
            let icon = if key.icon.is_empty() {
                crate::actions::icon_of(action)
            } else {
                key.icon.as_str()
            };
            let mut info = json!({
                "id": key.id,
                "label": key.label,
                "icon": icon,
                "kind": action.id,
                "needsObs": needs_obs(action),
                "hold": hold(action),
            });
            if let (Value::Object(info), Value::Object(target)) = (&mut info, target(action)) {
                info.extend(target);
            }
            // Every key shows its name (beta.10's hand test: Save a clip, Go live, End stream
            // and Mark were pictures nobody new could read). One exception:
            // An app key with its program's own icon shows the app's logo alone (plan 7.2);
            // the name stays for screen readers, and Show words brings it back
            if action.id == "app" && crate::pictures::id_of(&key.icon).is_some() {
                info["iconOnly"] = json!(true);
            }
            info
        }
    }
}

fn needs_obs(action: &Action) -> bool {
    action_type(&action.id).is_some_and(|kind| kind.needs_obs)
}

fn hold(action: &Action) -> bool {
    action_type(&action.id).is_some_and(|kind| kind.hold)
}

/// What a key's light follows on the phone: its scene, or its source.
fn target(action: &Action) -> Value {
    let field = |name: &str| action.field(name).unwrap_or_default();
    match action.id.as_str() {
        "scene" => json!({"scene": field("name")}),
        "vertical.scene" => json!({"vscene": field("name")}),
        "mute" | "unmute" | "mute.toggle" | PUSH_TO_TALK => json!({"source": field("source")}),
        _ => Value::Object(Map::new()),
    }
}

/// The PC's accent, link and contrast for the phones, as "#RRGGBB"; null when the person
/// keeps the phones on Midnight's own colours.
fn phone_look(settings: &Settings) -> Value {
    if !settings.look_on_phones {
        return Value::Null;
    }
    let (accent, _) =
        crate::looks::accent_for(&settings.accent, settings.accent_hue, settings.accent_light);
    let chosen = crate::looks::look(&settings.look);
    // Mono draws every key as a white outline, on the phone too
    let key_style = if chosen.id == "mono" {
        "outline"
    } else {
        settings.key_style.as_str()
    };
    let mut look = json!({
        // Which look (final design): a phone following the PC shows it, light or dark as
        // that phone's own Light or dark says; a phone that picked its own keeps that
        "id": chosen.id,
        "accent": format!("#{:06X}", accent.accent),
        "link": format!("#{:06X}", accent.link),
        "contrast": settings.contrast,
        "keyStyle": key_style,
        // Look and feel (final design): the keys' corners and the room between them
        "keyShape": settings.key_shape,
        "spacing": settings.key_spacing,
        "glow": settings.glow,
        // Festive touches (plan 4.34): the PC's switch; each phone checks the dates itself
        "festive": settings.festive,
    });
    // A dark look's surfaces and words go to the phone too, Midnight's included (the phone's
    // own look is Midnight too). A light look's are the phone's own (Daylight, Studio): only
    // its id goes, so a phone from before the light looks stays dark.
    if !chosen.day {
        let hex = |c: crate::looks::Rgb| format!("#{c:06X}");
        look["surfaces"] = json!({
            "bg": hex(chosen.bg),
            "surface1": hex(chosen.surface_1),
            "surface2": hex(chosen.surface_2),
            "surface3": hex(chosen.surface_3),
            "line2": hex(chosen.line_2),
            "text": hex(chosen.text),
            "text2": hex(chosen.text_2),
            "text3": hex(chosen.text_3),
        });
    }
    look
}

/// Whether a key can be tried from the key panel before Save: it has steps, isn't a
/// folder, and none of its steps needs the saved deck (push to talk, a desk sign, a
/// routine, a counter or clock, the show plan or a break).
pub fn can_try_unsaved(key: &Key) -> bool {
    !key.is_folder()
        && !key.steps().is_empty()
        && key.steps().iter().all(|step| {
            !step.runs_routine()
                && !crate::plan::CLOCK_KEYS.contains(&step.id.as_str())
                && ![
                    PUSH_TO_TALK,
                    HOLD_KEYS,
                    "clock.now",
                    "sign.set",
                    "number.clips",
                    "plan.next",
                    "break.timer",
                ]
                .contains(&step.id.as_str())
        })
}

/// Two start times for the same stream: OBS's own start time can move by a second
/// between looks.
fn near(a: i64, b: i64) -> bool {
    (a - b).abs() <= 5
}

/// One look at OBS during a show: the horizontal stream's scene while it is live, the
/// vertical one's while that is, and when either stopped.
fn follow_streams(
    recap: &mut Recap,
    now: i64,
    own_since: Option<i64>,
    scene: &str,
    vertical: Option<&(i64, String)>,
) {
    match own_since {
        Some(since) => {
            recap.main_live(since);
            recap.scene(now, scene);
        }
        None => recap.main_stopped(now),
    }
    match vertical {
        Some((at, name)) => {
            recap.vertical_scene(now, *at, name);
        }
        None => recap.vertical_stopped(now),
    }
}

/// End a show at `at`, or at the last moment it kept when nobody saw it end.
fn close(mut recap: Recap, at: Option<i64>) -> Recap {
    let end = at.unwrap_or_else(|| recap.last_seen()).max(recap.started);
    recap.main_stopped(end);
    recap.vertical_stopped(end);
    recap.ended = Some(end);
    recap
}
