//! What the window shows: one plain value the engine keeps up to date. The window
//! never asks OBS or a phone anything itself; it draws this, and only this, so what it
//! shows is what OBS and the phones confirmed.

use std::collections::BTreeMap;
use std::sync::Arc;

use deck_core::deck::Settings;
use deck_core::precheck::Check;
use serde_json::Value;

#[derive(Clone, Debug, Default)]
pub struct View {
    /// Counts every change but the live figures (the stream's speed, the mic's level),
    /// so the window redraws only those figures when nothing else changed (plan 6.39)
    pub revision: u64,
    /// The sound board in order, and the master volume.
    pub sounds: Vec<deck_core::sounds::Sound>,
    pub sounds_master: i64,
    /// Play both (true) or stop the first; the page as pads (true) or a list.
    pub sounds_both: bool,
    pub sounds_pads: bool,
    /// Quieter music while a sound plays.
    pub sounds_duck: bool,
    pub obs: ObsView,
    /// OBS's confirmed state, exactly as the phones get it (the hub's `state`).
    pub state: Value,
    /// The check before going live, every line, passed or not.
    pub check: Vec<Check>,
    /// Settings › Test report's figures so far (plan 8.14); empty while it's off.
    pub report: Arc<deck_core::report::TestReport>,
    /// Mic Guard's and the stream's alerts showing now: kind, and words.
    pub alerts: BTreeMap<String, String>,
    /// The paired phones, and which are connected now.
    pub phones: Vec<PhoneView>,
    /// The QR code's link, while the Phones screen shows it.
    pub pairing: Option<String>,
    /// The same ticket as an address a web browser opens (plan 9.19), while the QR
    /// code shows; none when this PC has no home network address.
    pub browser_pairing: Option<String>,
    /// The phone that just paired while Add a phone is open, for its last line; empty
    /// before the first one.
    pub just_paired: String,
    /// A phone asks to pair by matching numbers: show its code and ask Yes or No.
    pub asking: Option<Asking>,
    /// The decks and settings in use.
    pub settings: Arc<Settings>,
    /// The latest answer to something done from the window ("Hidden. Tap Undo…").
    pub toast: Option<Toast>,
    /// The last words a Show a message step sent, for a pop-up.
    pub message: Option<Toast>,
    pub link: LinkView,
    /// Something that went wrong at start, in plain words, shown once.
    pub problem: Option<String>,
    /// What happened, newest first: OBS, the stream, Panic, Mic Guard, phones.
    pub log: Vec<LogEntry>,
    /// The stream's sending speed and dropped frames, from OBS, while live.
    pub stream: Option<StreamStats>,
    /// Stats (final design): OBS's own figures, read every 2 seconds while live or while
    /// the Stats page is open; `None` while OBS is closed or hasn't answered yet.
    pub obs_stats: Option<ObsStats>,
    /// The sending speed through this stream, oldest first: (seconds since 1970, kbps),
    /// the last 30 minutes. Empty off air.
    pub speeds: Vec<(i64, u64)>,
    /// Stats' Editing, Meetings and This PC tabs: the whole PC as Windows reports it, read
    /// every 2 seconds while the page is open; `None` until the first reading.
    pub pc_load: Option<deck_system::load::Load>,
    /// The processor's and graphics card's use over the last 10 minutes, oldest first:
    /// (seconds since 1970, processor %, graphics %), while the page is open.
    pub loads: Vec<(i64, Option<f64>, Option<f64>)>,
    /// The program in front ("resolve.exe"), and the programs with a window open, read
    /// while Stats is open: which tab it opens on, and what the Editing and Meetings tabs
    /// say. Only program names, never a window's title.
    pub front_app: String,
    pub open_apps: Vec<String>,
    /// Windows' own mute on the default mic, while Stats is open; `None` with no mic.
    pub windows_mic_muted: Option<bool>,
    /// The mode on now (final design, Settings › Modes), by id, and why it came on.
    pub mode: Option<String>,
    pub mode_why: String,
    /// The song Windows says is playing (title, artist), for Home's Now playing widget
    pub song: Option<(String, String)>,
    /// The last song that played, kept while nothing plays, for Now playing's Play.
    pub last_song: Option<(String, String)>,
    /// Sounds › Into my mic: the virtual cable OBS lists, once looked for; Some(None)
    /// when there is none, None before it was looked for or while OBS was closed
    pub sound_cable: Option<Option<String>>,
    /// The PC is on its battery (or Windows' battery saver is on), read every 30 seconds
    pub on_battery: bool,
    /// This PC writes 21:30, not 9:30 PM. The words follow `times`; this redraws them.
    pub long_day: bool,
    /// Home's Lights card: the lights set up, as each said it was at the last look
    /// (every 20 seconds while a Home has the card, and right after a press there)
    pub lights: Vec<deck_core::runner::Light>,
    /// Your calendar from the next 2 days, read every 15 minutes while a link is set; and
    /// what went wrong at the last read, if anything
    pub calendar: Vec<deck_core::calendar::Event>,
    pub calendar_problem: String,
    /// When the calendar was last read (unix seconds), 0 for never
    pub calendar_read: i64,
    /// OBS's scene and source names, for the deck editor to offer.
    pub names: ObsNames,
    /// The Start menu's apps and games, for an app key (read when the editor opens).
    pub apps: Vec<deck_core::laptop::InstalledApp>,
    /// Programs with a window open, for "Comes up by itself" (read when it opens).
    pub running: Vec<String>,
    /// The mic's level in dB, while Settings shows its meter ("Try it"): a number only.
    pub mic_level: Option<f64>,
    /// After the stream: the newest streams kept, newest first (this PC only).
    pub recaps: Vec<deck_core::recap::Recap>,
    /// Streaming › Giveaway: the newest giveaways kept, newest first (this PC only).
    pub giveaways: Vec<deck_core::giveaway::Giveaway>,
    /// Spin to the end is running.
    pub giveaway_auto: bool,
    /// Routines' Recent runs, newest first (memory only, until the app quits).
    pub runs: Vec<deck_core::routines::Run>,
    /// Routines due while live that wait for the stream to end, by id.
    pub waiting: Vec<String>,
    /// First run's Try it: the latest key a phone tapped, and what this PC answered.
    pub first_tap: Option<FirstTap>,
    /// Whether Windows starts the app at sign-in, as Windows says (Settings).
    pub starts_with_windows: bool,
    /// A newer version on the website, once the update check (off unless turned on) saw it.
    pub update: Option<String>,
    /// The newest version's first three changes, from the website, for phones' What's new
    pub update_changes: Vec<String>,
    /// When the update check last heard from the website, as seconds since 1970 (final
    /// design, About: when it last checked); and whether the newest try got no answer.
    pub update_checked: Option<i64>,
    pub update_unreached: bool,
    /// What went wrong last time the app hit an error (plan 10.3), until the person copies
    /// the report or puts it away. Nothing is sent by itself.
    pub crash: Option<String>,
    /// Settings › Other apps › Check (plan 9.8): each app's answer, and whether a
    /// check is running now.
    pub app_checks: Vec<deck_core::runner::AppCheck>,
    pub checking_apps: bool,
    /// Settings › Other apps › Philips Hue › Pair: asking the bridge now (plan 9.17).
    pub pairing_hue: bool,
    /// Scene pictures on keys (Settings › Effects): each scene's last picture from OBS,
    /// taken when it went on air. Empty while turned off.
    /// How many times each key was pressed, per deck (favourites; this PC only).
    pub usage: Arc<deck_core::usage::Usage>,
    pub scene_pictures: std::collections::BTreeMap<String, std::sync::Arc<deck_core::ppm::Picture>>,
    /// Chat on top of your games (plan 7.4): the last lines a phone passed on, newest
    /// last, any chat that stopped working, and when a phone last passed chat on.
    pub chat: Arc<Vec<deck_core::chat::Line>>,
    pub chat_trouble: Vec<(String, String)>,
    pub chat_heard: Option<std::time::Instant>,
}

