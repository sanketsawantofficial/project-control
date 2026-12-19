//! Keyboard shortcuts that work in any app: Ctrl+Alt+P runs Panic, so the stream can be
//! hidden with no phone and the window closed, and Ctrl+Alt+U undoes it. The app registers only its own keys with
//! Windows; it never watches the keyboard (CLAUDE.md). Windows' side lives behind
//! `Shortcuts`, with a fake here so tests run on Linux.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use deck_core::deck::Settings;

use crate::Engine;

/// Panic, from anywhere on this PC.
pub const PANIC: &str = "Ctrl+Alt+P";

/// Undo (the last Panic or key), from anywhere on this PC.
pub const UNDO: &str = "Ctrl+Alt+U";

/// Show or hide the mini deck, from anywhere on this PC (module 77).
pub const MINI: &str = "Ctrl+Alt+K";
/// Show or hide chat on top of your games, from anywhere on this PC (plan 7.4).
pub const CHAT: &str = "Ctrl+Alt+C";

/// Every shortcut the app knows, for Settings: the keys, what they do, and where they work.
/// Only the "Any app" ones are asked of Windows; the others work only with the window in front.
pub const ALL: &[(&str, &str, &str)] = &[
    (PANIC, "Panic", "Any app"),
    (UNDO, "Undo", "Any app"),
    (MINI, "Mini deck: show or hide", "Any app"),
    (CHAT, "Chat on screen: show or hide", "Any app"),
    ("Ctrl+K", "Find anything", "This window"),
    ("Ctrl+F", "Find a key", "Deck page, while editing"),
];

/// The window's own everyday shortcuts (owner, 20 Dec), shown in Settings beside the ones
/// above. They work only with the window in front, so a key's shortcut may still use them.
pub const IN_WINDOW: &[(&str, &str, &str)] = &[
    ("F1", "Help for this page", "This window"),
    ("Ctrl+,", "Settings", "This window"),
    (
        "Ctrl+1 to Ctrl+9",
        "Open a page of the side menu",
        "This window",
    ),
    ("Ctrl+B", "Fold the side menu", "This window"),
    ("Ctrl+Z", "Undo a change", "Edit deck"),
    ("Ctrl+C, Ctrl+V", "Copy and paste keys", "Edit deck"),
    ("Ctrl+D", "Duplicate the key", "Edit deck"),
    ("F2", "Rename the key", "Edit deck"),
    ("Shift+F10", "The key's menu", "Edit deck"),
    ("Delete", "Remove the key", "Edit deck"),
    ("Esc", "Close the panel", "Edit deck"),
];

/// Called with the keys that were pressed.
pub type OnPress = Arc<dyn Fn(&str) + Send + Sync>;

/// Registers keys with the system. Only the listed keys are ever reported.
pub trait Shortcuts: Send + Sync {
    /// Ask for these keys. An error names the keys another app already holds.
    fn listen(&self, keys: &[&str], on_press: OnPress) -> Result<(), String>;

    /// Ask for these keys while the answer is kept; dropping it gives them back.
    fn hold(&self, keys: &str, on_press: OnPress) -> Result<Held, String>;
}

/// Shortcuts asked for, kept until dropped.
pub type Held = Box<dyn Send>;

/// The shortcuts of the deck in use that run its keys (plan 9.15), each written the one
/// way: shortcut, then the key's id and name. A shortcut the app keeps for itself, or
/// one a key before it took, is left out.
pub fn key_shortcuts(settings: &Settings) -> BTreeMap<String, (String, String)> {
    let mut wanted = BTreeMap::new();
    for key in settings.profile().every_key() {
        let Ok(keys) = deck_system::keys::name(&key.shortcut) else {
            continue;
        };
        if ALL
            .iter()
            .any(|(own, _, _)| deck_system::keys::name(own).ok().as_ref() == Some(&keys))
        {
            continue;
        }
        wanted
            .entry(keys)
            .or_insert_with(|| (key.id.clone(), key.label.clone()));
    }
    wanted
}

/// Listen for the deck in use's key shortcuts, and follow it as it changes (an edit, a
/// deck picked on a phone): checked every second, asked again of Windows only when
/// something changed. A shortcut another app holds is named once.
pub fn follow_keys(engine: &Engine, shortcuts: Arc<dyn Shortcuts>) {
    let engine = engine.clone();
    std::thread::Builder::new()
        .name("key shortcuts".into())
        .spawn(move || {
            let mut keys = KeyShortcuts::new(shortcuts);
            loop {
                if let Some(said) = keys.follow(&engine.settings(), &engine) {
                    engine.tell(false, said);
                }
                std::thread::sleep(Duration::from_secs(1));
            }
        })
        .ok();
}

/// The key shortcuts asked for now, and which key each runs.
pub struct KeyShortcuts {
    shortcuts: Arc<dyn Shortcuts>,
    wanted: BTreeMap<String, (String, String)>,
    held: Vec<Held>,
    runs: Arc<Mutex<BTreeMap<String, String>>>,
}

impl KeyShortcuts {
    pub fn new(shortcuts: Arc<dyn Shortcuts>) -> KeyShortcuts {
        KeyShortcuts {
            shortcuts,
            wanted: BTreeMap::new(),
            held: Vec::new(),
            runs: Arc::new(Mutex::new(BTreeMap::new())),
        }
    }

