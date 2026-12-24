//! The engine: everything the PC app does, without its window.
//!
//! It starts the link to the phones, follows OBS (and finds it again whenever it
//! closes), runs the hub between them, and keeps the deck and the paired phones on disk.
//! The window draws [`View`] and calls the engine's methods; so do the tests.
//!
//! The window speaks to the hub just as a phone does, under the name [`WINDOW`]: Panic
//! on the PC is the very same Panic as on a phone, and its answer comes back here.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use deck_core::deck::{Action, Settings};
use deck_core::hub::{Hub, Outgoing};
use deck_core::laptop::Laptop;
use deck_core::live::Live;
use deck_core::recap::{self, Recap};
use deck_core::runner::Runner;
use deck_core::store::{self, LoadError};
use deck_link::{glue, Announcer, Identity, Link, LinkEvent, Phones, Timing};
use deck_obs::{find, Client, ConnectError, Events, FakeObs};
use serde_json::{json, Value};
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::{mpsc, oneshot, watch, Notify};
use tokio::task::JoinHandle;

use crate::network;
use crate::view::{
    Asking, LinkView, LogEntry, ObsStats, ObsView, PhoneHealth, PhoneView, StreamStats, Toast, View,
};

/// The window's own name on the hub: its answers come back to it, not to a phone. (A
/// phone's id is random and longer, so it can never be this.)
pub const WINDOW: &str = "pc";
/// How often to look for OBS again, after it closed or couldn't be reached.
pub const OBS_RETRY: Duration = Duration::from_secs(3);
/// A QR code's ticket works for 5 minutes; the screen gets a fresh one before that.
pub const TICKET_REFRESH: Duration = Duration::from_secs(240);
/// The OBS password typed on the PC, kept in the app's folder only.
pub const PASSWORD_FILE: &str = "obs-password.txt";
/// How many lines "What happened" keeps.
pub const LOG_LINES: usize = 30;
/// "What happened", kept on this PC for Settings › Privacy's days.
pub const LOG_FILE: &str = "what-happened.json";

/// The lines kept from last time, younger than `days` (none when 0).
pub fn load_log(folder: &Path, days: u32, now: i64) -> Vec<LogEntry> {
    if days == 0 {
        let _ = std::fs::remove_file(folder.join(LOG_FILE));
        return Vec::new();
    }
    let Ok(text) = std::fs::read_to_string(folder.join(LOG_FILE)) else {
        return Vec::new();
    };
    let oldest = now - i64::from(days) * 24 * 3600;
    let lines: Vec<Value> = serde_json::from_str(&text).unwrap_or_default();
    lines
        .iter()
        .filter_map(|line| {
            let tone = match line["tone"].as_str()? {
                "ok" => "ok",
                "live" => "live",
                "warn" => "warn",
                _ => "neutral",
            };
            Some(LogEntry {
                at: line["at"].as_i64()?,
                what: line["what"].as_str()?.to_string(),
                who: line["who"].as_str().unwrap_or_default().to_string(),
                tone,
            })
        })
        .filter(|entry| entry.at >= oldest)
        .take(LOG_LINES)
        .collect()
}

/// Write the lines for next time, or remove the file when nothing is to be kept.
fn save_log(folder: &Path, days: u32, log: &[LogEntry]) {
    let file = folder.join(LOG_FILE);
    if days == 0 {
        let _ = std::fs::remove_file(file);
        return;
    }
    let lines: Vec<Value> = log
        .iter()
        .map(|e| json!({"at": e.at, "what": e.what, "who": e.who, "tone": e.tone}))
        .collect();
    let _ = std::fs::write(file, Value::Array(lines).to_string());
}
/// How often the stream's sending speed and dropped frames are read from OBS, while live.
pub const STATS_EVERY: Duration = Duration::from_secs(2);
pub const PHONES_FILE: &str = "phones.json";

/// Which OBS to follow.
#[derive(Clone)]
pub enum ObsChoice {
    /// OBS on this PC: its port and password come from OBS's own settings file, unless
    /// given here (or typed in the app).
    ThisPc {
        port: Option<u16>,
        password: Option<String>,
        settings_file: Option<PathBuf>,
    },
    /// The stand-in OBS, to try the app without OBS. The check says it's practice.
    StandIn,
    /// OBS at this address (tests).
    At {
        url: String,
        password: Option<String>,
    },
}

/// What to tell the person when OBS is open but takes no remote control.
pub const OBS_REMOTE_OFF: &str = "OBS is open, but its remote control is off. In OBS: Tools › WebSocket Server Settings › tick Enable WebSocket server, then OK.";
/// OBS Studio's own program names on Windows.
const OBS_PROGRAMS: [&str; 3] = ["obs64.exe", "obs32.exe", "obs.exe"];

/// How to start.
pub struct Options {
    /// The app's own folder: the deck, the PC's certificate, the paired phones.
    pub folder: PathBuf,
    pub obs: ObsChoice,
    /// The phones' port; `None`: 8780, or the next free one.
    pub port: Option<u16>,
    pub laptop: Arc<dyn Laptop>,
    pub pc_name: String,
    pub timing: Timing,
    /// How long to wait before looking for OBS again.
    pub retry: Duration,
    /// How often to read the stream's figures while live.
    pub stats_every: Duration,
    /// Announce the PC on the home network (mDNS), so phones find it without the camera.
    pub announce: bool,
}

impl Options {
    /// As people run it: the app's own folder, and OBS on this PC.
    pub fn for_this_pc(laptop: Arc<dyn Laptop>) -> Options {
        Options {
            folder: store::app_folder(),
            obs: ObsChoice::ThisPc {
                port: None,
                password: None,
                settings_file: None,
            },
            port: None,
            laptop,
            pc_name: network::pc_name(),
            timing: Timing::default(),
            retry: OBS_RETRY,
            stats_every: STATS_EVERY,
            announce: true,
        }
    }
}

struct Inner {
    hub: Hub,
    runner: Arc<Runner>,
    /// The PC itself: Windows' mic for Mic Guard while OBS is closed.
    laptop: Arc<dyn Laptop>,
    link: Arc<Link>,
    view: watch::Sender<View>,
    folder: PathBuf,
    deck_path: PathBuf,
    /// False when the deck file came from a newer app: it is never written over.
    writable: AtomicBool,
    /// Start with Windows was switched by hand: the look at the start says no more about it.
    start_switched: AtomicBool,
    /// Spin to the end's run: a new number stops the one before (plan 7.8).
    spin_run: AtomicU64,
    runtime: Handle,
    choice: ObsChoice,
    retry: Duration,
    stats_every: Duration,
    /// The stand-in OBS, kept running while the app uses it.
    stand_in: Option<FakeObs>,
    /// OBS as connected now.
    obs: Mutex<Option<Arc<Client>>>,
    /// Wakes the OBS loop at once: a password was typed, or "use OBS" changed.
    obs_wake: Notify,
    stop: watch::Sender<bool>,
    /// The window's own requests waiting for their answers.
    answers: Mutex<HashMap<u64, oneshot::Sender<Value>>>,
    next_id: AtomicU64,
    toasts: AtomicU64,
    /// The names of the decks first run made for your picks, to take back when they change.
    started: Mutex<Vec<String>>,
    /// The QR code's ticket shown now, and when it was made.
    pairing: Mutex<Option<(String, Instant)>>,
    /// Favourites' counts: kept here, and in the view for the window to show.
    usage: Arc<Mutex<deck_core::usage::Usage>>,
    tasks: Mutex<Vec<JoinHandle<()>>>,
    /// The PC on the home network, while announced.
    announcer: Mutex<Option<Announcer>>,
    /// Settings shows the mic's level ("Try it"): OBS's meters are asked for meanwhile.
    watching_level: AtomicBool,
    /// Settings' Read now on the calendar
    calendar_now: tokio::sync::watch::Sender<bool>,
    /// The Stats page is open: OBS's figures are read every 2 seconds, live or not.
    watching_stats: AtomicBool,
    /// Reads the whole PC for Stats (the processor needs the reading before).
    meter: Arc<Mutex<Option<deck_system::load::Meter>>>,
    /// Which mode is on (final design, Settings › Modes).
    modes: Mutex<deck_core::modes::Modes>,
    /// The check's mic test is reading OBS's meters (flow review item 44).
    testing_mic: AtomicBool,
    /// Each connected phone's own news, and the ping it hasn't answered yet.
    health: Mutex<HashMap<String, PhoneHealth>>,
    pings: Mutex<HashMap<String, (u64, Instant)>>,
    /// The test report (plan 8.14), and the phones that have connected since it began,
    /// so a second connect counts as a reconnect.
    report: Mutex<deck_core::report::TestReport>,
    /// Chat a phone passed on for the chat overlay (plan 7.4), in memory only.
    chat: Mutex<deck_core::chat::Chat>,
    seen_phones: Mutex<std::collections::HashSet<String>>,
}

/// The filter lists of at most this many sources and scenes are read for the editor.
const MOST_ASKED_FOR_FILTERS: usize = 80;
/// How often the PC asks each phone how fast it answers.
const PING_EVERY: Duration = Duration::from_secs(5);

/// Effects a phone can be told to use.
pub const PHONE_EFFECTS: [&str; 3] = ["Auto", "Full", "Light"];

/// A phone's news about itself, from its `health` message: only plain values, cut short.
pub fn read_health(message: &serde_json::Value, before: &PhoneHealth) -> PhoneHealth {
    let short = |name: &str| {
        message[name]
            .as_str()
            .map(|text| text.chars().filter(|c| !c.is_control()).take(20).collect())
            .unwrap_or_default()
    };
    let network = match message["network"].as_str() {
        Some(kind @ ("wifi" | "cable")) => kind.to_string(),
        _ => "other".to_string(),
    };
    let effects = message["effects"]
        .as_str()
        .filter(|e| PHONE_EFFECTS.contains(e))
        .unwrap_or("Auto")
        .to_string();
    PhoneHealth {
        battery: message["battery"]
            .as_u64()
            .filter(|b| *b <= 100)
            .map(|b| b as u8),
        charging: message["charging"].as_bool() == Some(true),
        network,
        android: short("android"),
        app: short("app"),
        effects,
        light: message["light"].as_bool() == Some(true),
        answers_ms: before.answers_ms,
    }
}

/// How long a sound can play, shortest first: a few seconds, then the whole sound.
pub const SOUND_LENGTHS: [Option<u64>; 9] = [
    Some(1_000),
    Some(2_000),
    Some(3_000),
    Some(5_000),
    Some(10_000),
    Some(15_000),
    Some(30_000),
    Some(60_000),
    None,
];

