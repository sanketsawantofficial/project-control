//! What the PC itself can do for a key: sounds, media keys, shortcuts, programs,
//! websites, typing, locking, the mic for every app. The Windows version comes with the
//! app's window (step R3); [`FakeLaptop`] stands in for it everywhere else.
//!
//! The app never watches the keyboard: these only send.

use std::collections::BTreeMap;
use std::sync::Mutex;

/// The PC itself. Each call is quick; an `Err` is plain words for the phone.
pub trait Laptop: Send + Sync {
    fn play_sound(&self, file: &str) -> Result<(), String>;
    /// Stop the sound file play_sound started, if it still plays.
    fn stop_sound(&self) {}
    fn media(&self, key: &str) -> Result<(), String>;
    fn hotkey(&self, keys: &str) -> Result<(), String>;
    /// Press a shortcut meant for the app just brought to the front. It gets there even when
    /// it's one this app holds for itself: Meet's chat is Ctrl+Alt+C, and so is ours.
    fn hotkey_in_app(&self, keys: &str) -> Result<(), String> {
        self.hotkey(keys)
    }
    /// Hold these keys down, in order ("ctrl+alt"), for a macro (plan 9.4).
    fn keys_down(&self, _keys: &str) -> Result<(), String> {
        Err("Holding keys works on Windows.".into())
    }
    /// Let them go, last first.
    fn keys_up(&self, _keys: &str) -> Result<(), String> {
        Err("Holding keys works on Windows.".into())
    }
    fn open_app(&self, path: &str) -> Result<(), String>;
    fn open_website(&self, url: &str) -> Result<(), String>;
    fn type_text(&self, text: &str) -> Result<(), String>;
    fn lock(&self) -> Result<(), String>;
    /// Sleep ("sleep"), restart ("restart") or turn off ("shutdown"), now, as the Start menu
    /// does: a program with unsaved work can still hold it.
    fn power(&self, _what: &str) -> Result<(), String> {
        Err("Sleep, restart and shut down work on Windows.".into())
    }
    /// This user's Pictures folder, where Take a picture of the stream saves.
    fn pictures_folder(&self) -> Option<std::path::PathBuf> {
        None
    }
    /// Windows' own mic mute for every app: "toggle", "mute" or "unmute". Gives what
    /// Windows reads back afterwards, or `None` when there is no microphone.
    fn mic_everywhere(&self, change: &str) -> Result<Option<bool>, String>;
    /// A VoiceMeeter channel ("Strip[0]", "Bus[1]"): "mute" flips its mute, "up" or
    /// "down" moves its gain 3 dB. Gives the value VoiceMeeter reads back (plan 9.7).
    fn voicemeeter(&self, _channel: &str, _change: &str) -> Result<f32, String> {
        Err("VoiceMeeter works on Windows.".into())
    }
    /// VoiceMeeter, read and left as it is (plan 9.8): what it says in words, or why it
    /// can't be reached. None when it isn't installed, so nobody is told about it.
    fn voicemeeter_look(&self) -> Option<Result<String, String>> {
        None
    }
    /// One program's own volume in Windows' mixer (plan 9.5): "up" or "down" a tenth,
    /// or "mute" on/off, for every sound it plays. Gives its level (0 to 100) and
    /// whether it is muted, as Windows reads them back, or `None` when it plays no sound.
    fn app_volume(&self, _program: &str, _change: &str) -> Result<Option<(u8, bool)>, String> {
        Err("App volume works on Windows.".into())
    }
    /// Windows' own volume, the speakers in use (plan 9.13): "up", "down", "set:45",
    /// "mute" on/off or "read". Gives the level (0 to 100) and mute as Windows reads them
    /// back, or `None` when the PC has no speakers. App volume takes "set:" and "read" too.
    fn windows_volume(&self, _change: &str) -> Result<Option<(u8, bool)>, String> {
        Err("Windows' volume works on Windows.".into())
    }
    /// Bring the first open program of `targets` to the front ("zoom.exe", or
    /// "chrome.exe|Meet" for a window whose title has "Meet"). False if none is open.
    fn focus_app(&self, targets: &[&str]) -> Result<bool, String>;
    /// The program in front, like "obs64.exe".
    fn front_app(&self) -> String;
    fn running_apps(&self) -> Vec<String>;
    /// Windows' own mic right now: its loudness (0 to 1) and whether Windows has it
    /// muted, for Mic Guard while OBS is closed. A number only; nothing is recorded.
    /// `None` when there is no mic (and everywhere but Windows).
    /// This app's own CPU time so far (ms), its working set (bytes), and the PC's logical
    /// processors, for the test report (plan 8.14). `None` where it can't be read.
    fn own_usage(&self) -> Option<(u64, u64, u32)> {
        None
    }
    fn mic_meter(&self) -> Option<(f64, bool)> {
        None
    }
    /// How busy the whole PC is now, for the phone's PC number keys. Read only while a phone
    /// shows one. `None` where it can't be read (everywhere but Windows).
    fn pc_load(&self) -> Option<PcLoad> {
        None
    }
    /// Running on its battery now, or with Windows' own battery saver on (final design,
    /// "Saver on battery"). False for a PC with no battery, and everywhere but Windows.
    fn on_battery(&self) -> bool {
        false
    }
    /// Whether this PC's clock shows 21:30 instead of 9:30 PM, so every time in the window
    /// follows it; `None` when it can't be read (and everywhere but Windows).
    fn twenty_four_hours(&self) -> Option<bool> {
        None
    }
    /// Whether Windows has the default mic muted, for Stats' Meetings tab; `None` when
    /// there is no mic (and everywhere but Windows).
    fn mic_muted(&self) -> Option<bool> {
        None
    }
    /// Put text on the clipboard, for the person to paste (After the stream's chapters).
    fn copy_text(&self, _text: &str) -> Result<(), String> {
        Err("Copying isn't ready on this computer. Select the text and press Ctrl+C.".into())
    }
    /// Open the file's folder with the file picked (a clip OBS saved).
    fn show_file(&self, _path: &str) -> Result<(), String> {
        Err("Showing a file isn't ready on this computer.".into())
    }
    /// Whether the app starts when this user signs in to Windows (Settings).
    fn starts_with_windows(&self) -> bool {
        false
    }
    /// Whether Windows calls every network this PC is on Public, hiding it from phones
    /// (plan 6.47). None: unknown.
    fn network_is_public(&self) -> Option<bool> {
        None
    }
    /// The song Windows says is playing now (Spotify, a browser, any player that tells
    /// Windows): its title and artist (plan 6.49). None: nothing playing, or unknown.
    fn now_playing(&self) -> Option<(String, String)> {
        None
    }
    fn set_start_with_windows(&self, _on: bool) -> Result<(), String> {
        Err("Starting with the computer is for Windows.".into())
    }
    /// A small text file from the web, for the update check (only when turned on).
    fn fetch_text(&self, _url: &str) -> Option<String> {
        None
    }
    /// A person's whole calendar file, which can be a few MB.
    fn fetch_calendar(&self, url: &str) -> Option<String> {
        self.fetch_text(url)
    }
    /// The apps and games in this PC's Start menu, for "Add an app or game". Read on
    /// this PC only; nothing is sent anywhere.
    fn installed_apps(&self) -> Vec<InstalledApp> {
        Vec::new()
    }
    /// The program a Start menu shortcut starts, like "spotify.exe", so its key can
    /// find its window. `None` when Windows can't tell (a game opened by its launcher).
    fn program_of_shortcut(&self, _path: &str) -> Option<String> {
        None
    }
    /// A program's (or shortcut's) own icon, as Windows shows it: width, height and
    /// RGBA pixels. `None` when there's none.
    fn program_icon(&self, _path: &str) -> Option<(u32, u32, Vec<u8>)> {
        None
    }
}

