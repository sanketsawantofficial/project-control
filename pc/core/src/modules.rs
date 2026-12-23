//! The product's modules (plan 6.35, owner 11 December 2026): Core and Safety are always
//! on; the rest can be switched off in first run and Settings. A module switched off only
//! hides things: it never deletes data and never cuts the link to OBS (Panic's safe scene
//! and Mic Guard through OBS are Safety, and Safety never hides).

use crate::deck::Settings;

/// One module: its id (kept in the deck file), its name and what it adds, in words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Module {
    pub id: &'static str,
    pub name: &'static str,
    /// One line on its card.
    pub line: &'static str,
    /// What it adds, a few words each.
    pub adds: &'static [&'static str],
    /// Core and Safety: always on, shown greyed out.
    pub always_on: bool,
}

/// Every module, in the order first run, Settings and the website show them.
pub const MODULES: [Module; 8] = [
    Module {
        id: "core",
        name: "Core",
        line: "Your deck, your phones, Home and Settings",
        adds: &[
            "Keys, pages and decks",
            "Pairing and phones",
            "Look and profile",
        ],
        always_on: true,
    },
    Module {
        id: "safety",
        name: "Safety",
        line: "Catches mistakes before anyone sees them. Free forever",
        adds: &["Panic", "Mic Guard", "The check before you go live"],
        always_on: true,
    },
    Module {
        id: "streaming",
        name: "Streaming",
        line: "OBS Studio, chat and your show",
        adds: &[
            "Scenes, recording, replay, vertical",
            "vMix and Streamlabs",
            "Chat, giveaways, Show plan, chapters",
        ],
        always_on: false,
    },
    Module {
        id: "sounds",
        name: "Sounds",
        line: "A soundboard of your own sounds, with or without OBS",
        adds: &[
            "Sound pads and groups",
            "Volumes, fades, Stop all",
            "The phone's Sounds tab",
        ],
        always_on: false,
    },
    Module {
        id: "gaming",
        name: "Gaming",
        line: "Your deck on top of your games",
        adds: &["Mini deck over games", "Mic light", "A Gaming deck"],
        always_on: false,
    },
    Module {
        id: "work",
        name: "Work and meetings",
        line: "Calls, focus and reminders",
        adds: &[
            "Mute, camera, leave",
            "Focus and Desk sign",
            "Alerts by the clock",
        ],
        always_on: false,
    },
    Module {
        id: "editing",
        name: "Editing",
        line: "Shortcuts for editing video, photos and sound",
        adds: &[
            "Cut, undo, play, zoom",
            "Markers and export",
            "An Editing deck",
        ],
        always_on: false,
    },
    Module {
        id: "everyday",
        name: "Everyday",
        line: "Shortcuts, apps, media and volume",
        adds: &[
            "Keyboard shortcuts and routines",
            "App launchers, media keys",
            "Voicemeeter and the clock",
        ],
        always_on: false,
    },
];

/// The module with this name ("Streaming").
pub fn module_named(name: &str) -> Option<&'static Module> {
    MODULES.iter().find(|module| module.name == name)
}

/// The module with this id.
pub fn module(id: &str) -> Option<&'static Module> {
    MODULES.iter().find(|module| module.id == id)
}

/// Whether a module is on. Core, Safety and unknown ids are always on.
pub fn is_on(settings: &Settings, id: &str) -> bool {
    match module(id) {
        Some(module) if !module.always_on => !settings.modules_off.iter().any(|off| off == id),
        _ => true,
    }
}

/// The modules that may be switched off, kept clean: known, optional and once each.
pub fn clean_off(ids: &[String]) -> Vec<String> {
    MODULES
        .iter()
        .filter(|module| !module.always_on && ids.iter().any(|id| id == module.id))
        .map(|module| module.id.to_string())
        .collect()
}