/// The running app. Cheap to clone: every clone is the same engine.
#[derive(Clone)]
pub struct Engine {
    inner: Arc<Inner>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Words for Recent runs.
pub mod routines_words {
    /// Why a routine ran when the person pressed Try it now or picked it in the palette.
    pub const TRIED: &str = "You ran it";
    pub const WAITING: &str = "Waiting: you're live. It runs when the stream ends.";
}

/// A template's deck among yours, and where it is: the one you have of that name, else in
/// the place of an empty one, else next to the rest. What its keys need is switched on.
fn put_deck(
    settings: &mut Settings,
    template: &crate::templates::Template,
    found: &crate::templates::Found,
) -> Result<usize, String> {
    use deck_core::deck::{Profile, MAX_PROFILES};
    let empty = |deck: &Profile| deck.pages.iter().all(|page| page.keys.is_empty());
    let named = (settings.profiles.iter()).position(|p| p.name.eq_ignore_ascii_case(template.name));
    let at = if let Some(at) = named.filter(|at| !empty(&settings.profiles[*at])) {
        at // picked before: keep what's there
    } else if let Some(at) = named.or_else(|| settings.profiles.iter().position(empty)) {
        settings.profiles[at] = Profile::new(template.name, template.pages(found));
        at
    } else if settings.profiles.len() >= MAX_PROFILES {
        return Err(format!("{MAX_PROFILES} decks at most"));
    } else {
        settings
            .profiles
            .push(Profile::new(template.name, template.pages(found)));
        settings.profiles.len() - 1
    };
    // The deck picked works as it shows: no key starts out saying Module off
    let profile = settings.profiles[at].clone();
    deck_core::modules::switch_on_for(settings, &profile);
    if template.obs {
        settings.use_obs = true; // its keys run through OBS
    }
    Ok(at)
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

impl Engine {
    /// Start everything: the deck from disk, the link to the phones, and the search
    /// for OBS. Call it inside the tokio runtime the app keeps running.
    pub async fn start(options: Options) -> io::Result<Engine> {
        std::fs::create_dir_all(&options.folder)?;

        // The deck
        let deck_path = options.folder.join(store::DECK_FILE);
        let mut writable = true;
        // A copy of the deck as the last version left it, before this one saves anything
        store::keep_before_update(&deck_path, deck_core::VERSION);
        let (settings, problem) = match store::load(&deck_path) {
            Ok(loaded) => (loaded.settings, loaded.problem),
            Err(LoadError::TooNew) => {
                writable = false;
                let words = "Your deck file was saved by a newer version of the app, so it is left as it is. Update the app to use it.";
                (Settings::default(), Some(words.to_string()))
            }
            Err(LoadError::Io(error)) => {
                writable = false;
                let words = format!("Your deck file couldn't be read ({error}), so it is left as it is and a fresh deck is in use.");
                (Settings::default(), Some(words))
            }
        };
        // The hub, and the stand-in OBS if that's the choice
        let runner = Arc::new(Runner::new(None, options.laptop.clone()));
        let (hub, out) = Hub::new(settings.clone(), runner.clone());
        let stand_in = match options.obs {
            ObsChoice::StandIn => Some(FakeObs::start().await?),
            _ => None,
        };
        hub.set_practice(stand_in.is_some());

        // Every stream kept on this PC. The newest still open (the app quit while live)
        // goes on if OBS is still live with it; older open ones end at their last moment
        let recaps_folder = options.folder.join(recap::FOLDER);
        let mut recaps = recap::load_all(&recaps_folder);
        let mut open = recaps.iter_mut().filter(|kept| kept.ended.is_none());
        if let Some(newest) = open.next() {
            hub.resume_recap(newest.clone());
        }
        for stale in open {
            let end = stale.last_seen();
            stale.main_stopped(end);
            stale.vertical_stopped(end);
            stale.ended = Some(end);
            let _ = recap::save(&recaps_folder, stale);
        }

        // Giveaways kept on this PC (plan 7.8): one left open when the app quit goes on
        let giveaways =
            deck_core::giveaway::load_all(&options.folder.join(deck_core::giveaway::FOLDER));
        if let Some(open) = giveaways.iter().find(|kept| kept.open()) {
            hub.resume_giveaway(open.clone());
        }

        // The sound board: the person's own sounds, kept in the app's folder
        let sounds = options.folder.join("sounds");
        hub.set_sounds(deck_core::sounds::Library::open(&sounds));
        // Key pictures: kept in the app's folder, sent to phones once each
        hub.set_pictures(options.folder.clone());

        // The link to the phones
        let identity = Identity::load_or_make(&options.folder)?;
        let phones = Phones::load(&options.folder.join(PHONES_FILE));
        let (link, link_events) = Link::start(
            identity,
            phones,
            &options.pc_name,
            options.port,
            options.timing,
        )
        .await?;
        let link = Arc::new(link);
        // Phones that pair without the camera find the PC this way; without it the QR
        // code still works, as it holds the PC's addresses
        // Web browsers get the deck page on the same port (plan 9.19), drawn with these icons
        link.serve_web_deck(crate::icons::ICONS);
        let announcer = if options.announce {
            Announcer::start(&options.pc_name, link.port(), link.fingerprint()).ok()
        } else {
            None
        };

        let settings_days = settings.log_days;
        let view = View {
            obs: ObsView {
                practice: stand_in.is_some(),
                words: "Looking for OBS".into(),
                ..ObsView::default()
            },
            state: hub.state_message(),
            check: hub.check(false),
            settings: Arc::new(settings),
            problem,
            recaps,
            giveaways,
            usage: Arc::new(deck_core::usage::read(
                &std::fs::read_to_string(options.folder.join(deck_core::usage::FILE))
                    .unwrap_or_default(),
            )),
            log: load_log(&options.folder, settings_days, now()),
            crash: crate::crash::read(&options.folder),
            link: LinkView {
                port: link.port(),
                fingerprint: link.fingerprint().to_string(),
                addresses: network::home_addresses(),
                pc_name: options.pc_name.clone(),
                public_network: false,
            },
            ..View::default()
        };
        let usage = Arc::new(Mutex::new((*view.usage).clone()));
        let (view, _) = watch::channel(view);
        let (stop, _) = watch::channel(false);
        let engine = Engine {
            inner: Arc::new(Inner {
                hub: hub.clone(),
                runner,
                laptop: options.laptop.clone(),
                link: link.clone(),
                view,
                folder: options.folder,
                deck_path,
                writable: AtomicBool::new(writable),
                start_switched: AtomicBool::new(false),
                spin_run: AtomicU64::new(0),
                runtime: Handle::current(),
                choice: options.obs,
                retry: options.retry,
                stats_every: options.stats_every,
                stand_in,
                obs: Mutex::new(None),
                obs_wake: Notify::new(),
                stop,
                answers: Mutex::new(HashMap::new()),
                next_id: AtomicU64::new(0),
                toasts: AtomicU64::new(0),
                started: Mutex::new(Vec::new()),
                pairing: Mutex::new(None),
                usage,
                tasks: Mutex::new(Vec::new()),
                announcer: Mutex::new(announcer),
                watching_level: AtomicBool::new(false),
                calendar_now: tokio::sync::watch::channel(false).0,
                watching_stats: AtomicBool::new(false),
                meter: Arc::new(Mutex::new(None)),
                modes: Mutex::new(deck_core::modes::Modes::new()),
                testing_mic: AtomicBool::new(false),
                health: Mutex::new(HashMap::new()),
                pings: Mutex::new(HashMap::new()),
                report: Mutex::new(Default::default()),
                chat: Mutex::new(Default::default()),
                seen_phones: Mutex::new(Default::default()),
            }),
        };
        engine.refresh_phones();

        // Everything that runs on its own
        let (to_phones, phones_out) = mpsc::unbounded_channel();
        let (others, link_news) = mpsc::unbounded_channel();
        let tasks = vec![
            tokio::spawn(engine.clone().tee(out, to_phones)),
            tokio::spawn(glue::run(link, link_events, hub, phones_out, others)),
            tokio::spawn(engine.clone().follow_link(link_news)),
            tokio::spawn(engine.clone().follow_obs()),
            tokio::spawn(engine.clone().keep_ticket_fresh()),
            tokio::spawn(engine.clone().follow_stream_stats()),
            tokio::spawn(engine.clone().follow_windows_mic()),
            tokio::spawn(engine.clone().follow_power()),
            tokio::spawn(engine.clone().follow_lights()),
            tokio::spawn(engine.clone().follow_calendar()),
            tokio::spawn(engine.clone().ping_phones()),
            tokio::spawn(engine.clone().measure_myself()),
            tokio::spawn(engine.clone().switch_decks_by_themselves()),
            tokio::spawn(engine.clone().check_for_updates()),
            tokio::spawn(engine.clone().follow_scene_pictures()),
        ];
        {
            let starting = engine.clone();
            tokio::spawn(async move {
                let laptop = starting.inner.laptop.clone();
                let on = tokio::task::spawn_blocking(move || laptop.starts_with_windows())
                    .await
                    .unwrap_or(false);
                starting.change_view(|view| {
                    // A switch pressed meanwhile knows better than this older answer
                    if !starting.inner.start_switched.load(Ordering::SeqCst) {
                        view.starts_with_windows = on;
                    }
                });
            });
        }
        lock(&engine.inner.tasks).extend(tasks);
        engine.give_app_keys_their_icons();
        engine.refresh_sounds();
        // Recent runs from before the app last quit
        if let Ok(text) =
            std::fs::read_to_string(engine.folder().join(deck_core::routines::RUNS_FILE))
        {
            let runs = deck_core::routines::read_runs(&text);
            engine.change_view(|view| view.runs = runs);
        }
        Ok(engine)
    }

    /// What the window shows, kept up to date.
    pub fn view(&self) -> watch::Receiver<View> {
        self.inner.view.subscribe()
    }

    /// The view as it is now.
    pub fn snapshot(&self) -> View {
        self.inner.view.borrow().clone()
    }

    // The sound board, from the PC's Sounds page

    /// Show the board as it is now.
    pub fn refresh_sounds(&self) {
        let board = self.inner.hub.with_sounds(|library| {
            (
                library.sounds.clone(),
                library.master,
                library.both,
                library.pads,
                library.duck,
            )
        });
        if let Some((rows, master, both, pads, duck)) = board {
            self.change_view(|view| {
                view.sounds = rows;
                view.sounds_master = master;
                view.sounds_both = both;
                view.sounds_pads = pads;
                view.sounds_duck = duck;
            });
        }
    }

    /// Add the person's own sound file.
    /// Add a sound file under `named`, or under the file's own name when that is empty.
    pub fn add_sound(&self, file: &std::path::Path, named: &str) -> Result<String, String> {
        let data = std::fs::read(file).map_err(|_| "Couldn't read that file".to_string())?;
        let original = file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let kind = file
            .extension()
            .map(|kind| kind.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if deck_core::sounds::KINDS.contains(&kind.as_str()) && !deck_core::sounds::is_sound(file) {
            return Err(format!(
                "{} has no sound: save it again as MP3 or WAV",
                deck_core::sounds::short_name(&original)
            ));
        }
        if let Some(Some(same)) = self
            .inner
            .hub
            .change_sounds(|library| library.same_as(&data).map(|sound| sound.name.clone()))
        {
            return Err(format!("{original} is on your board already, as {same}"));
        }
        let added = self
            .inner
            .hub
            .change_sounds(|library| library.add(named, &original, &data))
            .ok_or("The sound board isn't open")??;
        self.refresh_sounds();
        Ok(added.name)
    }

    pub fn change_sound_volume(&self, id: &str, step: i64) {
        let _ = self.inner.hub.change_sounds(|library| {
            let now = library.get(id).map(|s| s.volume).unwrap_or(100);
            library.set_volume(id, (now + step) as f64)
        });
        self.refresh_sounds();
    }

    /// Rename a sound; phones get the new name at once, and the keys that play it too.
    pub fn rename_sound(&self, id: &str, name: &str) -> Result<(), String> {
        let names =
            |library: &deck_core::sounds::Library| library.get(id).map(|sound| sound.name.clone());
        let renamed = self.inner.hub.change_sounds(|library| {
            let was = names(library);
            library.rename(id, name).map(|()| (was, names(library)))
        });
        self.refresh_sounds();
        let renamed = renamed.unwrap_or_else(|| Err("Sounds aren't ready yet".into()))?;
        if let (Some(was), Some(now)) = renamed {
            let mut settings = (*self.snapshot().settings).clone();
            if was != now && settings.follow_rename("board.play", "sound", &was, &now) {
                self.save_settings(settings)?;
            }
        }
        Ok(())
    }

    pub fn change_sounds_master(&self, step: i64) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_master((library.master + step) as f64));
        self.refresh_sounds();
    }

    /// Put a sound in a group (empty: none). Phones get the new board at once.
    pub fn set_sound_group(&self, id: &str, group: &str) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_group(id, group));
        self.refresh_sounds();
    }

    /// Show a sound on the phones, or leave it off.
    pub fn set_sound_hidden(&self, id: &str, hidden: bool) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_hidden(id, hidden));
        self.refresh_sounds();
    }

    /// Move a sound's start by `step` ms; it never passes the end.
    pub fn change_sound_start(&self, id: &str, step: i64) {
        let result = self.inner.hub.change_sounds(|library| {
            let sound = library
                .get(id)
                .ok_or_else(|| "That sound is gone".to_string())?;
            let start = (sound.start_ms as i64 + step).max(0) as u64;
            let end = sound.end_ms;
            library.set_trim(id, start, end)
        });
        if let Some(Err(problem)) = result {
            self.tell(false, problem);
        }
        self.refresh_sounds();
    }

    /// Step how long a sound plays through `SOUND_LENGTHS`: a few seconds from its
    /// start, or the whole sound. Negative is shorter.
    pub fn change_sound_length(&self, id: &str, step: i64) {
        let _ = self.inner.hub.change_sounds(|library| {
            let sound = library
                .get(id)
                .ok_or_else(|| "That sound is gone".to_string())?;
            let now = sound.plays_for_ms();
            let at = SOUND_LENGTHS.iter().position(|l| *l == now).unwrap_or(0) as i64;
            let next = SOUND_LENGTHS[(at + step).clamp(0, SOUND_LENGTHS.len() as i64 - 1) as usize];
            let start = sound.start_ms;
            library.set_trim(id, start, next.map(|ms| start + ms))
        });
        self.refresh_sounds();
    }

    /// Fade a sound in and out, or not.
    pub fn set_sound_fade(&self, id: &str, fade: bool) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_fade(id, fade));
        self.refresh_sounds();
    }

    /// Quieter music while a sound plays, or not.
    pub fn set_sounds_duck(&self, duck: bool) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_duck(duck));
        self.refresh_sounds();
    }

    /// Play both, or stop the first.
    pub fn set_sounds_both(&self, both: bool) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_both(both));
        self.refresh_sounds();
    }

    /// The page as pads or a list.
    pub fn set_sounds_pads(&self, pads: bool) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.set_pads(pads));
        self.refresh_sounds();
    }

    /// A sound to a new place in the list (plan 7.1)
    pub fn move_sound(&self, id: &str, to: usize) {
        let _ = self
            .inner
            .hub
            .change_sounds(|library| library.move_to(id, to));
        self.refresh_sounds();
    }

    pub fn remove_sound(&self, id: &str) {
        let _ = self.inner.hub.change_sounds(|library| library.remove(id));
        self.refresh_sounds();
    }

    /// Take sounds off the board so it can be undone: what to hand back to
    /// [`Engine::put_sounds_back`].
    pub fn take_sounds(
        &self,
        ids: &[String],
    ) -> Result<Vec<(usize, deck_core::sounds::Sound)>, String> {
        let taken = self
            .inner
            .hub
            .change_sounds(|library| library.take(ids))
            .unwrap_or_else(|| Err("There is no sound board".into()));
        self.refresh_sounds();
        taken
    }

    pub fn put_sounds_back(&self, taken: Vec<(usize, deck_core::sounds::Sound)>) {
        let back = self
            .inner
            .hub
            .change_sounds(|library| library.put_back(taken));
        self.refresh_sounds();
        if let Some(Err(problem)) = back {
            self.tell(false, problem);
        }
    }

    /// The moment to undo has passed: the removed sounds' files go.
    pub fn clear_taken_sounds(&self) {
        let _ = self.inner.hub.with_sounds(|library| library.clear_taken());
    }

    pub fn play_sound(&self, id: &str) {
        let engine = self.clone();
        let id = id.to_string();
        self.inner.runtime.spawn(async move {
            let outcome = engine.inner.hub.play_sound(&id).await;
            engine.tell(outcome.ok, outcome.text);
        });
    }

    pub fn listen_to_sound(&self, id: &str) {
        let engine = self.clone();
        let id = id.to_string();
        self.inner.runtime.spawn(async move {
            let outcome = engine.inner.hub.listen_to_sound(&id).await;
            engine.tell(outcome.ok, outcome.text);
        });
    }

    pub fn stop_sound(&self) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let outcome = engine.inner.hub.stop_sound().await;
            engine.tell(outcome.ok, outcome.text);
        });
    }

    pub fn hub(&self) -> &Hub {
        &self.inner.hub
    }

    pub fn link(&self) -> &Link {
        &self.inner.link
    }

    /// The folder the app keeps its files in.
    pub fn folder(&self) -> &Path {
        &self.inner.folder
    }

    /// Stop: the phones are let go and OBS is left as it is. The stream carries on.
    pub fn stop(&self) {
        let _ = self.inner.stop.send(true);
        self.inner.hub.let_shortcuts_go();
        lock(&self.inner.announcer).take(); // goodbye to the home network
        self.inner.link.stop();
        for task in lock(&self.inner.tasks).drain(..) {
            task.abort();
        }
        if let Some(obs) = lock(&self.inner.obs).take() {
            self.inner.runtime.spawn(async move { obs.close().await });
        }
    }

    fn change_view(&self, change: impl FnOnce(&mut View)) {
        self.inner.view.send_modify(|view| {
            change(view);
            view.revision += 1;
        });
    }

    /// A live figure only (the stream's speed, the mic's level): the window redraws just
    /// those, not every page (plan 6.39).
    fn change_figures(&self, change: impl FnOnce(&mut View)) {
        self.inner.view.send_modify(change);
    }

    /// Settings › Start with Windows: Windows' own Run list, then what Windows says now.
    pub fn set_start_with_windows(&self, on: bool) {
        self.inner.start_switched.store(true, Ordering::SeqCst);
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let laptop = engine.inner.laptop.clone();
            let (done, now) = tokio::task::spawn_blocking(move || {
                let done = laptop.set_start_with_windows(on);
                (done, laptop.starts_with_windows())
            })
            .await
            .unwrap_or((Err("Windows didn't answer".into()), !on));
            engine.change_view(|view| view.starts_with_windows = now);
            match done {
                Ok(()) if on => engine.toast(true, "Starts with Windows, in the tray"),
                Ok(()) => engine.toast(true, "Won't start with Windows"),
                Err(words) => engine.toast(false, words),
            }
        });
    }

    /// Sounds › Where sounds play (final design): "stream", "mic" or "here". Into my mic
    /// looks for a virtual cable at once.
    pub fn set_sounds_where(&self, choice: &str) {
        self.change_settings(|settings| {
            settings.sounds_on_laptop = choice == "here";
            settings.sounds_into_mic = choice == "mic";
        });
        if choice == "mic" {
            self.check_cable();
        }
    }

    /// Look for a free virtual cable among the sound outputs OBS lists.
    pub fn check_cable(&self) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let found = engine
                .inner
                .hub
                .sound_outputs()
                .await
                .map(|outputs| deck_core::sounds::virtual_cable(&outputs));
            engine.change_view(|view| view.sound_cable = found);
        });
    }

    /// Help's "More on the website" (plan 6.66): the page's guide, in the browser.
    pub fn open_guide(&self, url: String) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let laptop = engine.inner.laptop.clone();
            let done = tokio::task::spawn_blocking(move || laptop.open_website(&url))
                .await
                .unwrap_or_else(|_| Err("Windows didn't answer".into()));
            if let Err(words) = done {
                engine.toast(false, words);
            }
        });
    }

    /// Windows' own notification settings, where Do not disturb is (final design, Before
    /// you go live): Windows doesn't tell other apps whether it's on, so this is a reminder.
    pub fn open_windows_notifications(&self) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let laptop = engine.inner.laptop.clone();
            let done =
                tokio::task::spawn_blocking(move || laptop.open_app("ms-settings:notifications"))
                    .await
                    .unwrap_or_else(|_| Err("Windows didn't answer".into()));
            if done.is_err() {
                engine.tell(false, "Windows didn't open its notification settings");
            }
        });
    }

    /// Settings › Download and Home's update card: the website's download page.
    pub fn open_download(&self) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let laptop = engine.inner.laptop.clone();
            let url = format!("{}/#download", deck_core::WEBSITE);
            let done = tokio::task::spawn_blocking(move || laptop.open_website(&url))
                .await
                .unwrap_or_else(|_| Err("Windows didn't answer".into()));
            if let Err(words) = done {
                engine.toast(false, words);
            }
        });
    }

    /// Scene pictures on keys, only while turned on: one small picture of the scene on
    /// air each time OBS puts a new one on air (never a stream of them). Turned off, the
    /// pictures go and OBS is asked for none.
    async fn follow_scene_pictures(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut taken: Option<String> = None;
        loop {
            tokio::select! {
                _ = tokio::time::sleep(self.inner.stats_every.min(Duration::from_secs(1))) => {}
                _ = stop.changed() => return,
            }
            if !self.inner.hub.settings().scene_pictures {
                if taken.take().is_some() || !self.inner.view.borrow().scene_pictures.is_empty() {
                    self.change_view(|view| view.scene_pictures.clear());
                }
                continue;
            }
            let scene = self.inner.view.borrow().state["scene"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            if scene.is_empty() || taken.as_deref() == Some(scene.as_str()) {
                continue;
            }
            let request = json!({
                "sourceName": scene,
                "imageFormat": "ppm",
                "imageWidth": deck_core::ppm::KEY_PICTURE_WIDTH,
            });
            let Ok(reply) = self
                .inner
                .runner
                .call_obs("GetSourceScreenshot", request)
                .await
            else {
                continue; // OBS closed or busy: try on the next scene change
            };
            taken = Some(scene.clone());
            if let Some(picture) =
                deck_core::ppm::from_obs(reply["imageData"].as_str().unwrap_or_default())
            {
                self.change_view(|view| {
                    view.scene_pictures.insert(scene, Arc::new(picture));
                });
            }
        }
    }

    /// The update check, only while turned on in Settings: once at start and once a day,
    /// one plain request for the website's version number. Nothing about you is sent,
    /// and nothing is downloaded: Home says a newer version is ready, with Download.
    async fn check_for_updates(self) {
        let mut stop = self.inner.stop.subscribe();
        // Woken by any change to the view, so switching the check off clears Home's note at
        // once rather than at the next 5-second look
        let mut changes = self.inner.view.subscribe();
        let mut asked: Option<std::time::Instant> = None;
        // Asked again at once when Beta versions is switched
        let mut asked_beta = None;
        loop {
            let (wanted, beta) = {
                let settings = self.inner.hub.settings();
                (settings.check_updates, settings.beta_updates)
            };
            let due = asked.is_none_or(|at| at.elapsed() >= Duration::from_secs(24 * 3600))
                || asked_beta != Some(beta);
            if !wanted {
                if asked.take().is_some() {
                    self.inner.hub.set_update(None);
                    self.change_view(|view| {
                        view.update = None;
                        view.update_unreached = false;
                    });
                }
            } else if due {
                asked = Some(std::time::Instant::now());
                asked_beta = Some(beta);
                let laptop = self.inner.laptop.clone();
                let url = format!("{}/version.json", deck_core::WEBSITE);
                let answer = tokio::task::spawn_blocking(move || laptop.fetch_text(&url))
                    .await
                    .ok()
                    .flatten();
                let data = answer.and_then(|text| serde_json::from_str::<Value>(&text).ok());
                let latest = data.as_ref().and_then(|data| {
                    deck_system::startup::offered(
                        deck_core::VERSION,
                        data["version"].as_str(),
                        data["stable"].as_str(),
                        beta,
                    )
                });
                // Its three changes only when the version offered is the newest one they're for
                let changes = data
                    .as_ref()
                    .filter(|data| {
                        latest.is_some() && data["version"].as_str() == latest.as_deref()
                    })
                    .map(|data| deck_core::hub::update_changes(&data["changes"]))
                    .unwrap_or_default();
                if data.is_some() {
                    self.inner
                        .hub
                        .set_update(latest.clone().map(|version| (version, changes.clone())));
                }
                let heard = data.is_some();
                self.change_view(|view| {
                    // No answer (no internet, or the site down): keep what it last knew
                    if heard {
                        view.update = latest;
                        view.update_changes = changes;
                        view.update_checked = Some(chrono::Local::now().timestamp());
                    }
                    view.update_unreached = !heard;
                });
            }
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(5)) => {}
                _ = changes.changed() => {}
                _ = stop.changed() => return,
            }
        }
    }

    /// Say something in the window's toast: an answer to what the person just did.
    pub fn tell(&self, ok: bool, text: impl Into<String>) {
        self.toast(ok, text);
    }

    fn toast(&self, ok: bool, text: impl Into<String>) {
        let serial = self.inner.toasts.fetch_add(1, Ordering::Relaxed) + 1;
        let toast = Toast {
            serial,
            ok,
            text: text.into(),
        };
        self.change_view(|view| view.toast = Some(toast));
    }

    /// One line for "What happened", newest first.
    fn log(&self, what: impl Into<String>, who: impl Into<String>, tone: &'static str) {
        let entry = LogEntry {
            at: now(),
            what: what.into(),
            who: who.into(),
            tone,
        };
        self.change_view(|view| {
            view.log.insert(0, entry);
            view.log.truncate(LOG_LINES);
        });
        self.keep_log();
    }

    fn keep_log(&self) {
        let days = self.inner.hub.settings().log_days;
        let log = self.inner.view.borrow().log.clone();
        save_log(&self.inner.folder, days, &log);
    }

    /// Settings › Privacy: how many days "What happened" keeps (0: until the app quits).
    pub fn set_log_days(&self, days: u32) -> Result<(), String> {
        if !deck_core::deck::LOG_DAYS.contains(&days) {
            return Err("That isn't a choice".into());
        }
        let mut settings = self.inner.hub.settings();
        settings.log_days = days;
        self.save_settings(settings)?;
        self.keep_log();
        Ok(())
    }

    /// What changed between two of OBS's confirmed states, worth a line in the log.
    fn log_state(&self, before: &Value, after: &Value) {
        let was = |field: &str| before[field] == true;
        let is = |field: &str| after[field] == true;
        if !was("live") && is("live") {
            self.log(
                "Stream started",
                after["scene"].as_str().unwrap_or_default(),
                "live",
            );
        } else if was("live") && !is("live") && after["obs"] == "connected" {
            let since = before["liveSince"].as_i64().unwrap_or_else(now);
            self.log(
                "Stream ended",
                format!("After {}", duration_words(now() - since)),
                "neutral",
            );
        }
        if !was("recording") && is("recording") {
            self.log("Recording started", "", "live");
        } else if was("recording") && !is("recording") && after["obs"] == "connected" {
            self.log("Recording stopped", "", "neutral");
        }
        if !was("canUndo") && is("canUndo") {
            self.log("Panic hid the stream", "Undo brings it back", "live");
        } else if was("canUndo") && !is("canUndo") {
            self.log("Put back as it was", "Undo after Panic", "ok");
        }
    }

    // What the window does, as a phone would

    /// Ask the hub as the window, and wait for its answer (the `ack`).
    pub async fn request(&self, mut message: Value) -> Value {
        let id = self.inner.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        message["id"] = json!(id);
        let (answer, answered) = oneshot::channel();
        lock(&self.inner.answers).insert(id, answer);
        self.inner.hub.handle(WINDOW, &message).await;
        answered.await.unwrap_or_else(
            |_| json!({"type": "ack", "id": id, "ok": false, "toast": "The app is closing"}),
        )
    }

    /// The same without waiting: for the window's buttons. The answer shows as a toast.
    pub fn send(&self, message: Value) {
        self.count_dismissal(&message);
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            engine.request(message).await;
        });
    }

    /// Run a routine now (Try it now, the palette, or its When). Recent runs say how it
    /// went; a routine that stops or can't start says so in the window too.
    pub fn run_routine(&self, id: &str, why: &str) {
        let engine = self.clone();
        let (id, why) = (id.to_string(), why.to_string());
        self.inner.runtime.spawn(async move {
            engine.run_routine_now(&id, &why).await;
        });
    }

    async fn run_routine_now(&self, id: &str, why: &str) {
        let name = self
            .inner
            .hub
            .settings()
            .routines
            .iter()
            .find(|r| r.id == id)
            .map(|r| r.name.clone())
            .unwrap_or_default();
        let outcome = self.inner.hub.run_routine(id).await;
        let text = match outcome.text.strip_suffix(" is still running its steps") {
            Some(other) => format!("Didn't start: {other} was running its steps"),
            None => outcome.text.clone(),
        };
        if !outcome.ok {
            self.tell(false, format!("{name}: {text}"));
        } else if why == routines_words::TRIED {
            self.tell(true, format!("{name}: done"));
        }
        self.note_run(&name, why, outcome.ok, &text);
    }

    fn note_run(&self, name: &str, why: &str, ok: bool, text: &str) {
        let run = deck_core::routines::Run {
            name: name.to_string(),
            why: why.to_string(),
            at: now(),
            ok,
            text: text.to_string(),
        };
        let mut runs = Vec::new();
        self.change_view(|view| {
            deck_core::routines::remember(&mut view.runs, run);
            runs = view.runs.clone();
        });
        // Kept in their own file, so Recent runs outlast a restart
        let _ = std::fs::write(
            self.folder().join(deck_core::routines::RUNS_FILE),
            deck_core::routines::write_runs(&runs),
        );
    }

    pub fn panic(&self) {
        self.send(json!({"type": "panic"}));
    }

    pub fn undo(&self) {
        self.send(json!({"type": "undo"}));
    }

    /// Press a key of the deck in use, as if on a phone: the Deck page, Ctrl+K and the
    /// mini deck. Counted for favourites like a phone's press.
    /// A bar key on the PC's deck (final design): set its sound's level, as a phone's drag
    /// does. The key then shows what OBS or Windows reads back.
    pub fn set_level(&self, key: &str, level: u8) {
        self.send(json!({"type": "level", "key": key, "volume": level}));
    }

    /// One step down (-1) or up (1) of an up and down bar, as a phone's − and + send.
    pub fn step(&self, key: &str, by: i8) {
        self.send(json!({"type": "level", "key": key, "step": by}));
    }

    /// Home's This call: "both" (mic and camera), "hand" or "leave", in the call app open.
    pub fn call(&self, what: &str) {
        if what == "both" {
            self.send(json!({"type": "call_both"}));
        } else {
            self.send(json!({"type": "call_step", "what": what}));
        }
    }

    pub fn press(&self, key: &str) {
        let deck = self.inner.hub.deck_message()["id"].clone();
        self.send(json!({"type": "press", "deck": deck, "key": key}));
    }

    /// A timer key started from its list on the PC's deck, as a phone's pick does.
    pub fn timer_pick(&self, key: &str, minutes: u32) {
        self.send(json!({"type": "timer", "key": key, "minutes": minutes}));
    }

    /// Try this key, from the editor: runs it, never counted for favourites.
    pub fn try_key(&self, key: &str) {
        let deck = self.inner.hub.deck_message()["id"].clone();
        self.send(json!({"type": "press", "deck": deck, "key": key, "try": true}));
    }

    /// Try a key that isn't saved yet: its steps as they are in the key panel.
    pub fn try_unsaved(&self, key: deck_core::deck::Key) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let outcome = engine.inner.hub.try_unsaved(&key).await;
            engine.tell(outcome.ok, outcome.text);
        });
    }

    /// The day number for favourites' counts (days since 1970, by the PC's clock).
    fn today() -> i64 {
        now().div_euclid(86_400)
    }

    /// The same day number, for the window's Suggestions.
    pub fn day_now() -> i64 {
        Self::today()
    }

    /// A press that worked: counted on this PC, unless Suggest my favourites is off.
    /// The phone already has its answer; the count and its file are written off to the
    /// side, so a tap never waits for the disk.
    fn count_press(&self, deck: &str, key: &str) {
        if self.inner.view.borrow().settings.suggestions_off {
            return;
        }
        let (deck, key) = (deck.to_string(), key.to_string());
        self.change_usage(move |usage| usage.record(&deck, &key, Self::today()));
    }

    /// Change the counts, then save and show them, off the caller's path. One change at
    /// a time, so the file always holds the latest counts.
    fn change_usage(&self, change: impl FnOnce(&mut deck_core::usage::Usage) + Send + 'static) {
        let engine = self.clone();
        self.inner.runtime.spawn_blocking(move || {
            let mut usage = lock(&engine.inner.usage);
            change(&mut usage);
            let _ = std::fs::write(
                engine.folder().join(deck_core::usage::FILE),
                deck_core::usage::write(&usage),
            );
            // Shown while still held, so a Forget the counts can't be undone by a late write
            let shown = Arc::new(usage.clone());
            engine.change_view(|view| view.usage = shown);
        });
    }

    /// What the Deck page may suggest now: never while live, never while turned off.
    pub fn favourites(&self) -> Option<deck_core::usage::Favourites> {
        let view = self.snapshot();
        if view.settings.suggestions_off
            || view.settings.quiet_mode
            || view.settings.profiles.is_empty()
        {
            return None;
        }
        view.usage.suggest(
            view.settings.profile(),
            Self::today(),
            crate::words::live_any(&view.state),
        )
    }

    /// Move them: the favourites go to the front of the deck's first page.
    pub fn move_favourites(&self) {
        let Some(found) = self.favourites() else {
            return;
        };
        let mut settings = (*self.snapshot().settings).clone();
        let Some(profile) = settings.profiles.iter_mut().find(|p| p.id == found.deck) else {
            return;
        };
        let ids: Vec<String> = found.keys.iter().map(|(id, _)| id.clone()).collect();
        deck_core::usage::move_to_front(profile, &ids);
        self.change_usage(|usage| usage.taken());
        match self.save_settings(settings) {
            Ok(()) => self.toast(true, "Your favourites are first now, on every phone."),
            Err(problem) => self.toast(false, problem),
        }
    }

    /// Not now: no suggestions for 14 days.
    pub fn favourites_not_now(&self) {
        self.change_usage(|usage| usage.not_now(Self::today()));
    }

    /// Tips and reminders › Turn back on: the favourites suggestion stopped by three Not
    /// nows may come again.
    pub fn suggestions_back_on(&self) {
        self.change_usage(|usage| usage.turn_back_on());
    }

    /// Home's newer version, Later: put away until a version after this one.
    pub fn update_later(&self) {
        let Some(version) = self.snapshot().update.clone() else {
            return;
        };
        self.change_settings(|settings| settings.update_later = version);
    }

    /// Settings › Forget the counts: the file goes, and every count with it.
    pub fn forget_counts(&self) {
        let file = self.folder().join(deck_core::usage::FILE);
        {
            let mut usage = lock(&self.inner.usage);
            match std::fs::remove_file(&file) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => {
                    return self.toast(false, format!("Couldn't forget the counts: {error}"))
                }
            }
            *usage = deck_core::usage::Usage::default();
            self.change_view(|view| view.usage = Arc::new(deck_core::usage::Usage::default()));
        }
        self.toast(
            true,
            "Forgotten. Nothing is counted until you press a key again.",
        );
    }

    /// Put a scene on air, as a scene key would (OBS's own list only: the hub checks).
    pub fn show_scene(&self, scene: &str) {
        self.send(json!({"type": "scene", "scene": scene}));
    }

    /// Start the stream after the person saw the check.
    pub fn go_live(&self, vertical: bool) {
        self.send(json!({"type": "go_live", "vertical": vertical}));
    }

    /// End what is on air: the stream, the vertical one, or both, after the person said yes.
    pub fn end_stream(&self) {
        let state = self.snapshot().state.clone();
        let mut ends = Vec::new();
        if state["live"] == true {
            ends.push("stream.stop");
        }
        if state["vertical"]["live"] == true {
            ends.push("vertical.stream.stop");
        }
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            for id in ends {
                let runner = &engine.inner.runner;
                let outcome = runner.run(&Action::new(id, &[]), true).await;
                engine.tell(outcome.ok, outcome.text);
            }
        });
    }

    /// One fix from the check: "unmute", "replay" or "micguard".
    pub fn fix(&self, what: &str) {
        self.send(json!({"type": "fix", "what": what}));
    }

    /// Ask OBS for its scene and source names, for the deck editor (OBS's own list:
    /// nothing is guessed). The view has them a moment later.
    pub fn fetch_names(&self) {
        let engine = self.clone();
        self.inner
            .runtime
            .spawn(async move { engine.read_names().await });
    }

    async fn read_names(&self) {
        let scenes = self.inner.hub.scenes();
        let runner = &self.inner.runner;
        let answer = runner.call_obs("GetInputList", Value::Null).await;
        let inputs = answer.unwrap_or_default()["inputs"].take();
        let (mut sources, mut kinds) = (Vec::new(), std::collections::BTreeMap::new());
        for input in inputs.as_array().into_iter().flatten() {
            let Some(name) = input["inputName"].as_str() else {
                continue;
            };
            sources.push(name.to_string());
            if let Some(kind) = input["inputKind"].as_str() {
                kinds.insert(name.to_string(), kind.to_string());
            }
        }
        // The filters each has: OBS answers one source at a time, a millisecond or so each
        let mut filters = std::collections::BTreeMap::new();
        for name in sources.iter().chain(&scenes).take(MOST_ASKED_FOR_FILTERS) {
            let asked = json!({"sourceName": name});
            let Ok(answer) = runner.call_obs("GetSourceFilterList", asked).await else {
                continue;
            };
            let names: Vec<String> = answer["filters"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|filter| filter["filterName"].as_str())
                .map(str::to_string)
                .collect();
            if !names.is_empty() {
                filters.insert(name.clone(), names);
            }
        }
        let (vertical, transitions) = self.inner.hub.vertical_scenes_and_transitions();
        self.change_view(|view| {
            view.names = crate::view::ObsNames {
                scenes,
                sources,
                kinds,
                filters,
                vertical,
                transitions,
            }
        });
    }

    /// OBS is here for the first time (the user's own, not the practice one): Panic gets
    /// its first steps, and a deck made before OBS was there gets its scene, mic and sound
    /// keys (beta.10's hand test: both stayed empty after the first setup).
    fn set_up_from_obs(&self) {
        let before = self.inner.hub.settings();
        let mut settings = before.clone();
        let scenes = self.inner.hub.scenes();
        let (mic, desktop) = self.inner.hub.sound_names();
        let words =
            crate::setup::first_panic(&mut settings, &scenes, mic.as_deref(), desktop.as_deref());
        crate::templates::fill_from_obs(&mut settings, &scenes, mic, desktop);
        if settings == before || self.save_settings(settings).is_err() {
            return;
        }
        if let Some(words) = words {
            self.log("Panic is set up", words, "ok");
        }
    }

    /// Settings › Other apps › Check (plan 9.8): OBS when it's in use, then every other
    /// app that's set up, each asked only things that change nothing.
    pub fn check_apps(&self) {
        if self.snapshot().checking_apps {
            return;
        }
        self.change_view(|view| view.checking_apps = true);
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let settings = engine.inner.hub.settings();
            let runner = &engine.inner.runner;
            let mut checks = Vec::new();
            if settings.use_obs {
                let safe = crate::setup::safe_scene(&settings);
                checks.push(runner.check_obs(safe.as_deref()).await);
            }
            checks.extend(runner.check_other_apps().await);
            // Call and chat apps (final design, Settings: other apps): open now or not, from
            // the programs Windows lists, and only those on this PC or open
            let laptop = engine.inner.laptop.clone();
            let (running, installed) = tokio::task::spawn_blocking(move || {
                (laptop.running_apps(), laptop.installed_apps())
            })
            .await
            .unwrap_or_default();
            checks.extend(crate::setup::call_app_checks(&running, &installed));
            if checks.is_empty() {
                checks.push(deck_core::runner::AppCheck {
                    name: "Nothing to check yet".into(),
                    ok: false,
                    words: "Type where an app is above, then press Check again".into(),
                });
            }
            engine.change_view(|view| {
                view.app_checks = checks;
                view.checking_apps = false;
            });
        });
    }

    /// Settings › Other apps › Philips Hue › Pair (plan 9.17): asks the bridge for a user
    /// name, which works only in the 30 seconds after its round button was pressed. The
    /// name is kept as Hue's token, on this PC only.
    pub fn pair_hue(&self) {
        if self.snapshot().pairing_hue {
            return;
        }
        let Some(at) = self.inner.hub.settings().connections.get("hue").cloned() else {
            self.toast(false, "Type where the Hue Bridge is first");
            return;
        };
        let app = deck_apps::App {
            token: false,
            ..*deck_apps::app("hue").expect("Hue is an app")
        };
        let at = match deck_apps::Connection::read(&app, &at, "") {
            Ok(at) => at,
            Err(problem) => return self.toast(false, problem),
        };
        self.change_view(|view| view.pairing_hue = true);
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let said = deck_apps::hue::pair(&at).await;
            engine.change_view(|view| view.pairing_hue = false);
            match said {
                Ok(user) => {
                    engine.change_settings(|settings| {
                        settings.connections.insert("hue.token".into(), user);
                    });
                    engine.toast(true, "Paired with the Hue Bridge");
                }
                // "isn't open": about reaching it, so it's named first
                Err(problem) if problem.starts_with(|c: char| c.is_lowercase()) => {
                    engine.toast(false, format!("The Hue Bridge {problem}"));
                }
                Err(problem) => engine.toast(false, problem),
            }
        });
    }

    /// The Start menu's apps and games, for an app key's list. Read on this PC only.
    pub fn fetch_apps(&self) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let laptop = engine.inner.laptop.clone();
            let apps = tokio::task::spawn_blocking(move || laptop.installed_apps())
                .await
                .unwrap_or_default();
            engine.change_view(|view| view.apps = apps);
        });
    }

    /// Programs with a window open now, for "Comes up by itself" to offer (plan 6.100).
    /// Only their file names, read on this PC.
    pub fn fetch_running(&self) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let laptop = engine.inner.laptop.clone();
            let mut running = tokio::task::spawn_blocking(move || laptop.running_apps())
                .await
                .unwrap_or_default();
            running.sort_by_key(|name| name.to_lowercase());
            running.dedup_by_key(|name| name.to_lowercase());
            engine.change_view(|view| view.running = running);
        });
    }

    /// A picture the person picked, made key-sized and kept: the key's new icon.
    pub fn add_picture(&self, file: &Path) -> Result<String, String> {
        deck_core::pictures::add_file(self.folder(), file)
    }

    /// A ready-made picture (plan 6.26) in the accent colour, kept like a picked one.
    pub fn ready_picture(&self, id: &str) -> Result<String, String> {
        let settings = self.snapshot().settings;
        let colour =
            crate::looks::accent_for(&settings.accent, settings.accent_hue, settings.accent_light)
                .0
                .accent;
        let (width, height, rgba) = deck_core::pictures::ready_made_pixels(id, colour)
            .ok_or("That picture isn't one of ours")?;
        deck_core::pictures::add_pixels(self.folder(), width, height, rgba)
    }

    /// The program's own icon, kept as a key picture: the app key's icon. `None` when
    /// Windows has none for it.
    pub fn program_icon(&self, path: &str) -> Option<String> {
        let (width, height, rgba) = self.inner.laptop.program_icon(path)?;
        deck_core::pictures::add_pixels(self.folder(), width, height, rgba).ok()
    }

    /// App keys made before keys had pictures (plan 7.2) take their program's own icon,
    /// once, so phones show the app's logo. Saved only when a key changed.
    pub fn give_app_keys_their_icons(&self) {
        let mut settings = (*self.snapshot().settings).clone();
        if deck_core::deck::give_app_keys_their_icons(&mut settings.profiles, |path| {
            self.program_icon(path)
        }) {
            let _ = self.save_settings(settings);
        }
    }

    /// The program a shortcut starts, as Windows reads it, for an app key.
    pub fn program_of_shortcut(&self, path: &str) -> Option<String> {
        self.inner.laptop.program_of_shortcut(path)
    }

    pub fn use_deck(&self, name: &str) {
        self.send(json!({"type": "profile", "name": name}));
    }

    /// Mic Guard asked about talking while muted: the mute is on purpose.
    pub fn meant_it(&self) {
        self.send(json!({"type": "mic_guard", "answer": "meant_it"}));
    }

    /// The hub's messages: the window's answers to it, news to the window and the
    /// phones, settings to save.
    async fn tee(
        self,
        mut out: mpsc::UnboundedReceiver<Outgoing>,
        phones: mpsc::UnboundedSender<Outgoing>,
    ) {
        while let Some(message) = out.recv().await {
            match message {
                Outgoing::To(phone, message) if phone == WINDOW => self.for_window(message),
                Outgoing::All(message) => {
                    self.news(&message);
                    let _ = phones.send(Outgoing::All(message));
                }
                Outgoing::Settings(settings) => self.saved_by_phone(*settings),
                Outgoing::Recap(recap) => self.keep_recap(*recap),
                Outgoing::Pressed(deck, key) => self.count_press(&deck, &key),
                Outgoing::PanicTook(ms) => self.in_report(|report| report.panic(ms)),
                Outgoing::Chat(phone, message) => self.heard_chat(&phone, &message),
                Outgoing::Giveaway(giveaway) => self.keep_giveaway(*giveaway),
                Outgoing::PickMode(id) => self.pick_mode(id.as_deref()),
                Outgoing::Meters(on) => {
                    if self.inner.testing_mic.swap(on, Ordering::Relaxed) != on {
                        self.listen_to_meters();
                    }
                }
                Outgoing::To(phone, message) if message["pressed"].is_string() => {
                    self.tapped(&phone, &message);
                    let _ = phones.send(Outgoing::To(phone, message));
                }
                other => {
                    let _ = phones.send(other);
                }
            }
        }
    }

    /// A phone tapped a key: until first run is done, its Try it step says how it went.
    fn tapped(&self, phone: &str, ack: &Value) {
        if self.inner.view.borrow().settings.welcomed {
            return;
        }
        let tap = crate::view::FirstTap {
            key: ack["pressed"].as_str().unwrap_or_default().to_string(),
            ok: ack["ok"] == true,
            words: ack["toast"].as_str().unwrap_or_default().to_string(),
            answers_ms: lock(&self.inner.health)
                .get(phone)
                .and_then(|health| health.answers_ms),
        };
        self.change_view(|view| view.first_tap = Some(tap));
    }

    /// First run's starting deck, from a template: it fills the deck when that is still
    /// empty, or comes in next to it, and is the deck in use after.
    pub fn pick_starting_deck(
        &self,
        id: &str,
        found: &crate::templates::Found,
    ) -> Result<String, String> {
        let template = crate::templates::template(id).ok_or("That deck isn't in the list")?;
        let mut settings = self.inner.hub.settings();
        let at = put_deck(&mut settings, template, found)?;
        settings.active = at;
        // Made before OBS's list was here: its scene keys come when OBS does
        settings.deck_waits_for_obs = if template.obs && found.scenes.is_empty() {
            settings.profiles[at].id.clone()
        } else {
            String::new()
        };
        let name = settings.profiles[at].name.clone();
        self.save_settings(settings)?;
        self.change_view(|view| view.first_tap = None);
        Ok(name)
    }

    /// First run, on the way to Your phone: a deck for each pick, the first one in use, so a
    /// phone paired there opens on keys. Picks changed on a way back: the decks made here
    /// for the old ones go.
    pub fn make_starting_decks(
        &self,
        uses: &[String],
        found: &crate::templates::Found,
    ) -> Result<(), String> {
        let wanted = crate::templates::for_picks(uses);
        let mut settings = self.inner.hub.settings();
        let filled = |settings: &Settings| -> Vec<String> {
            (settings.profiles.iter())
                .filter(|deck| deck.pages.iter().any(|page| !page.keys.is_empty()))
                .map(|deck| deck.name.clone())
                .collect()
        };
        let before = filled(&settings);
        for template in &wanted {
            put_deck(&mut settings, template, found)?;
        }
        // By name: a new deck gets its id only as it's saved
        let mut started = lock(&self.inner.started);
        started.extend(
            filled(&settings)
                .into_iter()
                .filter(|name| !before.contains(name)),
        );
        let named = |deck: &deck_core::deck::Profile| {
            (wanted.iter()).any(|template| deck.name.eq_ignore_ascii_case(template.name))
        };
        settings
            .profiles
            .retain(|deck| named(deck) || !started.contains(&deck.name));
        drop(started);
        settings.active = (settings.profiles.iter())
            .position(|deck| deck.name.eq_ignore_ascii_case(wanted[0].name))
            .unwrap_or_default();
        // As pick_starting_deck: scene keys come when OBS does
        settings.deck_waits_for_obs = (wanted.iter())
            .find(|template| template.obs && found.scenes.is_empty())
            .and_then(|template| {
                (settings.profiles.iter())
                    .find(|deck| deck.name.eq_ignore_ascii_case(template.name))
            })
            .map(|deck| deck.id.clone())
            .unwrap_or_default();
        self.save_settings(settings)?;
        self.change_view(|view| view.first_tap = None);
        Ok(())
    }

    fn for_window(&self, message: Value) {
        match message["type"].as_str() {
            Some("ack") => {
                let text = message["toast"].as_str().unwrap_or_default().to_string();
                if !text.is_empty() {
                    self.toast(message["ok"] == true, text);
                }
                let id = message["id"].as_u64().unwrap_or_default();
                if let Some(answer) = lock(&self.inner.answers).remove(&id) {
                    let _ = answer.send(message);
                }
            }
            Some("progress") => {
                let (step, of) = (&message["step"], &message["of"]);
                self.toast(true, format!("Step {step} of {of}"));
            }
            _ => {}
        }
    }

    /// News for every phone is news for the window too.
    fn news(&self, message: &Value) {
        let hub = &self.inner.hub;
        match message["type"].as_str() {
            Some("state") => {
                let check = hub.check(false);
                let before = self.inner.view.borrow().state.clone();
                self.change_view(|view| {
                    view.state = message.clone();
                    view.check = check;
                });
                self.log_state(&before, message);
            }
            Some("deck") => {
                let settings = Arc::new(hub.settings());
                self.change_view(|view| view.settings = settings);
            }
            Some("alert") => {
                let kind = message["kind"].as_str().unwrap_or_default().to_string();
                let text = message["text"].as_str().unwrap_or_default().to_string();
                let tone = if kind == "talking" { "live" } else { "warn" };
                let who = if deck_core::health::is_stream(&kind) {
                    "Stream"
                } else {
                    "Mic Guard"
                };
                self.log(format!("{who}: {text}"), "", tone);
                if !self.inner.view.borrow().alerts.contains_key(&kind) {
                    self.in_report(|report| report.warnings += 1);
                }
                self.change_view(|view| {
                    view.alerts.insert(kind, text);
                });
            }
            // Show a message: a pop-up by the clock, over whatever is open (tray_alerts)
            Some("toast") => {
                let message = Toast {
                    serial: self.inner.toasts.fetch_add(1, Ordering::Relaxed) + 1,
                    ok: true,
                    text: message["text"].as_str().unwrap_or_default().to_string(),
                };
                self.change_view(|view| view.message = Some(message));
            }
            Some("alert_clear") => {
                let kind = message["kind"].as_str().unwrap_or_default();
                self.change_view(|view| {
                    view.alerts.remove(kind);
                });
            }
            _ => {}
        }
    }

    // Giveaway (plan 7.8)

    /// A giveaway changed: keep it on this PC (entries are saved as they come), and show it.
    fn keep_giveaway(&self, giveaway: deck_core::giveaway::Giveaway) {
        let folder = self.inner.folder.join(deck_core::giveaway::FOLDER);
        if let Err(error) = deck_core::giveaway::save(&folder, &giveaway) {
            self.toast(false, format!("Couldn't keep the giveaway: {error}"));
        }
        self.change_view(|view| {
            view.giveaways
                .retain(|kept| kept.started != giveaway.started);
            view.giveaways.insert(0, giveaway);
            view.giveaways.truncate(deck_core::giveaway::KEEP);
        });
    }

    /// Streaming › Giveaway's buttons (plan 7.8): "start", "draw" or "end". The hub says
    /// what happened, as a key's toast does.
    pub fn giveaway_do(&self, what: &str) {
        let hub = &self.inner.hub;
        let outcome = match what {
            "start" => hub.start_giveaway(),
            "draw" => hub.draw_winner(),
            _ => hub.end_giveaway(),
        };
        self.toast(outcome.ok, outcome.text);
    }

    /// Spin to the end (Last one left): spin, wait for the wheel and the name that's out
    /// to show, and spin again, until someone wins, a spin fails, or Stop.
    pub fn giveaway_spin_to_end(&self) {
        let run = self.inner.spin_run.fetch_add(1, Ordering::SeqCst) + 1;
        self.change_view(|view| view.giveaway_auto = true);
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let still = |engine: &Engine| engine.inner.spin_run.load(Ordering::SeqCst) == run;
            while still(&engine) {
                if !engine.inner.hub.can_spin() {
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    if engine.inner.hub.giveaway().is_none() {
                        break;
                    }
                    continue;
                }
                let outcome = engine.inner.hub.draw_winner();
                engine.toast(outcome.ok, outcome.text);
                let won = engine
                    .inner
                    .hub
                    .giveaway()
                    .and_then(|giveaway| giveaway.spin)
                    .is_some_and(|spin| spin.winner.is_some());
                if !outcome.ok || won {
                    break;
                }
                // The wheel turns, then shows who is out for a moment
                let seconds = engine.inner.hub.settings().giveaway_spin;
                tokio::time::sleep(Duration::from_secs(u64::from(seconds) + 4)).await;
            }
            if still(&engine) {
                engine.change_view(|view| view.giveaway_auto = false);
            }
        });
    }

    /// Stop Spin to the end: the spin under way finishes; no more follow.
    pub fn giveaway_stop_spinning(&self) {
        self.inner.spin_run.fetch_add(1, Ordering::SeqCst);
        self.change_view(|view| view.giveaway_auto = false);
    }

    /// Take a name out of the giveaway by hand.
    pub fn giveaway_remove(&self, name: &str, platform: &str) {
        if self.inner.hub.remove_entry(name, platform) {
            self.toast(true, format!("{name} removed from the giveaway"));
        }
    }

    /// Open the giveaway wheel's page in the browser, to see it before OBS does.
    pub fn giveaway_preview(&self, address: &str) {
        if let Err(problem) = self.inner.laptop.open_website(address) {
            self.toast(false, problem);
        }
    }

    /// Copy what to tell chat before a giveaway, or the winner's name.
    pub fn giveaway_copy(&self, text: &str, done: &str) {
        match self.inner.laptop.copy_text(text) {
            Ok(()) => self.toast(true, done.to_string()),
            Err(problem) => self.toast(false, problem),
        }
    }

    // After the stream

    fn recap_folder(&self) -> PathBuf {
        self.inner.folder.join(recap::FOLDER)
    }

    /// A stream's recap changed: keep it on this PC, and show it.
    fn keep_recap(&self, recap: Recap) {
        if let Err(error) = recap::save(&self.recap_folder(), &recap) {
            self.toast(false, format!("Couldn't keep the stream's marks: {error}"));
        }
        self.change_view(|view| {
            view.recaps.retain(|kept| kept.started != recap.started);
            view.recaps.insert(0, recap);
            view.recaps
                .sort_by_key(|kept| std::cmp::Reverse(kept.started));
        });
    }

    /// Rename a mark of a stream, live or ended.
    pub fn rename_mark(&self, started: i64, index: usize, name: &str) -> Result<(), String> {
        if self.inner.hub.rename_mark(started, index, name) {
            return Ok(()); // the hub sends the renamed recap back
        }
        self.change_recap(started, |recap| {
            recap
                .rename(index, name)
                .then_some(())
                .ok_or("A mark needs a name".to_string())
        })
    }

    /// Leave a scene change out of a stream's chapters, or put it back (Home's and
    /// Chapters' bars): kept in that stream's file, so Copy and the list agree. Gives
    /// the scene's name, for the line that says so.
    pub fn leave_out_scene(
        &self,
        started: i64,
        vertical: bool,
        index: usize,
        out: bool,
    ) -> Result<String, String> {
        let scene = self
            .inner
            .view
            .borrow()
            .recaps
            .iter()
            .find(|kept| kept.started == started)
            .and_then(|kept| {
                let scenes = if vertical {
                    &kept.vertical
                } else {
                    &kept.scenes
                };
                scenes.get(index).map(|scene| scene.name.trim().to_string())
            })
            .ok_or("That scene isn't kept any more")?;
        let scene = if scene.is_empty() {
            "That scene".to_string()
        } else {
            scene
        };
        if self
            .inner
            .hub
            .leave_out_scene(started, vertical, index, out)
        {
            return Ok(scene); // the hub sends the changed recap back
        }
        self.change_recap(started, |recap| {
            recap.leave_out(vertical, index, out);
            Ok(())
        })?;
        Ok(scene)
    }

    /// Change a kept stream's recap, save its file and show it.
    fn change_recap(
        &self,
        started: i64,
        change: impl FnOnce(&mut deck_core::recap::Recap) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut recap = self
            .inner
            .view
            .borrow()
            .recaps
            .iter()
            .find(|kept| kept.started == started)
            .cloned()
            .ok_or("That stream isn't kept any more")?;
        change(&mut recap)?;
        recap::save(&self.recap_folder(), &recap).map_err(|e| e.to_string())?;
        self.change_view(|view| {
            if let Some(kept) = view.recaps.iter_mut().find(|kept| kept.started == started) {
                *kept = recap;
            }
        });
        Ok(())
    }

    /// Put a snippet key's words on the clipboard, with {date}, {time} and {day} filled
    /// in (the command palette: its window is in front, so typing would land in it).
    pub fn copy_snippet(&self, key: &str) {
        let text = self
            .inner
            .view
            .borrow()
            .settings
            .profile()
            .every_key()
            .into_iter()
            .find(|found| found.id == key)
            .and_then(|found| match &found.body {
                deck_core::deck::Body::Steps(steps) => steps
                    .iter()
                    .find(|step| step.id == "text")
                    .and_then(|step| step.field("text"))
                    .map(str::to_string),
                deck_core::deck::Body::Folder(_) => None,
            });
        let Some(text) = text else {
            return self.toast(false, "That key isn't on this deck any more");
        };
        let filled = deck_core::runner::fill_in(&text, chrono::Local::now());
        match self.inner.laptop.copy_text(&filled) {
            Ok(()) => self.toast(true, "Snippet copied. Paste it with Ctrl+V."),
            Err(problem) => self.toast(false, problem),
        }
    }

    /// After the stream › Make it a key: add the key to the first page of the deck in
    /// use with room for it.
    pub fn make_key(&self, made: &deck_core::recap::Suggestion) {
        self.add_made_key(made);
    }

    /// Add a made key; the deck's and the key's ids once it's saved, for Undo.
    fn add_made_key(&self, made: &deck_core::recap::Suggestion) -> Option<(String, String)> {
        let fields: Vec<(&str, &str)> = made
            .fields
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        let key = deck_core::deck::Key::new(
            &made.label,
            deck_core::deck::Action::new(made.action, &fields),
        );
        let mut settings = (*self.snapshot().settings).clone();
        let active = settings.active.min(settings.profiles.len() - 1);
        let room = settings.profiles[active]
            .pages
            .iter_mut()
            .find(|page| page.keys.len() < deck_core::deck::MAX_KEYS_PER_PAGE);
        let Some(page) = room else {
            self.toast(
                false,
                "This deck is full. Make room on the Deck page first.",
            );
            return None;
        };
        let page_name = page.name.clone();
        let added = (settings.profiles[active].id.clone(), key.id.clone());
        let deck_id = added.0.clone();
        if let Some(page) = settings
            .profiles
            .iter_mut()
            .find(|profile| profile.id == deck_id)
            .and_then(|profile| {
                profile
                    .pages
                    .iter_mut()
                    .find(|page| page.keys.len() < deck_core::deck::MAX_KEYS_PER_PAGE)
            })
        {
            page.keys.push(key);
        }
        match self.save_settings(settings) {
            Ok(()) => {
                self.toast(true, format!("Added {} to {page_name}.", made.label));
                Some(added)
            }
            Err(problem) => {
                self.toast(false, problem);
                None
            }
        }
    }

    /// Settings › Suggestions (final design, "Suggestions you control"): up to three now.
    pub fn suggestions(&self) -> Vec<deck_core::suggest::Offer> {
        let view = self.snapshot();
        deck_core::suggest::offers(
            &view.usage,
            &view.settings,
            view.recaps.first(),
            Self::today(),
            crate::words::live_any(&view.state),
        )
    }

    /// Take a suggestion: it does its one thing, which goes at the top of the done list
    /// with its Undo.
    pub fn take_suggestion(&self, index: usize) {
        let Some(offer) = self.suggestions().into_iter().nth(index) else {
            return;
        };
        let done = if let Some(found) = offer.favourites {
            let view = self.snapshot();
            let Some(profile) = view.settings.profiles.iter().find(|p| p.id == found.deck) else {
                return;
            };
            let before = deck_core::suggest::first_page_order(profile);
            let names: Vec<&str> = found.keys.iter().map(|(_, label)| label.as_str()).collect();
            self.move_favourites();
            deck_core::suggest::Done {
                words: format!("Put {} first", names.join(", ")),
                undo: deck_core::suggest::Undo::Order {
                    deck: found.deck.clone(),
                    keys: before,
                },
            }
        } else if let Some(made) = offer.key {
            let Some((deck, key)) = self.add_made_key(&made) else {
                return;
            };
            deck_core::suggest::Done {
                words: format!("Added a key for {}", made.label),
                undo: deck_core::suggest::Undo::Remove { deck, key },
            }
        } else {
            return;
        };
        self.change_usage(move |usage| deck_core::suggest::record(usage, done));
    }

    /// Never: that kind of suggestion doesn't come again.
    pub fn never_suggest(&self, kind: &str) {
        if deck_core::suggest::KINDS.contains(&kind) {
            let kind = kind.to_string();
            self.change_usage(move |usage| {
                usage.never.insert(kind);
            });
        }
    }

    /// Undo from the done list: what that suggestion did is put back, and it leaves the list.
    pub fn undo_suggestion(&self, index: usize) {
        let Some(done) = self.snapshot().usage.done.get(index).cloned() else {
            return;
        };
        let mut settings = (*self.snapshot().settings).clone();
        if !deck_core::suggest::undo(&mut settings, &done.undo) {
            self.toast(
                false,
                "That's already gone, so there's nothing to put back.",
            );
        } else if let Err(problem) = self.save_settings(settings) {
            return self.toast(false, problem);
        } else {
            self.toast(true, format!("Put back: {}.", done.words));
        }
        self.change_usage(move |usage| {
            if usage.done.get(index) == Some(&done) {
                usage.done.remove(index);
            }
        });
    }

    /// Learn from how I use the app: off deletes what was learned, and nothing is counted
    /// until it's on again.
    pub fn set_learning(&self, on: bool) {
        self.change_settings(|settings| settings.suggestions_off = !on);
        if !on {
            self.forget_counts();
        }
    }

    /// After the stream › Next time: keep the note for the next check (empty clears it).
    pub fn set_next_time(&self, note: &str) {
        let note: String = note
            .trim()
            .chars()
            .take(deck_core::deck::NOTE_MAX)
            .collect();
        self.change_settings(|settings| settings.next_time = note);
    }

    /// Put a stream's chapters on the clipboard, for the video's description: the
    /// horizontal stream's, or the vertical one's (plan 6.23).
    pub fn copy_chapters(&self, started: i64, vertical: bool) {
        let found = self
            .inner
            .view
            .borrow()
            .recaps
            .iter()
            .find(|kept| kept.started == started)
            .map(|recap| {
                if vertical {
                    recap.vertical_chapters().text()
                } else {
                    recap.chapters().text()
                }
            });
        match found.map(|text| self.inner.laptop.copy_text(&text)) {
            Some(Ok(())) => self.toast(
                true,
                "Chapters copied. Paste them into the video description.",
            ),
            Some(Err(problem)) => self.toast(false, problem),
            None => self.toast(false, "That stream isn't kept any more"),
        }
    }

    /// Put a stream's every scene change on the clipboard (plan 6.46).
    pub fn copy_scenes(&self, started: i64, vertical: bool) {
        let found = self
            .inner
            .view
            .borrow()
            .recaps
            .iter()
            .find(|kept| kept.started == started)
            .map(|recap| recap.scene_list(vertical));
        match found.map(|text| self.inner.laptop.copy_text(&text)) {
            Some(Ok(())) => self.toast(
                true,
                "Scene changes copied. Paste them into the video description.",
            ),
            Some(Err(problem)) => self.toast(false, problem),
            None => self.toast(false, "That stream isn't kept any more"),
        }
    }

    /// Open the folder of a clip OBS saved in a stream, with the clip picked.
    pub fn show_clip(&self, started: i64, index: usize) {
        let path = self
            .inner
            .view
            .borrow()
            .recaps
            .iter()
            .find(|kept| kept.started == started)
            .and_then(|recap| recap.clips.get(index))
            .map(|clip| clip.from.clone());
        // The vertical canvas's clips name no file
        if path.as_deref() == Some("") {
            self.toast(
                false,
                "The vertical plugin keeps its clips in its own folder",
            );
            return;
        }
        match path.map(|path| self.inner.laptop.show_file(&path)) {
            Some(Ok(())) => {}
            Some(Err(problem)) => self.toast(false, problem),
            None => self.toast(false, "That clip isn't kept any more"),
        }
    }

    // The deck and settings

    /// The decks and settings as the app uses them now.
    pub fn settings(&self) -> Settings {
        self.inner.hub.settings()
    }

    /// A phone passed chat on (plan 7.4): the chat overlay shows its new lines.
    fn heard_chat(&self, phone: &str, message: &Value) {
        let now = Instant::now();
        let shown = {
            let mut chat = lock(&self.inner.chat);
            chat.heard(phone, message, now).then(|| {
                (
                    Arc::new(chat.lines.iter().cloned().collect::<Vec<_>>()),
                    chat.trouble.clone(),
                )
            })
        };
        match shown {
            Some((lines, trouble)) => self.change_view(|view| {
                view.chat = lines;
                view.chat_trouble = trouble;
                view.chat_heard = Some(now);
            }),
            // Only a heartbeat: no redraw of every page, just the time
            None => self.change_figures(|view| view.chat_heard = Some(now)),
        }
    }

    /// Use and save new settings from the window (the deck editor, Settings).
    /// Change the settings from any thread (a shortcut, a floating window), and save.
    pub fn change_settings(&self, change: impl FnOnce(&mut Settings)) {
        let mut settings = (*self.snapshot().settings).clone();
        change(&mut settings);
        if let Err(problem) = self.save_settings(settings) {
            self.tell(false, problem);
        }
    }

    pub fn save_settings(&self, settings: Settings) -> Result<(), String> {
        self.write(&settings)?;
        let watch_meters = settings.mic_guard.on != self.inner.hub.settings().mic_guard.on;
        let use_obs = settings.use_obs != self.inner.hub.settings().use_obs;
        let before = self.inner.hub.settings();
        let new_chat = (&before.chat_twitch, &before.chat_youtube, &before.chat_kick)
            != (
                &settings.chat_twitch,
                &settings.chat_youtube,
                &settings.chat_kick,
            );
        if new_chat {
            // Lines read for the old channels go with them
            lock(&self.inner.chat).clear();
            self.change_view(|view| {
                view.chat = Arc::default();
                view.chat_trouble.clear();
            });
        }
        let shown = Arc::new(settings.clone());
        self.change_view(|view| view.settings = shown); // the window sees its own save at once
        self.inner.hub.change_settings(settings);
        if watch_meters {
            self.listen_to_meters();
        }
        if use_obs {
            self.inner.obs_wake.notify_one();
        }
        Ok(())
    }

    fn write(&self, settings: &Settings) -> Result<(), String> {
        if !self.inner.writable.load(Ordering::Relaxed) {
            return Err("Your deck file is from a newer version of the app, so nothing is saved over it. Update the app.".into());
        }
        // One automatic copy a day, of the decks as they were before today's first change
        let path = &self.inner.deck_path;
        if path.exists() && store::wants_daily_backup(path) {
            let _ = store::back_up(path, &self.inner.hub.settings(), true);
        }
        store::save(&self.inner.deck_path, settings)
            .map_err(|error| format!("Couldn't save your deck: {error}"))
    }

    /// Save the deck in use (or every deck) to a deck file. Gives the words to show.
    pub fn export_decks(
        &self,
        every: bool,
        to: &std::path::Path,
        password: &str,
    ) -> Result<String, String> {
        let settings = self.inner.hub.settings();
        let only = (!every).then_some(settings.active);
        let mut text = serde_json::to_string_pretty(&deck_core::share::export(&settings, only))
            .map_err(|error| error.to_string())?;
        text.push('\n');
        let bytes = if password.is_empty() {
            text.into_bytes()
        } else {
            crate::locked::lock(text.as_bytes(), password)?
        };
        store::write_whole_file(to, &bytes)
            .map_err(|error| format!("Couldn't save the file: {error}"))?;
        Ok(format!(
            "Saved {}",
            to.file_name().unwrap_or_default().to_string_lossy()
        ))
    }

    /// Report a problem (plan 10.5): the person's words, the versions and, if they want it,
    /// what the app noted, on the clipboard for the person to send themselves.
    pub fn copy_problem_report(&self, did: &str, happened: &str, with_log: bool) {
        let report = crate::report::text(did, happened, with_log, &self.inner.view.borrow());
        match self.inner.laptop.copy_text(&report) {
            Ok(()) => self.toast(true, "Report copied. Paste it where you ask for help."),
            Err(problem) => self.toast(false, problem),
        }
    }

    /// Home › Copy report (plan 10.3): what went wrong last time and "What happened", phone
    /// names hidden, on the clipboard for the person to send us themselves.
    pub fn copy_crash_report(&self) {
        let (crash, log) = {
            let view = self.inner.view.borrow();
            (view.crash.clone(), view.log.clone())
        };
        let Some(crash) = crash else { return };
        let report = crate::crash::report(&crash, &log);
        match self.inner.laptop.copy_text(&report) {
            Ok(()) => {
                self.forget_crash();
                self.toast(
                    true,
                    "Report copied. Send it to us: the contact is on the website",
                );
            }
            Err(words) => self.toast(false, words),
        }
    }

    /// Home › Not now: the error report is put away for good.
    pub fn forget_crash(&self) {
        crate::crash::forget(&self.inner.folder);
        self.change_view(|view| view.crash = None);
    }

    /// Save app logs (plan 6.74): "What happened" with phone names as stand-ins, locked
    /// when a password is given. Gives the words to show.
    pub fn save_logs(&self, to: &std::path::Path, password: &str) -> Result<String, String> {
        let log = self.inner.view.borrow().log.clone();
        let text = logs_text(&log);
        let bytes = if password.is_empty() {
            text.into_bytes()
        } else {
            crate::locked::lock(text.as_bytes(), password)?
        };
        store::write_whole_file(to, &bytes)
            .map_err(|error| format!("Couldn't save the logs: {error}"))?;
        Ok(format!(
            "Saved {}",
            to.file_name().unwrap_or_default().to_string_lossy()
        ))
    }

    /// Read a deck file, to show what's in it before anything is added.
    pub fn read_deck_file(
        &self,
        from: &std::path::Path,
        password: &str,
    ) -> Result<deck_core::share::Incoming, String> {
        let mut bytes =
            std::fs::read(from).map_err(|error| format!("Couldn't read the file: {error}"))?;
        if crate::locked::is_locked(&bytes) {
            if password.is_empty() {
                return Err("That file is locked: type its password first".into());
            }
            bytes = crate::locked::unlock(&bytes, password)?;
        }
        let name = from
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        deck_core::share::read_named(&bytes, &name, &self.inner.hub.settings())
    }

    /// Add the decks read from a file, after the person said yes.
    /// `turn_on`: the switched-off modules their keys need come on too, as the person chose.
    pub fn add_decks(
        &self,
        incoming: deck_core::share::Incoming,
        turn_on: bool,
    ) -> Result<String, String> {
        let mut settings = self.inner.hub.settings();
        let count = incoming.decks.len();
        deck_core::share::add(&mut settings, incoming, turn_on);
        self.save_settings(settings)?;
        Ok(if count == 1 {
            "Added 1 deck".into()
        } else {
            format!("Added {count} decks")
        })
    }

    /// Every backup, newest first.
    pub fn backups(&self) -> Vec<store::Backup> {
        store::backups(&self.inner.deck_path)
    }

    /// A copy kept until removed.
    pub fn back_up_now(&self) -> Result<(), String> {
        store::back_up(&self.inner.deck_path, &self.inner.hub.settings(), false)
            .map(|_| ())
            .map_err(|error| format!("Couldn't make a backup: {error}"))
    }

    /// Deletes one backup (plan 6.75a); the question was asked on screen.
    pub fn remove_backup(&self, backup: &std::path::Path) -> Result<(), String> {
        store::remove_backup(&self.inner.deck_path, backup)
            .map_err(|error| format!("Couldn't delete that backup: {error}"))
    }

    /// Put a backup's decks and settings back. What's here now is kept as a backup first.
    pub fn restore(&self, backup: &std::path::Path) -> Result<(), String> {
        let settings = store::read_backup(backup)?;
        self.back_up_now()?;
        self.save_settings(settings)
    }

    /// A phone changed the settings (switched decks, turned Mic Guard on): save them.
    fn saved_by_phone(&self, settings: Settings) {
        let meters = settings.mic_guard.on;
        if let Err(problem) = self.write(&settings) {
            self.toast(false, problem);
        }
        self.change_view(|view| view.settings = Arc::new(settings));
        if meters {
            self.listen_to_meters();
        }
    }

    // Phones

    fn refresh_phones(&self) {
        let connected = self.inner.link.connected();
        let phones: Vec<PhoneView> = self
            .inner
            .link
            .paired()
            .into_iter()
            .map(|phone| PhoneView {
                health: if connected.contains(&phone.id) {
                    lock(&self.inner.health).get(&phone.id).cloned()
                } else {
                    None
                },
                connected: connected.contains(&phone.id),
                id: phone.id,
                name: phone.name,
                paired: phone.paired,
                seen: phone.seen,
            })
            .collect();
        self.change_view(|view| view.phones = phones);
    }

    /// Show a QR code to pair a phone: its link, with a fresh one-time ticket.
    pub fn show_pairing(&self) -> String {
        let link = self.new_ticket();
        self.change_view(|view| view.pairing = Some(link.clone()));
        self.check_network();
        link
    }

    /// Is Windows hiding this PC from phones? Asked aside: it takes Windows a moment.
    fn check_network(&self) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let laptop = engine.inner.laptop.clone();
            let public = tokio::task::spawn_blocking(move || laptop.network_is_public())
                .await
                .ok()
                .flatten()
                .unwrap_or(false);
            if engine.inner.view.borrow().link.public_network != public {
                engine.change_view(|view| view.link.public_network = public);
            }
        });
    }

    /// The QR code is put away: its ticket stops being renewed (and runs out by itself).
    pub fn hide_pairing(&self) {
        lock(&self.inner.pairing).take();
        self.change_view(|view| {
            view.pairing = None;
            view.browser_pairing = None;
            view.just_paired.clear();
        });
    }

    fn new_ticket(&self) -> String {
        let ticket = self.inner.link.new_ticket();
        let addresses = network::home_addresses();
        let link = self.inner.link.pair_link(&ticket, &addresses);
        // The same ticket opens the deck in a web browser (plan 9.19), at the likeliest address
        let browser = addresses
            .first()
            .map(|address| self.inner.link.web_link(&ticket, address));
        *lock(&self.inner.pairing) = Some((ticket, Instant::now()));
        self.change_view(|view| {
            view.link.addresses = addresses;
            view.browser_pairing = browser;
        });
        link
    }

    /// Add a phone › Use a web browser › Copy address (plan 9.19): the address with its
    /// one-time ticket, to paste on the tablet or computer that will show the deck.
    pub fn copy_browser_link(&self) {
        let Some(address) = self.snapshot().browser_pairing else {
            self.toast(
                false,
                "This PC isn't on a home network, so a browser can't reach it.",
            );
            return;
        };
        match self.inner.laptop.copy_text(&address) {
            Ok(()) => self.toast(
                true,
                "Address copied. Open it in the other device's browser within 5 minutes.",
            ),
            Err(problem) => self.toast(false, problem),
        }
    }

    /// The person's answer to "pair this phone?" (matching numbers).
    pub fn answer_pairing(&self, yes: bool) -> bool {
        let answered = self.inner.link.answer_pairing(yes);
        self.change_view(|view| view.asking = None);
        answered
    }

    /// Unpair a phone: it is let go at once and can't sign in again.
    pub fn forget_phone(&self, phone: &str) -> bool {
        let gone = self.inner.link.forget(phone);
        self.drop_jobs(|id| id == phone);
        self.refresh_phones();
        gone
    }

    /// A removed phone's job goes with it.
    fn drop_jobs(&self, gone: impl Fn(&str) -> bool) {
        let mut settings = self.inner.hub.settings();
        let before = settings.phone_jobs.len();
        settings.phone_jobs.retain(|id, _| !gone(id));
        if settings.phone_jobs.len() != before {
            if let Err(problem) = self.save_settings(settings) {
                self.tell(false, problem);
            }
        }
    }

    /// Unpair every phone. Each must pair again.
    pub fn forget_all_phones(&self) -> usize {
        let ids: Vec<String> = self.inner.link.paired().into_iter().map(|p| p.id).collect();
        let gone = ids.iter().filter(|id| self.inner.link.forget(id)).count();
        self.drop_jobs(|_| true);
        self.refresh_phones();
        gone
    }

    /// Start over: a fresh deck and no phones on this PC. The first-run questions come
    /// back. OBS and its settings are never touched.
    pub fn start_over(&self) -> Result<(), String> {
        let fresh = Settings {
            welcomed: false,
            ..Settings::default()
        };
        self.save_settings(fresh)?;
        self.hide_pairing();
        self.forget_all_phones();
        self.change_view(|view| view.log.clear());
        {
            let mut usage = lock(&self.inner.usage);
            *usage = deck_core::usage::Usage::default();
            let _ = std::fs::remove_file(self.folder().join(deck_core::usage::FILE));
            self.change_view(|view| view.usage = Arc::new(deck_core::usage::Usage::default()));
        }
        self.log("Started over", "A fresh deck, and no phones", "neutral");
        if self.inner.stand_in.is_none() && self.inner.view.borrow().obs.connected {
            self.set_up_from_obs(); // OBS is here already: Panic starts with its steps again
        }
        Ok(())
    }

    pub fn rename_phone(&self, phone: &str, name: &str) -> Result<String, String> {
        let named = self
            .inner
            .link
            .rename(phone, name)
            .map_err(str::to_string)?;
        let you = serde_json::json!({"type": "you", "name": named});
        self.inner.link.send(phone, &you);
        self.refresh_phones();
        Ok(named)
    }

    /// Identify: the phone fills its screen with its name and buzzes for 3 s, so you know
    /// which one it is. Only a connected phone can.
    pub fn identify_phone(&self, phone: &str) -> Result<(), String> {
        let view = self.snapshot();
        let found = view.phones.iter().find(|p| p.id == phone);
        match found {
            Some(p) if p.connected => {
                let message = serde_json::json!({"type": "identify", "name": p.name});
                self.inner.link.send(phone, &message);
                Ok(())
            }
            Some(p) => Err(format!("{} isn't connected", p.name)),
            None => Err("That phone isn't paired any more".into()),
        }
    }

    /// Tell a phone to use these effects (Auto, Full or Light), as if picked in its Look.
    pub fn set_phone_effects(&self, phone: &str, effects: &str) -> Result<(), String> {
        if !PHONE_EFFECTS.contains(&effects) {
            return Err("That isn't an effects choice".into());
        }
        if !self.inner.link.connected().iter().any(|id| id == phone) {
            return Err("Connect the phone first".into());
        }
        let message = serde_json::json!({"type": "effects", "effects": effects});
        self.inner.link.send(phone, &message);
        Ok(())
    }

    /// Every few seconds, ask each connected phone to answer at once: how fast it does is
    /// "Answers in 28 ms right now".
    async fn ping_phones(self) {
        let mut stop = self.inner.stop.subscribe();
        loop {
            tokio::select! {
                _ = tokio::time::sleep(PING_EVERY) => {}
                _ = stop.changed() => return,
            }
            for phone in self.inner.link.connected() {
                let t = self.inner.next_id.fetch_add(1, Ordering::Relaxed);
                lock(&self.inner.pings).insert(phone.clone(), (t, Instant::now()));
                self.inner
                    .link
                    .send(&phone, &serde_json::json!({"type": "ping", "t": t}));
            }
        }
    }

    /// Change the test report, only while Settings › Test report is on (plan 8.14).
    /// Nothing in it leaves this PC.
    fn in_report(&self, change: impl FnOnce(&mut deck_core::report::TestReport)) {
        if !self.inner.view.borrow().settings.test_report {
            return;
        }
        let now = {
            let mut report = lock(&self.inner.report);
            change(&mut report);
            Arc::new(report.clone())
        };
        self.change_view(|view| view.report = now);
    }

    /// Settings › Test report › Start again: every figure back to none.
    pub fn clear_report(&self) {
        *lock(&self.inner.report) = Default::default();
        lock(&self.inner.seen_phones).clear();
        self.change_view(|view| view.report = Default::default());
    }

    /// The report as a table for spikes/RESULTS.md, with this app's version and the time.
    pub fn report_text(&self) -> String {
        let made = format!(
            "{} {} · {}",
            deck_core::APP_NAME,
            deck_core::VERSION,
            chrono::Local::now().format("%-d %b %Y, %H:%M")
        );
        lock(&self.inner.report).text(&made)
    }

    /// Settings › Test report › Copy report: the table on the clipboard.
    pub fn copy_report(&self) {
        match self.inner.laptop.copy_text(&self.report_text()) {
            Ok(()) => self.toast(true, "Report copied. Paste it where you ask for help."),
            Err(problem) => self.toast(false, problem),
        }
    }

    /// Stats › Copy a report: the page's figures on the clipboard, to paste anywhere.
    /// Stats › Show on phones: the phone's Stats tool on every deck's row, or on none.
    pub fn show_stats_on_phones(&self, on: bool) {
        self.change_settings(|settings| {
            for profile in &mut settings.profiles {
                profile.hide_tabs.retain(|tab| tab != "stats");
                if !on {
                    profile.hide_tabs.push("stats".into());
                }
            }
        });
    }

    /// The tab shown says which figures: 0 Streaming, 1 Editing, 2 Meetings, 3 This PC.
    pub fn copy_stats(&self, tab: usize) {
        let view = self.inner.view.borrow();
        let report = if tab == 0 {
            crate::stats::stats(&view, chrono::Local::now()).report
        } else {
            crate::stats::pc_tab(&view, tab, chrono::Local::now()).report
        };
        drop(view);
        match self.inner.laptop.copy_text(&report) {
            Ok(()) => self.toast(true, "Report copied. Paste it wherever you ask for help."),
            Err(problem) => self.toast(false, problem),
        }
    }

    /// Mic Guard's warning answered "I meant it", "Pause" or "quiet": a dismissal.
    fn count_dismissal(&self, message: &serde_json::Value) {
        let answer = message["answer"].as_str().unwrap_or_default();
        if message["type"] == "mic_guard" && matches!(answer, "meant_it" | "pause" | "quiet") {
            self.in_report(|report| report.dismissed += 1);
        }
    }

    /// Every 10 seconds while the test report is on: this app's CPU and memory.
    async fn measure_myself(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut before: Option<(u64, Instant)> = None;
        loop {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(10)) => {}
                _ = stop.changed() => return,
            }
            if !self.inner.view.borrow().settings.test_report {
                before = None;
                continue;
            }
            let laptop = self.inner.laptop.clone();
            let Ok(Some((cpu_ms, bytes, processors))) =
                tokio::task::spawn_blocking(move || laptop.own_usage()).await
            else {
                continue;
            };
            let now = Instant::now();
            if let Some((was, at)) = before {
                let wall = now.duration_since(at).as_millis() as u64;
                let cpu =
                    deck_core::report::cpu_percent(cpu_ms.saturating_sub(was), wall, processors);
                let mb = (bytes / (1024 * 1024)) as u32;
                self.in_report(|report| report.usage(cpu, mb));
            }
            before = Some((cpu_ms, now));
        }
    }

    /// A phone renaming or unpairing itself from its own Look page (module 49). Every
    /// other message from a phone goes to the hub instead.
    fn about_the_phone(&self, phone: &str, message: &serde_json::Value) {
        // The phone timed its last tap, touch to OBS's answer, and sent it along
        if let Some(ms) = message["tapMs"].as_u64() {
            self.in_report(|report| report.tap(ms.min(u32::MAX as u64) as u32));
        }
        self.count_dismissal(message);
        let id = message
            .get("id")
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        let answer = |ok: bool, toast: String, name: Option<&str>| {
            let mut ack = serde_json::json!({"type": "ack", "id": id, "ok": ok, "toast": toast});
            if let Some(name) = name {
                ack["name"] = serde_json::json!(name);
            }
            self.inner.link.send(phone, &ack);
        };
        let was = self
            .inner
            .link
            .paired()
            .into_iter()
            .find(|known| known.id == phone)
            .map(|known| known.name);
        match message["type"].as_str() {
            Some("rename_me") => {
                let asked = message["name"].as_str().unwrap_or_default();
                match self.rename_phone(phone, asked) {
                    Ok(name) => {
                        answer(
                            true,
                            format!("This phone is now called {name}"),
                            Some(&name),
                        );
                        if let Some(was) = was {
                            self.log(format!("{was} is now called {name}"), "", "neutral");
                        }
                    }
                    Err(problem) => answer(false, problem, None),
                }
            }
            Some("health") => {
                {
                    let mut all = lock(&self.inner.health);
                    let before = all.get(phone).cloned().unwrap_or_default();
                    all.insert(phone.to_string(), read_health(message, &before));
                }
                self.refresh_phones();
            }
            Some("pong") => {
                let asked = lock(&self.inner.pings).remove(phone);
                if let Some((t, at)) = asked {
                    if message["t"].as_u64() == Some(t) {
                        let ms = at.elapsed().as_millis() as u64;
                        lock(&self.inner.health)
                            .entry(phone.to_string())
                            .or_default()
                            .answers_ms = Some(ms);
                        self.refresh_phones();
                    }
                }
            }
            Some("forget_me") => {
                answer(true, "Unpaired".into(), None);
                if self.forget_phone(phone) {
                    let name = was.unwrap_or_else(|| "A phone".into());
                    self.log(format!("{name} unpaired itself"), "", "neutral");
                }
            }
            _ => {}
        }
    }

    async fn follow_link(self, mut news: mpsc::UnboundedReceiver<LinkEvent>) {
        while let Some(event) = news.recv().await {
            match event {
                LinkEvent::Connected { name, phone } => {
                    if !lock(&self.inner.seen_phones).insert(phone.clone()) {
                        self.in_report(|report| report.reconnects += 1);
                    }
                    // The phone shows its own name as this PC keeps it (Look › This phone)
                    let you = serde_json::json!({"type": "you", "name": name});
                    self.inner.link.send(&phone, &you);
                    self.refresh_phones();
                    self.log(format!("{name} connected"), "", "ok");
                }
                LinkEvent::Disconnected { phone } => {
                    lock(&self.inner.health).remove(&phone);
                    lock(&self.inner.pings).remove(&phone);
                    let name = self
                        .inner
                        .view
                        .borrow()
                        .phones
                        .iter()
                        .find(|known| known.id == phone)
                        .map(|known| known.name.clone());
                    self.refresh_phones();
                    if let Some(name) = name {
                        self.log(format!("{name} left"), "", "neutral");
                    }
                }
                LinkEvent::PairingAsked { name, code } => {
                    self.change_view(|view| view.asking = Some(Asking { name, code }))
                }
                LinkEvent::PairingEnded => self.change_view(|view| view.asking = None),
                LinkEvent::Paired { name, .. } => {
                    self.refresh_phones();
                    self.toast(true, format!("Paired with {name}"));
                    self.log(format!("Paired: {name}"), "", "ok");
                    // The ticket on the screen was just used: the next phone gets a new one
                    if lock(&self.inner.pairing).is_some() {
                        self.show_pairing();
                        self.change_view(|view| view.just_paired = name);
                    }
                }
                LinkEvent::Message { phone, message } => self.about_the_phone(&phone, &message),
            }
        }
    }

    /// The state the phones get now, as they read it.
    pub fn phone_state(&self) -> Value {
        self.inner.hub.state_message()
    }

    /// Saver on battery (final design): how the PC is powered and how it writes the time,
    /// every 30 seconds, and the
    /// call program open (Teams, Zoom) every 5, for Mic Guard's words and the tablet.
    async fn follow_power(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut looks: u64 = 0;
        loop {
            if looks.is_multiple_of(6) {
                let laptop = self.inner.laptop.clone();
                let (battery, clock) = tokio::task::spawn_blocking(move || {
                    (laptop.on_battery(), laptop.twenty_four_hours())
                })
                .await
                .unwrap_or_default();
                // Every time in the window follows this PC's clock (21:30 or 9:30 PM)
                if let Some(clock) = clock {
                    deck_core::times::follow(clock);
                }
                let seen = self.snapshot();
                if seen.on_battery != battery || clock.is_some_and(|clock| clock != seen.long_day) {
                    self.change_view(|view| {
                        view.on_battery = battery;
                        view.long_day = clock.unwrap_or(view.long_day);
                    });
                }
            }
            let laptop = self.inner.laptop.clone();
            let running = tokio::task::spawn_blocking(move || laptop.running_apps())
                .await
                .unwrap_or_default();
            self.inner.hub.set_call(deck_core::hub::call_app(&running));
            self.inner.hub.set_running(&running);
            looks += 1;
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(5)) => {}
                _ = stop.changed() => return,
            }
        }
    }

    /// Home's Lights card and light bar keys: while a Home has the card or the deck a
    /// light bar, and a light is set up, ask the lights how they are every 20 seconds.
    /// Nothing is asked otherwise.
    /// The card added or a light set up is read at once, not 20 seconds later.
    async fn follow_lights(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut seen: Option<(bool, Vec<String>)> = None;
        let mut read_at: Option<std::time::Instant> = None;
        loop {
            let settings = self.inner.hub.settings();
            let now = (
                lights_wanted(&settings) || self.inner.hub.has_light_bars(),
                settings
                    .connections
                    .iter()
                    .filter(|(name, _)| name.starts_with("hue") || name.starts_with("elgato"))
                    .map(|(name, at)| format!("{name}={at}"))
                    .collect(),
            );
            if seen.as_ref() != Some(&now)
                || read_at.is_none_or(|at| at.elapsed() >= Duration::from_secs(20))
            {
                self.read_lights().await;
                seen = Some(now);
                read_at = Some(std::time::Instant::now());
            }
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(2)) => {}
                _ = stop.changed() => return,
            }
        }
    }

    async fn read_lights(&self) {
        // Home's Lights card, or a light bar key on the deck in use
        let wanted = lights_wanted(&self.inner.hub.settings()) || self.inner.hub.has_light_bars();
        let lights = if wanted && self.inner.hub.has_lights() {
            self.inner.hub.lights().await
        } else {
            Vec::new()
        };
        self.inner.hub.set_lights(lights.clone());
        if self.snapshot().lights != lights {
            self.change_view(|view| view.lights = lights);
        }
    }

    /// Your calendar (final design: Tomorrow on Home, the next call on a tablet): with a
    /// link set, read it every 15 minutes and at once when the link changes, on this PC
    /// only. The next call goes to the phones; nothing else of it does.
    async fn follow_calendar(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut seen: Option<String> = None;
        let mut read_at: Option<std::time::Instant> = None;
        let mut asked_now = self.inner.calendar_now.subscribe();
        loop {
            let link = self.inner.hub.settings().calendar_link.clone();
            let due = seen.as_deref() != Some(link.as_str())
                || read_at.is_none_or(|at| at.elapsed() >= Duration::from_secs(15 * 60))
                || *asked_now.borrow_and_update();
            if due {
                self.read_calendar(&link).await;
                seen = Some(link);
                read_at = Some(std::time::Instant::now());
                self.inner.calendar_now.send_replace(false);
            }
            // The next call moves into and out of the 12 hours as time passes
            let view = self.snapshot();
            let call =
                deck_core::calendar::next_call(&view.calendar, chrono::Utc::now().timestamp())
                    .map(|event| (event.title.clone(), event.start));
            self.inner.hub.set_next_call(call);
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(5)) => {}
                _ = asked_now.changed() => {}
                _ = stop.changed() => return,
            }
        }
    }

    async fn read_calendar(&self, link: &str) {
        if link.is_empty() {
            if !self.snapshot().calendar.is_empty() || !self.snapshot().calendar_problem.is_empty()
            {
                self.change_view(|view| {
                    view.calendar.clear();
                    view.calendar_problem.clear();
                    view.calendar_read = 0;
                });
            }
            return;
        }
        let laptop = self.inner.laptop.clone();
        let url = link.to_string();
        let text = tokio::task::spawn_blocking(move || laptop.fetch_text(&url))
            .await
            .ok()
            .flatten();
        let now = chrono::Utc::now().timestamp();
        let read = match text {
            Some(text) => deck_core::calendar::read(&text, now - 3600, now + 2 * 86_400 + 3600),
            None => {
                Err("Couldn't read the calendar: check the link and that this PC is online".into())
            }
        };
        self.change_view(|view| match read {
            Ok(events) => {
                view.calendar = events;
                view.calendar_problem.clear();
                view.calendar_read = now;
            }
            // Keep what was read last; say what went wrong
            Err(problem) => view.calendar_problem = problem,
        });
    }

    /// Settings' Read now: read the calendar at once.
    pub fn read_calendar_now(&self) {
        self.inner.calendar_now.send_replace(true);
    }

    /// A press on Home's Lights card: run it, say what the light said, then read the
    /// lights again so the card shows what they are now.
    pub fn light(&self, app: &str, room: &str, job: &str) {
        let engine = self.clone();
        let (app, room, job) = (app.to_string(), room.to_string(), job.to_string());
        self.inner.runtime.spawn(async move {
            let outcome = engine.inner.hub.light(&app, &room, &job).await;
            engine.tell(outcome.ok, outcome.text);
            engine.read_lights().await;
        });
    }

    /// While OBS is closed and Mic Guard is on (or its bar is open in Settings), read
    /// Windows' own mic five times a second: its level and mute, a number only. While OBS
    /// is open, OBS's meter and mute count instead (decisions, 3 December 2026).
    async fn follow_windows_mic(self) {
        let mut stop = self.inner.stop.subscribe();
        let started = std::time::Instant::now();
        loop {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_millis(200)) => {}
                _ = stop.changed() => return,
            }
            let hub = &self.inner.hub;
            hub.voice_tick();
            let showing = self.inner.watching_level.load(Ordering::Relaxed)
                && lock(&self.inner.obs).is_none();
            if !hub.wants_windows_mic() && !showing {
                continue;
            }
            let laptop = self.inner.laptop.clone();
            let reading = tokio::task::spawn_blocking(move || laptop.mic_meter())
                .await
                .ok()
                .flatten();
            hub.windows_mic(started.elapsed().as_secs_f64(), reading);
        }
    }

    /// Decks that come up by themselves: the program in front (its file name only), the
    /// stream going live, working hours. Once a second; nothing leaves the PC.
    async fn switch_decks_by_themselves(self) {
        use chrono::{Datelike, Timelike};
        let mut stop = self.inner.stop.subscribe();
        let mut auto = deck_core::autoswitch::AutoSwitch::new();
        let mut watcher = deck_core::routines::Watcher::new();
        let mut ticks: u64 = 0;
        let checking_apps = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        loop {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(1)) => {}
                _ = stop.changed() => return,
            }
            let hub = &self.inner.hub;
            let settings = hub.settings();
            let now = chrono::Local::now();
            let weekday = now.weekday().num_days_from_monday() as u8;
            let minute = now.hour() * 60 + now.minute();
            let live = hub.streaming();
            let mut switch = auto.live_changed(&settings, live);
            if switch.is_none() {
                switch = auto.hours_tick(&settings, weekday, minute);
            }
            // The program in front, read once for decks and routines alike
            use deck_core::routines::Watcher;
            let wants_front = deck_core::autoswitch::AutoSwitch::watches_apps(&settings)
                || Watcher::wants_front(&settings.routines)
                || (settings.modes_auto
                    && settings
                        .modes
                        .iter()
                        .any(|mode| matches!(mode.starts, deck_core::modes::Starts::Apps(_))));
            let front = if wants_front {
                let laptop = self.inner.laptop.clone();
                tokio::task::spawn_blocking(move || laptop.front_app())
                    .await
                    .unwrap_or_default()
            } else {
                String::new()
            };
            if switch.is_none() && deck_core::autoswitch::AutoSwitch::watches_apps(&settings) {
                switch = auto.front_changed(&settings, &front);
            }
            // The open programs, every 5 s and only while a program's deck is up
            if switch.is_none() && auto.waits_for_a_close() && ticks.is_multiple_of(5) {
                let laptop = self.inner.laptop.clone();
                let running = tokio::task::spawn_blocking(move || laptop.running_apps())
                    .await
                    .unwrap_or_default();
                switch = auto.open_now(&settings, &running);
            }
            // Routines (module 76). The running programs are read every 2 s, and only
            // when a routine waits for one to open: it costs more than the front one.
            ticks += 1;
            if !settings.routines.is_empty() {
                let running =
                    if Watcher::wants_running(&settings.routines) && ticks.is_multiple_of(2) {
                        let laptop = self.inner.laptop.clone();
                        tokio::task::spawn_blocking(move || laptop.running_apps())
                            .await
                            .ok()
                    } else {
                        None
                    };
                let phones = self
                    .snapshot()
                    .phones
                    .iter()
                    .filter(|phone| phone.connected)
                    .map(|phone| phone.id.clone())
                    .collect();
                let seen = deck_core::routines::Seen {
                    day: now.date_naive().num_days_from_ce() as i64,
                    minute,
                    weekday,
                    front: front.clone(),
                    running,
                    live,
                    recording: hub.recording(),
                    scene: hub.scene_on_air(),
                    phones,
                };
                let due = watcher.tick(&settings.routines, &seen);
                let waiting = watcher.waiting();
                if self.inner.view.borrow().waiting != waiting {
                    self.change_view(|view| view.waiting = waiting);
                }
                let mut run_now = Vec::new();
                for due in due {
                    if due.held {
                        let name = settings
                            .routines
                            .iter()
                            .find(|r| r.id == due.id)
                            .map(|r| r.name.clone())
                            .unwrap_or_default();
                        self.note_run(&name, &due.why, true, routines_words::WAITING);
                    } else {
                        run_now.push(due);
                    }
                }
                if !run_now.is_empty() {
                    // One after another: a second routine waits for the first to finish
                    let engine = self.clone();
                    self.inner.runtime.spawn(async move {
                        for due in run_now {
                            engine.run_routine_now(&due.id, &due.why).await;
                        }
                    });
                }
            }
            // Other streaming apps (plan 6.69): vMix and Streamlabs, asked every 5 s on
            // this PC, only once they're set up in Settings › Other apps
            if ticks.is_multiple_of(5)
                && ["vmix", "streamlabs"]
                    .iter()
                    .any(|id| settings.connections.contains_key(*id))
                && !checking_apps.swap(true, std::sync::atomic::Ordering::AcqRel)
            {
                // Off the loop, so a slow or missing app never holds up the tick; one
                // check at a time
                let hub = hub.clone();
                let checking = checking_apps.clone();
                tokio::spawn(async move {
                    hub.check_other_apps().await;
                    checking.store(false, std::sync::atomic::Ordering::Release);
                });
            }
            // Now playing keys (plan 6.49): the song, read every 3 s, only while the deck
            // has one. Title and artist only, and they stay on this PC and its phones.
            if ticks.is_multiple_of(3) && (hub.wants_song() || home_wants_song(&settings)) {
                let laptop = self.inner.laptop.clone();
                let song = tokio::task::spawn_blocking(move || laptop.now_playing())
                    .await
                    .ok()
                    .flatten();
                hub.set_song(song.clone());
                if self.snapshot().song != song {
                    self.change_view(|view| {
                        if song.is_some() {
                            view.last_song = song.clone();
                        }
                        view.song = song;
                    });
                }
            }
            // PC slider keys (plan 9.13): Windows' and programs' volumes, read every 2 s,
            // only while the deck has one, so a change made in Windows shows on the key
            if ticks.is_multiple_of(2) && !hub.wants_pc_volumes().is_empty() {
                hub.read_pc_volumes().await;
            }
            if let Some(switch) = switch {
                if hub.use_deck(&switch.deck).ok {
                    self.tell(true, switch.words);
                }
            }
            // Modes (final design): after the decks, so a mode's deck has the last word
            let moment = deck_core::modes::Moment {
                live,
                front: &front,
                weekday,
                minute,
            };
            let change =
                lock(&self.inner.modes).tick(&settings.modes, settings.modes_auto, &moment);
            if let Some(change) = change {
                self.mode_changed(&settings, change);
            }
            // A call while live: the mode stays, and the other one is offered once
            if settings.modes_auto {
                let offer = lock(&self.inner.modes)
                    .offer_while_live(&settings.modes, &moment)
                    .cloned();
                if let Some(other) = offer {
                    self.offer_mode(&settings, &other);
                }
            }
        }
    }

    /// Home's Now playing widget: play or pause what Windows is playing.
    pub fn play_pause(&self) {
        let laptop = self.inner.laptop.clone();
        std::thread::spawn(move || {
            let _ = laptop.media("play_pause");
        });
    }

    /// Settings › Modes, the status bar's mode menu or a phone's banner: a mode picked by
    /// hand (None: no mode). It holds until the next thing that starts a mode.
    pub fn pick_mode(&self, id: Option<&str>) {
        let settings = self.inner.hub.settings();
        let change = lock(&self.inner.modes).pick(&settings.modes, id);
        if let Some(change) = change {
            self.mode_changed(&settings, change);
        }
    }

    /// A call program came to the front while live: the mode on stays, the phones' banner
    /// offers the other one, and the window says so.
    fn offer_mode(&self, settings: &Settings, other: &deck_core::modes::Mode) {
        let on = lock(&self.inner.modes)
            .current()
            .and_then(|id| settings.modes.iter().find(|mode| mode.id == id))
            .map(|mode| mode.name.clone())
            .unwrap_or_default();
        let why = format!("You're live, so {on} stays on");
        self.inner.hub.offer_mode(&on, &why, &other.name, &other.id);
        self.tell(
            true,
            format!("You're live, so {on} stays on. Switch to {} from the mode at the top if you want it.", other.name),
        );
    }

    /// A mode came on or went off: the phones' deck, the window's Home and accent, the
    /// phones' banner.
    fn mode_changed(&self, settings: &Settings, change: deck_core::modes::Change) {
        let mode = change
            .to
            .as_deref()
            .and_then(|id| settings.modes.iter().find(|mode| mode.id == id));
        let name_of = |id: &Option<String>| {
            id.as_deref()
                .and_then(|id| settings.modes.iter().find(|mode| mode.id == id))
                .map(|mode| mode.name.clone())
                .unwrap_or_default()
        };
        if let Some(mode) = mode {
            if !mode.deck.is_empty()
                && settings.profiles.iter().any(|p| p.name == mode.deck)
                && settings.profile().name != mode.deck
            {
                self.inner.hub.use_deck(&mode.deck);
            }
        }
        let why = change.why.clone();
        self.inner.hub.set_mode(
            &mode.map(|mode| mode.name.clone()).unwrap_or_default(),
            if change.by_hand { "" } else { &why },
            &name_of(&change.from),
            change.from.as_deref().unwrap_or(""),
        );
        let id = change.to.clone();
        self.change_view(|view| {
            view.mode = id;
            view.mode_why = why;
        });
    }

    async fn keep_ticket_fresh(self) {
        let mut stop = self.inner.stop.subscribe();
        loop {
            let shown = lock(&self.inner.pairing).is_some();
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(if shown { 5 } else { 15 })) => {}
                _ = stop.changed() => return,
            }
            let stale = lock(&self.inner.pairing)
                .as_ref()
                .is_some_and(|(_, made)| made.elapsed() >= TICKET_REFRESH);
            if stale {
                self.show_pairing();
            } else if shown {
                // Made private while the code shows: the warning goes by itself
                self.check_network();
            }
        }
    }

    // OBS

    /// The OBS password typed on the PC, used next time the app knocks. Empty forgets it.
    pub fn set_obs_password(&self, password: &str) -> io::Result<()> {
        let path = self.inner.folder.join(PASSWORD_FILE);
        let password = password.trim();
        if password.is_empty() {
            match std::fs::remove_file(&path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        } else {
            store::write_whole_file(&path, format!("{password}\n").as_bytes())?;
        }
        self.inner.obs_wake.notify_one();
        Ok(())
    }

    /// Try OBS again now, not in a few seconds.
    pub fn look_for_obs(&self) {
        self.inner.obs_wake.notify_one();
    }

    /// Passwords to try, in order: given when the app started, OBS's own file, typed
    /// on this PC. A stale one never locks OBS out.
    fn passwords(&self, given: Option<String>, found: Option<String>) -> Vec<Option<String>> {
        let typed = |folder: &Path| {
            std::fs::read_to_string(folder.join(PASSWORD_FILE))
                .ok()
                .map(|text| text.trim().to_string())
                .filter(|text| text.len() <= 200 && !text.chars().any(char::is_control))
        };
        let mut all: Vec<String> = Vec::new();
        for password in [given, found, typed(&self.inner.folder)]
            .into_iter()
            .flatten()
        {
            if !password.is_empty() && !all.contains(&password) {
                all.push(password);
            }
        }
        if all.is_empty() {
            vec![None]
        } else {
            all.into_iter().map(Some).collect()
        }
    }

    fn events_wanted(&self) -> Events {
        let watching = self.inner.watching_level.load(Ordering::Relaxed)
            || self.inner.testing_mic.load(Ordering::Relaxed);
        if self.inner.hub.settings().mic_guard.on || watching {
            Events::ALL | Events::INPUT_VOLUME_METERS // Mic Guard reads the mic's level
        } else {
            Events::ALL
        }
    }

    /// Mic Guard was turned on or off: OBS's meters come, or stop.
    fn listen_to_meters(&self) {
        let Some(obs) = lock(&self.inner.obs).clone() else {
            return;
        };
        let events = self.events_wanted();
        self.inner.runtime.spawn(async move {
            let _ = obs.reidentify(events).await;
        });
    }

    /// The Stats page opened or closed: while it is open, OBS's figures are read every 2
    /// seconds even off air; closed and off air, they aren't read at all.
    pub fn watch_stats(&self, on: bool) {
        let was = self.inner.watching_stats.swap(on, Ordering::Relaxed);
        if !on || was {
            return;
        }
        // The whole PC, every 2 seconds while the page is open: the processor, graphics
        // card, memory and space, the program in front and Windows' mic mute
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let mut round = 0u32;
            while engine.inner.watching_stats.load(Ordering::Relaxed) {
                let laptop = engine.inner.laptop.clone();
                let meter = engine.inner.meter.clone();
                let every_fifth = round.is_multiple_of(5);
                let read = tokio::task::spawn_blocking(move || {
                    let load = meter.lock().ok().map(|mut meter| {
                        meter
                            .get_or_insert_with(deck_system::load::Meter::new)
                            .read()
                    });
                    let open = every_fifth.then(|| laptop.running_apps());
                    (load, laptop.front_app(), open, laptop.mic_muted())
                })
                .await;
                if let Ok((load, front, open, muted)) = read {
                    let wall = chrono::Utc::now().timestamp();
                    engine.change_figures(|view| {
                        if let Some(load) = load {
                            view.loads.push((wall, load.cpu, load.gpu));
                            view.loads.retain(|(at, _, _)| *at >= wall - 10 * 60);
                            view.pc_load = Some(load);
                        }
                        view.front_app = front;
                        if let Some(open) = open {
                            view.open_apps = open;
                        }
                        view.windows_mic_muted = muted;
                    });
                }
                round = round.wrapping_add(1);
                tokio::time::sleep(engine.inner.stats_every).await;
            }
        });
    }

    /// Show the mic's level, ten times a second, while Settings is open at Mic Guard;
    /// stop when it closes. Only a number: nothing is recorded.
    pub fn watch_level(&self, on: bool) {
        let was = self.inner.watching_level.swap(on, Ordering::Relaxed);
        if was == on {
            return;
        }
        self.listen_to_meters();
        if !on {
            self.change_figures(|view| view.mic_level = None);
            return;
        }
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            // Drawn again only when the bar visibly moves (a twentieth) or Hears you
            // changes: the window stays light on an old laptop
            let mut drawn: Option<(i64, bool)> = None;
            while engine.inner.watching_level.load(Ordering::Relaxed) {
                let level = engine.inner.hub.mic_level();
                let threshold = engine.inner.hub.settings().mic_guard.threshold_db;
                let look = level.map(|db| {
                    (
                        (crate::setup::level_share(db) * 20.0).round() as i64,
                        db >= threshold,
                    )
                });
                if look != drawn {
                    drawn = look;
                    engine.change_figures(|view| view.mic_level = level);
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        });
    }

    /// Whether OBS Studio has a window open on this PC (not the stand-in).
    async fn obs_is_open(&self) -> bool {
        if matches!(self.inner.choice, ObsChoice::StandIn) {
            return false;
        }
        let laptop = self.inner.laptop.clone();
        tokio::task::spawn_blocking(move || laptop.running_apps())
            .await
            .unwrap_or_default()
            .iter()
            .any(|program| OBS_PROGRAMS.contains(&program.to_lowercase().as_str()))
    }

    /// One try at OBS. The error is what to tell the person.
    async fn connect_obs(&self) -> Result<Client, String> {
        let (url, passwords) = match &self.inner.choice {
            ObsChoice::StandIn => {
                let url = self
                    .inner
                    .stand_in
                    .as_ref()
                    .map(FakeObs::url)
                    .unwrap_or_default();
                (url, vec![None])
            }
            ObsChoice::At { url, password } => {
                (url.clone(), self.passwords(password.clone(), None))
            }
            ObsChoice::ThisPc {
                port,
                password,
                settings_file,
            } => {
                let found = find::find_on_this_pc(settings_file.as_slice());
                if let Some(found) = &found {
                    if !found.enabled && port.is_none() {
                        return Err(OBS_REMOTE_OFF.into());
                    }
                }
                let port = port
                    .or(found.as_ref().map(|found| found.port))
                    .unwrap_or(find::DEFAULT_PORT);
                let passwords = self.passwords(password.clone(), found.map(|found| found.password));
                (format!("ws://127.0.0.1:{port}"), passwords)
            }
        };
        let events = self.events_wanted();
        for password in &passwords {
            match Client::connect(&url, password.as_deref(), events).await {
                Ok(client) => return Ok(client),
                Err(ConnectError::NeedsPassword | ConnectError::WrongPassword) => continue,
                Err(ConnectError::NotReachable(_)) => {
                    // OBS open with its remote control off looks like OBS closed from
                    // here: on a new PC that is the usual first problem, so say which
                    if self.obs_is_open().await {
                        return Err(OBS_REMOTE_OFF.into());
                    }
                    return Err("OBS is closed. Open OBS and the deck comes back by itself.".into());
                }
                Err(ConnectError::UnsupportedVersion) => {
                    return Err(
                        "This OBS is too old for the app. Update OBS to version 28 or newer."
                            .into(),
                    )
                }
                Err(ConnectError::Protocol(_)) => {
                    return Err(
                        "OBS answered in a way the app doesn't understand. Update OBS.".into(),
                    )
                }
            }
        }
        Err("OBS asked for a password and none worked. Type OBS's password in the app: OBS shows it in Tools › WebSocket Server Settings.".into())
    }

    fn obs_gone(&self, words: &str) {
        self.inner.runner.set_obs(None);
        let was_connected = lock(&self.inner.obs).take().is_some();
        if was_connected && !words.is_empty() {
            self.log(
                "OBS closed",
                "The deck comes back when OBS opens",
                "neutral",
            );
        }
        self.inner.hub.detach(words);
        let practice = self.inner.stand_in.is_some();
        self.change_view(|view| {
            view.obs = ObsView {
                connected: false,
                practice,
                words: words.to_string(),
                version: String::new(),
            }
        });
    }

    async fn obs_live(&self, obs: &Client) -> Option<Live> {
        let start = Instant::now();
        Live::start(
            obs,
            self.inner.hub.settings().mic_guard,
            Arc::new(move || start.elapsed().as_secs_f64()),
            Arc::new(|| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs_f64())
                    .unwrap_or(0.0)
            }),
        )
        .await
        .ok()
    }

    /// Wait before trying OBS again; a nudge (a password typed) cuts it short. False
    /// when the app is stopping.
    async fn pause(&self, stop: &mut watch::Receiver<bool>, how_long: Duration) -> bool {
        tokio::select! {
            _ = tokio::time::sleep(how_long) => true,
            _ = self.inner.obs_wake.notified() => true,
            _ = stop.changed() => false,
        }
    }

    /// Find OBS, follow it, and find it again whenever it closes, until the app stops.
    async fn follow_obs(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut said = String::new();
        loop {
            if *stop.borrow() {
                return;
            }
            if !self.inner.hub.settings().use_obs {
                // A deck for work only: OBS is never looked for
                if said != "off" {
                    said = "off".into();
                    self.obs_gone("");
                }
                if !self.pause(&mut stop, Duration::from_secs(3600)).await {
                    return;
                }
                continue;
            }
            let client = match self.connect_obs().await {
                Ok(client) => Arc::new(client),
                Err(words) => {
                    if words != said {
                        said = words.clone();
                        self.obs_gone(&words);
                    }
                    if !self.pause(&mut stop, self.inner.retry).await {
                        return;
                    }
                    continue;
                }
            };
            said.clear();
            // Events first, so nothing between the first look and following is missed
            let mut events = client.events();
            let Some(live) = self.obs_live(&client).await else {
                said = "OBS didn't answer. Trying again.".into();
                self.obs_gone(&said);
                client.close().await;
                if !self.pause(&mut stop, self.inner.retry).await {
                    return;
                }
                continue;
            };
            self.inner.runner.set_obs(Some(client.clone()));
            *lock(&self.inner.obs) = Some(client.clone());
            self.inner.hub.attach(live);
            let practice = self.inner.stand_in.is_some();
            let version = client.obs_version().to_string();
            if practice {
                self.log(
                    "Practice OBS started",
                    "The stand-in, not your real OBS",
                    "neutral",
                );
            } else {
                self.log(format!("Connected to OBS {version}"), "", "ok");
            }
            self.change_view(|view| {
                view.obs = ObsView {
                    connected: true,
                    practice,
                    words: if practice {
                        "Practice: the stand-in OBS, not your real one".into()
                    } else {
                        format!("Connected to OBS {version}")
                    },
                    version,
                }
            });
            if !practice {
                self.set_up_from_obs();
            }
            // Its scenes and sources, for every list that offers them
            self.fetch_names();
            // Into my mic: look for the cable each time OBS opens, as it may be new
            if self.snapshot().settings.sounds_into_mic {
                self.check_cable();
            }
            let words = loop {
                tokio::select! {
                    event = events.recv() => match event {
                        Ok(event) => {
                            self.inner.hub.obs_event(&event);
                            // A scene or source made, named or removed in OBS: the lists follow
                            if matches!(
                                event.kind.as_str(),
                                "SceneListChanged"
                                    | "SceneNameChanged"
                                    | "InputCreated"
                                    | "InputRemoved"
                                    | "InputNameChanged"
                            ) {
                                self.fetch_names();
                            }
                            // A mic added after the app found OBS: used at once, not at the
                            // next start. OBS gives it its place a moment after making it
                            if self.inner.hub.mic_came_or_went(&event) {
                                tokio::time::sleep(Duration::from_millis(400)).await;
                                if let Some(live) = self.obs_live(&client).await {
                                    self.inner.hub.attach(live);
                                }
                            }
                        }
                        Err(RecvError::Lagged(_)) => {
                            // Fell behind OBS: ask it for everything again
                            if let Some(live) = self.obs_live(&client).await {
                                self.inner.hub.attach(live);
                            }
                        }
                        Err(RecvError::Closed) => break "OBS closed. The deck comes back when OBS opens.",
                    },
                    _ = client.closed() => break "OBS closed. The deck comes back when OBS opens.",
                    _ = self.inner.obs_wake.notified() => {
                        if !self.inner.hub.settings().use_obs {
                            break "";
                        }
                    }
                    _ = stop.changed() => {
                        client.close().await;
                        return;
                    }
                }
            };
            client.close().await;
            said = words.to_string();
            self.obs_gone(words);
            if !self.inner.hub.settings().use_obs {
                said = "off".into();
            }
        }
    }
}

