//! The deck editor's working copy: every change, and the check before saving, without
//! a window.

use deck_app::editor::{ask_for, library, over, readable, Editor};
use deck_core::actions::action_type;
use deck_core::deck::{Action, Body, Key, Page, Pin, Profile, Settings};

fn deck() -> Settings {
    let keys = vec![
        Key::new("Gameplay", Action::new("scene", &[("name", "Gameplay")])),
        Key::new("Mic", Action::new("mute.toggle", &[("source", "Mic/Aux")])),
        Key::new("Clip", Action::new("replay.save", &[])),
    ];
    Settings {
        profiles: vec![
            Profile::new("Streaming", vec![Page::new("Main", keys)]),
            Profile::new("Meetings", vec![Page::new("Calls", Vec::new())]),
        ],
        ..Settings::default()
    }
}

fn labels(editor: &Editor) -> Vec<String> {
    editor.page().keys.iter().map(|k| k.label.clone()).collect()
}

#[test]
fn it_opens_on_the_deck_in_use_and_changes_nothing_until_asked() {
    let mut settings = deck();
    settings.active = 1;
    let editor = Editor::new(settings.clone());
    assert_eq!(editor.profile().name, "Meetings");
    assert!(!editor.changed());
    assert_eq!(editor.check().unwrap().to_json(), settings.to_json());
}

#[test]
fn a_new_key_does_what_was_picked_and_is_named_after_it() {
    let mut editor = Editor::new(deck());
    editor.add_key("record.toggle").unwrap();
    assert!(editor.changed());
    let key = editor.selected().unwrap();
    assert_eq!(key.label, "Recording");
    assert_eq!(key.steps()[0].id, "record.toggle");
    assert_eq!(editor.key, Some(3));
    assert!(editor.add_key("nonsense").is_err());
    assert!(editor
        .add_key("wait")
        .unwrap_err()
        .contains("only be one of several steps"));
}

#[test]
fn a_key_is_named_coloured_moved_and_removed() {
    let mut editor = Editor::new(deck());
    editor.select(Some(1));
    editor.set_label("  Desk   mic ").unwrap();
    assert_eq!(editor.selected().unwrap().label, "Desk mic");
    assert!(editor.set_label("   ").unwrap_err().contains("name"));
    // Too long: its first 40 letters, never the old name back (beta.10's hand test)
    editor.set_label(&"x".repeat(41)).unwrap();
    assert_eq!(editor.selected().unwrap().label, "x".repeat(40));
    editor.set_label("Desk mic").unwrap();
    editor.set_color("teal").unwrap();
    assert_eq!(editor.selected().unwrap().color, "teal");
    assert!(
        editor.set_color("red").is_err(),
        "red and green are for states only"
    );
    editor.set_color("").unwrap();
    editor.move_key(-1);
    assert_eq!(labels(&editor), ["Desk mic", "Gameplay", "Clip"]);
    assert_eq!(editor.key, Some(0));
    editor.move_key(-1); // already first: nothing moves
    assert_eq!(editor.key, Some(0));
    editor.remove_key().unwrap();
    assert_eq!(labels(&editor), ["Gameplay", "Clip"]);
    assert_eq!(editor.key, None);
    assert!(editor.remove_key().is_err());
}

#[test]
fn a_key_takes_a_built_in_icon_or_its_actions_own() {
    let mut editor = Editor::new(deck());
    editor.select(Some(1));
    editor.set_icon("headphones").unwrap();
    assert_eq!(editor.selected().unwrap().icon, "headphones");
    assert!(editor.changed());
    assert!(
        editor.set_icon("<svg>").is_err(),
        "only the built-in icons, never a drawing of the user's"
    );
    assert_eq!(editor.selected().unwrap().icon, "headphones");
    editor.set_icon("").unwrap();
    assert_eq!(editor.selected().unwrap().icon, "");
    editor.select(None);
    assert!(editor.set_icon("mic").is_err(), "no key picked");
}

#[test]
fn a_key_takes_turns_between_jobs_made_tap_by_tap() {
    let mut editor = Editor::new(deck());
    editor.select(Some(0));
    // Only the next tap can be added: tap 4 waits for tap 3
    editor.pick_slot(Some("turn_3"));
    assert_eq!(editor.slot, None);
    editor.pick_slot(Some("turn_2"));
    assert_eq!(editor.slot, Some("turn_2"));
    assert!(editor.doing().is_none(), "nothing on tap 2 yet");
    editor.set_action("scene").unwrap();
    editor.set_field("name", "Just Chatting").unwrap();
    editor.set_label("Chatting").unwrap();
    editor.set_icon("chat").unwrap();
    editor.pick_slot(Some("turn_3"));
    editor.set_action("scene").unwrap();
    editor.set_field("name", "BRB").unwrap();
    let key = editor.selected().unwrap().clone();
    assert_eq!(key.ways(), 3);
    assert_eq!(key.label, "Gameplay", "a later tap's name is its own");
    assert_eq!(key.turns[0].label, "Chatting");
    assert_eq!(key.turns[0].icon, "chat");
    assert_eq!(key.turns[1].steps()[0].field("name"), Some("BRB"));
    // Changing tap 1 keeps the others
    editor.pick_slot(None);
    editor.set_action("scene").unwrap();
    editor.set_field("name", "Starting soon").unwrap();
    assert_eq!(editor.selected().unwrap().ways(), 3);
    // Nothing held, and no key-of-its-own job, takes turns
    editor.pick_slot(Some("turn_4"));
    assert!(editor.set_action("stream.stop").is_err());
    assert!(editor.set_action("counter").is_err());
    assert!(editor.set_action("volume.slider").is_err());
    editor.pick_slot(None);
    assert!(
        editor.set_action("stream.stop").is_err(),
        "tap 1 can't be held either"
    );
    // Removing tap 2 moves tap 3 up
    editor.pick_slot(Some("turn_2"));
    editor.clear_slot().unwrap();
    assert_eq!(editor.slot, None);
    let key = editor.selected().unwrap();
    assert_eq!(key.ways(), 2);
    assert_eq!(key.turns[0].steps()[0].field("name"), Some("BRB"));
    // Saved and read back the same
    let saved = editor.check().unwrap();
    assert_eq!(saved.profiles[0].pages[0].keys[0].turns.len(), 1);
}

#[test]
fn a_key_takes_a_shortcut_on_the_pc_written_one_way() {
    let mut editor = Editor::new(deck());
    editor.select(Some(0));
    editor.set_shortcut("ctrl + alt + 1").unwrap();
    assert_eq!(editor.selected().unwrap().shortcut, "Ctrl+Alt+1");
    // Half typed, it stays as typed and the save says what's wrong
    editor.select(Some(1));
    editor.set_shortcut("Ctrl+").unwrap();
    assert_eq!(editor.selected().unwrap().shortcut, "Ctrl+");
    let wrong = editor.check().unwrap_err();
    assert!(
        wrong[0].starts_with("Mic: Write a shortcut like Ctrl+Alt+1"),
        "{wrong:?}"
    );
    // One shortcut runs one key, and never one of the app's own
    editor.set_shortcut("Ctrl+Alt+1").unwrap();
    let wrong = editor.check().unwrap_err().join("\n");
    assert!(
        wrong.contains("Mic: Ctrl+Alt+1 runs Gameplay already"),
        "{wrong}"
    );
    editor.set_shortcut("Ctrl+Alt+P").unwrap();
    let wrong = editor.check().unwrap_err().join("\n");
    assert!(
        wrong.contains("Mic: Ctrl+Alt+P runs Panic already"),
        "{wrong}"
    );
    editor.set_shortcut("F13").unwrap();
    let saved = editor.check().unwrap();
    assert_eq!(saved.profiles[0].pages[0].keys[1].shortcut, "F13");
    // Copied, a key leaves its shortcut behind
    assert_eq!(
        saved.profiles[0].pages[0].keys[1].with_new_ids().shortcut,
        ""
    );
}

