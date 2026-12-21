//! Decks in files (module 20): save the deck in use or every deck to a file, and add
//! decks from a file. A file holds decks' pages and keys only, never Panic, Mic Guard or
//! paired phones, which belong to each PC. Adding a deck never runs anything.

use serde_json::{json, Value};

use crate::actions::action_type;
use crate::deck::{self, Body, Key, Profile, Settings};

/// The file's contents for `only` one deck (its index), or every deck.
pub fn export(settings: &Settings, only: Option<usize>) -> Value {
    let profiles: Vec<Profile> = match only {
        Some(index) => settings.profiles.get(index).cloned().into_iter().collect(),
        None => settings.profiles.clone(),
    };
    let mut data = Settings {
        profiles,
        active: 0,
        ..Settings::default()
    }
    .to_json();
    data["kind"] = json!("decks");
    // Each PC keeps its own safety settings and phones: they never travel in a deck file
    if let Value::Object(map) = &mut data {
        map.retain(|name, _| matches!(name.as_str(), "version" | "kind" | "profiles" | "active"));
    }
    // Which app made it, so a PC with an older one can say which update it needs
    data["madeWith"] = json!(crate::VERSION);
    // Saving every deck takes the routines too (plan 6.75): one file to move to a new PC
    if only.is_none() && !settings.routines.is_empty() {
        let list: Vec<Value> = settings.routines.iter().map(|r| r.to_json()).collect();
        data["routines"] = Value::Array(list);
    }
    data
}

/// Decks read from a file, checked and named so they don't clash, not added yet.
#[derive(Debug, Clone)]
pub struct Incoming {
    pub decks: Vec<Profile>,
    /// One line per deck: "Meetings: 2 pages, 14 keys (was Meetings)".
    pub summary: Vec<String>,
    /// Keys to look at before adding: they open programs or websites, type or press keys.
    pub to_check: Vec<String>,
    /// Routines from a whole-deck file, switched off until the person turns them on.
    pub routines: Vec<crate::routines::Routine>,
    /// Modules switched off on this PC that the decks' keys need (final design, "Share
    /// and add decks"): the person is asked whether to turn them on.
    pub modules_off: Vec<String>,
}

/// Read a deck file (or a whole deck.json or settings.json from another PC).
pub fn read(bytes: &[u8], existing: &Settings) -> Result<Incoming, String> {
    read_named(bytes, "", existing)
}

/// Read a deck file, or a Stream Deck profile (flow review 41), named `file_name` for a
/// profile that doesn't name itself.
pub fn read_named(bytes: &[u8], file_name: &str, existing: &Settings) -> Result<Incoming, String> {
    let mut left_out = Vec::new();
    let mut data: Value = if crate::import::is_zip(bytes) {
        let made = crate::import::stream_deck(bytes, file_name)?;
        left_out = made.left_out;
        made.data
    } else {
        let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
        serde_json::from_slice(bytes).map_err(|_| "That file isn't a deck file.".to_string())?
    };
    // Fresh ids: never the same as a deck already here; a pin on the phone's bar keeps
    // pointing at its key (plan 6.61)
    renew_ids(&mut data, &mut std::collections::HashMap::new());
    let parsed = deck::parse(&data).map_err(|error| {
        if error.too_new {
            newer_words(data.get("madeWith").and_then(Value::as_str))
        } else {
            format!("That file can't be read: {}", error.problems.join(" "))
        }
    })?;
    let mut taken: Vec<String> = existing
        .profiles
        .iter()
        .map(|p| p.name.to_lowercase())
        .collect();
    let mut incoming = Incoming {
        decks: Vec::new(),
        summary: Vec::new(),
        to_check: Vec::new(),
        routines: Vec::new(),
        modules_off: Vec::new(),
    };
    for mut profile in parsed.settings.profiles {
        let was = profile.name.clone();
        let mut name = was.clone();
        let mut number = 2;
        while taken.contains(&name.to_lowercase()) {
            name = format!("{was} {number}");
            number += 1;
        }
        taken.push(name.to_lowercase());
        profile.name = name.clone();
        profile.on_live = false; // the live deck stays the one this PC already has
        let keys = all_keys(&profile);
        let renamed = if name == was {
            String::new()
        } else {
            format!(" (was {was})")
        };
        incoming.summary.push(format!(
            "{name}: {} {}, {} {}{renamed}",
            profile.pages.len(),
            if profile.pages.len() == 1 {
                "page"
            } else {
                "pages"
            },
            keys.len(),
            if keys.len() == 1 { "key" } else { "keys" },
        ));
        for key in &keys {
            if let Some(module) = crate::modules::key_module_off(key, existing) {
                if !incoming.modules_off.iter().any(|id| id == module.id) {
                    incoming.modules_off.push(module.id.to_string());
                }
            }
        }
        for key in keys {
            if key
                .steps()
                .iter()
                .any(|step| action_type(&step.id).is_some_and(|kind| kind.laptop_only))
            {
                incoming.to_check.push(format!("{name} › {}", key.label));
            }
        }
        incoming.decks.push(profile);
    }
    if incoming.decks.is_empty() {
        return Err("That file has no decks.".into());
    }
    if !left_out.is_empty() {
        let count = left_out.len();
        incoming.summary.push(format!(
            "{count} {} left out, with no match here yet: {}. Add {} yourself after.",
            if count == 1 { "key" } else { "keys" },
            left_out.join(", "),
            if count == 1 { "it" } else { "them" },
        ));
    }
    for mut routine in parsed.settings.routines {
        // A routine runs by itself: it waits, off, until the person has looked at it
        routine.on = false;
        incoming.routines.push(routine);
    }
    if !incoming.routines.is_empty() {
        let count = incoming.routines.len();
        incoming.summary.push(format!(
            "{count} {}, off until you turn {} on in Routines",
            if count == 1 { "routine" } else { "routines" },
            if count == 1 { "it" } else { "them" },
        ));
    }
    Ok(incoming)
}

