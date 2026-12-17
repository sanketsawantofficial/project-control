//! Decks from other deck apps (flow review 41): an Elgato Stream Deck profile file
//! (.streamDeckProfile, a zip of one manifest.json per page) read into a deck file's
//! JSON, so the usual "Add decks from a file" shows what's in it before anything is
//! added. Keys this app has no match for are left out and named; nothing runs.
//!
//! Touch Portal's files aren't read yet: its page format isn't published, and a guess
//! could put the wrong action on a key.

use std::io::Read;

use serde_json::{json, Map, Value};

/// The most a file may hold once unpacked: a profile is a few hundred kilobytes of JSON
/// and small pictures; anything bigger isn't one.
const MOST_UNPACKED: u64 = 32 * 1024 * 1024;

/// Whether the bytes are a zip file (a Stream Deck profile is one).
pub fn is_zip(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK\x03\x04")
}

/// The files in a zip whose names end in `ending`, as (name, contents). Only stored and
/// deflated entries, as Stream Deck writes them.
pub fn zip_files(bytes: &[u8], ending: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let bad = || "That file isn't a deck file.".to_string();
    // The end of the central directory: its last 22 bytes, plus any comment
    let start = bytes.len().saturating_sub(22 + 65_535);
    let end = (start..bytes.len().saturating_sub(21))
        .rev()
        .find(|&at| bytes[at..].starts_with(b"PK\x05\x06"))
        .ok_or_else(bad)?;
    let u16_at = |at: usize| -> Result<usize, String> {
        bytes
            .get(at..at + 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)
            .ok_or_else(bad)
    };
    let u32_at = |at: usize| -> Result<usize, String> {
        bytes
            .get(at..at + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
            .ok_or_else(bad)
    };
    let count = u16_at(end + 10)?;
    let mut at = u32_at(end + 16)?;
    let mut files = Vec::new();
    let mut unpacked: u64 = 0;
    for _ in 0..count {
        if !bytes
            .get(at..)
            .is_some_and(|b| b.starts_with(b"PK\x01\x02"))
        {
            return Err(bad());
        }
        let method = u16_at(at + 10)?;
        let packed = u32_at(at + 20)?;
        let size = u32_at(at + 24)?;
        let name_len = u16_at(at + 28)?;
        let extra_len = u16_at(at + 30)?;
        let comment_len = u16_at(at + 32)?;
        let local = u32_at(at + 42)?;
        let name = String::from_utf8_lossy(bytes.get(at + 46..at + 46 + name_len).ok_or_else(bad)?)
            .replace('\\', "/");
        at += 46 + name_len + extra_len + comment_len;
        if !name.to_lowercase().ends_with(&ending.to_lowercase()) {
            continue;
        }
        unpacked += size as u64;
        if unpacked > MOST_UNPACKED {
            return Err("That file is too big to be a deck.".into());
        }
        if !bytes
            .get(local..)
            .is_some_and(|b| b.starts_with(b"PK\x03\x04"))
        {
            return Err(bad());
        }
        let data_at = local + 30 + u16_at(local + 26)? + u16_at(local + 28)?;
        let data = bytes.get(data_at..data_at + packed).ok_or_else(bad)?;
        let contents = match method {
            0 => data.to_vec(),
            8 => {
                let mut out = Vec::with_capacity(size);
                flate2::read::DeflateDecoder::new(data)
                    .take(MOST_UNPACKED)
                    .read_to_end(&mut out)
                    .map_err(|_| bad())?;
                out
            }
            _ => return Err("That file is packed in a way this app can't read.".into()),
        };
        files.push((name, contents));
    }
    Ok(files)
}

/// What a Stream Deck profile becomes: a deck file's JSON, and the keys left out.
#[derive(Debug)]
pub struct FromStreamDeck {
    pub data: Value,
    pub left_out: Vec<String>,
}

/// One page as Stream Deck keeps it: its key spots ("column,row") and its folder id,
/// if it is a folder's page.
struct SdPage {
    folder: String,
    name: String,
    spots: Vec<((u32, u32), Value)>,
}

/// Read a Stream Deck profile file into one deck.
pub fn stream_deck(bytes: &[u8], file_name: &str) -> Result<FromStreamDeck, String> {
    let files = zip_files(bytes, "manifest.json")?;
    if files.is_empty() {
        return Err("That file isn't a deck file or an Elgato profile.".into());
    }
    let mut deck_name = String::new();
    let mut pages: Vec<SdPage> = Vec::new();
    for (path, contents) in &files {
        let contents = contents.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(contents);
        let Ok(manifest) = serde_json::from_slice::<Value>(contents) else {
            continue;
        };
        // The folder that holds this manifest: "X.sdProfile/Profiles/Y/manifest.json"
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        let folder = parts
            .len()
            .checked_sub(2)
            .and_then(|i| parts.get(i))
            .map(|p| p.trim_end_matches(".sdProfile").to_uppercase())
            .unwrap_or_default();
        // The profile's own manifest names it; older files keep its keys there too
        let nested = parts.iter().any(|p| p.eq_ignore_ascii_case("Profiles"));
        if !nested {
            if let Some(name) = manifest["Name"].as_str() {
                deck_name = name.trim().to_string();
            }
        }
        let mut spots = Vec::new();
        let mut take = |actions: &Map<String, Value>| {
            for (spot, action) in actions {
                let mut numbers = spot.split(',').filter_map(|n| n.trim().parse::<u32>().ok());
                if let (Some(column), Some(row)) = (numbers.next(), numbers.next()) {
                    spots.push(((column, row), action.clone()));
                }
            }
        };
        if let Some(actions) = manifest["Actions"].as_object() {
            take(actions);
        }
        for controller in manifest["Controllers"].as_array().into_iter().flatten() {
            if controller["Type"].as_str().is_none_or(|t| t == "Keypad") {
                if let Some(actions) = controller["Actions"].as_object() {
                    take(actions);
                }
            }
        }
        if spots.is_empty() && !nested {
            continue;
        }
        // Row by row, as the keys sit on the Stream Deck
        spots.sort_by_key(|((column, row), _)| (*row, *column));
        pages.push(SdPage {
            folder,
            name: manifest["Name"]
                .as_str()
                .unwrap_or_default()
                .trim()
                .to_string(),
            spots,
        });
    }
    if deck_name.is_empty() {
        deck_name = file_name
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(file_name)
            .trim_end_matches(".streamDeckProfile")
            .trim()
            .to_string();
    }
    if deck_name.is_empty() {
        deck_name = "Imported deck".into();
    }
    // Pages that a folder key opens go inside that key, not beside the others
    let mut opened: Vec<String> = Vec::new();
    for page in &pages {
        for (_, action) in &page.spots {
            if is_folder(action) {
                if let Some(id) = child_id(action) {
                    opened.push(id);
                }
            }
        }
    }
    let mut left_out = Vec::new();
    let mut deck_pages = Vec::new();
    let top: Vec<&SdPage> = pages
        .iter()
        .filter(|p| !opened.contains(&p.folder))
        .collect();
    for (index, page) in top.iter().enumerate() {
        let keys = keys_of(page, &pages, &mut left_out, true);
        if keys.is_empty() {
            continue;
        }
        let name = if page.name.is_empty() {
            format!("Page {}", index + 1)
        } else {
            page.name.clone()
        };
        deck_pages.push(json!({ "name": name, "keys": keys }));
    }
    if deck_pages.is_empty() {
        return Err(if left_out.is_empty() {
            "That profile has no keys.".into()
        } else {
            format!(
                "None of that profile's keys have a match here: {}.",
                left_out.join(", ")
            )
        });
    }
    let data = json!({
        "version": 2,
        "kind": "decks",
        "profiles": [{ "name": deck_name, "pages": deck_pages }],
    });
    Ok(FromStreamDeck { data, left_out })
}

fn keys_of(page: &SdPage, all: &[SdPage], left_out: &mut Vec<String>, top: bool) -> Vec<Value> {
    let mut keys = Vec::new();
    for (_, action) in &page.spots {
        let uuid = action["UUID"].as_str().unwrap_or_default();
        let title = title_of(action);
        if uuid.ends_with("backtoparent") {
            continue; // the phone's folder has its own way back
        }
        if is_folder(action) {
            let inside = child_id(action).and_then(|id| all.iter().find(|p| p.folder == id));
            match inside {
                Some(child) if top => {
                    let inner = keys_of(child, all, left_out, false);
                    if inner.is_empty() {
                        continue;
                    }
                    let label = if title.is_empty() {
                        "Folder".into()
                    } else {
                        title
                    };
                    keys.push(
                        json!({ "label": label, "folder": [{ "name": label, "keys": inner }] }),
                    );
                }
                // One level of folders only: a folder in a folder is left out
                _ => left_out.push(named(&title, "a folder inside a folder")),
            }
            continue;
        }
        match action_of(uuid, &action["Settings"], &title) {
            Some((icon, step)) => {
                let label = if title.is_empty() {
                    fallback_label(&step)
                } else {
                    title
                };
                keys.push(json!({ "label": label, "icon": icon, "action": step }));
            }
            None => left_out.push(named(&title, short_kind(uuid))),
        }
    }
    keys
}

fn named(title: &str, kind: &str) -> String {
    if title.is_empty() {
        kind.to_string()
    } else {
        format!("{title} ({kind})")
    }
}

fn short_kind(uuid: &str) -> &str {
    uuid.rsplit('.')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("a plugin key")
}

fn is_folder(action: &Value) -> bool {
    action["UUID"]
        .as_str()
        .is_some_and(|u| u.ends_with("openchild") || u.ends_with(".folder"))
}

fn child_id(action: &Value) -> Option<String> {
    let settings = &action["Settings"];
    ["ProfileUUID", "profileUUID", "ChildUUID", "PageUUID"]
        .iter()
        .find_map(|k| settings[k].as_str())
        .map(|id| id.trim_end_matches(".sdProfile").to_uppercase())
}

/// The words on the key: its title, else its name.
fn title_of(action: &Value) -> String {
    let state = action["State"].as_u64().unwrap_or(0) as usize;
    let states = action["States"].as_array();
    let from_state = states
        .and_then(|s| s.get(state).or_else(|| s.first()))
        .and_then(|s| s["Title"].as_str())
        .unwrap_or_default();
    let title = if from_state.trim().is_empty() {
        action["Name"].as_str().unwrap_or_default()
    } else {
        from_state
    };
    title.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn fallback_label(step: &Value) -> String {
    for field in ["name", "source", "url", "keys", "path", "text"] {
        if let Some(words) = step[field].as_str().filter(|w| !w.is_empty()) {
            return words.chars().take(24).collect();
        }
    }
    step["do"].as_str().unwrap_or("Key").to_string()
}

fn text_of(settings: &Value, names: &[&str]) -> Option<String> {
    names
        .iter()
        .find_map(|n| settings[n].as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// This app's action for a Stream Deck one, with its icon; None where there is no match.
fn action_of(uuid: &str, settings: &Value, title: &str) -> Option<(&'static str, Value)> {
    let uuid = uuid.to_lowercase();
    let system = uuid.strip_prefix("com.elgato.streamdeck.system.");
    match system {
        Some("hotkey") | Some("hotkeyswitch") => {
            let keys = settings["Hotkeys"]
                .as_array()
                .and_then(|list| list.iter().find_map(shortcut))?;
            return Some(("keyboard", json!({ "do": "hotkey", "keys": keys })));
        }
        Some("website") => {
            let url = text_of(settings, &["path", "url"])?;
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return None;
            }
            return Some(("globe", json!({ "do": "website", "url": url })));
        }
        Some("open") | Some("openapp") => {
            let path = text_of(settings, &["path", "appPath"])?;
            return Some(("app", json!({ "do": "app", "path": path })));
        }
        Some("text") => {
            let text = text_of(settings, &["pastedText", "text"])?;
            return Some(("text", json!({ "do": "text", "text": text })));
        }
        Some("multimedia") => {
            // Stream Deck's Multimedia list, in its own order
            let key = match settings["actionIdx"].as_u64()? {
                0 => "play_pause",
                1 => "next",
                2 => "previous",
                3 => "volume_mute",
                4 => "volume_up",
                5 => "volume_down",
                _ => return None,
            };
            return Some(("music", json!({ "do": "media", "key": key })));
        }
        _ => {}
    }
    // Elgato's OBS Studio plugin
    if uuid.starts_with("com.elgato.obsstudio.") || uuid.starts_with("com.elgato.streamdeck.obs.") {
        let what = uuid.rsplit('.').next().unwrap_or_default();
        return match what {
            "scene" => {
                let name = text_of(settings, &["sceneId", "scene", "sceneName"])
                    .or_else(|| (!title.is_empty()).then(|| title.to_string()))?;
                Some(("scene", json!({ "do": "scene", "name": name })))
            }
            "record" => Some(("record", json!({ "do": "record.toggle" }))),
            "replay" | "replaybuffer" | "savereplay" => {
                Some(("scissors", json!({ "do": "replay.save" })))
            }
            "source" | "mixer" | "mute" | "audiomixer" => {
                let source = text_of(settings, &["sourceId", "source", "sourceName", "inputName"])?;
                Some(("mic", json!({ "do": "mute.toggle", "source": source })))
            }
            // Start or stop the stream from an imported key: left for you to add, so a
            // stray press can't end a stream
            _ => None,
        };
    }
    None
}

/// "ctrl+shift+m" from one of Stream Deck's saved hotkeys (Windows key codes).
fn shortcut(hotkey: &Value) -> Option<String> {
    let code = hotkey["VKeyCode"].as_i64().filter(|c| *c > 0)? as u32;
    let key = match code {
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(code)?.to_ascii_lowercase().to_string(),
        0x70..=0x87 => format!("f{}", code - 0x6F),
        0x60..=0x69 => format!("num{}", code - 0x60),
        0x0D => "enter".into(),
        0x20 => "space".into(),
        0x09 => "tab".into(),
        0x1B => "esc".into(),
        0x08 => "backspace".into(),
        0x2E => "delete".into(),
        0x2D => "insert".into(),
        0x24 => "home".into(),
        0x23 => "end".into(),
        0x21 => "pageup".into(),
        0x22 => "pagedown".into(),
        0x26 => "up".into(),
        0x28 => "down".into(),
        0x25 => "left".into(),
        0x27 => "right".into(),
        0x2C => "printscreen".into(),
        0x13 => "pause".into(),
        0xBD => "minus".into(),
        0xBB => "plus".into(),
        0xBC => "comma".into(),
        0xBE => "period".into(),
        _ => return None,
    };
    let mut parts = Vec::new();
    for (flag, name) in [
        ("KeyCtrl", "ctrl"),
        ("KeyShift", "shift"),
        ("KeyOption", "alt"),
        ("KeyCmd", "win"),
    ] {
        if hotkey[flag].as_bool() == Some(true) {
            parts.push(name.to_string());
        }
    }
    parts.push(key);
    Some(parts.join("+"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A zip with stored (unpacked) entries, as a test's Stream Deck file.
    pub fn zip(files: &[(&str, &str)]) -> Vec<u8> {
        zip_packed(files, false)
    }

    /// The same, with each entry deflated as Stream Deck writes them.
    fn zip_packed(files: &[(&str, &str)], deflate: bool) -> Vec<u8> {
        use std::io::Write;
        let mut out = Vec::new();
        let mut central = Vec::new();
        for (name, text) in files {
            let packed: Vec<u8> = if deflate {
                let mut encoder =
                    flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
                encoder.write_all(text.as_bytes()).unwrap();
                encoder.finish().unwrap()
            } else {
                text.as_bytes().to_vec()
            };
            let method: u8 = if deflate { 8 } else { 0 };
            let body = &packed;
            let size = text.len() as u32;
            let offset = out.len() as u32;
            let crc = 0u32; // not checked when reading
            let mut header = Vec::new();
            header.extend_from_slice(b"PK\x03\x04");
            header.extend_from_slice(&[20, 0, 0, 0, method, 0, 0, 0, 0, 0]);
            header.extend_from_slice(&crc.to_le_bytes());
            header.extend_from_slice(&(body.len() as u32).to_le_bytes());
            header.extend_from_slice(&size.to_le_bytes());
            header.extend_from_slice(&(name.len() as u16).to_le_bytes());
            header.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&header);
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(body);
            central.extend_from_slice(b"PK\x01\x02");
            central.extend_from_slice(&[20, 0, 20, 0, 0, 0, method, 0, 0, 0, 0, 0]);
            central.extend_from_slice(&crc.to_le_bytes());
            central.extend_from_slice(&(body.len() as u32).to_le_bytes());
            central.extend_from_slice(&size.to_le_bytes());
            central.extend_from_slice(&(name.len() as u16).to_le_bytes());
            central.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            central.extend_from_slice(&offset.to_le_bytes());
            central.extend_from_slice(name.as_bytes());
        }
        let start = out.len() as u32;
        let count = files.len() as u16;
        out.extend_from_slice(&central);
        out.extend_from_slice(b"PK\x05\x06");
        out.extend_from_slice(&[0, 0, 0, 0]);
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&(central.len() as u32).to_le_bytes());
        out.extend_from_slice(&start.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }

    #[test]
    fn a_stream_deck_profile_becomes_a_deck_and_names_what_it_leaves_out() {
        let main = r#"{"Name":"Streaming","Actions":{
            "1,0":{"UUID":"com.elgato.streamdeck.system.hotkey","Settings":{"Hotkeys":[{"KeyCtrl":true,"KeyShift":true,"KeyOption":false,"KeyCmd":false,"VKeyCode":77}]},"State":0,"States":[{"Title":"Mute Discord"}]},
            "0,0":{"UUID":"com.elgato.obsstudio.scene","Settings":{"sceneId":"Gameplay"},"State":0,"States":[{"Title":""}]},
            "2,0":{"UUID":"com.elgato.streamdeck.system.website","Settings":{"path":"https://twitch.tv/dashboard"},"States":[{"Title":"Dashboard"}]},
            "0,1":{"UUID":"com.elgato.streamdeck.system.multimedia","Settings":{"actionIdx":0},"States":[{"Title":"Play"}]},
            "1,1":{"UUID":"com.someone.spotify.like","Settings":{},"States":[{"Title":"Like song"}]},
            "2,1":{"UUID":"com.elgato.streamdeck.profile.openchild","Settings":{"ProfileUUID":"abc-1"},"States":[{"Title":"Sounds"}]},
            "3,1":{"UUID":"com.elgato.obsstudio.stream","Settings":{},"States":[{"Title":"Go live"}]}
        }}"#;
        let child = r#"{"Name":"","Actions":{
            "0,0":{"UUID":"com.elgato.streamdeck.profile.backtoparent","Settings":{}},
            "1,0":{"UUID":"com.elgato.obsstudio.source","Settings":{"sourceId":"Mic/Aux"},"States":[{"Title":"Mic"}]}
        }}"#;
        let file = zip(&[
            ("P1.sdProfile/manifest.json", main),
            ("P1.sdProfile/Profiles/ABC-1.sdProfile/manifest.json", child),
            ("P1.sdProfile/Images/key.png", "not json"),
        ]);
        assert!(is_zip(&file));
        let made = stream_deck(&file, "Streaming.streamDeckProfile").expect("a deck");
        let deck = &made.data["profiles"][0];
        assert_eq!(deck["name"], "Streaming");
        assert_eq!(
            deck["pages"].as_array().unwrap().len(),
            1,
            "the folder's page goes inside its key"
        );
        let keys = deck["pages"][0]["keys"].as_array().unwrap();
        let labels: Vec<&str> = keys.iter().map(|k| k["label"].as_str().unwrap()).collect();
        assert_eq!(
            labels,
            ["Gameplay", "Mute Discord", "Dashboard", "Play", "Sounds"],
            "row by row"
        );
        assert_eq!(
            keys[0]["action"],
            json!({ "do": "scene", "name": "Gameplay" })
        );
        assert_eq!(
            keys[1]["action"],
            json!({ "do": "hotkey", "keys": "ctrl+shift+m" })
        );
        assert_eq!(
            keys[3]["action"],
            json!({ "do": "media", "key": "play_pause" })
        );
        assert_eq!(
            keys[4]["folder"][0]["keys"][0]["action"],
            json!({ "do": "mute.toggle", "source": "Mic/Aux" })
        );
        assert_eq!(made.left_out, ["Like song (like)", "Go live (stream)"]);
        let incoming = crate::share::read_named(&file, "x", &crate::deck::Settings::default())
            .expect("it loads as a deck");
        assert_eq!(
            incoming.summary.last().unwrap(),
            "2 keys left out, with no match here yet: Like song (like), Go live (stream). Add them yourself after."
        );
    }

    #[test]
    fn a_packed_profile_is_added_like_any_deck_file_and_runs_nothing() {
        let page = r#"{"Name":"Work","Actions":{
            "0,0":{"UUID":"com.elgato.streamdeck.system.open","Settings":{"path":"C:\\Tools\\notes.exe"},"States":[{"Title":"Notes"}]},
            "1,0":{"UUID":"com.elgato.streamdeck.system.text","Settings":{"pastedText":"Be right back"},"States":[{"Title":"BRB"}]}
        }}"#;
        let file = zip_packed(&[("W.sdProfile/manifest.json", page)], true);
        let existing = crate::deck::Settings::default();
        let incoming =
            crate::share::read_named(&file, "Work.streamDeckProfile", &existing).expect("a deck");
        assert_eq!(incoming.decks.len(), 1);
        assert_eq!(incoming.decks[0].pages[0].keys.len(), 2);
        assert_eq!(incoming.summary[0], "Work: 1 page, 2 keys");
        // Opening a program and typing are listed to look at before adding
        assert_eq!(incoming.to_check, ["Work › Notes", "Work › BRB"]);
    }

    #[test]
    fn a_zip_without_a_profile_says_so() {
        let file = zip(&[("readme.txt", "hello")]);
        assert_eq!(
            stream_deck(&file, "x.zip").unwrap_err(),
            "That file isn't a deck file or an Elgato profile."
        );
        assert!(zip_files(b"PK\x03\x04 broken", "manifest.json").is_err());
    }
}