/// How busy the whole PC is, in percent, as Task Manager's Performance tab shows it. Each
/// is `None` when Windows doesn't say, or not yet: two of them need two looks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PcLoad {
    pub processor: Option<f64>,
    pub graphics: Option<f64>,
    pub memory: Option<f64>,
}

/// An app or game in the Start menu: its name, and the shortcut that opens it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledApp {
    pub name: String,
    pub path: String,
}

/// Start menu entries that aren't apps to open from a key.
const NOT_APPS: [&str; 8] = [
    "uninstall",
    "help",
    "read me",
    "readme",
    "manual",
    "documentation",
    "website",
    "license",
];

/// The apps and games in these Start menu folders (and their folders, a few deep):
/// every shortcut, named as the Start menu names it, once each, in a-to-z order.
pub fn apps_in(folders: &[std::path::PathBuf]) -> Vec<InstalledApp> {
    fn walk(folder: &std::path::Path, depth: usize, found: &mut Vec<InstalledApp>) {
        let Ok(entries) = std::fs::read_dir(folder) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if depth < 3 {
                    walk(&path, depth + 1, found);
                }
                continue;
            }
            let is_link = path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("lnk") || e.eq_ignore_ascii_case("url"));
            let name = path
                .file_stem()
                .map(|s| s.to_string_lossy().trim().to_string())
                .unwrap_or_default();
            let lower = name.to_lowercase();
            if is_link && !name.is_empty() && !NOT_APPS.iter().any(|word| lower.contains(word)) {
                found.push(InstalledApp {
                    name,
                    path: path.display().to_string(),
                });
            }
        }
    }
    let depth = |path: &str| std::path::Path::new(path).components().count();
    let mut found = Vec::new();
    for folder in folders {
        walk(folder, 0, &mut found);
    }
    found.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            // Of two with one name, the one nearer the top of the Start menu
            .then(depth(&a.path).cmp(&depth(&b.path)))
            .then(a.path.cmp(&b.path))
    });
    found.dedup_by(|a, b| a.name.eq_ignore_ascii_case(&b.name));
    found
}