#[test]
fn a_key_does_something_else_on_a_long_press_or_two_taps() {
    let mut editor = Editor::new(deck());
    editor.select(Some(0));
    editor.pick_slot(Some("long_press"));
    assert!(editor.doing().is_none(), "nothing on a long press yet");
    assert!(
        editor.set_field("name", "BRB").is_err(),
        "pick what it does first"
    );
    editor.set_action("scene").unwrap();
    editor.set_field("name", "BRB").unwrap();
    editor.pick_slot(Some("double_tap"));
    editor.set_action("replay.save").unwrap();
    assert!(
        editor.set_action("stream.stop").is_err(),
        "something you hold never becomes two taps"
    );
    editor.pick_slot(None);
    let key = editor.selected().unwrap().clone();
    assert_eq!(
        key.steps()[0].field("name"),
        Some("Gameplay"),
        "the tap is untouched"
    );
    assert_eq!(
        key.slot("long_press").unwrap().steps()[0].field("name"),
        Some("BRB")
    );
    assert_eq!(key.slot("double_tap").unwrap().steps()[0].id, "replay.save");

    // A tap that must be held leaves no room for a long press
    assert!(editor.set_action("stream.stop").is_err());
    editor.pick_slot(Some("long_press"));
    editor.clear_slot().unwrap();
    editor.pick_slot(None);
    editor.set_action("stream.stop").unwrap();
    assert!(!editor.can_long_press());
    editor.pick_slot(Some("long_press"));
    assert!(editor.set_action("scene").is_err());

    // On the bar the key does one thing
    editor.pick_slot(None);
    editor.set_action("scene").unwrap();
    editor.pin().unwrap();
    let bar = editor.bar();
    let pinned = &bar[0];
    assert!(pinned.long_press.is_none() && pinned.double_tap.is_none());
}

#[test]
fn a_key_does_something_else_on_shift_but_nothing_you_hold() {
    let mut editor = Editor::new(deck());
    editor.select(Some(0));
    editor.pick_slot(Some("shift"));
    assert!(editor.doing().is_none());
    assert!(
        editor.set_action("stream.stop").is_err(),
        "nothing you hold goes on Shift"
    );
    editor.set_action("scene").unwrap();
    editor.set_field("name", "BRB").unwrap();
    editor.pick_slot(None);
    let key = editor.selected().unwrap().clone();
    assert_eq!(key.steps()[0].field("name"), Some("Gameplay"));
    assert_eq!(
        key.slot("shift").unwrap().steps()[0].field("name"),
        Some("BRB")
    );
    editor.pick_slot(Some("shift"));
    editor.clear_slot().unwrap();
    assert!(editor.selected().unwrap().shift.is_none());
}

#[test]
fn a_program_picked_names_a_key_still_named_after_its_action() {
    let mut editor = Editor::new(deck());
    editor.add_key("app").unwrap();
    assert_eq!(editor.selected().unwrap().label, "Open an app");
    assert_eq!(editor.shown_action(), Some("app"));
    editor
        .set_path("path", r"C:\Program Files\Spotify\Spotify.exe")
        .unwrap();
    let key = editor.selected().unwrap();
    assert_eq!(key.label, "Spotify");
    assert_eq!(
        key.steps()[0].field("path"),
        Some(r"C:\Program Files\Spotify\Spotify.exe")
    );
    // A name the person chose stays
    editor.set_label("Music").unwrap();
    editor.set_path("path", r"C:\Apps\Other.exe").unwrap();
    assert_eq!(editor.selected().unwrap().label, "Music");
}

#[test]
fn a_new_action_keeps_the_fields_it_shares_and_drops_the_rest() {
    let mut editor = Editor::new(deck());
    editor.select(Some(1)); // Mic: mute.toggle on Mic/Aux
    editor.set_action("mute").unwrap();
    assert_eq!(
        editor.selected().unwrap().steps()[0],
        Action::new("mute", &[("source", "Mic/Aux")])
    );
    editor.set_action("record.toggle").unwrap();
    assert_eq!(
        editor.selected().unwrap().steps()[0],
        Action::new("record.toggle", &[])
    );
}

#[test]
fn fields_are_filled_in_and_cleared() {
    let mut editor = Editor::new(deck());
    editor.add_key("scene").unwrap();
    let problems = editor.check().unwrap_err();
    assert!(
        problems
            .iter()
            .any(|p| p.starts_with("Streaming › Main › Switch scene:")),
        "{problems:?}"
    );
    editor.set_field("name", " Just Chatting ").unwrap();
    editor.set_field("transition", "cut").unwrap();
    assert_eq!(
        editor.selected().unwrap().steps()[0],
        Action::new("scene", &[("name", "Just Chatting"), ("transition", "cut")])
    );
    editor.set_field("transition", "").unwrap();
    assert_eq!(
        editor.selected().unwrap().steps()[0],
        Action::new("scene", &[("name", "Just Chatting")])
    );
    assert!(editor.set_field("colour", "x").is_err());
    assert!(editor.check().is_ok());
}

#[test]
fn a_renamed_scene_drops_obs_old_id_for_it() {
    let mut settings = deck();
    settings.profiles[0].pages[0].keys[0].body = Body::Steps(vec![Action::new(
        "scene",
        &[("name", "Gameplay"), ("uuid", "abc-123")],
    )]);
    let mut editor = Editor::new(settings);
    editor.select(Some(0));
    editor.set_field("name", "BRB").unwrap();
    assert_eq!(
        editor.selected().unwrap().steps()[0],
        Action::new("scene", &[("name", "BRB")])
    );
}

#[test]
fn pages_are_added_renamed_and_removed_but_never_the_last() {
    let mut editor = Editor::new(deck());
    editor.add_page().unwrap();
    assert_eq!(editor.page().name, "Page 2");
    assert_eq!(editor.page, 1);
    editor.rename_page("Sounds").unwrap();
    editor.add_page().unwrap();
    assert_eq!(editor.page().name, "Page 3");
    editor.remove_page().unwrap();
    editor.remove_page().unwrap();
    assert_eq!(editor.page().name, "Main");
    assert!(editor
        .remove_page()
        .unwrap_err()
        .contains("at least one page"));
}

#[test]
fn decks_are_added_renamed_and_removed_with_their_names_used_once() {
    let mut editor = Editor::new(deck());
    editor.add_deck().unwrap();
    assert_eq!(editor.profile().name, "New deck");
    assert!(editor
        .rename_deck("streaming")
        .unwrap_err()
        .contains("already"));
    editor.rename_deck("Editing").unwrap();
    editor.open_deck(0);
    editor.remove_deck().unwrap();
    let names: Vec<&str> = editor
        .settings()
        .profiles
        .iter()
        .map(|p| p.name.as_str())
        .collect();
    assert_eq!(names, ["Meetings", "Editing"]);
    editor.remove_deck().unwrap();
    assert!(editor
        .remove_deck()
        .unwrap_err()
        .contains("at least one deck"));
}

#[test]
fn the_pc_editor_can_make_laptop_keys_a_phone_never_can() {
    let mut editor = Editor::new(deck());
    editor.add_key("hotkey").unwrap();
    editor.set_field("keys", "ctrl+shift+m").unwrap();
    let saved = editor.check().unwrap();
    assert!(saved.profiles[0].pages[0].keys[3].steps()[0].laptop_only());
}

