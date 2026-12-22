//! Suggestions you control (final design): up to three, each with Not now, Never and the
//! action; a done list with Undo; nothing while live, in Quiet mode or with learning off.

use deck_core::deck::{Action, Key, Page, Profile, Settings};
use deck_core::recap::Recap;
use deck_core::suggest::{self, Done, Undo};
use deck_core::usage::{self, Usage};

fn key(label: &str, action: &str) -> Key {
    let mut key = Key::new(label, Action::new(action, &[]));
    key.id = label.to_string();
    key
}

fn settings() -> Settings {
    let keys = vec![
        key("Live", "stream.start"),
        key("Clip", "replay.save"),
        key("Mute", "mute.toggle"),
        key("Mark", "chapter.add"),
    ];
    let mut profile = Profile::new("Streaming", vec![Page::new("Main", keys)]);
    profile.id = "deck".into();
    Settings {
        profiles: vec![profile],
        ..Settings::default()
    }
}

/// Two weeks of presses on the deck: Mark and Mute most.
fn learned() -> Usage {
    let mut usage = Usage::default();
    for (label, times) in [("Mark", 20), ("Mute", 12), ("Clip", 3)] {
        for _ in 0..times {
            usage.record("deck", label, 0);
        }
    }
    usage
}

fn stream() -> Recap {
    let mut recap = Recap::new(1_000);
    for (at, name) in [
        (0, "Starting"),
        (60, "Gaming"),
        (600, "Chatting"),
        (700, "Gaming"),
    ] {
        recap.scene(1_000 + at, name);
    }
    recap
}

#[test]
fn up_to_three_suggestions_each_with_its_reason() {
    let found = suggest::offers(&learned(), &settings(), Some(&stream()), 20, false);
    assert!(found.len() <= suggest::MAX_OFFERS);
    assert_eq!(found[0].kind, suggest::FAVOURITES);
    assert_eq!(found[0].act, "Move them");
    assert!(found[0].why.contains("Mark"), "{}", found[0].why);
    assert!(found
        .iter()
        .any(|offer| offer.kind == suggest::MAKE_KEY && offer.title == "A key for Gaming"));
}

#[test]
fn never_live_in_quiet_mode_or_with_learning_off() {
    let usage = learned();
    assert!(suggest::offers(&usage, &settings(), Some(&stream()), 20, true).is_empty());
    let mut quiet = settings();
    quiet.quiet_mode = true;
    assert!(suggest::offers(&usage, &quiet, Some(&stream()), 20, false).is_empty());
    let mut off = settings();
    off.suggestions_off = true;
    assert!(suggest::offers(&usage, &off, Some(&stream()), 20, false).is_empty());
}

#[test]
fn never_hides_that_kind_for_good_and_is_kept_in_the_file() {
    let mut usage = learned();
    usage.never.insert(suggest::MAKE_KEY.to_string());
    let found = suggest::offers(&usage, &settings(), Some(&stream()), 20, false);
    assert!(found.iter().all(|offer| offer.kind != suggest::MAKE_KEY));
    let read = usage::read(&usage::write(&usage));
    assert!(read.never.contains(suggest::MAKE_KEY));
    // Nothing to suggest: an empty list, which the page says plainly
    usage.never.insert(suggest::FAVOURITES.to_string());
    assert!(suggest::offers(&usage, &settings(), Some(&stream()), 20, false).is_empty());
}

#[test]
fn what_a_suggestion_did_can_be_undone_from_the_list() {
    let mut settings = settings();
    let before = suggest::first_page_order(&settings.profiles[0]);
    usage::move_to_front(
        &mut settings.profiles[0],
        &["Mark".to_string(), "Mute".to_string()],
    );
    assert_eq!(suggest::first_page_order(&settings.profiles[0])[0], "Mark");
    let mut usage = Usage::default();
    suggest::record(
        &mut usage,
        Done {
            words: "Put Mark and Mute first".into(),
            undo: Undo::Order {
                deck: "deck".into(),
                keys: before.clone(),
            },
        },
    );
    suggest::record(
        &mut usage,
        Done {
            words: "Added Gaming".into(),
            undo: Undo::Remove {
                deck: "deck".into(),
                key: "Clip".into(),
            },
        },
    );
    // Newest first, and both kept in the file
    let read = usage::read(&usage::write(&usage));
    assert_eq!(read.done, usage.done);
    assert_eq!(read.done[0].words, "Added Gaming");
    // Undo the move: the old order is back
    assert!(suggest::undo(&mut settings, &read.done[1].undo));
    assert_eq!(suggest::first_page_order(&settings.profiles[0]), before);
    // Undo the added key: it goes; a second Undo finds nothing to put back
    assert!(suggest::undo(&mut settings, &read.done[0].undo));
    assert!(!suggest::first_page_order(&settings.profiles[0]).contains(&"Clip".to_string()));
    assert!(!suggest::undo(&mut settings, &read.done[0].undo));
}