/// A key tapped on a phone during first run, as this PC answered it: never a guess.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstTap {
    pub key: String,
    pub ok: bool,
    /// The answer's own words ("Starting soon is on air"), or empty.
    pub words: String,
    /// How fast that phone answered the PC's last ping, when it has.
    pub answers_ms: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObsNames {
    pub scenes: Vec<String>,
    pub sources: Vec<String>,
    /// What kind each source is, as OBS names it ("browser_source"), by the source's name.
    pub kinds: std::collections::BTreeMap<String, String>,
    /// The filters of each source and scene that has any.
    pub filters: std::collections::BTreeMap<String, Vec<String>>,
    /// The vertical canvas's own scenes (the Aitum Vertical plugin), and OBS's transitions.
    pub vertical: Vec<String>,
    pub transitions: Vec<String>,
}

impl ObsNames {
    /// The sources whose kind starts with one of these; every source when none does, so a
    /// kind OBS names in a new way is never hidden.
    pub fn sources_of(&self, kinds: &[&str]) -> Vec<String> {
        let found: Vec<String> = self
            .sources
            .iter()
            .filter(|name| {
                self.kinds
                    .get(*name)
                    .is_some_and(|kind| kinds.iter().any(|one| kind.starts_with(one)))
            })
            .cloned()
            .collect();
        if found.is_empty() {
            self.sources.clone()
        } else {
            found
        }
    }

