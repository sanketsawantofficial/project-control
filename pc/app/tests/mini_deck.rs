//! The mini deck (module 77): which keys it holds, and where it opens.

use std::sync::Arc;

use deck_app::mini_deck::{keys, place, KEYS, SIZE};
use deck_app::view::View;
use deck_core::deck::{Action, Body, Key, Page, Profile, Settings};

fn key(label: &str) -> Key {
    Key::new(label, Action::new("replay.save", &[]))
}

#[test]
fn it_holds_the_first_six_keys_that_run_something() {
    let mut folder = key("Folder");
    folder.body = Body::Folder(vec![Page::new("Inside", vec![key("Hidden")])]);
    let mut first: Vec<Key> = vec![folder];
    first.extend((1..=8).map(|n| key(&format!("K{n}"))));
    let settings = Settings {
        profiles: vec![Profile::new(
            "Streaming",
            vec![
                Page::new("Main", first),
                Page::new("More", vec![key("Later")]),
            ],
        )],
        ..Settings::default()
    };
    let view = View {
        settings: Arc::new(settings),
        ..View::default()
    };
    let labels: Vec<String> = keys(&view).into_iter().map(|k| k.label).collect();
    assert_eq!(labels, ["K1", "K2", "K3", "K4", "K5", "K6"]);
    assert_eq!(KEYS, 6);
}

#[test]
fn it_opens_where_it_was_left_if_that_screen_is_still_there() {
    let area = (0, 0, 1920, 1040);
    assert_eq!(place(Some((300, 200)), |_, _| true, area, 1.0), (300, 200));
    let corner = (1920 - SIZE.0 - 16, 1040 - SIZE.1 - 16);
    assert_eq!(
        place(Some((5000, 200)), |x, _| x < 1920, area, 1.0),
        corner,
        "a screen that's gone: back to the main one"
    );
    assert_eq!(place(None, |_, _| true, area, 1.0), corner);
    assert_eq!(
        place(None, |_, _| true, area, 1.5),
        (1920 - 522 - 24, 1040 - 294 - 24)
    );
}