    /// Ask for the shortcuts these settings' deck in use wants, if they changed. A press
    /// runs its key as a tap on the Deck page does. Gives the words to show when another
    /// app holds some.
    pub fn follow(&mut self, settings: &Settings, engine: &Engine) -> Option<String> {
        let wanted = key_shortcuts(settings);
        if wanted == self.wanted {
            return None;
        }
        self.held.clear(); // given back first, so a key that kept its shortcut asks again
        let mut taken = Vec::new();
        let mut runs = BTreeMap::new();
        for (keys, (id, label)) in &wanted {
            let pressing = engine.clone();
            let ids = self.runs.clone();
            let on_press: OnPress = Arc::new(move |pressed: &str| {
                let id = ids.lock().unwrap().get(pressed).cloned();
                if let Some(id) = id {
                    pressing.press(&id);
                }
            });
            match self.shortcuts.hold(keys, on_press) {
                Ok(held) => {
                    self.held.push(held);
                    runs.insert(keys.clone(), id.clone());
                }
                Err(_) => taken.push(format!("{keys} ({label})")),
            }
        }
        *self.runs.lock().unwrap() = runs;
        self.wanted = wanted;
        (!taken.is_empty()).then(|| {
            format!(
                "Another app uses {}, so those keys run only from the deck",
                taken.join(", ")
            )
        })
    }
}

/// Connect the app's shortcuts to the engine. Each is asked for on its own, so one that
/// another app holds doesn't take the other with it; a taken one is named once.
pub fn connect(engine: &Engine, shortcuts: &dyn Shortcuts) {
    for (keys, what, still) in [
        (PANIC, "Panic", "Panic is still on Home and your phones."),
        (UNDO, "Undo", "Undo is still on Home and your phones."),
        (
            MINI,
            "the mini deck",
            "Settings › Mini deck still shows it.",
        ),
        (CHAT, "chat on screen", "Streaming › Chat still shows it."),
    ] {
        let doing = engine.clone();
        let on_press: OnPress = Arc::new(move |pressed: &str| {
            if pressed == PANIC {
                doing.panic();
            } else if pressed == UNDO {
                doing.undo();
            } else if pressed == MINI {
                doing.change_settings(|s| s.mini_deck = !s.mini_deck);
            } else if pressed == CHAT && !deck_core::modules::shows(&doing.settings(), "overlay") {
                // Switched off (plan 6.108): a short note, and nothing opens
                doing.tell(
                    false,
                    "Chat on your screen is off. Turn it on in Settings › Modules.",
                );
            } else if pressed == CHAT {
                doing.change_settings(|s| {
                    s.chat_overlay = if s.chat_overlay == "off" {
                        "always"
                    } else {
                        "off"
                    }
                    .into();
                });
            }
        });
        if let Err(taken) = shortcuts.listen(&[keys], on_press) {
            engine.tell(
                false,
                format!("{taken} is used by another app, so it won't run {what}. {still}"),
            );
        }
    }
}

/// Windows' own shortcuts (RegisterHotKey), from `deck-system`.
#[cfg(windows)]
pub struct WindowsShortcuts;

#[cfg(windows)]
impl Shortcuts for WindowsShortcuts {
    fn listen(&self, keys: &[&str], on_press: OnPress) -> Result<(), String> {
        deck_system::hotkeys::listen(keys, on_press)
    }

    fn hold(&self, keys: &str, on_press: OnPress) -> Result<Held, String> {
        deck_system::hotkeys::hold(&[keys], on_press).map(|held| Box::new(held) as Held)
    }
}

/// Who listens, and for which keys.
type Listeners = Arc<Mutex<Vec<(Vec<String>, OnPress)>>>;

/// A stand-in for Windows: keys are "pressed" by the test.
#[derive(Default)]
pub struct FakeShortcuts {
    taken: Vec<String>,
    listening: Listeners,
}

/// A fake shortcut held: dropping it gives the keys back, as on Windows.
struct FakeHeld {
    keys: String,
    listening: Listeners,
}

impl Drop for FakeHeld {
    fn drop(&mut self) {
        self.listening
            .lock()
            .unwrap()
            .retain(|(wanted, _)| wanted.first() != Some(&self.keys));
    }
}

impl FakeShortcuts {
    /// A stand-in where another app already holds these keys.
    pub fn with_taken(keys: &[&str]) -> FakeShortcuts {
        FakeShortcuts {
            taken: keys.iter().map(|k| k.to_string()).collect(),
            ..FakeShortcuts::default()
        }
    }

    /// Press keys. Only registered keys reach the app, as on Windows.
    pub fn press(&self, keys: &str) -> bool {
        let listening = self.listening.lock().unwrap();
        match listening
            .iter()
            .find(|(wanted, _)| wanted.iter().any(|k| k == keys))
        {
            Some((_, on_press)) => {
                on_press(keys);
                true
            }
            None => false,
        }
    }
}

impl Shortcuts for FakeShortcuts {
    fn listen(&self, keys: &[&str], on_press: OnPress) -> Result<(), String> {
        if let Some(taken) = keys.iter().find(|k| self.taken.iter().any(|t| t == *k)) {
            return Err(taken.to_string());
        }
        let keys = keys.iter().map(|k| k.to_string()).collect();
        self.listening.lock().unwrap().push((keys, on_press));
        Ok(())
    }

    fn hold(&self, keys: &str, on_press: OnPress) -> Result<Held, String> {
        self.listen(&[keys], on_press)?;
        Ok(Box::new(FakeHeld {
            keys: keys.to_string(),
            listening: self.listening.clone(),
        }))
    }
}