/// Remembers what it was asked to do. Tests make a call fail with [`FakeLaptop::fail`].
#[derive(Default)]
pub struct FakeLaptop {
    state: Mutex<FakeState>,
}

#[derive(Default)]
struct FakeState {
    calls: Vec<(String, String)>,
    fail: Vec<(String, String)>,
    /// `None`: every app counts as open.
    open_apps: Option<Vec<String>>,
    front: String,
    /// Windows' own mic mute; `None`: no microphone.
    mic_muted: Option<bool>,
    starts_with_windows: bool,
    /// Windows' network kind: Some(true) when it is Public
    public_network: Option<bool>,
    /// The song playing now: title and artist.
    song: Option<(String, String)>,
    /// How busy the PC is.
    load: Option<PcLoad>,
    /// What the website says, for the update check; `None`: no answer.
    web: Option<String>,
    /// Unplugged, on its battery.
    battery: bool,
    apps: Vec<InstalledApp>,
    /// Shortcut path, and the program it starts.
    shortcuts: Vec<(String, String)>,
    /// VoiceMeeter's channels, by name; `None`: VoiceMeeter isn't open.
    voicemeeter: Option<BTreeMap<String, f32>>,
    /// Programs playing sound: their level and mute.
    app_levels: Vec<(String, u8, bool)>,
    /// Windows' own volume and mute; `None`: no speakers.
    windows_level: Option<(u8, bool)>,
    /// Shortcuts this app holds for itself: pressed plainly, they come back to it.
    own_shortcuts: Vec<String>,
}

impl FakeLaptop {
    pub fn set_load(&self, load: Option<PcLoad>) {
        self.state().load = load;
    }

