//! Ready decks for your apps (plan 9.3): every deck file in pc/app/gallery reads as a deck
//! file from anyone does, holds built-in actions only, and adds in one tap.

use deck_app::editor::Editor;
use deck_app::gallery::{all, get, ids, read, GROUPS};
use deck_app::templates::Found;
use deck_core::actions::action_type;
use deck_core::deck::Settings;

/// What a gallery deck must never hold: keys that start programs, open websites or files,
/// type words, or press keys the person picks. Those are the person's own to make.
const NEVER: [&str; 6] = ["app", "website", "file", "folder", "text", "hotkey"];

#[test]
fn every_gallery_file_reads_as_one_deck_under_a_heading() {
    let files = ids();
    assert!(files.len() >= 10, "the gallery has its ready decks");
    assert_eq!(all().len(), files.len(), "every file reads");
    for ready in all() {
        assert!(
            GROUPS.contains(&ready.group.as_str()),
            "{}: {:?} isn't a heading",
            ready.id,
            ready.group
        );
        assert!(
            !ready.line.is_empty() && !ready.deck.name.is_empty(),
            "{}: a name and a line",
            ready.id
        );
        let keys: Vec<_> = ready.deck.pages.iter().flat_map(|p| &p.keys).collect();
        assert!(keys.len() >= 4, "{}: a deck worth adding", ready.id);
        for key in keys {
            assert!(!key.label.is_empty(), "{}: every key has a name", ready.id);
            for step in key.steps() {
                assert!(
                    action_type(&step.id).is_some(),
                    "{}: {} is a built-in action",
                    ready.id,
                    step.id
                );
                assert!(
                    !NEVER.contains(&step.id.as_str()),
                    "{}: {} is the person's own to make",
                    ready.id,
                    step.id
                );
            }
        }
    }
}

#[test]
fn the_gallery_covers_streaming_editing_office_gaming_and_everyday() {
    let names: Vec<String> = all().into_iter().map(|r| r.deck.name).collect();
    for name in [
        "Premiere Pro",
        "DaVinci Resolve",
        "CapCut",
        "Photoshop",
        "Excel and Word",
        "Discord and clips",
        "Music",
        "OBS Studio Mode",
        "Stream figures",
        "Vertical stream",
        "Streamlabs Desktop",
        "Key Light",
        "Slack",
        "Windows",
        "vMix",
        "Easy access",
    ] {
        assert!(names.iter().any(|n| n == name), "{name} is in the gallery");
    }
    let groups: Vec<String> = all().into_iter().map(|r| r.group).collect();
    for group in GROUPS {
        assert!(groups.iter().any(|g| g == group), "{group} has a deck");
    }
}

/// Zoom, Teams, Google Meet and PowerPoint were ready decks until 28 December 2026: Meetings
/// and Presenting have every key they had.
#[test]
fn the_ready_decks_that_left_are_whole_in_meetings_and_presenting() {
    for id in ["zoom", "teams", "meet", "powerpoint"] {
        assert!(get(id).is_none(), "{id} came back");
    }
    let has = |id: &str| -> Vec<String> {
        let pages = deck_app::templates::template(id)
            .unwrap()
            .pages(&Found::default());
        let keys = pages.iter().flat_map(|page| &page.keys);
        keys.map(|key| key.steps()[0].id.clone()).collect()
    };
    let meetings = has("meetings");
    for job in ["mute", "camera", "hand", "share", "chat", "leave"] {
        assert!(meetings.contains(&format!("call.{job}")), "{job}");
    }
    assert!(meetings.contains(&"sign.set".to_string()), "In a meeting");
    let slides = ["start", "from_here", "previous", "next", "black", "end"];
    assert_eq!(
        has("presenting"),
        slides.map(|job| format!("present.{job}"))
    );
}

#[test]
fn a_ready_deck_adds_in_one_tap_with_fresh_ids_and_its_own_name() {
    let mut editor = Editor::new(Settings::default());
    editor
        .add_deck_from("gallery:premiere", "", &Found::default())
        .unwrap();
    editor
        .add_deck_from("gallery:premiere", "", &Found::default())
        .unwrap();
    let decks = &editor.settings().profiles;
    let names: Vec<&str> = decks.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names[names.len() - 2..], ["Premiere Pro", "Premiere Pro 2"]);
    let first = &decks[decks.len() - 2].pages[0].keys[0];
    let second = &decks[decks.len() - 1].pages[0].keys[0];
    assert_eq!(first.label, "Play/stop");
    assert_ne!(first.id, second.id, "each add gets fresh ids");
    assert!(editor
        .add_deck_from("gallery:nope", "", &Found::default())
        .is_err());
    assert!(
        get("music").is_some_and(|r| !r.needs_obs()),
        "music needs no OBS"
    );
    assert!(
        get("discord").is_some_and(|r| r.needs_obs()),
        "clips need OBS"
    );
}

#[test]
fn a_broken_gallery_file_is_refused() {
    assert!(read("bad", "{").is_err());
    assert!(read(
        "empty",
        r#"{"version": 2, "kind": "decks", "profiles": []}"#
    )
    .is_err());
}