impl Engine {
    /// While live, read the stream's sending speed and dropped frames from OBS every
    /// 2 seconds; never while off air.
    async fn follow_stream_stats(self) {
        let mut stop = self.inner.stop.subscribe();
        let mut last: Option<(u64, Instant)> = None;
        let mut off_air: u32 = 0;
        // OBS's frames a second as set, read once while it answers (0: not yet)
        let mut fps_set = 0.0;
        // The stream's health judges time from here (owner's pick, 16 Dec)
        let began = Instant::now();
        loop {
            tokio::select! {
                _ = tokio::time::sleep(self.inner.stats_every) => {}
                _ = stop.changed() => return,
            }
            let live = self.inner.view.borrow().state["live"] == true;
            if !live {
                // Off air, every 15th reading: how much space is free where OBS records,
                // for the check before going live
                if off_air.is_multiple_of(15) {
                    let stats = self.inner.runner.call_obs("GetStats", Value::Null).await;
                    let free = stats.ok().and_then(|s| s["availableDiskSpace"].as_f64());
                    self.inner.hub.set_disk_free(free);
                    let check = self.inner.hub.check(false);
                    if self.inner.view.borrow().check != check {
                        self.change_view(|view| view.check = check);
                    }
                }
                if off_air == 0 {
                    self.inner.hub.stream_ended();
                }
                off_air = off_air.wrapping_add(1);
                last = None;
                if self.inner.view.borrow().stream.is_some()
                    || !self.inner.view.borrow().speeds.is_empty()
                {
                    self.change_figures(|view| {
                        view.stream = None;
                        view.speeds.clear();
                    });
                }
                // The Stats page is open: OBS's own figures, off air too
                if self.inner.watching_stats.load(Ordering::Relaxed) {
                    let general = self.inner.runner.call_obs("GetStats", Value::Null).await;
                    fps_set = self.fps_set(fps_set).await;
                    let figures = general.ok().and_then(|g| obs_stats(&g, fps_set));
                    if self.inner.view.borrow().obs_stats != figures {
                        self.change_figures(|view| view.obs_stats = figures);
                    }
                } else if self.inner.view.borrow().obs_stats.is_some() {
                    self.change_figures(|view| view.obs_stats = None);
                }
                continue;
            }
            off_air = 0;
            let Ok(status) = self
                .inner
                .runner
                .call_obs("GetStreamStatus", Value::Null)
                .await
            else {
                continue;
            };
            let bytes = status["outputBytes"].as_u64().unwrap_or(0);
            let skipped = status["outputSkippedFrames"].as_f64().unwrap_or(0.0);
            let total = status["outputTotalFrames"].as_f64().unwrap_or(0.0);
            let now = Instant::now();
            // Dropped frames, a falling speed, nothing sent, reconnecting: the phones warn
            self.inner.hub.stream_status(deck_core::health::Sample {
                at: now.duration_since(began).as_secs_f64(),
                bytes,
                skipped: skipped as u64,
                total: total as u64,
                reconnecting: status["outputReconnecting"].as_bool().unwrap_or(false),
            });
            let kbps = match last {
                Some((before, then)) if bytes >= before => {
                    let seconds = now.duration_since(then).as_secs_f64().max(0.001);
                    ((bytes - before) as f64 * 8.0 / 1000.0 / seconds).round() as u64
                }
                _ => 0,
            };
            let first = last.is_none();
            last = Some((bytes, now));
            if first {
                // A new stream: its own chart, from empty
                self.change_figures(|view| view.speeds.clear());
                continue; // the speed needs two readings
            }
            // OBS's processor share and frames drawn in time, for the rings (plan 6.56)
            let mut general = self
                .inner
                .runner
                .call_obs("GetStats", Value::Null)
                .await
                .unwrap_or_default();
            let lasted = status["outputDuration"].as_u64().unwrap_or(0);
            self.inner.runner.since_live(lasted, &mut general);
            let drawn_total = general["renderTotalFrames"].as_f64().unwrap_or(0.0);
            let drawn_late = general["renderSkippedFrames"].as_f64().unwrap_or(0.0);
            let stats = StreamStats {
                dropped: skipped as u64,
                sent: total as u64,
                cpu: general["cpuUsage"]
                    .as_f64()
                    .unwrap_or(0.0)
                    .clamp(0.0, 100.0),
                drawn_percent: if drawn_total > 0.0 {
                    (100.0 - drawn_late * 100.0 / drawn_total).clamp(0.0, 100.0)
                } else {
                    100.0
                },
                kbps,
                dropped_percent: if total > 0.0 {
                    skipped * 100.0 / total
                } else {
                    0.0
                },
            };
            fps_set = self.fps_set(fps_set).await;
            let figures = obs_stats(&general, fps_set);
            let wall = chrono::Utc::now().timestamp();
            self.change_figures(|view| {
                view.stream = Some(stats);
                view.obs_stats = figures;
                view.speeds.push((wall, kbps));
                let oldest = wall - 30 * 60;
                view.speeds.retain(|(at, _)| *at >= oldest);
            });
        }
    }

