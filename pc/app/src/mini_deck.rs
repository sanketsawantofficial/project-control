//! The mini deck (module 77): six keys of the deck in use, in a small window on top of
//! everything. A click runs a key and the game keeps the focus. Ctrl+Alt+K shows or hides
//! it; it opens where it was left.

use deck_core::deck::Key;

use crate::view::View;

/// How many keys it holds: two rows of three.
pub const KEYS: usize = 6;
/// Its size, in logical pixels: a handle on top, then the keys.
pub const SIZE: (i32, i32) = (348, 196);
const MARGIN: i32 = 16;

/// The keys it shows: the first six of the deck in use's first page that run something.
/// A folder opens its own keys on the Deck page and the phone, so it's left out.
pub fn keys(view: &View) -> Vec<Key> {
    let profile = view.settings.profile();
    profile
        .pages
        .first()
        .map(|page| {
            page.keys
                .iter()
                .filter(|key| !key.is_folder())
                .take(KEYS)
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

/// Where it opens: where it was left, if that's still on a screen, or else the bottom
/// right of the main screen's work area (x, y, width, height, physical pixels).
pub fn place(
    saved: Option<(i32, i32)>,
    on_a_screen: impl Fn(i32, i32) -> bool,
    area: (i32, i32, i32, i32),
    scale: f32,
) -> (i32, i32) {
    if let Some((x, y)) = saved.filter(|(x, y)| on_a_screen(*x, *y)) {
        return (x, y);
    }
    let px = |logical: i32| (logical as f32 * scale).round() as i32;
    let (x, y, width, height) = area;
    (
        x + width - px(SIZE.0) - px(MARGIN),
        y + height - px(SIZE.1) - px(MARGIN),
    )
}
