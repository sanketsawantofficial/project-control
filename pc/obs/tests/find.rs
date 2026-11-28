//! Finding OBS's own remote-control settings (the twins of tests/test_obs_find.py).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use deck_obs::find::{find_obs_settings, obs_folders, read_settings_file, DEFAULT_PORT};
use serde_json::{json, Value};

const PASSWORD: &str = "kY7%abc=#;xyz";

const OLD_STYLE: &str = "\u{feff}[General]\nPre19Defaults=false\n\n[OBSWebSocket]\nFirstLoad=false\nServerEnabled=true\nServerPort=4455\nAlertsEnabled=false\nAuthRequired=true\nServerPassword=kY7%abc=#;xyz\n";

/// A new empty folder for one test.
fn folder() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "deck-find-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn new_style() -> Value {
    json!({
        "alerts_enabled": false,
        "auth_required": true,
        "first_load": false,
        "server_enabled": true,
        "server_password": PASSWORD,
        "server_port": 4460,
    })
}

fn write_new_style(obs: &Path, changes: Value) -> PathBuf {
    let mut data = new_style();
    for (name, value) in changes.as_object().unwrap() {
        data[name] = value.clone();
    }
    let path = obs
        .join("plugin_config")
        .join("obs-websocket")
        .join("config.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, data.to_string()).unwrap();
    path
}

fn env(pairs: &[(&str, &Path)]) -> impl Fn(&str) -> Option<String> {
    let pairs: Vec<(String, String)> = pairs
        .iter()
        .map(|(name, path)| (name.to_string(), path.to_string_lossy().into_owned()))
        .collect();
    move |name| {
        pairs
            .iter()
            .find(|(wanted, _)| wanted == name)
            .map(|(_, value)| value.clone())
    }
}

#[test]
fn reads_the_new_style_file() {
    let settings = read_settings_file(&write_new_style(&folder(), json!({}))).unwrap();
    assert!(settings.enabled);
    assert_eq!(settings.port, 4460);
    assert!(settings.auth_required);
    assert_eq!(settings.password, PASSWORD);
}

#[test]
fn reads_the_old_style_file_with_awkward_password_characters() {
    let path = folder().join("global.ini");
    std::fs::write(&path, OLD_STYLE).unwrap();
    let settings = read_settings_file(&path).unwrap();
    assert!(settings.enabled);
    assert_eq!(settings.port, 4455);
    assert_eq!(settings.password, PASSWORD);
}

#[test]
fn remote_control_switched_off_is_noticed() {
    let path = write_new_style(&folder(), json!({"server_enabled": false}));
    assert!(!read_settings_file(&path).unwrap().enabled);
}

#[test]
fn broken_or_unrelated_files_are_ignored() {
    let here = folder();
    let broken = here.join("config.json");
    std::fs::write(&broken, "{not json").unwrap();
    let unrelated = here.join("global.ini");
    std::fs::write(&unrelated, "[General]\nName=value\n").unwrap();
    assert!(read_settings_file(&broken).is_none());
    assert!(read_settings_file(&unrelated).is_none());
    assert!(read_settings_file(&here.join("missing.json")).is_none());
}

#[test]
fn a_nonsense_port_falls_back_to_the_default() {
    for port in [
        json!("abc"),
        json!(0),
        json!(70000),
        json!(true),
        json!(4460.5),
    ] {
        let path = write_new_style(&folder(), json!({"server_port": port}));
        assert_eq!(
            read_settings_file(&path).unwrap().port,
            DEFAULT_PORT,
            "{port}"
        );
    }
    let path = write_new_style(&folder(), json!({"server_port": "4470"}));
    assert_eq!(read_settings_file(&path).unwrap().port, 4470);
}

#[test]
fn finds_the_file_under_appdata() {
    let here = folder();
    let appdata = here.join("AppData").join("Roaming");
    let expected = write_new_style(&appdata.join("obs-studio"), json!({}));
    let settings = find_obs_settings(&env(&[("APPDATA", &appdata)]), &here.join("nobody"), &[]);
    assert_eq!(settings.unwrap().source, expected);
}

#[test]
fn new_style_wins_over_old_style() {
    let here = folder();
    let appdata = here.join("Roaming");
    write_new_style(&appdata.join("obs-studio"), json!({"server_port": 5000}));
    std::fs::write(appdata.join("obs-studio").join("global.ini"), OLD_STYLE).unwrap();
    let settings = find_obs_settings(&env(&[("APPDATA", &appdata)]), &here, &[]);
    assert_eq!(settings.unwrap().port, 5000);
}

#[test]
fn finds_the_microsoft_store_version() {
    let here = folder();
    let local = here.join("Local");
    let package = local
        .join("Packages")
        .join("OBSProject.OBSStudio_abc123")
        .join("LocalCache")
        .join("Roaming");
    let expected = write_new_style(&package.join("obs-studio"), json!({}));
    let roaming = here.join("Roaming");
    let found = find_obs_settings(
        &env(&[("APPDATA", &roaming), ("LOCALAPPDATA", &local)]),
        &here.join("nobody"),
        &[],
    );
    assert_eq!(found.unwrap().source, expected);
}

#[test]
fn a_file_named_by_hand_is_tried_first() {
    let here = folder();
    let appdata = here.join("Roaming");
    write_new_style(&appdata.join("obs-studio"), json!({"server_port": 5000}));
    let portable = write_new_style(&here.join("portable"), json!({"server_port": 6000}));
    let found = find_obs_settings(&env(&[("APPDATA", &appdata)]), &here, &[portable]);
    assert_eq!(found.unwrap().port, 6000);
}

#[test]
fn nothing_found_is_none_not_an_error() {
    let here = folder();
    assert!(find_obs_settings(&env(&[]), &here, &[]).is_none());
    assert!(!obs_folders(&env(&[]), &here).is_empty()); // still lists where it would look
}

#[test]
fn the_password_never_shows_when_printed() {
    let settings = read_settings_file(&write_new_style(&folder(), json!({}))).unwrap();
    assert!(!format!("{settings:?}").contains("kY7"));
}