#[test]
fn the_library_finds_actions_by_words_and_group() {
    let all = library("", "");
    assert!(all.len() > 100);
    assert!(
        all.iter().all(|kind| !kind.step_only),
        "Wait is never a whole key"
    );
    let scenes: Vec<&str> = library("scene", "obs").iter().map(|k| k.id).collect();
    assert!(scenes.contains(&"scene"), "{scenes:?}");
    assert!(library("zoom", "").iter().any(|kind| kind.app == "Zoom"));
    assert!(library("xyzzy", "").is_empty());
}

#[test]
fn problems_read_as_places_not_paths() {
    let settings = deck();
    assert_eq!(
        readable(
            "profiles[0].pages[0].keys[1].action.source: must be text.",
            &settings
        ),
        "Streaming › Main › Mic: source must be text."
    );
    assert_eq!(
        readable("profiles: there must be at least one profile.", &settings),
        "there must be at least one profile."
    );
}

#[test]
fn an_empty_box_is_asked_for_by_the_name_the_editor_shows() {
    let settings = deck();
    let at = "profiles[0].pages[0].keys[1].action";
    assert_eq!(
        readable(&format!("{at}: 'wait' needs 'seconds'."), &settings),
        "Streaming › Main › Mic: type how many seconds to wait."
    );
    assert_eq!(
        readable(&format!("{at}: 'scene' needs 'name'."), &settings),
        "Streaming › Main › Mic: fill in Scene for Switch scene."
    );
    // Under the box itself, when it has to be filled in
    assert_eq!(ask_for("wait", "seconds"), "Type how many seconds to wait.");
    assert_eq!(ask_for("scene", "name"), "Fill in Scene.");
    assert_eq!(ask_for("scene", "transition"), "");
}

#[test]
fn every_action_has_its_icon_in_the_set() {
    use deck_app::icons::{icon, ICONS};
    use deck_core::actions::{ACTIONS, OLD_ACTIONS};
    for kind in ACTIONS.iter().chain(OLD_ACTIONS) {
        assert!(
            ICONS.iter().any(|(name, _)| *name == kind.icon),
            "{} has no icon {}",
            kind.id,
            kind.icon
        );
    }
    assert_eq!(
        icon("nonsense"),
        icon("app"),
        "an unknown icon is the plain one"
    );
    assert!(icon("folder").starts_with('M'));
}

/// The keys for one call app left the list on 28 December 2026. A deck that has them opens,
/// changes and saves as before; only picking a new one is gone.
#[test]
fn a_deck_with_the_old_call_keys_is_edited_and_saved_as_before() {
    let old: Vec<Key> = deck_core::actions::OLD_ACTIONS
        .iter()
        .map(|kind| Key::new(kind.label, Action::new(kind.id, &[])))
        .collect();
    let mut macro_key = Key::new("Quiet", Action::new("zoom.mute", &[]));
    macro_key.body = Body::Steps(vec![
        Action::new("zoom.mute", &[]),
        Action::new("zoom.camera", &[]),
    ]);
    let mut keys = old.clone();
    keys.push(macro_key);
    let mut editor = Editor::new(Settings {
        profiles: vec![Profile::new("Calls", vec![Page::new("Old", keys)])],
        ..Settings::default()
    });
    editor.select(Some(1));
    editor.set_label("My camera").unwrap();
    editor.select(Some(old.len()));
    editor.add_step("wait").unwrap();
    editor.set_field("seconds", "1").unwrap();
    let saved = editor.check().expect("a deck the app reads");
    let again = deck_core::deck::parse(&saved.to_json()).unwrap().settings;
    let keys = &again.profiles[0].pages[0].keys;
    for (key, kind) in keys.iter().zip(deck_core::actions::OLD_ACTIONS) {
        assert_eq!(key.steps()[0].id, kind.id);
        assert_eq!(deck_app::words::key_does(key), kind.label);
    }
    assert_eq!(keys[1].label, "My camera");
    let steps: Vec<&str> = keys[old.len()]
        .steps()
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    assert_eq!(steps, ["zoom.mute", "zoom.camera", "wait"]);
}

#[test]
fn a_deck_can_come_up_by_itself() {
    let mut editor = Editor::new(deck());
    editor.set_apps("Zoom, ms-teams.exe, zoom.exe").unwrap();
    assert_eq!(editor.profile().apps, ["zoom.exe", "ms-teams.exe"]);
    assert!(editor.set_apps("C:\\apps\\zoom.exe").is_err());
    editor.set_on_live(true);
    assert!(editor.profile().on_live);
    editor
        .set_hours("Mon tue, Friday", "9:00", "17:30")
        .unwrap();
    let hours = editor.profile().hours.clone().unwrap();
    assert_eq!(
        (hours.days, hours.start.as_str(), hours.end.as_str()),
        (vec![0, 1, 4], "09:00", "17:30")
    );
    assert!(editor.set_hours("Mon", "9", "17:00").is_err());
    assert!(editor.set_hours("Someday", "09:00", "17:00").is_err());
    editor.set_hours("", "", "").unwrap();
    assert!(editor.profile().hours.is_none());
    editor.check().expect("a deck the app reads");
}

#[test]
fn a_key_runs_steps_in_order_and_each_step_has_its_own_fields() {
    let mut editor = Editor::new(deck());
    editor.select(Some(0));
    editor.add_step("wait").unwrap();
    editor.set_field("seconds", "1").unwrap();
    editor.add_step("record.toggle").unwrap();
    let ids: Vec<&str> = editor
        .selected()
        .unwrap()
        .steps()
        .iter()
        .map(|a| a.id.as_str())
        .collect();
    assert_eq!(ids, ["scene", "wait", "record.toggle"]);
    assert_eq!(editor.step, 2);

    // The step shown moves, is changed or goes; the others stay
    editor.move_step(-1).unwrap();
    assert_eq!(editor.step, 1);
    editor.select_step(0);
    editor.set_field("name", "Chatting").unwrap();
    editor.select_step(2);
    editor.set_action("stream.start").unwrap();
    let key = editor.selected().unwrap();
    assert_eq!(
        key.steps()[0].fields,
        [("name".to_string(), "Chatting".to_string())]
    );
    assert_eq!(key.steps()[2].id, "stream.start");
    editor.remove_step().unwrap();
    editor.remove_step().unwrap();
    assert!(editor.remove_step().unwrap_err().contains("needs one step"));
    assert!(editor.check().is_ok());
}

#[test]
fn a_key_becomes_a_folder_whose_own_pages_and_keys_are_edited_inside() {
    let mut editor = Editor::new(deck());
    editor.select(Some(2));
    editor.make_folder().unwrap();
    assert!(editor.selected().unwrap().is_folder());
    assert!(editor.add_step("wait").is_err());
    editor.open_folder().unwrap();
    assert_eq!(editor.folder_name(), Some("Clip"));
    assert_eq!(editor.pages().len(), 1);
    editor.add_key("replay.save").unwrap();
    editor.add_page().unwrap();
    editor.add_key("record.toggle").unwrap();
    assert!(editor
        .make_folder()
        .unwrap_err()
        .contains("can't hold another folder"));
    editor.close_folder();
    assert_eq!(editor.key, Some(2));
    assert_eq!(labels(&editor), ["Gameplay", "Mic", "Clip"]);
    let Body::Folder(pages) = &editor.selected().unwrap().body else {
        panic!("still a folder");
    };
    assert_eq!(pages.len(), 2);
    assert!(editor.check().is_ok());
}

