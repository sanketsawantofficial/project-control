//! The mic light (module 77): a small window on top of everything that says Muted in red
//! while OBS says the mic is muted, Mic on otherwise, and No OBS when OBS hasn't said. It
//! never takes the focus and clicks go straight through it, so a game never notices it.
//! It can't float over a game in exclusive full screen: Windows draws nothing on top.

use crate::view::View;
use crate::words::mic_state;

/// The light's window title, never shown: it marks the window as one that floats.
pub const TITLE: &str = "Mic light";
/// The mini deck's, for the same reason.
pub const MINI_TITLE: &str = "Mini deck";

/// The light's size, in logical pixels.
pub const SIZE: (i32, i32) = (132, 36);

/// Space from the screen's edge, in logical pixels.
const MARGIN: i32 = 16;

/// Windows that float on top and never take the focus when they open.
pub fn floats(title: &str) -> bool {
    title == TITLE || title == MINI_TITLE
}

/// What the light shows now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Light {
    pub shown: bool,
    /// "muted", "on" or "none": red, green or grey, always with words.
    pub state: &'static str,
    pub words: &'static str,
}

pub fn light(view: &View) -> Light {
    let state = if view.obs.connected {
        mic_state(&view.state)
    } else {
        "none" // OBS closed: what it said last may no longer be true
    };
    let words = match state {
        "muted" => "Muted",
        "on" => "Mic on",
        _ if view.obs.connected => "Mic: no answer",
        _ => "No OBS",
    };
    let shown = match view.settings.mic_light.as_str() {
        "always" => view.settings.use_obs,
        "muted" => state == "muted",
        _ => false,
    };
    Light {
        shown,
        state,
        words,
    }
}

/// The Show list's words, in order, and the setting each stands for.
pub const SHOW_WORDS: [(&str, &str); 3] = [
    ("off", "Off"),
    ("always", "Always"),
    ("muted", "Only while muted"),
];

/// The Corner list's words, in order.
pub const CORNER_WORDS: [(&str, &str); 4] = [
    ("top-right", "Top right"),
    ("top-left", "Top left"),
    ("bottom-right", "Bottom right"),
    ("bottom-left", "Bottom left"),
];

/// The words for a setting, or the first ones.
pub fn words_for(list: &[(&'static str, &'static str)], id: &str) -> &'static str {
    list.iter()
        .find(|(each, _)| *each == id)
        .unwrap_or(&list[0])
        .1
}

/// The setting for some words, or the first one.
pub fn id_for(list: &[(&'static str, &'static str)], words: &str) -> &'static str {
    list.iter()
        .find(|(_, each)| *each == words)
        .unwrap_or(&list[0])
        .0
}

/// Where the light goes: its corner of the screen's work area (x, y, width, height, in
/// physical pixels), at this scale.
pub fn place(corner: &str, area: (i32, i32, i32, i32), scale: f32) -> (i32, i32) {
    let (x, y, width, height) = area;
    let px = |logical: i32| (logical as f32 * scale).round() as i32;
    let (w, h, m) = (px(SIZE.0), px(SIZE.1), px(MARGIN));
    let left = x + m;
    let right = x + width - w - m;
    let top = y + m;
    let bottom = y + height - h - m;
    match corner {
        "top-left" => (left, top),
        "bottom-right" => (right, bottom),
        "bottom-left" => (left, bottom),
        _ => (right, top),
    }
}