    pub fn new() -> FakeLaptop {
        let laptop = FakeLaptop::default();
        laptop.state().mic_muted = Some(false);
        laptop
    }

    fn state(&self) -> std::sync::MutexGuard<'_, FakeState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Windows calls this PC's network Public (true) or not (false).
    pub fn set_public_network(&self, public: Option<bool>) {
        self.state().public_network = public;
    }

    /// The song Windows says is playing: title and artist.
    pub fn set_song(&self, song: Option<(&str, &str)>) {
        self.state().song = song.map(|(title, artist)| (title.into(), artist.into()));
    }

    /// Every call so far: its name and what it was given.
    pub fn calls(&self) -> Vec<(String, String)> {
        self.state().calls.clone()
    }

    /// Make `call` fail with these words.
    pub fn fail(&self, call: &str, words: &str) {
        self.state()
            .fail
            .push((call.to_string(), words.to_string()));
    }

    /// Only these programs are open.
    pub fn set_open_apps(&self, apps: &[&str]) {
        self.state().open_apps = Some(apps.iter().map(|app| app.to_string()).collect());
    }

    /// VoiceMeeter is open, every channel unmuted at 0 dB.
    pub fn open_voicemeeter(&self) {
        self.state().voicemeeter = Some(BTreeMap::new());
    }

    /// This program plays sound at this level.
    pub fn set_app_level(&self, program: &str, level: u8) {
        self.state()
            .app_levels
            .push((program.to_string(), level, false));
    }

    /// Windows' own volume, unmuted; `None`: no speakers.
    pub fn set_windows_level(&self, level: Option<u8>) {
        self.state().windows_level = level.map(|level| (level, false));
    }

    /// This app holds these shortcuts, as it holds Ctrl+Alt+C for Chat on your screen: a
    /// plain press of one is noted as "own_shortcut", since no other app gets it.
    pub fn hold_shortcuts(&self, keys: &[&str]) {
        self.state().own_shortcuts = keys.iter().map(|keys| keys.to_string()).collect();
    }

    pub fn set_front(&self, app: &str) {
        self.state().front = app.to_string();
    }

    /// What the website answers the update check with.
    pub fn set_web(&self, text: Option<&str>) {
        self.state().web = text.map(str::to_string);
    }

    /// Unplugged, on its battery (or plugged in again).
    pub fn set_battery(&self, on: bool) {
        self.state().battery = on;
    }

    /// Windows' mic mute; `None` for a PC with no microphone.
    pub fn set_mic(&self, muted: Option<bool>) {
        self.state().mic_muted = muted;
    }

    /// The Start menu's apps.
    pub fn set_installed_apps(&self, apps: &[(&str, &str)]) {
        self.state().apps = apps
            .iter()
            .map(|(name, path)| InstalledApp {
                name: name.to_string(),
                path: path.to_string(),
            })
            .collect();
    }

    /// The program a shortcut starts.
    pub fn set_shortcut(&self, path: &str, program: &str) {
        self.state()
            .shortcuts
            .push((path.to_string(), program.to_string()));
    }

    fn call(&self, name: &str, value: &str) -> Result<(), String> {
        let mut state = self.state();
        if let Some((_, words)) = state.fail.iter().find(|(call, _)| call == name) {
            return Err(words.clone());
        }
        state.calls.push((name.to_string(), value.to_string()));
        Ok(())
    }
}

impl Laptop for FakeLaptop {
    fn play_sound(&self, file: &str) -> Result<(), String> {
        self.call("play_sound", file)
    }

    fn stop_sound(&self) {
        let _ = self.call("stop_sound", "");
    }

    fn power(&self, what: &str) -> Result<(), String> {
        self.call("power", what)
    }

    fn pictures_folder(&self) -> Option<std::path::PathBuf> {
        Some(std::env::temp_dir())
    }

    fn now_playing(&self) -> Option<(String, String)> {
        self.state().song.clone()
    }

