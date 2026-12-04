//! Keyboard shortcuts that work in any app: Ctrl+Alt+P runs Panic, so the stream can be
//! hidden with no phone and the window closed, and Ctrl+Alt+U undoes it. The app registers only its own keys with
//! Windows; it never watches the keyboard (CLAUDE.md). Windows' side lives behind
//! `Shortcuts`, with a fake here so tests run on Linux.

use std::sync::{Arc, Mutex};

use crate::Engine;

/// Panic, from anywhere on this PC.
pub const PANIC: &str = "Ctrl+Alt+P";

/// Undo (the last Panic or key), from anywhere on this PC.
pub const UNDO: &str = "Ctrl+Alt+U";

/// Show or hide the mini deck, from anywhere on this PC (module 77).
pub const MINI: &str = "Ctrl+Alt+K";

/// Every shortcut the app knows, for Settings: the keys, what they do, and where they work.
/// Only the "Any app" ones are asked of Windows; the others work only with the window in front.
pub const ALL: &[(&str, &str, &str)] = &[
    (PANIC, "Panic", "Any app"),
    (UNDO, "Undo", "Any app"),
    (MINI, "Mini deck: show or hide", "Any app"),
    ("Ctrl+K", "Find anything", "This window"),
    ("Ctrl+F", "Find a key", "Deck page, while editing"),
];

/// Called with the keys that were pressed.
pub type OnPress = Arc<dyn Fn(&str) + Send + Sync>;

/// Registers keys with the system. Only the listed keys are ever reported.
pub trait Shortcuts: Send + Sync {
    /// Ask for these keys. An error names the keys another app already holds.
    fn listen(&self, keys: &[&str], on_press: OnPress) -> Result<(), String>;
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
    ] {
        let doing = engine.clone();
        let on_press: OnPress = Arc::new(move |pressed: &str| {
            if pressed == PANIC {
                doing.panic();
            } else if pressed == UNDO {
                doing.undo();
            } else if pressed == MINI {
                doing.change_settings(|s| s.mini_deck = !s.mini_deck);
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
}

/// A stand-in for Windows: keys are "pressed" by the test.
#[derive(Default)]
pub struct FakeShortcuts {
    taken: Vec<String>,
    listening: Mutex<Vec<(Vec<String>, OnPress)>>,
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
}
