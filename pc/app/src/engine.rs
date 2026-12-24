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

// One subject a file; this one holds the state, the start, and what joins them
mod day;
mod evening;
mod files;
mod obs;
mod phones;
mod sounds;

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
/// Which mics "Mute the mic everywhere" muted, until they are on again.
pub const QUIET_FILE: &str = "muted-mics.json";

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
    /// One save at a time: the file and the window end with the hub's own settings.
    saving: Mutex<()>,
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
        runner.remember_quiet_in(options.folder.join(QUIET_FILE));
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
                saving: Mutex::new(()),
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

    /// The show plan, from its page: "start", "next" or "stop", as a phone's Plan sends.
    pub fn run_plan(&self, what: &str) {
        self.send(json!({"type": format!("plan_{what}")}));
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
        let mut settings = self.settings();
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
                Outgoing::Settings(_) => self.saved_by_phone(),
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
        let mut name = String::new();
        self.try_change(|settings| {
            let at = put_deck(settings, template, found)?;
            settings.active = at;
            // Made before OBS's list was here: its scene keys come when OBS does
            settings.deck_waits_for_obs = if template.obs && found.scenes.is_empty() {
                settings.profiles[at].id.clone()
            } else {
                String::new()
            };
            name = settings.profiles[at].name.clone();
            Ok(())
        })?;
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
        self.try_change(|settings| self.start_with(settings, uses, found))?;
        self.change_view(|view| view.first_tap = None);
        Ok(())
    }

    fn start_with(
        &self,
        settings: &mut Settings,
        uses: &[String],
        found: &crate::templates::Found,
    ) -> Result<(), String> {
        let wanted = crate::templates::for_picks(uses);
        let filled = |settings: &Settings| -> Vec<String> {
            (settings.profiles.iter())
                .filter(|deck| deck.pages.iter().any(|page| !page.keys.is_empty()))
                .map(|deck| deck.name.clone())
                .collect()
        };
        let before = filled(settings);
        for template in &wanted {
            put_deck(settings, template, found)?;
        }
        // By name: a new deck gets its id only as it's saved
        let mut started = lock(&self.inner.started);
        started.extend(
            filled(settings)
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
                self.show_settings();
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

    // After the stream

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
        let changed = self.try_change(|settings| {
            change(settings);
            Ok(())
        });
        if let Err(problem) = changed {
            self.tell(false, problem);
        }
    }

    /// Change the settings as they are now, with nobody else's change in between: OBS
    /// arriving and a person finishing setup both change the deck, on threads of their own.
    /// `change` itself saves nothing.
    pub fn try_change(
        &self,
        change: impl FnOnce(&mut Settings) -> Result<(), String>,
    ) -> Result<(), String> {
        let _one = lock(&self.inner.saving);
        let before = self.settings();
        let mut settings = before.clone();
        change(&mut settings)?;
        if settings == before {
            return Ok(());
        }
        self.save_one(settings)
    }

    pub fn save_settings(&self, settings: Settings) -> Result<(), String> {
        let _one = lock(&self.inner.saving);
        self.save_one(settings)
    }

    fn save_one(&self, settings: Settings) -> Result<(), String> {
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
        self.inner.hub.change_settings(settings);
        self.show_settings(); // the window sees its own save at once
        if watch_meters {
            self.listen_to_meters();
        }
        if use_obs {
            self.inner.obs_wake.notify_one();
        }
        Ok(())
    }

    /// The window shows the settings the hub has now, read as they are put there: read
    /// before, older ones could come after newer ones.
    pub(super) fn show_settings(&self) {
        let hub = &self.inner.hub;
        self.change_view(|view| view.settings = Arc::new(hub.settings()));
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

    // Phones

    // OBS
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
