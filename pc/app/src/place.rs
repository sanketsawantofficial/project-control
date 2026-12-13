//! The window opens where it was (plan 6.85): its size, place and maximised state are kept
//! in a small file next to the settings, and a place off every screen is not restored.

use std::path::Path;

/// Where the window was, in physical pixels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximised: bool,
}

const FILE: &str = "window.txt";
/// Smaller than this is a window nobody can use; the app opens at its own size instead
const SMALLEST: (u32, u32) = (640, 420);
/// Bigger than any screen today: a broken file, not a window
const LARGEST: u32 = 16_000;

impl Place {
    /// One line: x y width height maximised
    pub fn text(&self) -> String {
        format!(
            "{} {} {} {} {}",
            self.x, self.y, self.width, self.height, self.maximised as u8
        )
    }

    /// The line read back; None for anything broken, too small or too big
    pub fn read(text: &str) -> Option<Place> {
        let mut parts = text.split_whitespace();
        let x = parts.next()?.parse().ok()?;
        let y = parts.next()?.parse().ok()?;
        let width = parts.next()?.parse().ok()?;
        let height = parts.next()?.parse().ok()?;
        let maximised = parts.next()? == "1";
        let place = Place {
            x,
            y,
            width,
            height,
            maximised,
        };
        let sized =
            (SMALLEST.0..=LARGEST).contains(&width) && (SMALLEST.1..=LARGEST).contains(&height);
        sized.then_some(place)
    }

    /// True when the window's top bar would show on one of the screens, each given as
    /// x, y, width, height: at least 100 px of it across and its top inside a screen
    pub fn on_a_screen(&self, screens: &[(i32, i32, u32, u32)]) -> bool {
        screens.iter().any(|&(sx, sy, sw, sh)| {
            let left = self.x.max(sx);
            let right = (self.x + self.width as i32).min(sx + sw as i32);
            right - left >= 100 && self.y >= sy && self.y < sy + sh as i32 - 40
        })
    }
}

pub fn load(folder: &Path) -> Option<Place> {
    Place::read(&std::fs::read_to_string(folder.join(FILE)).ok()?)
}

pub fn save(folder: &Path, place: &Place) {
    let _ = std::fs::write(folder.join(FILE), place.text());
}

const SEEN: &str = "seen-version.txt";

/// What's new, once after an update (plan 6.94): the version this PC had before, when it
/// differs from `now`, else None; `now` is kept, so it shows once. A first start (no deck
/// file yet) has nothing new to tell.
pub fn updated_from(folder: &Path, now: &str, had_deck: bool) -> Option<String> {
    let before = std::fs::read_to_string(folder.join(SEEN))
        .ok()
        .map(|text| text.trim().to_string());
    let _ = std::fs::write(folder.join(SEEN), now);
    match before {
        Some(before) if before != now && !before.is_empty() => Some(before),
        Some(_) => None,
        // Before 0.73.0 nothing was kept: an existing deck means an update
        None => had_deck.then(|| "an earlier version".to_string()),
    }
}
