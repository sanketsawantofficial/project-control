//! Chat on top of your games (plan 7.4): the last lines of stream chat in a see-through
//! window over a game, for one screen. Like the mini deck it never takes the focus; and
//! only its top strip and its resize corner take clicks, so a click anywhere on the
//! chat itself goes to the game underneath. Chat comes from a phone (deck_core::chat).

use std::time::Instant;

use deck_core::deck::{Settings, CHAT_OVERLAY_SIZE};
use deck_core::looks::{contrast, Rgb};

use crate::view::View;

/// The top strip (handle, name, ×) and the resize corner, in logical pixels.
pub const STRIP: f32 = 30.0;
pub const GRIP: f32 = 18.0;
const MARGIN: i32 = 16;
/// The most lines drawn: more never fit, and fewer redraw faster on an old laptop.
pub const SHOWN: usize = 30;

/// Settings' words for when it shows, and back.
pub fn show_words(choice: &str) -> &'static str {
    match choice {
        "always" => "Always",
        "live" => "Only while live",
        _ => "Off",
    }
}

pub fn show_choice(words: &str) -> &'static str {
    match words {
        "Always" => "always",
        "Only while live" => "live",
        _ => "off",
    }
}

/// Settings' words for its text size.
pub fn size_words(choice: &str) -> &'static str {
    match choice {
        "small" => "Small",
        "large" => "Large",
        _ => "Medium",
    }
}

/// Whether it shows now: Always, or Only while live and OBS says the stream is.
pub fn shown(view: &View) -> bool {
    // Off with its switch, or with Chat or Streaming (plan 6.108): it closes, its setting kept
    if !deck_core::modules::shows(&view.settings, "overlay") {
        return false;
    }
    match view.settings.chat_overlay.as_str() {
        "always" => true,
        "live" => view.state["live"] == true,
        _ => false,
    }
}

/// Its size in logical pixels: the saved one, or the first-time size.
pub fn size(settings: &Settings) -> (i32, i32) {
    settings.chat_overlay_size.unwrap_or(CHAT_OVERLAY_SIZE)
}

/// Its text size in logical pixels: Small, Medium or Large.
pub fn text_px(settings: &Settings) -> f32 {
    match settings.chat_overlay_text.as_str() {
        "small" => 12.0,
        "large" => 17.0,
        _ => 14.0,
    }
}

/// How solid it is, 0 to 255, for Windows.
pub fn alpha(settings: &Settings) -> u8 {
    ((u32::from(settings.chat_overlay_opacity.clamp(30, 100)) * 255) / 100) as u8
}

/// The parts that take clicks, in logical pixels (x, y, width, height): the top strip
/// and the resize corner. Everything else lets clicks through to the game: the window
/// is click-through until the pointer is over one of these (see `takes_click`).
pub fn shape((width, height): (i32, i32)) -> Vec<(f32, f32, f32, f32)> {
    let (width, height) = (width as f32, height as f32);
    vec![
        (0.0, 0.0, width, STRIP),
        (width - GRIP, height - GRIP, GRIP, GRIP),
    ]
}

/// Whether a click at the pointer should go to the chat window rather than through it:
/// on its strip or its corner, or anywhere while a drag that started there goes on.
/// `at` is the window's top-left corner and `pointer` the pointer, in physical pixels;
/// `size` is logical.
pub fn takes_click(
    size: (i32, i32),
    scale: f32,
    at: (i32, i32),
    pointer: (i32, i32),
    dragging: bool,
) -> bool {
    if dragging {
        return true;
    }
    let (x, y) = (
        (pointer.0 - at.0) as f32 / scale,
        (pointer.1 - at.1) as f32 / scale,
    );
    shape(size)
        .iter()
        .any(|(px, py, w, h)| x >= *px && x < px + w && y >= *py && y < py + h)
}

/// Where it opens: where it was left, if that's still on a screen, or else the top left
/// of the main screen's work area, under the mic light's usual corner (physical pixels).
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
    let (x, y, _, height) = area;
    let (_, tall) = CHAT_OVERLAY_SIZE;
    (x + px(MARGIN), y + (height - px(tall)) / 2)
}

