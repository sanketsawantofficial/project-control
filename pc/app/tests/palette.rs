//! The command palette (Ctrl+K): what it offers and how typing narrows it.

use std::sync::Arc;

use deck_app::palette::{self, SHOWN};
use deck_app::view::{ObsView, View};
use deck_core::deck::{Action, Key, Page, Profile, Settings};
use serde_json::json;

fn view(connected: bool, live: bool) -> View {
    let mut mute = Key::new("Mute", Action::new("mute.toggle", &[]));
    mute.turns = vec![Key::new("Unmute", Action::new("mute.toggle", &[]))];
    let keys = vec![Key::new("Clip", Action::new("replay.save", &[])), mute];
    View {
        obs: ObsView {
            connected,
            ..ObsView::default()
        },
        state: json!({"live": live, "scene": "Gaming", "scenes": ["Starting soon", "Gaming", "BRB"]}),
        sounds: vec![deck_core::sounds::Sound {
            id: "s1".into(),
            name: "Airhorn".into(),
            file: "s1.mp3".into(),
            volume: 80,
            group: String::new(),
            hidden: false,
            start_ms: 0,
            end_ms: None,
            fade: false,
        }],
        settings: Arc::new(Settings {
            profiles: vec![
                Profile::new("Streaming", vec![Page::new("Main", keys)]),
                Profile::new("Meetings", vec![Page::new("Calls", Vec::new())]),
            ],
            ..Settings::default()
        }),
        ..View::default()
    }
}

fn labels(items: &[palette::Item]) -> Vec<&str> {
    items.iter().map(|item| item.label.as_str()).collect()
}

#[test]
fn it_offers_safety_pages_decks_keys_scenes_and_sounds() {
    let all = palette::everything(&view(true, false));
    let said = labels(&all);
    assert_eq!(said[0], "Panic: hide the stream", "Panic first, always");
    for words in [
        "Undo",
        "Go live",
        "Go to Settings",
        "Go to Streaming",
        "Go to Chapters",
        "Use deck: Meetings",
        "Clip",
        "Mute",
        "Show scene: BRB",
        "Play sound: Airhorn",
    ] {
        assert!(said.contains(&words), "{words} missing from {said:?}");
    }
    assert!(
        !said.contains(&"Use deck: Streaming"),
        "not the deck in use"
    );
    assert!(
        !said.contains(&"Show scene: Gaming"),
        "not the scene on air"
    );
    assert!(!said.contains(&"Unmute"), "a two-way key shows once");
}

#[test]
fn nothing_obs_is_offered_while_obs_is_closed_or_live() {
    let closed = palette::everything(&view(false, false));
    assert!(!labels(&closed)
        .iter()
        .any(|l| *l == "Go live" || l.starts_with("Show scene")));
    let live = palette::everything(&view(true, true));
    assert!(!labels(&live).contains(&"Go live"));
}

#[test]
fn typing_narrows_by_every_word_in_any_order() {
    let v = view(true, false);
    assert_eq!(
        labels(&palette::find(&v, "brb scene", &[])),
        ["Show scene: BRB"]
    );
    assert_eq!(
        labels(&palette::find(&v, "AIR", &[])),
        ["Play sound: Airhorn"]
    );
    assert_eq!(palette::find(&v, "airhorn", &[])[0].id, "sound:s1");
    assert!(palette::find(&v, "zzz", &[]).is_empty());
    assert_eq!(palette::find(&v, "", &[]).len(), SHOWN);
}

#[test]
fn routines_can_be_run_from_the_palette() {
    use deck_core::routines::{Routine, When};
    let mut shown = view(true, false);
    let mut settings = (*shown.settings).clone();
    settings.routines = vec![Routine {
        id: "r1".into(),
        name: "Start the show".into(),
        on: true,
        when: When::KeyOnly,
        steps: vec![Action::new("replay.save", &[])],
        waits_while_live: false,
    }];
    shown.settings = Arc::new(settings);
    let found = palette::find(&shown, "routine start", &[]);
    assert_eq!(found[0].label, "Run routine: Start the show");
    assert_eq!(found[0].id, "routine:r1");
    assert!(labels(&palette::everything(&shown)).contains(&"Go to Routines"));
}

#[test]
fn nothing_typed_shows_panic_then_the_last_picks() {
    let v = view(true, false);
    let mut recent = Vec::new();
    for id in ["sound:s1", "panic", "scene:BRB", "sound:s1", "key:gone"] {
        palette::remember(&mut recent, id);
    }
    assert_eq!(recent, ["key:gone", "sound:s1", "scene:BRB", "panic"]);
    let shown = palette::find(&v, "", &recent);
    assert_eq!(shown[0].id, "panic", "Panic always opens the list");
    let recents: Vec<&str> = shown
        .iter()
        .filter(|item| item.kind == "Recent")
        .map(|item| item.id.as_str())
        .collect();
    assert_eq!(
        recents,
        ["sound:s1", "scene:BRB"],
        "a deleted key drops out"
    );
    assert_eq!(shown.len(), SHOWN);
    assert_eq!(
        shown.iter().filter(|item| item.id == "sound:s1").count(),
        1,
        "listed once"
    );
    assert!(
        palette::find(&v, "airhorn", &recent)
            .iter()
            .all(|item| item.kind != "Recent"),
        "typing searches everything as usual"
    );
}

