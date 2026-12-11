//! The command palette (module 72): Ctrl+K inside the window, never system-wide. One
//! box finds pages, Panic, Undo, Go live, decks, keys (apps, snippets and work keys by
//! name), scenes, routines and sounds; Enter runs the first. A snippet is copied, not
//! typed: the palette's own window is in front, so typing would land in it. Only what the app already offers elsewhere: the palette is a shortcut, not a
//! new way in.

use crate::view::View;

/// The most lines the palette shows at once.
pub const SHOWN: usize = 8;
/// How many recent picks open the list, after Panic.
pub const RECENT: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// What it does, in words ("Use deck: Meetings").
    pub label: String,
    /// Where it comes from ("Page", "Key", "Scene"…).
    pub kind: &'static str,
    /// What to run: "page:home", "panic", "undo", "golive", "deck:<name>", "key:<id>",
    /// "scene:<name>", "sound:<id>", "routine:<id>" or "snippet:<key id>" (copies it).
    pub id: String,
}

fn item(label: impl Into<String>, kind: &'static str, id: impl Into<String>) -> Item {
    Item {
        label: label.into(),
        kind,
        id: id.into(),
    }
}

/// Everything the palette can do now, in the order it lists them.
pub fn everything(view: &View) -> Vec<Item> {
    let mut items = vec![item("Panic: hide the stream", "Safety", "panic")];
    items.push(item("Undo", "Safety", "undo"));
    let uses_obs = deck_core::modules::shows(&view.settings, "obs");
    let live = view.state["live"].as_bool() == Some(true);
    if uses_obs && view.obs.connected && !live {
        items.push(item("Go live", "Stream", "golive"));
    }
    for (page, words) in [
        ("home", "Home"),
        ("deck", "Deck"),
        ("phones", "Phones"),
        ("routines", "Routines"),
        ("sounds", "Sounds"),
        ("settings", "Settings"),
        ("about", "About"),
    ] {
        if page == "sounds" && !deck_core::modules::is_on(&view.settings, "sounds") {
            continue;
        }
        items.push(item(
            format!("Go to {words}"),
            "Page",
            format!("page:{page}"),
        ));
    }
    let settings = &view.settings;
    let in_use = settings.profile();
    for profile in &settings.profiles {
        if profile.name != in_use.name {
            items.push(item(
                format!("Use deck: {}", profile.name),
                "Deck",
                format!("deck:{}", profile.name),
            ));
        }
    }
    let keys = in_use.every_key();
    let seconds: Vec<&str> = keys
        .iter()
        .filter_map(|key| key.second.as_ref().map(|second| second.id.as_str()))
        .collect();
    for key in keys {
        // Keys of a module switched off stay out of the results (plan 6.35)
        if key.label.trim().is_empty()
            || seconds.contains(&key.id.as_str())
            || crate::words::module_off(key, settings).is_some()
        {
            continue;
        }
        let label = key.label.trim();
        let only = match &key.body {
            deck_core::deck::Body::Steps(steps) if steps.len() == 1 => steps[0].id.as_str(),
            _ => "",
        };
        let pack = deck_core::actions::action_type(only).map_or("", |kind| kind.pack);
        items.push(match (only, pack) {
            ("text", _) => item(
                format!("Copy snippet: {label}"),
                "Snippet",
                format!("snippet:{}", key.id),
            ),
            ("app", _) => item(
                format!("Open app: {label}"),
                "App",
                format!("key:{}", key.id),
            ),
            ("mic.all.toggle" | "mic.all.mute" | "mic.all.unmute", _)
            | (_, "work" | "meetings") => item(label, "Work", format!("key:{}", key.id)),
            _ => item(label, "Key", format!("key:{}", key.id)),
        });
    }
    if uses_obs && view.obs.connected {
        let on_air = view.state["scene"].as_str().unwrap_or_default();
        for scene in view.state["scenes"].as_array().into_iter().flatten() {
            let Some(scene) = scene.as_str().filter(|s| *s != on_air) else {
                continue;
            };
            items.push(item(
                format!("Show scene: {scene}"),
                "Scene",
                format!("scene:{scene}"),
            ));
        }
    }
    for routine in &view.settings.routines {
        items.push(item(
            format!("Run routine: {}", routine.name),
            "Routine",
            format!("routine:{}", routine.id),
        ));
    }
    let sounds_on = deck_core::modules::is_on(settings, "sounds");
    for sound in view.sounds.iter().filter(|_| sounds_on) {
        let (id, name) = (&sound.id, &sound.name);
        items.push(item(
            format!("Play sound: {name}"),
            "Sound",
            format!("sound:{id}"),
        ));
    }
    items
}

/// The lines matching what was typed: every word, in any order, ignoring case. Nothing
/// typed shows Panic, then the last few picks (marked Recent), then the rest.
pub fn find(view: &View, typed: &str, recent: &[String]) -> Vec<Item> {
    let words: Vec<String> = typed
        .split_whitespace()
        .map(|word| word.to_lowercase())
        .collect();
    let all = everything(view);
    if words.is_empty() {
        let mut shown: Vec<Item> = all.iter().filter(|i| i.id == "panic").cloned().collect();
        for id in recent.iter().filter(|id| *id != "panic").take(RECENT) {
            // Only what can still be done: a deleted key or a closed OBS drops out
            if let Some(found) = all.iter().find(|item| item.id == *id) {
                shown.push(Item {
                    kind: "Recent",
                    ..found.clone()
                });
            }
        }
        let rest: Vec<Item> = all
            .into_iter()
            .filter(|item| !shown.iter().any(|s| s.id == item.id))
            .collect();
        shown.extend(rest);
        shown.truncate(SHOWN);
        return shown;
    }
    all.into_iter()
        .filter(|item| {
            let said = format!("{} {}", item.label, item.kind).to_lowercase();
            words.iter().all(|word| said.contains(word.as_str()))
        })
        .take(SHOWN)
        .collect()
}

/// Remember a pick for Recent: newest first, each once. Kept until the app quits.
pub fn remember(recent: &mut Vec<String>, id: &str) {
    recent.retain(|seen| seen != id);
    recent.insert(0, id.to_string());
    recent.truncate(RECENT + 1); // one spare: Panic is never shown as recent
}