#[test]
fn find_a_key_looks_in_every_deck_page_and_folder() {
    let mut editor = Editor::new(deck());
    editor.select(Some(2));
    editor.make_folder().unwrap();
    editor.open_folder().unwrap();
    editor.add_key("record.toggle").unwrap();
    editor.close_folder();
    let found = deck_app::editor::find(editor.settings(), "record");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].words, "Streaming › Main › Clip › Recording");
    let found = deck_app::editor::find(editor.settings(), "gameplay");
    assert_eq!(found[0].words, "Streaming › Main › Gameplay");
    assert!(deck_app::editor::find(editor.settings(), " ").is_empty());

    let mut other = Editor::new(editor.settings().clone());
    other.open_deck(1);
    let spot = deck_app::editor::find(editor.settings(), "record")[0].clone();
    other.go_to(&spot);
    assert_eq!(other.folder_name(), Some("Clip"));
    assert_eq!(other.selected().unwrap().label, "Recording");
}

#[test]
fn keys_pin_to_the_phones_bar_as_links_two_at_most() {
    let mut editor = Editor::new(deck());
    assert_eq!(editor.pin().unwrap_err(), "Pick a key first");
    editor.select(Some(2));
    editor.pin().unwrap();
    editor.select(Some(0));
    editor.pin().unwrap();
    let names: Vec<String> = editor.bar().iter().map(|k| k.label.clone()).collect();
    assert_eq!(names, ["Clip", "Gameplay"]);
    assert!(editor.changed());
    editor.select(Some(1));
    assert!(editor.pin().unwrap_err().contains("Unpin one first"));
    // A link (plan 6.61): the key's own id, and changing the key changes the pin
    assert_eq!(editor.bar()[0].id, editor.page().keys[2].id);
    editor.select(Some(2));
    editor.set_label("Clip it").unwrap();
    assert_eq!(editor.bar()[0].label, "Clip it");
    let saved = editor.check().unwrap();
    assert_eq!(saved.profiles[0].bar.len(), 2);
    assert_eq!(
        saved.profiles[0].bar[0],
        Pin::Link(editor.page().keys[2].id.clone())
    );
    assert!(editor
        .link(&editor.page().keys[0].id.clone())
        .unwrap_err()
        .contains("already"));
    editor.unpin(0).unwrap();
    assert_eq!(editor.bar().len(), 1);
    assert!(editor.unpin(5).is_err());
}

#[test]
fn a_folder_never_goes_on_the_bar() {
    let mut editor = Editor::new(deck());
    editor.select(Some(0));
    editor.make_folder().unwrap();
    editor.select(Some(0));
    assert!(editor.pin().unwrap_err().contains("folder"));
}

#[test]
fn a_key_you_hold_never_goes_on_the_bar() {
    let mut editor = Editor::new(deck());
    editor.add_key("stream.stop").unwrap();
    assert!(editor.pin().unwrap_err().contains("hold"));
    assert!(editor.bar().is_empty());
}

// App keys (module 75)

#[test]
fn an_app_from_the_list_is_named_and_knows_its_program() {
    let mut editor = Editor::new(deck());
    editor.add_key("app").unwrap();
    let link = r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Skyline Racer.lnk";
    editor.set_app(link, Some("racer.exe")).unwrap();
    let key = editor.selected().unwrap();
    assert_eq!(key.label, "Skyline Racer");
    assert_eq!(
        key.steps()[0],
        Action::new("app", &[("path", link), ("program", "racer.exe")])
    );
    // A program file is its own program; a typed path forgets the old one
    editor.set_app(r"C:\Apps\Spotify.exe", None).unwrap();
    assert_eq!(
        editor.selected().unwrap().steps()[0].field("program"),
        Some("spotify.exe")
    );
    editor.set_field("path", r"C:\Apps\Other.lnk").unwrap();
    assert_eq!(editor.selected().unwrap().steps()[0].field("program"), None);
}

#[test]
fn an_app_key_keeps_its_mode_as_an_id_and_says_what_it_needs() {
    let mut editor = Editor::new(deck());
    editor.add_key("app").unwrap();
    editor.set_field("path", r"C:\Games\Racer.lnk").unwrap();
    editor.set_field("mode", "Bring it to the front").unwrap();
    assert_eq!(
        editor.selected().unwrap().steps()[0].field("mode"),
        Some("front")
    );
    let problems = editor.check().unwrap_err();
    assert!(
        problems.iter().any(|p| p.contains("Pick the app again")),
        "no program, no guess: {problems:?}"
    );
    editor
        .set_app(r"C:\Games\Racer.lnk", Some("racer.exe"))
        .unwrap();
    editor
        .set_field("mode", "Open it, then switch scene")
        .unwrap();
    let problems = editor.check().unwrap_err();
    assert!(
        problems.iter().any(|p| p.contains("scene to put on air")),
        "{problems:?}"
    );
    editor.set_field("scene", "Gameplay").unwrap();
    assert!(editor.check().is_ok());
    // Keys made before there were modes just open
    editor.set_field("mode", "").unwrap();
    editor.set_field("scene", "").unwrap();
    assert!(editor.check().is_ok());
}

#[test]
fn a_key_takes_its_programs_icon_unless_it_has_its_own() {
    let mut editor = Editor::new(deck());
    editor.add_key("app").unwrap();
    editor.set_app(r"C:\Apps\Spotify.exe", None).unwrap();
    editor
        .use_program_icon(Some("picture:0123456789abcdef"))
        .unwrap();
    assert_eq!(editor.selected().unwrap().icon, "picture:0123456789abcdef");
    // Another app replaces the program's icon, but never one the person chose
    editor
        .use_program_icon(Some("picture:fedcba9876543210"))
        .unwrap();
    assert_eq!(editor.selected().unwrap().icon, "picture:fedcba9876543210");
    editor.set_icon("mic").unwrap();
    editor
        .use_program_icon(Some("picture:0123456789abcdef"))
        .unwrap();
    assert_eq!(editor.selected().unwrap().icon, "mic");
    assert!(editor.set_icon("picture:../../x").is_err());
    assert!(editor.check().is_ok());
}

#[test]
fn tabs_move_with_the_arrows_and_the_open_page_follows_its_keys() {
    let mut editor = Editor::new(deck());
    editor.add_page().unwrap();
    editor.open_page(0);
    // Main, Page 2, Sounds, Chat: Main moves right, past Page 2
    editor.move_tab(0, 1).unwrap();
    assert_eq!(editor.profile().pages[1].name, "Main");
    assert_eq!(editor.page().name, "Main");
    // Chat moves to the front
    for at in (1..=3).rev() {
        editor.move_tab(at, -1).unwrap();
    }
    assert_eq!(editor.profile().tab_order[0], "chat");
    assert!(editor.move_tab(0, -1).is_err());
    editor.toggle_tab("sounds").unwrap();
    let saved = editor.check().unwrap();
    assert_eq!(saved.profiles[0].hide_tabs, vec!["sounds".to_string()]);
    assert_eq!(saved.profiles[0].tab_order[0], "chat");
}

#[test]
fn decks_and_pages_wear_a_tab_icon_from_the_list_only() {
    let mut editor = Editor::new(deck());
    editor.set_page_icon("mic").unwrap();
    assert_eq!(editor.page().icon, "mic");
    editor.set_deck_icon("gamepad").unwrap();
    assert!(editor.set_page_icon("nope").is_err());
    assert!(editor.set_deck_icon("<b>").is_err());
    editor.set_page_icon("").unwrap();
    assert_eq!(editor.page().icon, "");
    // Kept in the file and read back
    let text = editor.settings().to_json();
    let back = deck_core::deck::parse(&text).unwrap().settings;
    assert_eq!(back.profiles[0].icon, "gamepad");
}