/// A chatter's own colour when it reads well on the overlay's background (3:1, for
/// large bold text), or None to use the theme's text colour. Colour is never the only
/// sign of anything here: names are bold and followed by a colon.
pub fn readable(color: &str, background: Rgb) -> Option<Rgb> {
    let hex = color.strip_prefix('#')?;
    let rgb = Rgb::from_str_radix(hex, 16).ok()?;
    (contrast(rgb, background) >= 3.0).then_some(rgb)
}

/// The words for a site, short: screen readers hear them too.
pub fn site(platform: &str) -> &'static str {
    match platform {
        "youtube" => "YouTube",
        "kick" => "Kick",
        _ => "Twitch",
    }
}

/// What it says instead of chat, if anything; and any chat that stopped working.
pub fn notes(view: &View, now: Instant) -> (String, String) {
    let settings = &view.settings;
    let channels = [
        &settings.chat_twitch,
        &settings.chat_youtube,
        &settings.chat_kick,
    ]
    .iter()
    .any(|c| !c.trim().is_empty());
    let phones = view.phones.iter().any(|p| p.connected);
    let reading = view
        .chat_heard
        .is_some_and(|at| now.duration_since(at) < deck_core::chat::QUIET_FOR);
    let waiting = deck_core::chat::waiting_words(channels, phones, reading, view.chat.len())
        .unwrap_or_default();
    let trouble = view
        .chat_trouble
        .iter()
        .map(|(_, words)| words.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    (waiting.to_string(), trouble)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_strip_and_the_corner_take_clicks() {
        let parts = shape((320, 380));
        assert_eq!(parts[0], (0.0, 0.0, 320.0, STRIP));
        assert_eq!(parts[1], (302.0, 362.0, GRIP, GRIP));
        // The chat between them lets clicks through: nothing covers its middle
        let (x, y) = (160.0, 200.0);
        assert!(!parts
            .iter()
            .any(|(px, py, w, h)| x >= *px && x < px + w && y >= *py && y < py + h));
    }

    #[test]
    fn the_pointer_on_the_strip_or_corner_takes_clicks_and_elsewhere_they_go_through() {
        // At 150% scale, window at (100, 50), 320 × 380 logical
        let at = (100, 50);
        assert!(takes_click((320, 380), 1.5, at, (300, 60), false));
        assert!(takes_click(
            (320, 380),
            1.5,
            at,
            (100 + 470, 50 + 560),
            false
        ));
        assert!(!takes_click((320, 380), 1.5, at, (340, 350), false));
        assert!(!takes_click((320, 380), 1.5, at, (20, 20), false));
        // A drag that left the strip keeps the window until the button is let go
        assert!(takes_click((320, 380), 1.5, at, (340, 350), true));
    }

    #[test]
    fn it_opens_where_it_was_left_if_that_is_still_on_a_screen() {
        let area = (0, 0, 1920, 1040);
        assert_eq!(place(Some((50, 60)), |_, _| true, area, 1.0), (50, 60));
        let fresh = place(Some((5000, 60)), |x, _| x < 1920, area, 1.0);
        assert_eq!(fresh, (16, (1040 - CHAT_OVERLAY_SIZE.1) / 2));
        assert_eq!(place(None, |_, _| true, area, 1.5).0, 24);
    }

    #[test]
    fn a_dark_name_on_a_dark_overlay_uses_the_theme_text() {
        let dark = 0x15_17_1C;
        assert_eq!(readable("#FF7F50", dark), Some(0xFF7F50));
        assert_eq!(readable("#0000FF", dark), None);
        assert_eq!(readable("", dark), None);
        assert_eq!(readable("#zzzzzz", dark), None);
    }

    #[test]
    fn opacity_is_a_share_of_255() {
        let mut settings = Settings::default();
        assert_eq!(alpha(&settings), 216);
        settings.chat_overlay_opacity = 100;
        assert_eq!(alpha(&settings), 255);
        settings.chat_overlay_opacity = 55;
        assert_eq!(alpha(&settings), 140);
    }
}