    /// The sources that can make a sound: pictures, colours and text can't.
    pub fn with_sound(&self) -> Vec<String> {
        const SILENT: [&str; 5] = [
            "image_source",
            "color_source",
            "text_",
            "slideshow",
            "monitor_",
        ];
        self.sources
            .iter()
            .filter(|name| {
                !self
                    .kinds
                    .get(*name)
                    .is_some_and(|kind| SILENT.iter().any(|one| kind.starts_with(one)))
            })
            .cloned()
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogEntry {
    /// Seconds since 1970.
    pub at: i64,
    pub what: String,
    pub who: String,
    /// "ok", "live", "warn" or "neutral".
    pub tone: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StreamStats {
    /// Sending speed in kilobits a second, over the last few seconds.
    pub kbps: u64,
    /// Frames OBS couldn't send, of all it sent this stream: 0 to 100.
    pub dropped_percent: f64,
    /// OBS's own share of the PC's processor, 0 to 100, as OBS says (plan 6.56).
    pub cpu: f64,
    /// Frames OBS drew in time, of all it drew since it opened: 0 to 100.
    pub drawn_percent: f64,
    /// Frames OBS couldn't send this stream, and all it sent: the network's share.
    pub dropped: u64,
    pub sent: u64,
}

/// OBS's own figures for the Stats page, as GetStats and GetVideoSettings give them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObsStats {
    /// Frames a second OBS draws now, and what it is set to (0: not known).
    pub fps: f64,
    pub fps_set: f64,
    /// Frames OBS drew too late (rendering lag), of all it drew since it opened.
    pub missed: u64,
    pub drawn: u64,
    /// Frames the encoder skipped (encoding lag), of all it was given since it opened.
    pub skipped: u64,
    pub encoded: u64,
    /// OBS's share of the processor in percent, and its memory in MB.
    pub cpu: f64,
    pub memory_mb: f64,
    /// Free space where OBS records, in MB.
    pub disk_free_mb: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObsView {
    pub connected: bool,
    /// On the stand-in OBS, not the real one.
    pub practice: bool,
    /// What is going on, in plain words: "OBS is closed. Open OBS and…".
    pub words: String,
    /// OBS's own version, like "32.0.2", while connected.
    pub version: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhoneView {
    pub id: String,
    pub name: String,
    pub connected: bool,
    /// Seconds since 1970: when it was paired, and last signed in.
    pub paired: i64,
    pub seen: i64,
    /// What the phone last said about itself, while connected.
    pub health: Option<PhoneHealth>,
}

/// A connected phone's own news: never a guess, only what it said, and how fast it
/// answered the PC's last ping.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhoneHealth {
    /// Percent, 0 to 100, if the phone said.
    pub battery: Option<u8>,
    pub charging: bool,
    /// "wifi", "cable" or "other".
    pub network: String,
    /// "14" and "0.56.0".
    pub android: String,
    pub app: String,
    /// Battery and speed on the phone, by id: "Auto" (Balanced), "Full" (Best look) or
    /// "Light" (Saver); with Auto, whether it
    /// picked Light.
    pub effects: String,
    pub light: bool,
    /// The last round trip, PC to phone and back, in ms.
    pub answers_ms: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asking {
    /// The phone's own name, as it says.
    pub name: String,
    /// The six digits both screens show.
    pub code: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    /// Counts up with every toast, so the same words twice still show twice.
    pub serial: u64,
    pub ok: bool,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkView {
    /// The port phones connect to.
    pub port: u16,
    /// What a phone checks the PC by.
    pub fingerprint: String,
    /// This PC's addresses on the home network, the likeliest first.
    pub addresses: Vec<String>,
    pub pc_name: String,
    /// Windows calls every network this PC is on Public, so phones can't reach it
    /// (plan 6.47); read when the QR code opens
    pub public_network: bool,
}