#[test]
fn a_vertical_scene_key_is_named_v_and_its_scene() {
    let mut editor = Editor::new(deck());
    editor.add_key("vertical.scene").unwrap();
    editor.set_field("name", "Just chatting").unwrap();
    assert_eq!(editor.selected().unwrap().label, "V: Just chatting");
    editor.set_field("name", "Gameplay").unwrap();
    assert_eq!(editor.selected().unwrap().label, "V: Gameplay");
    // A name of your own stays
    editor.set_label("Tall cam").unwrap();
    editor.set_field("name", "BRB").unwrap();
    assert_eq!(editor.selected().unwrap().label, "Tall cam");
}

// The key panel's Cancel and Save (plan 6.63)

#[test]
fn cancel_puts_the_key_back_as_it_was() {
    let start = deck();
    let mut editor = Editor::new(start.clone());
    editor.select(Some(1));
    editor.set_label("Desk mic").unwrap();
    editor.set_color("teal").unwrap();
    editor.move_key(-1);
    assert!(editor.changed());
    assert!(editor.revert_key());
    assert_eq!(labels(&editor), ["Gameplay", "Mic", "Clip"]);
    assert_eq!(editor.selected().unwrap().color, "");
    assert_eq!(editor.key, Some(1));
    assert!(
        !editor.changed(),
        "nothing else was changed before the panel opened"
    );
    assert_eq!(editor.check().unwrap().to_json(), start.to_json());

    // Changes made before the panel opened on this key stay
    editor.select(Some(2));
    editor.set_label("Replay").unwrap();
    editor.select(Some(0));
    editor.set_label("Game").unwrap();
    assert!(editor.revert_key());
    assert_eq!(labels(&editor), ["Gameplay", "Mic", "Replay"]);
    assert!(editor.changed());

    // Picking the same key again keeps what Cancel goes back to
    editor.select(Some(0));
    editor.set_label("Game").unwrap();
    editor.select(Some(0));
    assert!(editor.revert_key());
    assert_eq!(labels(&editor)[0], "Gameplay");
    editor.select(None);
    assert!(
        !editor.revert_key(),
        "the panel is closed: nothing to put back"
    );
}

#[test]
fn cancel_takes_a_new_key_away() {
    let mut editor = Editor::new(deck());
    editor.add_key("record.toggle").unwrap();
    editor.set_label("Rec").unwrap();
    assert!(editor.revert_key());
    assert_eq!(labels(&editor), ["Gameplay", "Mic", "Clip"]);
    assert_eq!(editor.key, None);
    assert!(!editor.changed());
}

#[test]
fn save_from_the_panel_saves_the_whole_deck_and_stays_in_edit_deck() {
    let mut editor = Editor::new(deck());
    editor.open_deck(1);
    editor.open_deck(0);
    editor.select(Some(2));
    editor.set_label("Replay").unwrap();
    editor.select(Some(0));
    editor.set_label("Game").unwrap();
    let saved = editor.check().unwrap();
    let names: Vec<_> = saved.profiles[0].pages[0]
        .keys
        .iter()
        .map(|k| k.label.as_str())
        .collect();
    assert_eq!(
        names,
        ["Game", "Mic", "Replay"],
        "every change, not just this key"
    );
    let again = editor.reopen(saved.clone());
    assert_eq!(again.deck, 0);
    assert_eq!(again.page, 0);
    assert_eq!(again.key, None, "the panel closes");
    assert!(!again.changed());
    assert_eq!(again.check().unwrap().to_json(), saved.to_json());
}

#[test]
fn decks_move_left_and_right_and_the_one_in_use_follows() {
    let mut editor = Editor::new(deck());
    editor.move_deck(0, 1).unwrap();
    assert_eq!(editor.settings().profiles[0].name, "Meetings");
    assert_eq!(
        editor.settings().active,
        1,
        "Streaming is still the deck in use"
    );
    assert_eq!(editor.deck, 1, "the open deck follows");
    assert!(editor.move_deck(1, 1).is_err());
    assert!(editor.move_deck(0, -1).is_err());
    assert!(editor.changed());
}

#[test]
fn a_step_reads_as_its_action_and_what_it_is_set_to() {
    use deck_app::editor::step_summary;
    let scene = Action::new("scene", &[("name", "Gameplay")]);
    assert_eq!(step_summary(&scene), "Switch scene: Gameplay");
    assert_eq!(
        step_summary(&Action::new("replay.save", &[])),
        "Save a clip"
    );
}

#[test]
fn a_pin_to_a_removed_key_goes_with_it_and_says_so() {
    let mut editor = Editor::new(deck());
    editor.select(Some(2));
    editor.pin().unwrap();
    editor.remove_key().unwrap();
    assert!(editor.bar().is_empty());
    assert!(editor.take_note().unwrap().contains("off the bar too"));
    assert!(editor.check().unwrap().profiles[0].bar.is_empty());
}

#[test]
fn add_on_the_bar_offers_this_decks_keys_not_yet_pinned() {
    let mut editor = Editor::new(deck());
    let choices = editor.bar_choices();
    assert!(!choices.is_empty());
    let first = choices[0].clone();
    editor.link(&first.id).unwrap();
    assert!(!editor
        .bar_choices()
        .iter()
        .any(|choice| choice.id == first.id));
}

#[test]
fn each_page_can_have_its_own_bar_and_starts_from_the_decks() {
    let mut editor = Editor::new(deck());
    editor.select(Some(0));
    editor.pin().unwrap();
    editor.set_bar_per_page(true);
    assert!(!editor.page_has_own_bar());
    editor.select(Some(2));
    editor.pin().unwrap(); // this page now has its own: the deck's pin and this one
    assert!(editor.page_has_own_bar());
    assert_eq!(editor.bar().len(), 2);
    assert_eq!(editor.profile().bar.len(), 1);
    let saved = editor.check().unwrap();
    assert!(saved.profiles[0].bar_per_page);
    assert_eq!(saved.profiles[0].bar_keys(0).len(), 2);
    // Back to the same on every page: the deck's pins again
    editor.set_bar_per_page(false);
    assert_eq!(editor.bar().len(), 1);
}

#[test]
fn moving_several_keys_keeps_their_order() {
    let mut editor = Editor::new(deck());
    editor.add_page().unwrap();
    editor.open_page(0);
    let labels: Vec<String> = editor.page().keys.iter().map(|k| k.label.clone()).collect();
    editor.pick(0, false);
    editor.pick(2, true); // Shift+click: 0 to 2
    assert_eq!(editor.picked(), [0, 1, 2]);
    editor.pick(1, false); // Ctrl+click takes one back off
    assert_eq!(editor.picked(), [0, 2]);
    editor.move_picked(1).unwrap();
    assert!(editor.take_note().unwrap().starts_with("Moved 2 keys to"));
    assert!(editor.picked().is_empty());
    editor.open_page(1);
    let moved: Vec<String> = editor.page().keys.iter().map(|k| k.label.clone()).collect();
    assert_eq!(moved, [labels[0].clone(), labels[2].clone()]);
}

