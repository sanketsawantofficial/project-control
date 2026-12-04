//! The mic light (module 77): what it shows, when, and where.

use std::sync::Arc;

use deck_app::mic_light::{floats, light, place, CORNER_WORDS, SHOW_WORDS, TITLE};
use deck_app::mic_light::{id_for, words_for};
use deck_app::view::{ObsView, View};
use deck_core::deck::Settings;
use serde_json::json;

fn view(obs: bool, mic: Option<&str>, show: &str) -> View {
    let settings = Settings {
        mic_light: show.into(),
        ..Settings::default()
    };
    View {
        state: match mic {
            Some(mic) => json!({"mic": mic}),
            None => json!({}),
        },
        obs: ObsView {
            connected: obs,
            ..ObsView::default()
        },
        settings: Arc::new(settings),
        ..View::default()
    }
}

#[test]
fn it_says_only_what_obs_confirmed_with_words_not_colour_alone() {
    let muted = light(&view(true, Some("muted"), "always"));
    assert_eq!(
        (muted.state, muted.words, muted.shown),
        ("muted", "Muted", true)
    );
    let on = light(&view(true, Some("on"), "always"));
    assert_eq!((on.state, on.words), ("on", "Mic on"));
    let unsaid = light(&view(true, None, "always"));
    assert_eq!((unsaid.state, unsaid.words), ("none", "Mic: no answer"));
    let closed = light(&view(false, Some("muted"), "always"));
    assert_eq!(
        (closed.state, closed.words),
        ("none", "No OBS"),
        "OBS closed: what it said last may not be true now"
    );
}

#[test]
fn it_shows_as_set() {
    assert!(!light(&view(true, Some("muted"), "off")).shown);
    assert!(light(&view(true, Some("muted"), "muted")).shown);
    assert!(!light(&view(true, Some("on"), "muted")).shown);
    assert!(
        !light(&view(false, Some("muted"), "muted")).shown,
        "never a guess"
    );
    assert!(floats(TITLE));
    assert!(!floats(deck_core::APP_NAME));
}

#[test]
fn it_sits_in_its_corner_of_the_work_area() {
    let area = (0, 0, 1920, 1040);
    assert_eq!(place("top-right", area, 1.0), (1920 - 132 - 16, 16));
    assert_eq!(place("top-left", area, 1.0), (16, 16));
    assert_eq!(place("bottom-left", area, 1.0), (16, 1040 - 36 - 16));
    assert_eq!(
        place("bottom-right", area, 2.0),
        (1920 - 264 - 32, 1040 - 72 - 32)
    );
    assert_eq!(
        place("odd", (100, 50, 800, 600), 1.0),
        (100 + 800 - 148, 66)
    );
}

#[test]
fn the_settings_words_go_both_ways() {
    for (id, words) in SHOW_WORDS.iter().chain(CORNER_WORDS.iter()) {
        let list: &[(&str, &str)] = if SHOW_WORDS.iter().any(|(each, _)| each == id) {
            &SHOW_WORDS
        } else {
            &CORNER_WORDS
        };
        assert_eq!(words_for(list, id), *words);
        assert_eq!(id_for(list, words), *id);
    }
    assert_eq!(words_for(&SHOW_WORDS, "odd"), "Off");
}