/// What a file from a newer app says: the update it needs, when the file names it.
pub fn newer_words(made_with: Option<&str>) -> String {
    match made_with {
        Some(version) => format!(
            "That file comes from {} {version}, newer than this one ({}). Update this app from the website, then add it.",
            crate::APP_NAME,
            crate::VERSION
        ),
        None => format!(
            "That file comes from a newer {}. Update this app from the website, then add it.",
            crate::APP_NAME
        ),
    }
}

/// The switched-off modules the file's keys need, by name: "Gaming and Editing".
pub fn modules_words(incoming: &Incoming) -> String {
    let names: Vec<&str> = incoming
        .modules_off
        .iter()
        .filter_map(|id| crate::modules::module(id).map(|module| module.name))
        .collect();
    match names.as_slice() {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Add the decks. They come after the ones already here. `turn_on`: the modules their
/// keys need are switched on too, as the person chose.
pub fn add(settings: &mut Settings, incoming: Incoming, turn_on: bool) {
    if turn_on {
        settings
            .modules_off
            .retain(|off| !incoming.modules_off.contains(off));
    }
    settings.profiles.extend(incoming.decks);
    settings.routines.extend(incoming.routines);
}

fn all_keys(profile: &Profile) -> Vec<&Key> {
    let mut keys = Vec::new();
    let own = profile.bar.iter().filter_map(|pin| match pin {
        crate::deck::Pin::Key(key) => Some(key),
        crate::deck::Pin::Link(_) => None,
    });
    for key in profile.pages.iter().flat_map(|p| &p.keys).chain(own) {
        keys.push(key);
        if let Body::Folder(pages) = &key.body {
            keys.extend(pages.iter().flat_map(|p| &p.keys));
        }
    }
    keys
}

/// Give every id a fresh one, the same new id each time an old one comes up, so links
/// to a key (`{"key": "<id>"}` on the phone's bar) follow it. Ids that aren't text go.
fn renew_ids(value: &mut Value, fresh: &mut std::collections::HashMap<String, String>) {
    let mut renew = |old: &str| {
        fresh
            .entry(old.to_string())
            .or_insert_with(deck::new_id)
            .clone()
    };
    match value {
        Value::Object(map) => {
            match map.get("id") {
                Some(Value::String(old)) => {
                    let new = renew(old);
                    map.insert("id".into(), Value::String(new));
                }
                Some(_) => {
                    map.remove("id");
                }
                None => {}
            }
            // A link to a key: an object holding only the key's id (an action's own
            // "key", like a media key's, sits beside "do" and is left alone)
            if map.len() == 1 {
                if let Some(Value::String(old)) = map.get("key") {
                    let new = renew(old);
                    map.insert("key".into(), Value::String(new));
                }
            }
            map.values_mut().for_each(|inner| renew_ids(inner, fresh));
        }
        Value::Array(items) => items.iter_mut().for_each(|inner| renew_ids(inner, fresh)),
        _ => {}
    }
}