#[test]
fn a_key_let_go_on_a_page_tab_moves_there_with_the_others_picked() {
    let mut editor = Editor::new(deck());
    editor.add_page().unwrap();
    editor.open_page(0);
    let labels: Vec<String> = editor.page().keys.iter().map(|k| k.label.clone()).collect();
    // Not picked: only the dragged key goes
    editor.move_key_to_page(1, 1).unwrap();
    assert!(editor.take_note().unwrap().starts_with("Moved 1 key to"));
    // Picked with another: both go, in their order
    editor.pick(1, false);
    editor.pick(0, false);
    editor.move_key_to_page(1, 1).unwrap();
    editor.open_page(1);
    let moved: Vec<String> = editor.page().keys.iter().map(|k| k.label.clone()).collect();
    assert_eq!(
        moved,
        [labels[1].clone(), labels[0].clone(), labels[2].clone()]
    );
    assert!(
        editor.move_key_to_page(0, 1).is_err(),
        "already on that page"
    );
    assert!(editor.move_key_to_page(99, 0).is_err(), "no such key");
}

#[test]
fn a_full_page_takes_what_fits_and_says_so() {
    let mut editor = Editor::new(deck());
    editor.add_page().unwrap();
    editor.open_page(1);
    while editor.page().keys.len() < deck_core::deck::MAX_KEYS_PER_PAGE - 1 {
        editor.add_key("replay.save").unwrap();
    }
    editor.open_page(0);
    editor.pick(0, false);
    editor.pick(1, false);
    editor.move_picked(1).unwrap();
    assert!(editor.take_note().unwrap().starts_with("Moved 1 of 2"));
}

#[test]
fn picked_keys_take_one_colour_or_go_together() {
    let mut editor = Editor::new(deck());
    let before = editor.page().keys.len();
    editor.pick_all();
    editor.color_picked("teal").unwrap();
    assert!(editor.page().keys.iter().all(|k| k.color == "teal"));
    editor.clear_picked();
    editor.pick(0, false);
    editor.pick(1, false);
    editor.remove_picked().unwrap();
    assert_eq!(editor.page().keys.len(), before - 2);
    assert!(editor.remove_picked().is_err(), "nothing picked any more");
}

#[test]
fn a_scene_key_takes_its_scenes_name_and_a_name_you_typed_stays() {
    let mut editor = Editor::new(deck());
    editor.add_key("scene").unwrap();
    editor.set_field("name", "Gameplay").unwrap();
    assert_eq!(editor.selected().unwrap().label, "Gameplay");
    editor.set_field("name", "BRB").unwrap(); // still the scene's name: it follows
    assert_eq!(editor.selected().unwrap().label, "BRB");
    editor.set_label("Break time").unwrap();
    editor.set_field("name", "Ending").unwrap();
    assert_eq!(editor.selected().unwrap().label, "Break time");
}

#[test]
fn pasted_keys_get_new_ids() {
    let mut editor = Editor::new(deck());
    let before = editor.page().keys.len();
    editor.select(Some(0));
    editor.copy_keys().unwrap();
    editor.paste_keys().unwrap();
    let keys = &editor.page().keys;
    assert_eq!(keys.len(), before + 1);
    assert_eq!(keys[before].label, keys[0].label);
    assert_ne!(keys[before].id, keys[0].id);
    assert!(editor.check().is_ok(), "the file reads back");
}

