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
    assert_eq!(
        labels,
        ["K1", "K2", "K3", "K4", "K5"],
        "five of the deck's keys; Panic is the sixth"
    );
    assert_eq!(KEYS, 6);
}

#[test]
fn it_leaves_out_keys_a_click_must_not_run() {
    let end = Key::new("End stream", Action::new("stream.stop", &[]));
    let talk = Key::new(
        "Talk",
        Action::new("mic.push_to_talk", &[("source", "Mic")]),
    );
    let settings = Settings {
        profiles: vec![Profile::new(
            "Streaming",
            vec![Page::new("Main", vec![end, talk, key("Clip")])],
        )],
        ..Settings::default()
    };
    let view = View {
        settings: Arc::new(settings),
        ..View::default()
    };
    let labels: Vec<String> = keys(&view).into_iter().map(|k| k.label).collect();
    assert_eq!(labels, ["Clip"]);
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

#[test]
fn clicks_go_through_the_gaps_between_its_keys() {
    use deck_app::mini_deck::{shape, SIZE};
    let (width, height) = (SIZE.0 as f32, SIZE.1 as f32);
    // No keys: the whole window takes clicks (it says how to add some)
    assert_eq!(shape(0), vec![(0.0, 0.0, width, height)]);
    let six = shape(6);
    assert_eq!(six.len(), 7, "the top strip and six keys");
    let inside = |x: f32, y: f32| {
        six.iter()
            .any(|&(px, py, w, h)| x >= px && x < px + w && y >= py && y < py + h)
    };
    let keys = &six[1..];
    for pair in keys.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if a.1 == b.1 {
            // Between two keys of a row: a gap of 6 px that takes no clicks
            let gap = a.0 + a.2 + 3.0;
            assert!(
                !inside(gap, a.1 + a.3 / 2.0),
                "the gap at {gap} lets clicks through"
            );
        }
    }
    for &(x, y, w, h) in keys {
        assert!(
            w >= 96.0 && h >= 56.0,
            "keys stay big enough to hit: {w}x{h}"
        );
        assert!(x + w <= width && y + h <= height, "inside the window");
    }
    // Between the two rows
    let below = keys[0].1 + keys[0].3 + 3.0;
    assert!(!inside(keys[0].0 + 10.0, below));
    // Three keys: one row, as tall as the space
    assert_eq!(shape(3).len(), 4);
}

#[test]
fn it_shows_the_page_picked_for_it_and_the_first_page_if_that_one_is_gone() {
    let second = Page::new("Games", vec![key("Win"), key("Lose")]);
    let picked = second.id.clone();
    let mut settings = Settings {
        profiles: vec![Profile::new(
            "Streaming",
            vec![Page::new("Main", vec![key("Clip")]), second],
        )],
        mini_page: picked,
        ..Settings::default()
    };
    let labels = |settings: &Settings| -> Vec<String> {
        let view = View {
            settings: Arc::new(settings.clone()),
            ..View::default()
        };
        keys(&view).into_iter().map(|k| k.label).collect()
    };
    assert_eq!(labels(&settings), ["Win", "Lose"]);
    settings.mini_page = "gone".into();
    assert_eq!(labels(&settings), ["Clip"]);
    let back = deck_core::deck::parse(&settings.to_json())
        .unwrap()
        .settings;
    assert_eq!(back.mini_page, "gone");
}

#[test]
fn a_key_kept_off_the_mini_deck_makes_room_for_the_next() {
    let mut first: Vec<Key> = (1..=7).map(|n| key(&format!("K{n}"))).collect();
    first[1].set_shown_on("mini", false);
    // Kept off other screens only: it stays
    first[2].set_shown_on("phone", false);
    let settings = Settings {
        profiles: vec![Profile::new("Streaming", vec![Page::new("Main", first)])],
        ..Settings::default()
    };
    let view = View {
        settings: Arc::new(settings),
        ..View::default()
    };
    let labels: Vec<String> = keys(&view).into_iter().map(|k| k.label).collect();
    assert_eq!(labels, ["K1", "K3", "K4", "K5", "K6"], "five, then Panic");
}