/// The finer switches inside a module, as Settings had them before modules (plan 6.9).
/// Each keeps working inside its module: "obs" is Settings' Use OBS Studio, the rest are
/// the ids in `hidden_modules`. Mic Guard keeps its own switch, under Safety.
pub fn finer(id: &str) -> &'static [&'static str] {
    match id {
        // Streaming's pages have one each (plan 6.108); Chat on your screen sits inside Chat
        "streaming" => &["obs", "plan", "chat", "overlay", "giveaway", "chapters"],
        "work" => &["alerts"],
        "gaming" => &["games"],
        "everyday" => &["shortcuts"],
        _ => &[],
    }
}

/// The module a finer switch belongs to.
pub fn module_of_switch(switch: &str) -> &'static str {
    MODULES
        .iter()
        .find(|module| finer(module.id).contains(&switch))
        .map_or("core", |module| module.id)
}

/// The switch another one sits inside: Chat on your screen and Giveaway need Chat (a
/// giveaway takes its entries from chat, plan 7.8), and the Show plan
/// puts its scenes on air through OBS, so it needs OBS (plan 6.108).
pub fn inside(switch: &str) -> Option<&'static str> {
    match switch {
        "overlay" | "giveaway" => Some("chat"),
        "plan" => Some("obs"),
        _ => None,
    }
}

/// Whether a finer switch's things show: its module on, the switch it sits inside on, and
/// the switch itself on.
pub fn shows(settings: &Settings, switch: &str) -> bool {
    let own = match switch {
        "obs" => settings.use_obs,
        other => !settings.hidden_modules.iter().any(|hidden| hidden == other),
    };
    own && inside(switch).is_none_or(|outer| shows(settings, outer))
        && is_on(settings, module_of_switch(switch))
}

/// The module an action belongs to, from its id and its pack in the action table: what
/// Edit deck › Add key and the library show or hide.
pub fn module_of_action(id: &str, pack: &str) -> &'static str {
    if id == "sound" || id.starts_with("board.") {
        return "sounds";
    }
    if id.starts_with("panic") {
        return "safety";
    }
    match pack {
        "obs" | "vertical" | "streamlabs" | "vmix" => "streaming",
        "meetings" | "work" | "present" | "coding" => "work",
        "gaming" => "gaming",
        "editing" => "editing",
        "laptop" | "clocks" | "browser" | "elgato" | "homeassistant" | "hue" | "voicemeeter" => {
            "everyday"
        }
        _ => "core",
    }
}

/// The module a deck template belongs to, from its uses: a template shows while any of
/// its modules is on. "presenting" is work; an empty list (Start empty) is core.
pub fn module_of_use(used: &str) -> &'static str {
    match used {
        "streaming" => "streaming",
        "work" | "presenting" | "meetings" => "work",
        "gaming" => "gaming",
        "editing" => "editing",
        "everyday" => "everyday",
        "sounds" => "sounds",
        _ => "core",
    }
}

/// Whether a deck template shows (plan 6.35): any of its uses' modules is on; one with no
/// uses (Start empty) always shows.
pub fn template_shows(settings: &Settings, uses: &[&str]) -> bool {
    uses.is_empty() || uses.iter().any(|used| is_on(settings, module_of_use(used)))
}

/// Whether a deck's extra tab shows (plan 6.35): Sounds with the Sounds module, Chat with
/// Streaming's Chat switch.
pub fn shows_tab(settings: &Settings, tab: &str) -> bool {
    match tab {
        "sounds" => is_on(settings, "sounds"),
        "chat" => shows(settings, "chat"),
        // The phone's Stats: the stream's figures from OBS
        "stats" => is_on(settings, "streaming"),
        _ => true,
    }
}

/// The switched-off module a key needs (plan 6.35): the first of its steps'. A folder needs
/// none; Core and Safety are never off.
pub fn key_module_off(key: &crate::deck::Key, settings: &Settings) -> Option<&'static Module> {
    key.steps().iter().find_map(|action| {
        let pack = crate::actions::action_type(&action.id).map_or("", |kind| kind.pack);
        let id = module_of_action(&action.id, pack);
        (!is_on(settings, id)).then(|| module(id)).flatten()
    })
}