    fn pc_load(&self) -> Option<PcLoad> {
        self.state().load
    }

    fn media(&self, key: &str) -> Result<(), String> {
        self.call("media", key)
    }

    fn hotkey(&self, keys: &str) -> Result<(), String> {
        let own = self.state().own_shortcuts.iter().any(|own| own == keys);
        self.call(if own { "own_shortcut" } else { "hotkey" }, keys)
    }

    fn hotkey_in_app(&self, keys: &str) -> Result<(), String> {
        self.call("hotkey", keys)
    }

    fn keys_down(&self, keys: &str) -> Result<(), String> {
        self.call("keys_down", keys)
    }

    fn keys_up(&self, keys: &str) -> Result<(), String> {
        self.call("keys_up", keys)
    }

    fn open_app(&self, path: &str) -> Result<(), String> {
        self.call("open_app", path)
    }

    fn open_website(&self, url: &str) -> Result<(), String> {
        self.call("open_website", url)
    }

    fn type_text(&self, text: &str) -> Result<(), String> {
        self.call("type_text", text)
    }

    fn lock(&self) -> Result<(), String> {
        self.call("lock", "")
    }

    fn voicemeeter_look(&self) -> Option<Result<String, String>> {
        self.state()
            .voicemeeter
            .as_ref()
            .map(|_| Ok("VoiceMeeter is open".to_string()))
    }

    fn voicemeeter(&self, channel: &str, change: &str) -> Result<f32, String> {
        self.call("voicemeeter", &format!("{channel} {change}"))?;
        let mut state = self.state();
        let Some(channels) = state.voicemeeter.as_mut() else {
            return Err("VoiceMeeter isn't open".into());
        };
        let key = format!(
            "{channel}.{}",
            if change == "mute" { "Mute" } else { "Gain" }
        );
        let now = channels.entry(key).or_insert(0.0);
        *now = match change {
            "mute" => 1.0 - *now,
            "up" => (*now + 3.0).min(12.0),
            _ => (*now - 3.0).max(-60.0),
        };
        Ok(*now)
    }

    fn app_volume(&self, program: &str, change: &str) -> Result<Option<(u8, bool)>, String> {
        self.call("app_volume", &format!("{program} {change}"))?;
        let mut state = self.state();
        let Some(app) = state
            .app_levels
            .iter_mut()
            .find(|a| a.0.eq_ignore_ascii_case(program))
        else {
            return Ok(None);
        };
        change_level(&mut app.1, &mut app.2, change)?;
        Ok(Some((app.1, app.2)))
    }

    fn windows_volume(&self, change: &str) -> Result<Option<(u8, bool)>, String> {
        self.call("windows_volume", change)?;
        let mut state = self.state();
        let Some((level, muted)) = state.windows_level.as_mut() else {
            return Ok(None);
        };
        change_level(level, muted, change)?;
        Ok(Some((*level, *muted)))
    }

    fn mic_everywhere(&self, change: &str) -> Result<Option<bool>, String> {
        self.call("mic_everywhere", change)?;
        let mut state = self.state();
        let Some(muted) = state.mic_muted else {
            return Ok(None);
        };
        let muted = match change {
            "toggle" => !muted,
            "mute" => true,
            _ => false,
        };
        state.mic_muted = Some(muted);
        Ok(Some(muted))
    }

    fn focus_app(&self, targets: &[&str]) -> Result<bool, String> {
        self.call("focus_app", &targets.join(","))?;
        let state = self.state();
        let Some(open) = &state.open_apps else {
            return Ok(true);
        };
        let wanted: Vec<String> = targets
            .iter()
            .map(|target| target.split('|').next().unwrap_or_default().to_lowercase())
            .collect();
        Ok(open.iter().any(|app| wanted.contains(&app.to_lowercase())))
    }

    fn front_app(&self) -> String {
        self.state().front.clone()
    }

