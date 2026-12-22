//! The mini deck (module 77): six keys of the deck in use, in a small window on top of
//! everything. A click runs a key and the game keeps the focus. Ctrl+Alt+K shows or hides
//! it; it opens where it was left.

use deck_core::deck::Key;

use crate::view::View;

/// How many keys it holds: two rows of three.
pub const KEYS: usize = 6;
/// Its last key is always Panic (final design, "Edit keys for every device"), so five are
/// the deck's.
pub const ROOM: usize = KEYS - 1;
/// Its size, in logical pixels: a handle on top, then the keys.
pub const SIZE: (i32, i32) = (348, 196);
const MARGIN: i32 = 16;
/// Its layout in float.slint, in logical pixels: padding, the handle's height, spacing.
const PAD: f32 = 8.0;
const HANDLE: f32 = 28.0;
const GAP: f32 = 6.0;
/// How opaque it is with See-through on: 180 of 255.
pub const SEE_THROUGH: u8 = 180;

/// The parts of the mini deck that take clicks, in logical pixels (x, y, width, height):
/// the top strip with its handle and ×, and each key. Clicks in the gaps between keys go
/// to the game underneath. With no keys, the whole window (it says how to add some).
pub fn shape(keys: usize) -> Vec<(f32, f32, f32, f32)> {
    let (width, height) = (SIZE.0 as f32, SIZE.1 as f32);
    if keys == 0 {
        return vec![(0.0, 0.0, width, height)];
    }
    let mut parts = vec![(0.0, 0.0, width, PAD + HANDLE + GAP / 2.0)];
    let rows = keys.min(KEYS).div_ceil(3);
    let inner = width - 2.0 * PAD;
    let key_width = (inner - 2.0 * GAP) / 3.0;
    let top = PAD + HANDLE + GAP;
    let key_height = (height - top - PAD - GAP * (rows as f32 - 1.0)) / rows as f32;
    for index in 0..keys.min(KEYS) {
        let (col, row) = ((index % 3) as f32, (index / 3) as f32);
        parts.push((
            PAD + col * (key_width + GAP),
            top + row * (key_height + GAP),
            key_width,
            key_height,
        ));
    }
    parts
}

/// The keys it shows: the first five that run something on the page picked for it in
/// Settings, or the deck in use's first page; Panic comes after them.
/// A folder opens its own keys on the Deck page and the phone, so it's left out. So are
/// keys that must be held (End stream) and push to talk: the mini deck takes clicks, and a
/// click must never end a stream or leave a mic on.
pub fn keys(view: &View) -> Vec<Key> {
    let mut keys = candidates(view.settings.profile(), &view.settings.mini_page);
    keys.truncate(ROOM);
    keys
}

/// Every key the mini deck could show, in its own order (Edit for › Mini deck) or the
/// page's: the first six are the ones it shows.
pub fn candidates(profile: &deck_core::deck::Profile, mini_page: &str) -> Vec<Key> {
    let keys: Vec<Key> = profile
        .pages
        .iter()
        .find(|page| page.id == mini_page)
        .or_else(|| profile.pages.first())
        .map(|page| {
            page.keys
                .iter()
                .filter(|key| {
                    !key.is_folder() && !key.holds() && !held_to_talk(key) && key.shows_on("mini")
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    deck_core::deck::in_order(keys, &profile.mini_order)
}

/// Push to talk: on while held, which a click can't do.
fn held_to_talk(key: &Key) -> bool {
    key.steps().iter().any(|step| step.id == "mic.push_to_talk")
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