#[test]
fn snippets_apps_and_work_keys_are_named_by_kind() {
    let mut base = view(false, false);
    let keys = vec![
        Key::new(
            "Sign-off",
            Action::new("text", &[("text", "Thanks, {day}")]),
        ),
        Key::new("Zoom", Action::new("app", &[("path", "zoom.exe")])),
        Key::new("Copy", Action::new("work.copy", &[])),
        Key::new("Call mute", Action::new("meet.mute", &[])),
        Key::new("Every mic", Action::new("mic.all.toggle", &[])),
    ];
    base.settings = Arc::new(Settings {
        profiles: vec![Profile::new("Work", vec![Page::new("Desk", keys)])],
        ..Settings::default()
    });
    let all = palette::everything(&base);
    let kind = |label: &str| all.iter().find(|i| i.label == label).map(|i| i.kind);
    assert_eq!(kind("Copy snippet: Sign-off"), Some("Snippet"));
    assert!(
        all.iter().any(|i| i.id.starts_with("snippet:")),
        "a snippet is copied, not pressed"
    );
    assert_eq!(kind("Open app: Zoom"), Some("App"));
    assert_eq!(kind("Copy"), Some("Work"));
    assert_eq!(kind("Call mute"), Some("Work"));
    assert_eq!(kind("Every mic"), Some("Work"));
    let found = palette::find(&base, "snippet", &[]);
    assert_eq!(labels(&found), vec!["Copy snippet: Sign-off"]);
}

#[test]
fn a_module_switched_off_leaves_the_results_and_marks_its_keys() {
    let mut shown = view(true, false);
    let settings = Arc::make_mut(&mut shown.settings);
    settings.modules_off = vec!["streaming".into(), "sounds".into()];
    let all = palette::everything(&shown);
    let said = labels(&all);
    for gone in [
        "Go live",
        "Clip",
        "Show scene: BRB",
        "Play sound: Airhorn",
        "Go to Sounds",
        "Go to Streaming",
        "Go to Chapters",
    ] {
        assert!(!said.contains(&gone), "{gone} should be hidden");
    }
    assert_eq!(said[0], "Panic: hide the stream", "Safety never hides");
    let keys = shown.settings.profile().pages[0].keys.clone();
    let tiles = deck_app::words::tiles(&keys, &shown);
    assert_eq!(tiles[0].state, "Module off");
    assert!(tiles[0].words);
    assert_eq!(
        deck_app::words::module_off(&keys[0], &shown.settings),
        Some("Streaming")
    );
}

/// Beta.10's hand test: a setting was one of 17 pages away. Ctrl+K finds each by its own
/// name and by what people call it, and says which page and row to open.
#[test]
fn settings_are_found_by_name_and_by_what_people_call_them() {
    let v = view(true, false);
    for (typed, name) in [
        ("text size", "Text size"),
        ("font", "Text size"),
        ("autostart", "Start with Windows"),
        ("websocket password", "OBS's password"),
        ("countdown", "Count down first"),
        ("dark", "Look"),
    ] {
        let found = palette::find(&v, typed, &[]);
        assert!(
            found.iter().any(|i| i.label == name && i.kind == "Setting"),
            "{typed} didn't find {name}: {:?}",
            labels(&found)
        );
    }
    let found = &palette::find(&v, "text size", &[])[0];
    assert_eq!(palette::setting_of(&found.id), Some((1, "Text size")));
    assert_eq!(palette::setting_of("panic"), None);
    // A setting its page hides isn't offered
    let mut off = view(true, false);
    Arc::make_mut(&mut off.settings).mic_guard.on = false;
    assert!(!labels(&palette::everything(&off)).contains(&"Mic to watch"));
}

/// Each setting is a row or a section of settings.slint, under the category the list says.
#[test]
fn every_setting_is_where_the_list_says() {
    let page = include_str!("../ui/settings.slint");
    for setting in palette::SETTINGS {
        let shown = format!("shown: root.category == {}", setting.category);
        let there = page.split("shown: root.category == ").skip(1).any(|part| {
            let number: String = part.chars().take_while(char::is_ascii_digit).collect();
            number == setting.category.to_string()
                && (part.contains(&format!("label: \"{}\"", setting.name))
                    || part.contains(&format!("title: \"{}\"", setting.name)))
        });
        assert!(there, "{} isn't under {shown}", setting.name);
    }
}