#[test]
fn keys_from_obs_skip_scenes_already_on_keys() {
    let mut editor = Editor::new(deck());
    let scenes: Vec<String> = ["Gameplay", "Starting soon", "Fresh"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let missing = editor.missing_scenes(&scenes);
    assert!(missing.contains(&"Fresh".to_string()));
    assert!(!missing.contains(&"Gameplay".to_string()), "{missing:?}");
    editor.add_scene_keys(&scenes).unwrap();
    assert!(editor.missing_scenes(&scenes).is_empty());
    assert!(editor.add_scene_keys(&scenes).is_err());
}

#[test]
fn undo_puts_a_removed_key_back_and_steps_back_through_changes() {
    let mut editor = Editor::new(deck());
    assert!(!editor.can_undo());
    editor.select(Some(0));
    let before = editor.mark();
    editor.remove_key().unwrap();
    editor.keep_for_undo(before);
    let before = editor.mark();
    editor.select(Some(0));
    editor.remove_key().unwrap();
    editor.keep_for_undo(before);
    assert_eq!(labels(&editor), ["Clip"]);
    editor.undo().unwrap();
    assert_eq!(labels(&editor), ["Mic", "Clip"]);
    editor.undo().unwrap();
    assert_eq!(labels(&editor), ["Gameplay", "Mic", "Clip"]);
    assert!(editor.undo().is_err(), "nothing more to undo");
    // A change that changes nothing is not kept
    let before = editor.mark();
    editor.keep_for_undo(before);
    assert!(!editor.can_undo());
}

/// Plan 6.78: any action can go on the bar as a new key of its own, made on the PC
#[test]
fn a_new_key_just_for_the_bar() {
    let mut editor = Editor::new(deck());
    let offered = editor.bar_new_choices();
    assert!(
        offered.iter().any(|c| c.id == "new:replay.save"),
        "a clip key is offered"
    );
    assert!(
        !offered.iter().any(|c| c.id == "new:stream.stop"),
        "a held key is not"
    );
    editor.bar_new("replay.save").unwrap();
    assert_eq!(editor.bar().len(), 1);
    assert!(!editor.bar()[0].label.is_empty());
    let saved = editor.check().unwrap();
    assert!(matches!(saved.profiles[0].bar[0], Pin::Key(_)));
    assert!(editor.bar_new("stream.stop").is_err());
    assert!(editor.bar_new("no.such").is_err());
}

#[test]
fn an_empty_page_starts_with_a_ready_made_set() {
    use deck_app::editor::{page_starter, PAGE_STARTERS};
    let mut editor = Editor::new(deck());
    for index in 0..PAGE_STARTERS.len() {
        editor.add_page().unwrap();
        editor.fill_page(index).unwrap();
        assert_eq!(editor.page().keys.len(), page_starter(index).unwrap().len());
        assert!(
            editor.fill_page(index).is_err(),
            "a page with keys keeps them"
        );
    }
    assert!(editor.check().is_ok(), "every set loads");
    assert!(editor.fill_page(9).is_err());
    // Each music key says and shows what it does, not "Music control" and a note five times
    editor.add_page().unwrap();
    editor.fill_page(2).unwrap();
    let play = editor
        .page()
        .keys
        .iter()
        .find(|key| key.label == "Play/pause")
        .expect("the music set has Play/pause");
    assert_eq!(play.icon, "play");
    let mut labels: Vec<&str> = editor
        .page()
        .keys
        .iter()
        .map(|k| k.label.as_str())
        .collect();
    labels.dedup();
    assert_eq!(labels.len(), editor.page().keys.len());
}

#[test]
fn a_pinned_key_opens_like_any_key() {
    // Owner, 16 Dec: a key on the phone's bar gets the same options as the deck's keys.
    // A link opens its key where it lives, even in a folder on another page
    let mut editor = Editor::new(deck());
    editor.add_page().unwrap();
    editor.add_key("record.toggle").unwrap();
    editor.make_folder().unwrap();
    editor.open_folder().unwrap();
    editor.add_key("replay.save").unwrap();
    let inner = editor.selected().unwrap().id.clone();
    editor.close_folder();
    editor.open_page(0);
    editor.link(&inner).unwrap();
    editor.select_pin(0).unwrap();
    assert_eq!(
        editor.folder,
        Some((1, 0)),
        "the link didn't open its folder"
    );
    assert_eq!(editor.selected().unwrap().id, inner);
    assert_eq!(editor.pin, None, "a link opens the key itself, not the pin");

    // A key of the bar's own opens on the bar: its name changes there, not on a page
    let mut editor = Editor::new(deck());
    editor.bar_new("replay.save").unwrap();
    editor.select_pin(0).unwrap();
    assert_eq!(editor.pin, Some(0));
    assert_eq!(editor.key, None);
    editor.set_label("Clip it").unwrap();
    editor.set_color("teal").unwrap();
    assert_eq!(editor.bar()[0].label, "Clip it");
    assert_eq!(labels(&editor), ["Gameplay", "Mic", "Clip"]);
    // On the bar a key does one thing and isn't a folder
    assert!(editor.make_folder().is_err());
    assert!(editor.set_action("stream.stop").is_err());
    // Cancel puts back what it was when it opened
    assert!(editor.revert_key());
    assert_eq!(editor.bar()[0].label, "Save a clip");
    // Remove in its panel takes it off the bar, and nothing else
    editor.select_pin(0).unwrap();
    editor.remove_key().unwrap();
    assert!(editor.bar().is_empty());
    assert_eq!(editor.pin, None);
    assert_eq!(labels(&editor).len(), 3);
}

#[test]
fn pins_move_along_the_bar_and_back_to_the_deck() {
    let mut editor = Editor::new(deck());
    editor.select(Some(0));
    editor.pin().unwrap();
    editor.bar_new("replay.save").unwrap();
    editor.select_pin(1).unwrap();
    editor.move_pin(1, 0).unwrap();
    let names: Vec<String> = editor.bar().iter().map(|k| k.label.clone()).collect();
    assert_eq!(names, ["Save a clip", "Gameplay"]);
    assert_eq!(editor.pin, Some(0), "the open key moved with its pin");
    // Dragged up off the bar: the bar's own key goes onto the page, keeping what it does
    editor.pin_to_deck(0).unwrap();
    assert_eq!(labels(&editor), ["Gameplay", "Mic", "Clip", "Save a clip"]);
    assert_eq!(editor.selected().unwrap().label, "Save a clip");
    // A link's key is on the deck already: it just comes off the bar
    editor.pin_to_deck(0).unwrap();
    assert!(editor.bar().is_empty());
    assert_eq!(labels(&editor).len(), 4);
    let saved = editor.check().unwrap();
    assert!(saved.profiles[0].bar.is_empty());
    assert!(!matches!(saved.profiles[0].bar.first(), Some(Pin::Key(_))));
}

#[test]
fn a_key_made_a_folder_keeps_what_it_did_as_the_first_key_inside() {
    let mut editor = Editor::new(deck());
    editor.select(Some(1));
    editor.make_folder().unwrap();
    editor.open_folder().unwrap();
    assert_eq!(labels(&editor), ["Mic"]);
    assert_eq!(editor.page().keys[0].steps()[0].id, "mute.toggle");
    assert!(editor.take_note().unwrap().contains("first key inside"));
}

#[test]
fn a_key_is_duplicated_right_after_itself_and_the_copy_is_picked() {
    let mut editor = Editor::new(deck());
    editor.select(Some(0));
    editor.duplicate_key().unwrap();
    assert_eq!(labels(&editor), ["Gameplay", "Gameplay", "Mic", "Clip"]);
    assert_eq!(editor.key, Some(1));
    assert_ne!(editor.page().keys[0].id, editor.page().keys[1].id);
    editor.select(None);
    assert!(editor.duplicate_key().is_err());
}

#[test]
fn picked_keys_move_into_a_folder_and_back_out() {
    let mut editor = Editor::new(deck());
    editor.select(Some(2));
    editor.make_folder().unwrap();
    editor.select(None);
    // Gameplay and Mic go into the Clip folder
    editor.pick(0, false);
    editor.pick(1, true);
    let choices = editor.move_choices();
    assert_eq!(choices, ["Main", "Into Clip"]);
    editor.move_picked_choice(1).unwrap();
    assert_eq!(labels(&editor), ["Clip"]);
    editor.select(Some(0));
    editor.open_folder().unwrap();
    assert_eq!(labels(&editor), ["Clip", "Gameplay", "Mic"]);
    // Mic comes back out
    editor.pick(2, false);
    assert_eq!(editor.move_choices(), ["Page 1", "Out of the folder"]);
    editor.move_picked_choice(1).unwrap();
    assert_eq!(labels(&editor), ["Clip", "Gameplay"]);
    editor.close_folder();
    assert_eq!(labels(&editor), ["Clip", "Mic"]);
}

#[test]
fn a_dragged_step_moves_past_others_and_the_rest_close_up() {
    let mut editor = Editor::new(deck());
    editor.select(Some(0));
    editor.add_step("wait").unwrap();
    editor.add_step("replay.save").unwrap();
    let ids = |editor: &Editor| -> Vec<String> {
        editor
            .selected()
            .unwrap()
            .steps()
            .iter()
            .map(|a| a.id.clone())
            .collect()
    };
    assert_eq!(ids(&editor), ["scene", "wait", "replay.save"]);
    editor.select_step(0);
    editor.move_step(2).unwrap();
    assert_eq!(ids(&editor), ["wait", "replay.save", "scene"]);
    assert_eq!(editor.step, 2);
}

#[test]
fn keys_whose_scene_obs_no_longer_has_are_named() {
    let editor = Editor::new(deck());
    assert!(
        editor.lost_scene_keys(&[]).is_empty(),
        "OBS's scenes unknown: nothing said"
    );
    assert!(editor.lost_scene_keys(&["Gameplay".into()]).is_empty());
    assert_eq!(
        editor.lost_scene_keys(&["Just Chatting".into()]),
        ["Gameplay"]
    );
}

#[test]
fn a_saved_change_leaves_the_key_open_and_undo_still_works() {
    // Edit deck saves itself (final design): after a save, nothing waits, the key panel
    // stays where it was and Undo still steps back
    let mut editor = Editor::new(deck());
    editor.select(Some(1));
    let before = editor.mark();
    editor.set_label("Desk mic").unwrap();
    editor.keep_for_undo(before);
    assert!(editor.changed());
    assert!(editor.check().is_ok());
    let saved = editor.check().unwrap();
    editor.mark_saved(saved);
    assert!(!editor.changed());
    assert_eq!(editor.key, Some(1));
    assert!(editor.can_undo());
    editor.undo().unwrap();
    assert_ne!(
        editor.selected().map(|key| key.label.as_str()),
        Some("Desk mic")
    );
}

#[test]
fn a_save_keeps_what_changed_elsewhere_while_edit_deck_was_open() {
    let opened = deck();
    let mut editor = Editor::new(opened.clone());
    editor.select(Some(1));
    editor.set_label("Desk mic").unwrap();
    // Meanwhile: bigger text in Settings, a phone switched deck, and a key made from a clip
    let mut now = opened.clone();
    now.text_size = 120;
    now.active = 1;
    let clip = Key::new("Last clip", Action::new("replay.save", &[]));
    now.profiles[1].pages[0].keys.push(clip);
    now.profiles
        .push(Profile::new("From a file", vec![Page::new("Main", vec![])]));
    let saved = over(editor.before(), editor.check().unwrap(), now.clone());
    assert_eq!(saved.text_size, 120);
    assert_eq!(
        saved.profile().name,
        "Meetings",
        "the phone's deck stays up"
    );
    assert_eq!(saved.profiles[0].pages[0].keys[1].label, "Desk mic");
    assert_eq!(saved.profiles[1].pages[0].keys[0].label, "Last clip");
    assert_eq!(saved.profiles[2].name, "From a file");
    // Nothing edited: nothing changes
    let same = over(&opened, opened.clone(), now.clone());
    assert_eq!(same.to_json(), now.to_json());
    // The deck in use, renamed here: still the one in use
    let mut renamed = opened.clone();
    renamed.profiles[0].name = "Live".into();
    let saved = over(&opened, renamed, opened.clone());
    assert_eq!(saved.profile().name, "Live");
    assert_eq!(saved.profiles.len(), 2);
}

#[test]
fn an_open_edit_deck_takes_a_deck_changed_elsewhere() {
    let opened = deck();
    let mut editor = Editor::new(opened.clone());
    editor.select(Some(2));
    let before = editor.mark();
    editor.set_label("Save it").unwrap();
    editor.keep_for_undo(before);
    let saved = editor.check().unwrap();
    // With a change of its own still to save, it waits
    let mut now = saved.clone();
    let mark = Key::new("Mark", Action::new("mark", &[]));
    now.profiles[0].pages[0].keys.push(mark);
    editor.follow(&now);
    assert_eq!(labels(&editor), ["Gameplay", "Mic", "Save it"]);
    editor.mark_saved(saved);
    editor.follow(&now);
    assert_eq!(labels(&editor), ["Gameplay", "Mic", "Save it", "Mark"]);
    assert_eq!(editor.key, Some(2), "the open key stays open");
    assert!(!editor.changed());
    // Undo takes back the name typed here, and a deck changed elsewhere stays changed
    let mut now = editor.settings().clone();
    now.profiles[1].pages[0].name = "Talks".into();
    editor.follow(&now);
    editor.undo().unwrap();
    assert_eq!(editor.page().keys[2].label, "Clip");
    let saved = over(editor.before(), editor.check().unwrap(), now);
    assert_eq!(saved.profiles[1].pages[0].name, "Talks");
}

#[test]
fn show_on_and_on_the_watch_change_a_key_and_undo_puts_them_back() {
    let mut editor = Editor::new(deck());
    editor.toggle_shown_on(2, "phone").unwrap();
    assert!(!editor.page().keys[2].shows_on("phone"));
    assert!(editor.changed());
    editor.toggle_shown_on(2, "phone").unwrap();
    assert!(editor.page().keys[2].shows_on("phone"));
    // Picked for the watch: it shows there, even after it was kept off
    editor.toggle_shown_on(2, "watch").unwrap();
    editor.toggle_on_watch(2).unwrap();
    assert!(editor.page().keys[2].on_watch);
    assert!(editor.page().keys[2].shows_on("watch"));
    // Kept off the watch again: no longer picked for it either
    editor.toggle_shown_on(2, "watch").unwrap();
    assert!(!editor.page().keys[2].on_watch);
    assert!(editor.toggle_shown_on(9, "phone").is_err());
}

#[test]
fn the_watch_holds_six_keys_and_no_folder() {
    let keys = (0..8)
        .map(|n| Key::new(&format!("Key {n}"), Action::new("replay.save", &[])))
        .collect();
    let mut editor = Editor::new(Settings {
        profiles: vec![Profile::new("Streaming", vec![Page::new("Main", keys)])],
        ..Settings::default()
    });
    for at in 0..6 {
        editor.toggle_on_watch(at).unwrap();
    }
    let full = editor.toggle_on_watch(6).unwrap_err();
    assert!(full.contains("holds 6 keys"), "{full}");
    // Taking one off makes room
    editor.toggle_on_watch(0).unwrap();
    editor.toggle_on_watch(6).unwrap();
    assert!(editor.page().keys[6].on_watch);
    let mut folder = Key::new("More", Action::new("replay.save", &[]));
    folder.body = Body::Folder(vec![Page::new("In", Vec::new())]);
    let mut editor = Editor::new(Settings {
        profiles: vec![Profile::new(
            "Streaming",
            vec![Page::new("Main", vec![folder])],
        )],
        ..Settings::default()
    });
    assert!(editor.toggle_on_watch(0).unwrap_err().contains("folder"));
}

#[test]
fn a_key_let_go_on_a_folder_goes_inside_it() {
    let mut editor = Editor::new(deck());
    editor.select(Some(1));
    editor.make_folder().unwrap();
    // Gameplay onto Mic's folder: the folder moves up a place, and holds one more key
    editor.move_key_to_folder(0, 1).unwrap();
    assert_eq!(labels(&editor), ["Mic", "Clip"]);
    let Body::Folder(pages) = &editor.page().keys[0].body else {
        panic!("still a folder");
    };
    let inside: Vec<&str> = pages[0].keys.iter().map(|k| k.label.as_str()).collect();
    assert_eq!(inside, ["Mic", "Gameplay"]);
    // Not onto an ordinary key, itself, or one that isn't there
    assert!(editor.move_key_to_folder(0, 1).is_err());
    assert!(editor.move_key_to_folder(0, 0).is_err());
    assert!(editor.move_key_to_folder(1, 9).is_err());
    assert!(editor.check().is_ok());
}

#[test]
fn several_decks_go_at_once_and_one_always_stays() {
    let mut editor = Editor::new(deck());
    editor.add_deck().unwrap();
    let ids: Vec<String> = editor
        .settings()
        .profiles
        .iter()
        .map(|deck| deck.id.clone())
        .collect();
    assert!(editor.remove_ticked_decks().is_err(), "nothing ticked");
    for id in &ids {
        editor.tick_deck(id);
    }
    assert!(editor.remove_ticked_decks().is_err(), "one deck stays");
    editor.tick_deck(&ids[1]);
    editor.remove_ticked_decks().unwrap();
    assert_eq!(editor.settings().profiles.len(), 1);
    assert_eq!(editor.profile().name, "Meetings");
    assert_eq!(editor.settings().active, 0);
    assert!(!editor.is_ticked(&ids[0]));
    assert!(editor.check().is_ok());
}

#[test]
fn the_last_four_actions_picked_lead_the_recent_ones() {
    let mut editor = Editor::new(deck());
    for id in [
        "replay.save",
        "record.toggle",
        "scene",
        "chapter.add",
        "mute.toggle",
        "scene",
    ] {
        editor.note_recent(id);
    }
    assert_eq!(
        editor.settings().recent_actions,
        ["scene", "mute.toggle", "chapter.add", "record.toggle"]
    );
}

#[test]
fn every_ready_made_key_goes_on_the_page_and_loads() {
    use deck_app::templates::{ready_key, Found, READY_KEYS};
    let mut editor = Editor::new(deck());
    let found = Found {
        scenes: vec!["Gameplay".into(), "BRB".into()],
        ..Found::default()
    };
    for (id, line, ..) in READY_KEYS {
        assert!(!line.is_empty());
        let key = ready_key(id, &found).unwrap_or_else(|| panic!("{id} can't be made"));
        assert!(key.steps().len() > 1, "{id} runs several steps");
        editor.add_ready_key(key).unwrap();
    }
    assert_eq!(editor.page().keys.len(), 3 + READY_KEYS.len());
    assert!(editor.check().is_ok(), "{:?}", editor.check().err());
    assert!(ready_key("no-such", &found).is_none());
    assert!(
        ready_key("brb", &Found::default()).is_none(),
        "no break scene in OBS: muting alone isn't Be right back"
    );
}

#[test]
fn a_new_number_key_is_named_for_what_it_shows() {
    let name = |id: &str| action_type(id).unwrap().key_name();
    assert_eq!(name("number.pc.processor"), "Processor");
    assert_eq!(name("number.pc.graphics"), "Graphics card");
    assert_eq!(name("number.live"), "Time live");
    assert_eq!(name("number.cpu"), "OBS's processor use");
    assert!(action_type("number.live")
        .unwrap()
        .named("Number: time live"));
}