    fn mic_muted(&self) -> Option<bool> {
        self.state().mic_muted
    }

    fn on_battery(&self) -> bool {
        self.state().battery
    }

    fn running_apps(&self) -> Vec<String> {
        self.state().open_apps.clone().unwrap_or_default()
    }

    fn copy_text(&self, text: &str) -> Result<(), String> {
        self.call("copy_text", text)
    }

    fn show_file(&self, path: &str) -> Result<(), String> {
        self.call("show_file", path)
    }

    fn starts_with_windows(&self) -> bool {
        self.state().starts_with_windows
    }

    fn network_is_public(&self) -> Option<bool> {
        self.state().public_network
    }

    fn set_start_with_windows(&self, on: bool) -> Result<(), String> {
        self.call("start_with_windows", if on { "on" } else { "off" })?;
        self.state().starts_with_windows = on;
        Ok(())
    }

    fn fetch_text(&self, url: &str) -> Option<String> {
        self.state().calls.push(("fetch".into(), url.into()));
        self.state().web.clone()
    }

    fn installed_apps(&self) -> Vec<InstalledApp> {
        self.state().apps.clone()
    }

    fn program_icon(&self, path: &str) -> Option<(u32, u32, Vec<u8>)> {
        // A plain 2 by 2 icon for any program it knows
        let state = self.state();
        let known = state.apps.iter().any(|app| app.path == path) || path.ends_with(".exe");
        known.then(|| (2, 2, [40, 120, 220, 255].repeat(4)))
    }

    fn program_of_shortcut(&self, path: &str) -> Option<String> {
        let state = self.state();
        let found = state.shortcuts.iter().find(|(link, _)| link == path);
        found.map(|(_, program)| program.clone())
    }
}

/// The PC app until its Windows parts arrive: every key that acts on the PC itself says
/// so plainly, instead of pretending it worked.
#[derive(Default)]
pub struct NotYet;

/// What a PC key answers until the Windows parts are in.
pub const NOT_YET: &str = "Keys that act on the PC itself come in the next update";

impl Laptop for NotYet {
    fn play_sound(&self, _: &str) -> Result<(), String> {
        Err(NOT_YET.into())
    }

    fn media(&self, _: &str) -> Result<(), String> {
        Err(NOT_YET.into())
    }

    fn hotkey(&self, _: &str) -> Result<(), String> {
        Err(NOT_YET.into())
    }

    fn open_app(&self, _: &str) -> Result<(), String> {
        Err(NOT_YET.into())
    }

    fn open_website(&self, _: &str) -> Result<(), String> {
        Err(NOT_YET.into())
    }

    fn type_text(&self, _: &str) -> Result<(), String> {
        Err(NOT_YET.into())
    }

    fn lock(&self) -> Result<(), String> {
        Err(NOT_YET.into())
    }

    fn mic_everywhere(&self, _: &str) -> Result<Option<bool>, String> {
        Err(NOT_YET.into())
    }

    fn focus_app(&self, _: &[&str]) -> Result<bool, String> {
        Err(NOT_YET.into())
    }

    fn front_app(&self) -> String {
        String::new()
    }

    fn running_apps(&self) -> Vec<String> {
        Vec::new()
    }
}

/// A stand-in's level after a change: as Windows would, a tenth up or down, a level set,
/// the mute flipped, or nothing for "read".
fn change_level(level: &mut u8, muted: &mut bool, change: &str) -> Result<(), String> {
    match change {
        "up" => *level = (*level + 10).min(100),
        "down" => *level = level.saturating_sub(10),
        "mute" => *muted = !*muted,
        "read" => {}
        _ => match change
            .strip_prefix("set:")
            .and_then(|n| n.parse::<u8>().ok())
        {
            Some(to) if to <= 100 => *level = to,
            _ => return Err(format!("'{change}' isn't a volume change")),
        },
    }
    Ok(())
}
