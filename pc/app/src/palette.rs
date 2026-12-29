//! The command palette (module 72): Ctrl+K inside the window, never system-wide. One
//! box finds pages, Panic, Undo, Go live, decks, keys (apps, snippets and work keys by
//! name), scenes, routines, sounds and settings; Enter runs the first. A snippet is copied, not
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

/// A setting to find: its name as Settings shows it, the category it is in (its place in
/// settings.slint's list), other words people type for it, and what must be on for it to show.
pub struct Setting {
    pub name: &'static str,
    pub category: usize,
    pub also: &'static str,
    pub needs: &'static str,
}

const fn setting(
    name: &'static str,
    category: usize,
    also: &'static str,
    needs: &'static str,
) -> Setting {
    Setting {
        name,
        category,
        also,
        needs,
    }
}

/// Every setting Ctrl+K finds (beta.10's hand test: 17 pages to hunt through). A test
/// checks each against settings.slint, so a renamed or moved row can't be left behind.
pub const SETTINGS: &[Setting] = &[
    setting("Your name", 0, "profile greeting", ""),
    setting("Your picture", 0, "profile photo avatar", ""),
    setting("Accent", 1, "colour color orange theme", ""),
    setting(
        "Look",
        1,
        "theme dark light daylight midnight mode colours colors",
        "",
    ),
    setting("Text size", 1, "bigger larger font letters", ""),
    setting("Contrast", 1, "easier to read", ""),
    setting("Keys", 1, "key style solid outline soft", ""),
    setting("Key shape", 1, "round square corners", ""),
    setting("Spacing", 1, "gap between keys", ""),
    setting("Background glow", 1, "light", ""),
    setting("Festive touches", 1, "christmas snow lights", ""),
    setting("Motion", 1, "animation movement reduce", ""),
    setting("Use on phones too", 1, "same look phone", ""),
    setting("Quiet mode", 2, "tips pop-ups notifications off", ""),
    setting("Page tips", 2, "help cards hints", ""),
    setting("Learn from how I use the app", 2, "suggestions", ""),
    setting("Modules", 3, "turn on off parts features hide", ""),
    setting("Switch by themselves", 4, "modes automatic game work", ""),
    setting("Use OBS", 5, "streaming off", "streaming"),
    setting("Connection", 5, "obs websocket server connect", "obs"),
    setting("Panel inside OBS", 5, "dock browser", "obs"),
    setting("OBS's password", 5, "websocket server", "obs"),
    setting("OBS stops answering", 5, "alert warning", "alerts"),
    setting("OBS saves a clip", 5, "alert replay", "alerts"),
    setting("Mini deck", 6, "overlay on top game", "games"),
    setting("See-through", 6, "transparent mini deck", "games"),
    setting("Show the mic light", 6, "overlay muted", "games"),
    setting("Corner", 6, "mic light place", "games"),
    setting("Calendar link", 7, "meetings next call google outlook", ""),
    setting("vMix", 7, "app", ""),
    setting("Streamlabs Desktop", 7, "app", ""),
    setting("Elgato light", 7, "key light lamp", ""),
    setting("Home Assistant", 7, "lights smart home", ""),
    setting("Philips Hue", 7, "lights bridge lamp", ""),
    setting("Battery and speed", 9, "saver slow fast laptop", ""),
    setting("Saver on battery", 9, "laptop power", ""),
    setting("Scene pictures on keys", 9, "preview thumbnails", ""),
    setting("Tones on this PC", 9, "sound beep", ""),
    setting("Mic Guard", 10, "talking while muted loud warning", "guard"),
    setting("Mic to watch", 10, "mic guard", "guard"),
    setting("Talking while muted for", 10, "mic guard seconds", "guard"),
    setting("Silent while live for", 10, "mic guard", "guard"),
    setting("Count down first", 10, "go live countdown 3 2 1", "obs"),
    setting("Windows pop-ups", 10, "notifications do not disturb", "obs"),
    setting("What happened list", 12, "log history privacy", ""),
    setting("Forget the counts", 12, "privacy", ""),
    setting("Save decks to a file", 13, "export share", ""),
    setting("Add decks from a file", 13, "import", ""),
    setting("Backups", 13, "restore", ""),
    setting("Save app logs", 13, "problem report", ""),
    setting("Shortcuts", 14, "hotkeys keyboard ctrl alt", "shortcuts"),
    setting("When you close the window", 15, "tray quit exit", ""),
    setting("Use Windows' title bar", 15, "window", ""),
    setting("Start with Windows", 15, "autostart boot open", ""),
    setting("Check for updates", 15, "new version", ""),
    setting("Beta versions", 15, "updates early", ""),
    setting("Remove every phone", 16, "unpair reset", ""),
    setting("Start over", 16, "reset factory delete everything", ""),
    setting("Time taps and Panic", 17, "test report speed", ""),
];

/// Whether what a setting needs is on now: Settings hides its row when it isn't.
fn setting_shows(settings: &deck_core::deck::Settings, needs: &str) -> bool {
    match needs {
        "" => true,
        "streaming" => deck_core::modules::is_on(settings, "streaming"),
        "obs" => settings.use_obs && deck_core::modules::is_on(settings, "streaming"),
        "guard" => settings.mic_guard.on,
        module => deck_core::modules::shows(settings, module),
    }
}

/// The category and row of a "setting:<category>:<name>" pick.
pub fn setting_of(id: &str) -> Option<(i32, &str)> {
    let (category, name) = id.strip_prefix("setting:")?.split_once(':')?;
    Some((category.parse().ok()?, name))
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
    // Every page that shows now, in the sidebar's order (plan 6.108)
    for page in deck_core::pages::visible(&view.settings) {
        items.push(item(
            format!("Go to {}", page.name),
            "Page",
            format!("page:{}", page.id),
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
        .flat_map(|key| key.turns.iter().map(|turn| turn.id.as_str()))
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
    for each in SETTINGS {
        if setting_shows(settings, each.needs) {
            items.push(item(
                each.name,
                "Setting",
                format!("setting:{}:{}", each.category, each.name),
            ));
        }
    }
    items
}

/// The other words people type for a setting; "" for anything else.
fn also(id: &str) -> &'static str {
    setting_of(id)
        .and_then(|(_, name)| SETTINGS.iter().find(|s| s.name == name))
        .map_or("", |s| s.also)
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
            let said = format!("{} {} {}", item.label, item.kind, also(&item.id)).to_lowercase();
            if setting_of(&item.id).is_none() {
                return words.iter().all(|word| said.contains(word.as_str()));
            }
            // There are many settings, each with other words for it: a word finds one from
            // its start only, so "air" finds a sound and not "unpair"
            let said = format!(" {said}");
            words.iter().all(|word| said.contains(&format!(" {word}")))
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
