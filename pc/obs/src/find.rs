//! Find OBS's own remote-control settings on this computer (the twin of
//! `project_control/obs/find.py`).
//!
//! OBS keeps the port and password of its WebSocket server in a small file. Reading it
//! means the streamer never has to copy a password by hand. We only ever read these
//! files; we never change them.

use std::fmt;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// obs-websocket's own default port.
pub const DEFAULT_PORT: u16 = 4455;
/// OBS 28 and newer: `plugin_config/obs-websocket/config.json`.
const JSON_FILE: [&str; 3] = ["plugin_config", "obs-websocket", "config.json"];
/// OBS 27 with the old plugin: `global.ini`, section `[OBSWebSocket]`.
const LEGACY_FILE: &str = "global.ini";
const LEGACY_SECTION: &str = "OBSWebSocket";

/// What OBS's settings file says about its WebSocket server.
#[derive(Clone, PartialEq, Eq)]
pub struct ObsRemoteSettings {
    pub source: PathBuf,
    pub enabled: bool,
    pub port: u16,
    pub auth_required: bool,
    pub password: String,
}

// Never let the password reach a log or a screen
impl fmt::Debug for ObsRemoteSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shown = if self.password.is_empty() { "" } else { "***" };
        f.debug_struct("ObsRemoteSettings")
            .field("source", &self.source)
            .field("enabled", &self.enabled)
            .field("port", &self.port)
            .field("auth_required", &self.auth_required)
            .field("password", &shown)
            .finish()
    }
}

/// Every folder OBS may keep its settings in, most likely first. `env` looks up an
/// environment variable.
pub fn obs_folders(env: &dyn Fn(&str) -> Option<String>, home: &Path) -> Vec<PathBuf> {
    let set = |name: &str| env(name).filter(|value| !value.is_empty());
    let mut folders = Vec::new();
    if let Some(appdata) = set("APPDATA") {
        // The normal installer and Steam
        folders.push(PathBuf::from(appdata).join("obs-studio"));
    }
    if let Some(local) = set("LOCALAPPDATA") {
        // The Microsoft Store version keeps a private copy
        let packages = PathBuf::from(local).join("Packages");
        if let Ok(entries) = std::fs::read_dir(&packages) {
            let mut found: Vec<PathBuf> = entries
                .flatten()
                .filter(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with("OBSProject.OBSStudio_")
                })
                .map(|entry| entry.path())
                .filter(|path| path.is_dir())
                .collect();
            found.sort();
            for package in found {
                folders.push(
                    package
                        .join("LocalCache")
                        .join("Roaming")
                        .join("obs-studio"),
                );
            }
        }
    }
    if let Some(config) = set("XDG_CONFIG_HOME") {
        folders.push(PathBuf::from(config).join("obs-studio"));
    }
    folders.push(home.join(".config").join("obs-studio"));
    folders.push(
        home.join(".var")
            .join("app")
            .join("com.obsproject.Studio")
            .join("config")
            .join("obs-studio"),
    );
    folders.push(
        home.join("Library")
            .join("Application Support")
            .join("obs-studio"),
    );
    let mut seen = Vec::new();
    folders.retain(|folder| {
        let new = !seen.contains(folder);
        seen.push(folder.clone());
        new
    });
    folders
}

/// Read one settings file, new style (JSON) or old style (`global.ini`). `None` if it
/// can't be used.
pub fn read_settings_file(path: &Path) -> Option<ObsRemoteSettings> {
    let bytes = std::fs::read(path).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let is_json = path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"));
    if is_json {
        let data: Value = serde_json::from_str(text).ok()?;
        let data = data.as_object()?;
        return Some(ObsRemoteSettings {
            source: path.to_path_buf(),
            enabled: truthy(data.get("server_enabled"), false),
            port: port(data.get("server_port").map(plain).as_deref()),
            auth_required: truthy(data.get("auth_required"), true),
            password: data
                .get("server_password")
                .filter(|value| truthy(Some(value), false))
                .map(plain)
                .unwrap_or_default(),
        });
    }
    let section = ini_section(text, LEGACY_SECTION)?;
    let value = |key: &str| {
        section
            .iter()
            .rev() // the last one wins, as in OBS
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    };
    let yes = |key: &str, default: &str| {
        value(key)
            .unwrap_or(default)
            .trim()
            .eq_ignore_ascii_case("true")
    };
    Some(ObsRemoteSettings {
        source: path.to_path_buf(),
        enabled: yes("ServerEnabled", "false"),
        port: port(value("ServerPort")),
        auth_required: yes("AuthRequired", "true"),
        password: value("ServerPassword").unwrap_or_default().to_string(),
    })
}

/// The first usable settings file. `extra_files` are tried first.
pub fn find_obs_settings(
    env: &dyn Fn(&str) -> Option<String>,
    home: &Path,
    extra_files: &[PathBuf],
) -> Option<ObsRemoteSettings> {
    let mut candidates: Vec<PathBuf> = extra_files.to_vec();
    for folder in obs_folders(env, home) {
        let mut json = folder.clone();
        for part in JSON_FILE {
            json.push(part);
        }
        candidates.push(json);
        candidates.push(folder.join(LEGACY_FILE));
    }
    candidates
        .iter()
        .filter(|path| path.is_file())
        .find_map(|path| read_settings_file(path))
}

/// The same, for this computer and the person using it.
pub fn find_on_this_pc(extra_files: &[PathBuf]) -> Option<ObsRemoteSettings> {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default();
    find_obs_settings(&|name| std::env::var(name).ok(), &home, extra_files)
}

/// Python's `bool()` of a JSON value, as `find.py` reads the file.
fn truthy(value: Option<&Value>, default: bool) -> bool {
    match value {
        None => default,
        Some(Value::Null) => false,
        Some(Value::Bool(yes)) => *yes,
        Some(Value::Number(number)) => number.as_f64().is_some_and(|n| n != 0.0),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(items)) => !items.is_empty(),
        Some(Value::Object(fields)) => !fields.is_empty(),
    }
}

/// A JSON value as plain text: a string as it is, anything else as JSON writes it.
fn plain(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// A port from the file, or OBS's default when it is missing or nonsense.
fn port(value: Option<&str>) -> u16 {
    value
        .and_then(|text| text.trim().parse::<u16>().ok())
        .filter(|port| *port > 0)
        .unwrap_or(DEFAULT_PORT)
}

/// The `key=value` lines of one `[section]` of an INI file, in order. Keys keep their
/// capitals; a value runs to the end of its line, so a password may hold `=`, `;` or `#`.
fn ini_section(text: &str, wanted: &str) -> Option<Vec<(String, String)>> {
    let mut found = false;
    let mut inside = false;
    let mut lines = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
            continue;
        }
        if let Some(name) = trimmed
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            inside = name.trim() == wanted;
            found |= inside;
            continue;
        }
        if !inside {
            continue;
        }
        let split = trimmed.find(['=', ':']);
        if let Some(at) = split {
            let (key, value) = trimmed.split_at(at);
            lines.push((key.trim().to_string(), value[1..].trim().to_string()));
        }
    }
    found.then_some(lines)
}
