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

    /// The window made to fit one screen (x, y, width, height), at the screen's scale: no
    /// bigger than the room the taskbar and the title bar leave, and moved in so its right
    /// and bottom edges show. A screen with less room than `least` gets a maximised window.
    pub fn fitted(&self, screen: (i32, i32, u32, u32), scale: f32, least: (u32, u32)) -> Place {
        let (sx, sy, sw, _) = screen;
        let (room_w, room_h) = room(screen, scale);
        if room_w < least.0 || room_h < least.1 {
            return Place {
                maximised: true,
                ..*self
            };
        }
        let width = self.width.min(room_w);
        let height = self.height.min(room_h);
        let x = self.x.clamp(sx, sx + (sw - width) as i32);
        let y = self.y.clamp(sy, sy + (room_h - height) as i32);
        Place {
            x,
            y,
            width,
            height,
            maximised: self.maximised,
        }
    }

    /// A first start (plan 8.20): the app's own size in the middle of the screen, fitted to
    /// it, so a small laptop screen shows the whole window and its buttons
    pub fn first(
        screen: (i32, i32, u32, u32),
        scale: f32,
        want: (u32, u32),
        least: (u32, u32),
    ) -> Place {
        let (sx, sy, _, _) = screen;
        let (room_w, room_h) = room(screen, scale);
        let width = want.0.min(room_w);
        let height = want.1.min(room_h);
        Place {
            x: sx + (room_w - width) as i32 / 2 + (SIDES * scale) as i32 / 2,
            y: sy + (room_h - height) as i32 / 2,
            width,
            height,
            maximised: false,
        }
        .fitted(screen, scale, least)
    }
}

/// The taskbar's height and the title bar's, in the screen's own pixels at 100 %
const TASKBAR: f32 = 48.0;
const TITLE: f32 = 32.0;
/// A little air at the screen's sides for the window's border
const SIDES: f32 = 16.0;

/// The inside a window can have on a screen: its width less the borders, its height less
/// the taskbar and the title bar
fn room(screen: (i32, i32, u32, u32), scale: f32) -> (u32, u32) {
    let (_, _, sw, sh) = screen;
    (
        sw.saturating_sub((SIDES * scale) as u32),
        sh.saturating_sub(((TASKBAR + TITLE) * scale) as u32),
    )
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
