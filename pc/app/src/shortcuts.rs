//! Keyboard shortcuts that work in any app: Ctrl+Alt+P runs Panic, so the stream can be
//! hidden with no phone and the window closed. The app registers only its own keys with
//! Windows; it never watches the keyboard (CLAUDE.md). Windows' side lives behind
//! `Shortcuts`, with a fake here so tests run on Linux.

use std::sync::{Arc, Mutex};

use crate::Engine;

/// Panic, from anywhere on this PC.
pub const PANIC: &str = "Ctrl+Alt+P";

/// Called with the keys that were pressed.
pub type OnPress = Arc<dyn Fn(&str) + Send + Sync>;

/// Registers keys with the system. Only the listed keys are ever reported.
pub trait Shortcuts: Send + Sync {
    /// Ask for these keys. An error names the keys another app already holds.
    fn listen(&self, keys: &[&str], on_press: OnPress) -> Result<(), String>;
}

/// Connect the app's shortcuts to the engine. If a key is taken, say so once.
pub fn connect(engine: &Engine, shortcuts: &dyn Shortcuts) {
    let doing = engine.clone();
    let on_press: OnPress = Arc::new(move |keys: &str| {
        if keys == PANIC {
            doing.panic();
        }
    });
    if let Err(taken) = shortcuts.listen(&[PANIC], on_press) {
        engine.tell(
            false,
            format!("{taken} is used by another app, so it won't run Panic. Panic is still on Home and your phones."),
        );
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
    listening: Mutex<Option<(Vec<String>, OnPress)>>,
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
        match listening.as_ref() {
            Some((wanted, on_press)) if wanted.iter().any(|k| k == keys) => {
                on_press(keys);
                true
            }
            _ => false,
        }
    }
}

impl Shortcuts for FakeShortcuts {
    fn listen(&self, keys: &[&str], on_press: OnPress) -> Result<(), String> {
        if let Some(taken) = keys.iter().find(|k| self.taken.iter().any(|t| t == *k)) {
            return Err(taken.to_string());
        }
        let keys = keys.iter().map(|k| k.to_string()).collect();
        *self.listening.lock().unwrap() = Some((keys, on_press));
        Ok(())
    }
}