/// How many keys, in every deck and its folders, need this module: the keys that hide
/// while it is off (final design, Settings › Modules).
pub fn keys_needing(settings: &Settings, id: &str) -> usize {
    let needs = |key: &crate::deck::Key| {
        key.steps().iter().any(|action| {
            let pack = crate::actions::action_type(&action.id).map_or("", |kind| kind.pack);
            module_of_action(&action.id, pack) == id
        })
    };
    settings
        .profiles
        .iter()
        .flat_map(|profile| &profile.pages)
        .flat_map(|page| &page.keys)
        .map(|key| match &key.body {
            crate::deck::Body::Folder(pages) => {
                usize::from(needs(key))
                    + pages
                        .iter()
                        .flat_map(|page| &page.keys)
                        .filter(|key| needs(key))
                        .count()
            }
            _ => usize::from(needs(key)),
        })
        .sum()
}

/// The page switch an action needs (plan 6.108): the chat overlay key needs Chat on your
/// screen, Next part needs Show plan. Other actions need only their module.
pub fn switch_of_action(id: &str) -> Option<&'static str> {
    match id {
        "float.chat" => Some("overlay"),
        "plan.next" => Some("plan"),
        "giveaway.start" | "giveaway.draw" | "giveaway.end" => Some("giveaway"),
        _ => None,
    }
}

/// A finer switch's name, as Settings › Modules says it.
pub fn switch_name(switch: &str) -> &'static str {
    match switch {
        "obs" => "OBS Studio",
        "plan" => "Show plan",
        "chat" => "Chat",
        "overlay" => "Chat on your screen",
        "giveaway" => "Giveaway",
        "chapters" => "Chapters",
        "alerts" => "Alerts",
        "games" => "Over games",
        "shortcuts" => "Shortcuts",
        _ => "",
    }
}

/// What a key needs that is off, by name (plans 6.35 and 6.108): its module, else the page
/// switch one of its steps needs ("Show plan"). None while everything it needs is on.
pub fn key_off(key: &crate::deck::Key, settings: &Settings) -> Option<&'static str> {
    if let Some(module) = key_module_off(key, settings) {
        return Some(module.name);
    }
    key.steps()
        .iter()
        .filter_map(|action| switch_of_action(&action.id))
        .find(|switch| !shows(settings, switch))
        .map(switch_name)
}

/// What a key says when something it needs is off (plan 6.108): "Module off" for a module,
/// "Show plan is off" for a page switch. The PC and the phone say the same.
pub fn key_off_words(off: &str) -> String {
    if module_named(off).is_some() {
        "Module off".to_string()
    } else {
        format!("{off} is off")
    }
}

/// The finer switches that don't show while their module is on (plan 6.108): the phone
/// hides what each one runs there. A module that is off says so in `modules_off` alone.
pub fn switches_off(settings: &Settings) -> Vec<&'static str> {
    MODULES
        .iter()
        .filter(|module| is_on(settings, module.id))
        .flat_map(|module| finer(module.id).iter().copied())
        .filter(|switch| !shows(settings, switch))
        .collect()
}

/// Turns a finer switch on with everything it needs (plan 6.108): the switch it sits inside
/// and its module. Chat on your screen turns on Chat and Streaming too. Nothing else changes.
pub fn turn_on(settings: &mut Settings, switch: &str) {
    if switch == "obs" {
        settings.use_obs = true;
    } else {
        settings.hidden_modules.retain(|hidden| hidden != switch);
    }
    if let Some(outer) = inside(switch) {
        turn_on(settings, outer);
    }
    let module = module_of_switch(switch);
    settings.modules_off.retain(|off| off != module);
}

/// Switches on every module a deck's keys need (first run's starting deck): a deck picked
/// to start with works as it shows, with no key saying Module off. Returns the modules
/// switched on.
pub fn switch_on_for(settings: &mut Settings, profile: &crate::deck::Profile) -> Vec<&'static str> {
    let mut on: Vec<&'static str> = Vec::new();
    for key in profile.every_key() {
        if let Some(module) = key_module_off(key, settings) {
            settings.modules_off.retain(|off| off != module.id);
            on.push(module.id);
        }
    }
    on
}