    /// OBS's frames a second as set in its Video settings, asked for until it answers.
    async fn fps_set(&self, known: f64) -> f64 {
        if known > 0.0 {
            return known;
        }
        let Ok(video) = self
            .inner
            .runner
            .call_obs("GetVideoSettings", Value::Null)
            .await
        else {
            return 0.0;
        };
        let top = video["fpsNumerator"].as_f64().unwrap_or(0.0);
        let bottom = video["fpsDenominator"].as_f64().unwrap_or(1.0).max(1.0);
        top / bottom
    }
}

/// The Stats page's figures from OBS's GetStats answer; `None` when it says nothing.
pub fn obs_stats(general: &Value, fps_set: f64) -> Option<ObsStats> {
    let fps = general["activeFps"].as_f64()?;
    let count = |name: &str| general[name].as_u64().unwrap_or(0);
    Some(ObsStats {
        fps,
        fps_set,
        missed: count("renderSkippedFrames"),
        drawn: count("renderTotalFrames"),
        skipped: count("outputSkippedFrames"),
        encoded: count("outputTotalFrames"),
        cpu: general["cpuUsage"]
            .as_f64()
            .unwrap_or(0.0)
            .clamp(0.0, 100.0),
        memory_mb: general["memoryUsage"].as_f64().unwrap_or(0.0).max(0.0),
        disk_free_mb: general["availableDiskSpace"].as_f64(),
    })
}

/// "2 h 14 min", "5 min", "40 s".
pub fn duration_words(seconds: i64) -> String {
    let seconds = seconds.max(0);
    let (hours, minutes) = (seconds / 3600, seconds % 3600 / 60);
    match (hours, minutes) {
        (0, 0) => format!("{seconds} s"),
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

/// When a phone last signed in, in words: "Now", "5 minutes ago", "Yesterday".
pub fn seen_words(seen: i64, connected: bool) -> String {
    seen_words_at(seen, connected, now())
}

/// The same, as of `now` (seconds since 1970).
pub fn seen_words_at(seen: i64, connected: bool, now: i64) -> String {
    if connected {
        return "Connected now".into();
    }
    let ago = (now - seen).max(0);
    match ago {
        0..=59 => "Seen just now".into(),
        60..=3599 => {
            let minutes = ago / 60;
            if minutes == 1 {
                "Seen a minute ago".into()
            } else {
                format!("Seen {minutes} minutes ago")
            }
        }
        3600..=86_399 => {
            let hours = ago / 3600;
            if hours == 1 {
                "Seen an hour ago".into()
            } else {
                format!("Seen {hours} hours ago")
            }
        }
        86_400..=172_799 => "Seen yesterday".into(),
        _ => format!("Seen {} days ago", ago / 86_400),
    }
}

/// The app logs' words (plan 6.74): the version, then each line oldest first, with every
/// name in "who" (a phone's name) replaced by Phone 1, Phone 2 wherever it appears
pub fn logs_text(log: &[crate::view::LogEntry]) -> String {
    let mut names: Vec<String> = Vec::new();
    for entry in log.iter().rev() {
        let who = entry.who.trim();
        if !who.is_empty() && !names.iter().any(|n| n == who) {
            names.push(who.to_string());
        }
    }
    // Longest first, so a name inside another isn't half replaced
    let mut swaps: Vec<(String, String)> = names
        .iter()
        .enumerate()
        .map(|(i, name)| (name.clone(), format!("Phone {}", i + 1)))
        .collect();
    swaps.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    let hide = |text: &str| {
        swaps
            .iter()
            .fold(text.to_string(), |text, (name, stand_in)| {
                text.replace(name, stand_in)
            })
    };
    let mut out = format!(
        "{} {} app logs\nNames of phones are replaced by Phone 1, Phone 2.\n\n",
        deck_core::APP_NAME,
        deck_core::VERSION
    );
    for entry in log.iter().rev() {
        let when = chrono::DateTime::from_timestamp(entry.at, 0)
            .map(|t| t.format("%Y-%m-%d %H:%M:%S UTC").to_string())
            .unwrap_or_default();
        let who = hide(&entry.who);
        out.push_str(&format!(
            "{when}  {}  {}  {}\n",
            entry.tone,
            hide(&entry.what),
            who
        ));
    }
    out
}

/// Whether a Home that could show (no mode's, or any mode's) has Now playing on it, so
/// the song is read for it too. Title and artist only, on this PC.
fn home_wants_song(settings: &Settings) -> bool {
    let has = |home: &[deck_core::modes::Widget]| home.iter().any(|widget| widget.kind == "song");
    has(&settings.home) || settings.modes.iter().any(|mode| has(&mode.home))
}

/// Whether any Home, a mode's or no mode's, has the Lights card.
fn lights_wanted(settings: &deck_core::deck::Settings) -> bool {
    settings
        .modes
        .iter()
        .map(|mode| &mode.home)
        .chain(std::iter::once(&settings.home))
        .any(|home| home.iter().any(|widget| widget.kind == "lights"))
}
