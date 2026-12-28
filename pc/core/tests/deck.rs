//! The deck file: the current app's decks come over whole, every rule the current app
//! checks is checked the same way (the twin of tests/test_settings.py), ids stay put,
//! and the file on disk is never lost.

use std::path::{Path, PathBuf};

use deck_core::deck::{
    self, laptop_only_changes, parse, Action, Body, Hours, Key, Page, Profile, Settings, Tab,
};
use deck_core::store::{self, LoadError};
use serde_json::{json, Value};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn current_app_file() -> Value {
    let text =
        std::fs::read_to_string(format!("{ROOT}/tests/vectors/decks/current-app.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn read(data: &Value) -> Settings {
    parse(data)
        .unwrap_or_else(|error| panic!("{error}"))
        .settings
}

fn problems(data: &Value) -> Vec<String> {
    parse(data)
        .expect_err("this deck should be refused")
        .problems
}

/// A deck file with its ids taken out and the version the current app writes.
fn without_ids(mut data: Value) -> Value {
    fn strip(value: &mut Value) {
        match value {
            Value::Object(fields) => {
                fields.shift_remove("id");
                fields.values_mut().for_each(strip);
            }
            Value::Array(items) => items.iter_mut().for_each(strip),
            _ => {}
        }
    }
    strip(&mut data);
    data["version"] = json!(2);
    data
}

fn with_key(action: Value) -> Value {
    json!({"version": 1, "pages": [{"name": "Main", "keys": [{"label": "K", "action": action}]}]})
}

fn first_key(settings: &Settings) -> &Key {
    &settings.profiles[0].pages[0].keys[0]
}

/// The example from docs/architecture.md, "Settings file".
fn example() -> Value {
    json!({
        "version": 1,
        "pages": [{
            "name": "Main",
            "keys": [
                {"label": "Gameplay", "icon": "scene", "action": {"do": "scene", "name": "Gameplay"}},
                {"label": "Clip", "icon": "scissors", "action": {"do": "replay.save"}},
                {"label": "Discord", "icon": "headphones", "action": {"do": "hotkey", "keys": "ctrl+shift+m"}},
            ],
        }],
        "panic": [
            {"do": "mute", "source": "Mic"},
            {"do": "hide", "source": "Webcam"},
            {"do": "scene", "name": "BRB", "transition": "cut"},
        ],
        "micGuard": {"talkSeconds": 3, "silentMinutes": 2},
    })
}

// The current app's decks come over

#[test]
fn the_current_apps_decks_come_over_whole() {
    let original = current_app_file();
    let parsed = parse(&original).unwrap();
    assert!(
        parsed.changed,
        "a version 2 file needs saving with its new ids"
    );
    let settings = parsed.settings;
    assert_eq!(settings.profiles.len(), 9);
    // Field for field what the current app wrote, ids aside
    let written = without_ids(settings.to_json());
    assert_eq!(
        serde_json::to_string(&written).unwrap(),
        serde_json::to_string(&original).unwrap()
    );
}

#[test]
fn every_deck_page_and_key_gets_its_own_id() {
    let settings = read(&current_app_file());
    let mut ids = Vec::new();
    for profile in &settings.profiles {
        ids.push(profile.id.clone());
        for page in &profile.pages {
            ids.push(page.id.clone());
            for key in &page.keys {
                ids.push(key.id.clone());
                if let Body::Folder(pages) = &key.body {
                    for page in pages {
                        ids.push(page.id.clone());
                        ids.extend(page.keys.iter().map(|key| key.id.clone()));
                    }
                }
            }
        }
    }
    let count = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), count, "no id is used twice");
    assert!(count > 150);
}

#[test]
fn ids_stay_put_from_one_save_to_the_next() {
    let first = read(&current_app_file());
    let again = parse(&first.to_json()).unwrap();
    assert!(
        !again.changed,
        "a version 3 file with good ids needs no saving"
    );
    assert_eq!(again.settings, first);
}

#[test]
fn a_copied_key_keeps_its_id_and_the_copy_gets_a_new_one() {
    let mut data = with_key(json!({"do": "replay.save"}));
    data["version"] = json!(2);
    data["profiles"] = json!([{"name": "Streaming", "pages": [{"id": "page1", "name": "Main", "keys": [
        {"id": "same", "label": "One", "action": {"do": "replay.save"}},
        {"id": "same", "label": "Two", "action": {"do": "replay.save"}},
        {"id": "not an id!", "label": "Three", "action": {"do": "replay.save"}},
    ]}]}]);
    data.as_object_mut().unwrap().remove("pages");
    let parsed = parse(&data).unwrap();
    assert!(parsed.changed);
    let keys = &parsed.settings.profiles[0].pages[0].keys;
    assert_eq!(keys[0].id, "same");
    assert_ne!(keys[1].id, "same");
    assert_ne!(keys[2].id, "not an id!");
    assert_eq!(parsed.settings.profiles[0].pages[0].id, "page1");
}

#[test]
fn a_key_is_found_by_its_id_wherever_it_is() {
    let settings = read(&current_app_file());
    for key in settings.every_key() {
        assert_eq!(
            settings.key(&key.id).map(|found| &found.label),
            Some(&key.label)
        );
    }
    assert!(settings.key("no-such-key").is_none());
}

// The same rules as the current app (tests/test_settings.py)

#[test]
fn the_documented_example_reads_and_writes_back_unchanged() {
    let settings = read(&example());
    let discord = &settings.profiles[0].pages[0].keys[2];
    assert_eq!(
        discord.steps(),
        [Action::new("hotkey", &[("keys", "ctrl+shift+m")])]
    );
    let panic: Vec<&str> = settings.panic.iter().map(|step| step.id.as_str()).collect();
    assert_eq!(panic, ["mute", "hide", "scene"]);
    let written = without_ids(settings.to_json());
    assert_eq!(
        written,
        json!({
            "version": 2,
            "activeProfile": "Streaming",
            "welcomed": false,
            "profiles": [{"name": "Streaming", "pages": example()["pages"]}],
            "panic": example()["panic"],
            "micGuard": {"on": true, "talkSeconds": 3.0, "silentMinutes": 2.0, "thresholdDb": -40.0},
        })
    );
    assert_eq!(read(&settings.to_json()), settings);
}

#[test]
fn mic_guard_can_name_its_mic_and_level() {
    let data = json!({
        "version": 1,
        "pages": [{"name": "M"}],
        "micGuard": {"source": "Blue Yeti", "thresholdDb": -32, "on": false},
    });
    let mic = read(&data).mic_guard;
    assert_eq!(
        (mic.source.as_str(), mic.threshold_db, mic.on),
        ("Blue Yeti", -32.0, false)
    );
}

#[test]
fn missing_parts_take_defaults() {
    let settings = read(&json!({"version": 1, "pages": [{"name": "Main"}]}));
    assert!(settings.panic.is_empty());
    assert_eq!(settings.mic_guard, deck::MicGuard::default());
    assert_eq!(settings.profiles[0].pages[0].name, "Main");
    assert!(settings.profiles[0].pages[0].keys.is_empty());
}

#[test]
fn every_key_type_is_accepted() {
    for action in [
        json!({"do": "scene", "name": "Game", "uuid": "abc"}),
        json!({"do": "mute.toggle", "source": "Mic"}),
        json!({"do": "show.toggle", "source": "Webcam", "scene": "Game"}),
        json!({"do": "stream.start"}),
        json!({"do": "record.toggle"}),
        json!({"do": "sound", "file": "C:\\Sounds\\horn.wav"}),
        json!({"do": "media", "key": "play_pause"}),
        json!({"do": "app", "path": "C:\\Program Files\\Spotify\\Spotify.exe"}),
        json!({"do": "website", "url": "https://example.com"}),
    ] {
        let settings = read(&with_key(action.clone()));
        assert_eq!(first_key(&settings).steps()[0].to_json(), action);
    }
}

#[test]
fn a_bad_action_is_named_with_where_it_is() {
    for (action, says) in [
        (json!({"do": "launch"}), "unknown action"),
        (json!({"name": "x"}), "needs \"do\""),
        (json!({"do": "scene"}), "needs 'name'"),
        (json!({"do": "scene", "name": ""}), "must be text"),
        (json!({"do": "scene", "name": 5}), "must be text"),
        (
            json!({"do": "scene", "name": "A", "transition": "fade"}),
            "\"cut\"",
        ),
        (json!({"do": "media", "key": "eject"}), "play_pause"),
        (
            json!({"do": "website", "url": "javascript:alert(1)"}),
            "https://",
        ),
        (json!({"do": "website", "url": "file:///C:/x"}), "https://"),
        (
            json!({"do": "replay.save", "seconds": 30}),
            "doesn't take seconds",
        ),
        (json!({"do": "scene", "name": "x".repeat(501)}), "too long"),
    ] {
        let found = problems(&with_key(action.clone()));
        assert_eq!(found.len(), 1, "{action}: {found:?}");
        // A version 1 file becomes the "Streaming" profile, so problems point there
        assert!(
            found[0].starts_with("profiles[0].pages[0].keys[0]"),
            "{}",
            found[0]
        );
        assert!(found[0].contains(says), "{} should say {says}", found[0]);
    }
}

#[test]
fn every_problem_is_listed_not_just_the_first() {
    let data = json!({"version": 1, "pages": [{"name": "Main", "keys": [
        {"label": "A", "action": {"do": "launch"}},
        {"label": "", "action": {"do": "stream.start"}},
        {"label": "C", "action": {"do": "scene"}},
    ]}]});
    assert_eq!(problems(&data).len(), 3);
}

#[test]
fn labels_must_be_short_text() {
    for label in [json!(""), json!("   "), json!(7), json!("x".repeat(41))] {
        let data = json!({"version": 1, "pages": [{"name": "M", "keys": [{"label": label, "action": {"do": "stream.start"}}]}]});
        assert_eq!(problems(&data).len(), 1, "{label}");
    }
}

#[test]
fn labels_are_kept_as_plain_text() {
    let label = "<b>Live</b> & loud";
    let data = json!({"version": 1, "pages": [{"name": "M", "keys": [{"label": label, "action": {"do": "stream.start"}}]}]});
    assert_eq!(first_key(&read(&data)).label, label);
}

#[test]
fn there_must_be_a_page() {
    for pages in [json!([]), json!(null), json!("Main")] {
        let found = problems(&json!({"version": 1, "pages": pages}));
        assert!(found[0].contains("at least one page"), "{found:?}");
    }
}

#[test]
fn page_and_key_counts_are_capped() {
    let key = json!({"label": "K", "action": {"do": "stream.start"}});
    let page = json!({"name": "P", "keys": vec![key; 49]});
    let found = problems(&json!({"version": 1, "pages": [page]}));
    assert_eq!(found, ["profiles[0].pages[0].keys: at most 48 on a page."]);
    let pages = vec![json!({"name": "P"}); 51];
    let found = problems(&json!({"version": 1, "pages": pages}));
    assert_eq!(found, ["profiles[0].pages: at most 50."]);
}

#[test]
fn mic_guard_timings_stay_sensible() {
    for (mic, ok) in [
        (json!({"talkSeconds": 2, "silentMinutes": 30}), true),
        (json!({"talkSeconds": 1}), false),
        (json!({"talkSeconds": 11}), false),
        (json!({"silentMinutes": 0}), false),
        (json!({"talkSeconds": true}), false),
        (json!({"talkSeconds": "3"}), false),
        (json!({"thresholdDb": 1}), false),
    ] {
        let data = json!({"version": 1, "pages": [{"name": "M"}], "micGuard": mic});
        assert_eq!(parse(&data).is_ok(), ok, "{mic}");
    }
}

#[test]
fn an_unknown_version_is_refused() {
    for version in [json!(0), json!("2"), json!(null), json!(2.5), json!(true)] {
        let error = parse(&json!({"version": version, "profiles": []})).unwrap_err();
        assert!(!error.too_new);
        assert!(
            error.problems[0].starts_with("Unknown settings version"),
            "{version}"
        );
    }
}

#[test]
fn a_newer_version_says_so() {
    let error = parse(&json!({"version": 4, "profiles": []})).unwrap_err();
    assert!(error.too_new);
    assert!(error.problems[0].contains("newer version"));
}

#[test]
fn a_phone_may_move_rename_copy_or_delete_laptop_keys() {
    let before = read(&with_key(json!({"do": "app", "path": "C:/x.exe"})));
    let mut after = before.clone();
    let page = &mut after.profiles[0].pages[0];
    page.keys[0].label = "Renamed".into();
    let mut copy = page.keys[0].clone();
    copy.id = deck::new_id();
    page.keys.push(copy);
    assert!(laptop_only_changes(&before, &after).is_empty());
    after.profiles[0].pages[0].keys.clear();
    assert!(laptop_only_changes(&before, &after).is_empty());
}

#[test]
fn a_phone_may_not_add_or_change_what_a_laptop_key_runs() {
    let before = read(&with_key(json!({"do": "app", "path": "C:/x.exe"})));
    let mut changed = before.clone();
    changed.profiles[0].pages[0].keys[0].body =
        Body::Steps(vec![Action::new("app", &[("path", "C:/evil.exe")])]);
    assert_eq!(laptop_only_changes(&before, &changed), ["K"]);
    let mut added = before.clone();
    added.profiles[0].pages[0].keys.push(Key::new(
        "Site",
        Action::new("website", &[("url", "https://example.com")]),
    ));
    assert_eq!(laptop_only_changes(&before, &added), ["Site"]);
}

#[test]
fn a_phone_cant_sneak_a_laptop_key_into_another_profile() {
    let before = read(&current_app_file());
    let mut after = before.clone();
    let program = Action::new("app", &[("path", "C:/other.exe")]);
    after.profiles[4].pages[0]
        .keys
        .push(Key::new("Sneaky", program));
    assert_eq!(laptop_only_changes(&before, &after), ["Sneaky"]);
}

#[test]
fn the_active_profile_is_the_one_in_use() {
    let mut data = current_app_file();
    data["activeProfile"] = json!("Meetings");
    assert_eq!(read(&data).profile().name, "Meetings");
    data["activeProfile"] = json!("No such deck");
    assert_eq!(read(&data).active, 0);
}

#[test]
fn profile_names_are_unique() {
    let data = json!({"version": 2, "profiles": [
        {"name": "Work", "pages": [{"name": "M"}]},
        {"name": "work", "pages": [{"name": "M"}]},
    ]});
    assert_eq!(
        problems(&data),
        ["profiles[1].name: two profiles are called 'work'."]
    );
}

#[test]
fn the_bottom_bar_holds_two_keys_and_no_folder() {
    let key = json!({"label": "K", "action": {"do": "replay.save"}});
    let folder = json!({"label": "F", "folder": [{"name": "In", "keys": [key]}]});
    let three = json!({"version": 2, "profiles": [{"name": "S", "pages": [{"name": "M"}], "bar": [key, key, key]}]});
    assert_eq!(
        problems(&three),
        ["profiles[0].bar: at most 2 keys on the bottom bar."]
    );
    let with_folder = json!({"version": 2, "profiles": [{"name": "S", "pages": [{"name": "M"}], "bar": [folder]}]});
    assert_eq!(
        problems(&with_folder),
        ["profiles[0].bar[0]: a folder can't go on the bottom bar."]
    );
}

#[test]
fn a_folder_holds_keys_and_never_another_folder() {
    let key = json!({"label": "K", "action": {"do": "replay.save"}});
    let inner = json!({"label": "In", "folder": [{"name": "P", "keys": [key]}]});
    let outer = json!({"label": "Out", "folder": [{"name": "P", "keys": [inner]}]});
    let found = problems(&json!({"version": 1, "pages": [{"name": "M", "keys": [outer]}]}));
    assert!(
        found[0].ends_with("a folder can't hold another folder."),
        "{found:?}"
    );
}

#[test]
fn a_two_way_key_has_two_jobs_and_no_more() {
    let data = json!({"version": 1, "pages": [{"name": "M", "keys": [{
        "label": "Cam",
        "action": {"do": "hide", "source": "Webcam"},
        "second": {"label": "Cam", "action": {"do": "show", "source": "Webcam"}},
    }]}]});
    let settings = read(&data);
    let second = &first_key(&settings).turns[0];
    assert_eq!(second.steps()[0].id, "show");
    let mut nested = data.clone();
    nested["pages"][0]["keys"][0]["second"]["second"] =
        json!({"label": "x", "action": {"do": "show", "source": "W"}});
    assert!(problems(&nested)[0].contains("nothing more"));
}

#[test]
fn a_key_takes_turns_between_up_to_five_jobs() {
    let job = |scene: &str| json!({"label": scene, "action": {"do": "scene", "name": scene}});
    let data = json!({"version": 1, "pages": [{"name": "M", "keys": [{
        "label": "One",
        "action": {"do": "scene", "name": "One"},
        "second": job("Two"),
        "more": [job("Three"), job("Four")],
    }]}]});
    let settings = read(&data);
    let key = first_key(&settings);
    assert_eq!(key.ways(), 4);
    let names: Vec<&str> = key.turns.iter().map(|job| job.label.as_str()).collect();
    assert_eq!(names, ["Two", "Three", "Four"]);
    assert_eq!(key.job("turn_3").unwrap().label, "Three");
    assert!(key.job("turn_5").is_none());
    // Written as older apps read a two-way key, and read back the same
    let written = key.to_json();
    assert_eq!(written["second"]["label"], "Two");
    assert_eq!(written["more"].as_array().unwrap().len(), 2);
    assert_eq!(read(&settings.to_json()), settings);
    // Five ways at most, "more" only after "second", and nothing inside a turn
    let mut six = data.clone();
    six["pages"][0]["keys"][0]["more"] = json!([job("3"), job("4"), job("5"), job("6")]);
    assert!(problems(&six)[0].contains("5 ways at most"));
    let mut alone = data.clone();
    alone["pages"][0]["keys"][0]
        .as_object_mut()
        .unwrap()
        .remove("second");
    assert!(problems(&alone)[0].contains("after \"second\""));
    let mut nested = data.clone();
    nested["pages"][0]["keys"][0]["more"][0]["more"] = json!([job("x")]);
    assert!(problems(&nested)[0].contains("nothing more"));
}

#[test]
fn a_key_can_do_something_else_on_a_long_press_or_two_taps() {
    let data = json!({"version": 1, "pages": [{"name": "M", "keys": [{
        "label": "Scenes",
        "action": {"do": "scene", "name": "Gameplay"},
        "long_press": {"label": "Break", "action": {"do": "scene", "name": "BRB"}},
        "double_tap": {"label": "Clip", "action": {"do": "replay.save"}},
    }]}]});
    let settings = read(&data);
    let key = first_key(&settings);
    assert_eq!(
        key.slot("long_press").unwrap().steps()[0].field("name"),
        Some("BRB")
    );
    assert_eq!(key.slot("double_tap").unwrap().steps()[0].id, "replay.save");
    assert!(key.slot("shift").is_none());
    let again = read(&settings.to_json());
    assert_eq!(first_key(&again), key, "saved and read back the same");

    // Something you hold to use never becomes two quick taps
    let mut two_taps = data.clone();
    two_taps["pages"][0]["keys"][0]["double_tap"] =
        json!({"label": "End", "action": {"do": "stream.stop"}});
    assert!(
        problems(&two_taps)[0].contains("can't be two taps"),
        "{:?}",
        problems(&two_taps)
    );

    // A key held to use has its long press taken already
    let held = json!({"version": 1, "pages": [{"name": "M", "keys": [{
        "label": "End",
        "action": {"do": "stream.stop"},
        "long_press": {"label": "Break", "action": {"do": "scene", "name": "BRB"}},
    }]}]});
    assert!(problems(&held)[0].contains("held to use already"));

    // A job is an action or steps, nothing more; a folder has none
    let mut nested = data.clone();
    nested["pages"][0]["keys"][0]["long_press"]["double_tap"] =
        json!({"label": "x", "action": {"do": "replay.save"}});
    assert!(problems(&nested)[0].contains("nothing more"));
    let folder = json!({"version": 1, "pages": [{"name": "M", "keys": [{
        "label": "More",
        "folder": [{"name": "P", "keys": []}],
        "double_tap": {"label": "Clip", "action": {"do": "replay.save"}},
    }]}]});
    assert!(problems(&folder)[0].contains("a folder opens on a tap"));
}

#[test]
fn a_key_can_do_something_else_on_shift_but_nothing_you_hold() {
    let data = json!({"version": 1, "pages": [{"name": "M", "keys": [{
        "label": "Cam",
        "action": {"do": "scene", "name": "Gameplay"},
        "shift": {"label": "Break", "action": {"do": "scene", "name": "BRB"}},
    }]}]});
    let settings = read(&data);
    let key = first_key(&settings);
    assert_eq!(key.slot("shift").unwrap().label, "Break");
    assert_eq!(first_key(&read(&settings.to_json())), key);

    let mut held = data.clone();
    held["pages"][0]["keys"][0]["shift"] = json!({"label": "End", "action": {"do": "stream.stop"}});
    assert!(problems(&held)[0].contains("can't be on Shift"));
}

#[test]
fn steps_wait_but_never_too_long_and_never_only_wait() {
    let steps = |list: Value| json!({"version": 1, "pages": [{"name": "M", "keys": [{"label": "S", "steps": list}]}]});
    let good = read(&steps(
        json!([{"do": "wait", "seconds": 2}, {"do": "stream.start"}]),
    ));
    assert_eq!(first_key(&good).steps()[0].field("seconds"), Some("2"));
    let only_wait = problems(&steps(json!([{"do": "wait", "seconds": "2"}])));
    assert!(only_wait[0].contains("does something"));
    let long: Vec<Value> = (0..3)
        .map(|_| json!({"do": "wait", "seconds": "25"}))
        .chain([json!({"do": "stream.start"})])
        .collect();
    assert!(problems(&steps(json!(long)))[0].contains("at most 60 seconds"));
    let alone = problems(&with_key(json!({"do": "wait", "seconds": "2"})));
    assert!(alone[0].contains("one of several steps"));
}

#[test]
fn panic_steps_always_end_in_the_same_place() {
    let mut data = with_key(json!({"do": "stream.start"}));
    data["panic"] = json!([{"do": "mute.toggle", "source": "Mic"}]);
    let found = problems(&data);
    assert!(
        found[0].starts_with("panic[0]: Panic steps can be"),
        "{found:?}"
    );
    assert!(found[0].ends_with("not 'mute.toggle'."));
}

#[test]
fn working_hours_can_run_past_midnight() {
    let day = Hours {
        days: vec![0, 1, 2, 3, 4],
        start: "09:00".into(),
        end: "17:30".into(),
    };
    assert!(day.covers(0, 9 * 60));
    assert!(!day.covers(0, 17 * 60 + 30));
    assert!(!day.covers(5, 10 * 60));
    let night = Hours {
        days: vec![4],
        start: "22:00".into(),
        end: "02:00".into(),
    };
    assert!(night.covers(4, 23 * 60)); // Friday evening
    assert!(night.covers(5, 60)); // the small hours of Saturday
    assert!(!night.covers(4, 60)); // but not Friday's small hours
    let bad = json!({"version": 2, "profiles": [{"name": "W", "pages": [{"name": "M"}],
        "switchWhen": {"hours": {"days": ["mon"], "from": "9:00", "to": "17:00"}}}]});
    assert_eq!(
        problems(&bad),
        ["profiles[0].switchWhen.hours.from: a time like 09:00."]
    );
}

// The file on disk

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("deck-test-{name}-{}", deck::new_id()));
        std::fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        names
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn load(path: &Path) -> store::Loaded {
    store::load(path).unwrap_or_else(|error| panic!("{error:?}"))
}

#[test]
fn no_file_gives_a_fresh_deck() {
    let folder = Folder::new("fresh");
    let loaded = load(&folder.file("deck.json"));
    assert_eq!(loaded.settings.profiles.len(), 1);
    assert!(loaded.problem.is_none());
}

#[test]
fn saved_settings_read_back_the_same() {
    let folder = Folder::new("save");
    let path = folder.file("deck.json");
    let settings = read(&current_app_file());
    store::save(&path, &settings).unwrap();
    assert_eq!(load(&path).settings, settings);
    assert_eq!(
        folder.names(),
        ["deck.json"],
        "no temporary file is left behind"
    );
}

#[test]
fn a_broken_file_is_moved_aside_never_lost() {
    for text in ["{not json", "[]", "{\"version\": 2, \"profiles\": []}"] {
        let folder = Folder::new("broken");
        let path = folder.file("deck.json");
        std::fs::write(&path, text).unwrap();
        let loaded = load(&path);
        assert!(loaded.problem.unwrap().contains("couldn't be read"));
        let backup = loaded.backup.unwrap();
        assert_eq!(std::fs::read_to_string(&backup).unwrap(), text);
        assert!(backup
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("deck.broken-"));
    }
}

#[test]
fn two_broken_files_in_one_second_keep_both() {
    let folder = Folder::new("twice");
    let path = folder.file("deck.json");
    for text in ["{one", "{two"] {
        std::fs::write(&path, text).unwrap();
        load(&path);
    }
    let broken: Vec<String> = folder
        .names()
        .into_iter()
        .filter(|n| n.contains("broken"))
        .collect();
    assert_eq!(broken.len(), 2);
}

#[test]
fn a_file_saved_by_notepad_with_a_byte_order_mark_reads() {
    let folder = Folder::new("bom");
    let path = folder.file("deck.json");
    let mut bytes = b"\xEF\xBB\xBF".to_vec();
    bytes.extend(serde_json::to_vec(&read(&example()).to_json()).unwrap());
    std::fs::write(&path, bytes).unwrap();
    assert!(load(&path).problem.is_none());
}

#[test]
fn a_file_from_a_newer_app_is_left_alone() {
    let folder = Folder::new("newer");
    let path = folder.file("deck.json");
    let text = "{\"version\": 9, \"whatever\": true}";
    std::fs::write(&path, text).unwrap();
    assert!(matches!(store::load(&path), Err(LoadError::TooNew)));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
}

#[test]
fn an_older_file_is_kept_as_a_backup_and_saved_with_ids() {
    let folder = Folder::new("older");
    let path = folder.file("deck.json");
    let text = serde_json::to_string(&example()).unwrap();
    std::fs::write(&path, &text).unwrap();
    let loaded = load(&path);
    assert_eq!(
        std::fs::read_to_string(folder.file("deck.v1-backup.json")).unwrap(),
        text
    );
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(saved["version"], 3);
    // The ids it was given are the ones it keeps
    assert_eq!(load(&path).settings, loaded.settings);
}

#[test]
fn the_new_app_keeps_its_files_apart_from_the_current_one() {
    let folder = store::app_folder();
    assert!(folder.ends_with(Path::new(store::DATA_FOLDER).join(store::APP_FOLDER)));
}

#[test]
fn the_countdown_is_kept_and_only_a_listed_choice_is_read() {
    let mut settings = read(&example());
    settings.countdown = 5;
    let written = settings.to_json();
    assert_eq!(written["countdown"], 5);
    assert_eq!(read(&written).countdown, 5);
    let mut odd = written.clone();
    odd["countdown"] = serde_json::json!(7);
    assert_eq!(read(&odd).countdown, 0, "7 isn't a choice: Off");
}

#[test]
fn effects_are_kept_and_anything_odd_is_auto() {
    let mut settings = read(&example());
    assert_eq!(settings.effects, "auto");
    assert!(
        settings.to_json().get("effects").is_none(),
        "Auto isn't written"
    );
    settings.effects = "light".into();
    let written = settings.to_json();
    assert_eq!(read(&written).effects, "light");
    let mut odd = written.clone();
    odd["effects"] = serde_json::json!("sparkly");
    assert_eq!(read(&odd).effects, "auto");
}

#[test]
fn the_obs_tray_alert_is_on_unless_turned_off() {
    let settings = read(&with_key(json!({"do": "replay.save"})));
    assert!(settings.alert_obs);
    let mut quiet = settings.clone();
    quiet.alert_obs = false;
    let data = quiet.to_json();
    assert_eq!(data["alertObs"], false);
    assert!(!read(&data).alert_obs);
    assert!(settings.alert_clips);
    let mut no_clips = settings.clone();
    no_clips.alert_clips = false;
    let data = no_clips.to_json();
    assert_eq!(data["alertClips"], false);
    assert!(!read(&data).alert_clips);
    assert!(
        settings.to_json().get("alertObs").is_none(),
        "only what's off is written"
    );
}

#[test]
fn phone_jobs_are_kept_and_anything_unknown_is_dropped() {
    use deck_core::deck::PhoneJob;
    let data = json!({"version": 1, "pages": [{"name": "M", "keys": []}], "phoneJobs": {
        "a": {"job": "chat"},
        "g": {"job": "deck"},
        "b": {"job": "tally", "scene": "Gameplay"},
        "c": {"job": "sign", "sign": "Focus"},
        "d": {"job": "sign", "sign": "<b>Hi</b>"},
        "e": {"job": "tally"},
        "f": {"job": "run", "program": "cmd.exe"},
    }});
    let settings = read(&data);
    let jobs: Vec<(&str, &PhoneJob)> = settings
        .phone_jobs
        .iter()
        .map(|(phone, job)| (phone.as_str(), job))
        .collect();
    assert_eq!(
        jobs,
        [
            ("a", &PhoneJob::Chat),
            ("b", &PhoneJob::Tally("Gameplay".into())),
            ("c", &PhoneJob::Sign("Focus".into())),
            ("g", &PhoneJob::Deck),
        ]
    );
    assert_eq!(read(&settings.to_json()).phone_jobs, settings.phone_jobs);
    let shared = deck_core::share::export(&settings, None);
    assert!(
        shared.get("phoneJobs").is_none(),
        "jobs never travel in a deck file"
    );
}

#[test]
fn the_look_and_accent_are_kept_and_unknown_ones_dropped() {
    let mut data = json!({"version": 1, "pages": [{"name": "M", "keys": []}], "look": "studio", "accent": "blue"});
    let settings = read(&data);
    assert_eq!(
        (settings.look.as_str(), settings.accent.as_str()),
        ("studio", "blue")
    );
    assert_eq!(read(&settings.to_json()).look, "studio");
    // A look from before the final design opens as the look that replaced it
    data["look"] = json!("graphite");
    assert_eq!(read(&data).look, "midnight");
    data["look"] = json!("hot-pink");
    data["accent"] = json!("red");
    let settings = read(&data);
    assert_eq!(
        (settings.look.as_str(), settings.accent.as_str()),
        ("system", "orange")
    );
    assert!(settings.to_json().get("look").is_none());
    // Every look survives a save and a restart, the default included
    for look in deck_core::looks::LOOKS {
        data["look"] = json!(look.id);
        assert_eq!(read(&read(&data).to_json()).look, look.id);
    }
}

#[test]
fn keys_are_soft_unless_another_style_is_picked() {
    let settings = read(&with_key(json!({"do": "replay.save"})));
    assert_eq!(settings.key_style, "soft");
    assert!(settings.to_json().get("keyStyle").is_none());
    for style in ["solid", "outline"] {
        let mut kept = settings.clone();
        kept.key_style = style.into();
        assert_eq!(read(&kept.to_json()).key_style, style);
    }
    let mut data = settings.to_json();
    data["keyStyle"] = json!("sparkly");
    assert_eq!(read(&data).key_style, "soft", "an unknown style falls back");
}

#[test]
fn closing_the_window_asks_unless_remembered() {
    let settings = read(&with_key(json!({"do": "replay.save"})));
    assert_eq!(settings.on_close, "ask");
    assert!(settings.to_json().get("onClose").is_none());
    let mut kept = settings.clone();
    kept.on_close = "tray".into();
    let data = kept.to_json();
    assert_eq!(data["onClose"], "tray");
    assert_eq!(read(&data).on_close, "tray");
    let mut odd = data.clone();
    odd["onClose"] = json!("explode");
    assert_eq!(read(&odd).on_close, "ask");
}

#[test]
fn the_mic_light_is_off_in_the_top_right_unless_set() {
    let settings = read(&with_key(json!({"do": "replay.save"})));
    assert_eq!(
        (settings.mic_light.as_str(), settings.mic_light_at.as_str()),
        ("off", "top-right")
    );
    let mut lit = settings.clone();
    lit.mic_light = "muted".into();
    lit.mic_light_at = "bottom-left".into();
    let data = lit.to_json();
    assert_eq!(data["micLight"], "muted");
    assert_eq!(data["micLightAt"], "bottom-left");
    let back = read(&data);
    assert_eq!(
        (back.mic_light.as_str(), back.mic_light_at.as_str()),
        ("muted", "bottom-left")
    );
    assert!(settings.to_json().get("micLight").is_none());
    let mut odd = data.clone();
    odd["micLight"] = json!("blink");
    odd["micLightAt"] = json!("middle");
    let odd = read(&odd);
    assert_eq!(
        (odd.mic_light.as_str(), odd.mic_light_at.as_str()),
        ("off", "top-right")
    );
}

#[test]
fn a_bar_keys_options_go_to_the_phones_and_odd_ones_are_said() {
    let settings = read(&with_key(json!({
        "do": "volume.slider", "source": "Mic", "barStep": "10", "travel": "Long",
        "saved": "70", "letGo": "on", "tall": "3", "tap": "Mute or unmute"
    })));
    let key = first_key(&settings);
    assert_eq!(
        deck_core::hub::bar_feel(key),
        Some(
            json!({"step": 10, "travel": "long", "saved": 70, "letGo": true, "tall": 3, "tap": "mute"})
        )
    );
    assert_eq!(deck_core::hub::bar_step(key), 10);
    // None set: the phones' own feel, and steps of 5 on the PC's deck
    let plain = read(&with_key(json!({"do": "volume.slider", "source": "Mic"})));
    assert_eq!(deck_core::hub::bar_feel(first_key(&plain)), None);
    assert_eq!(deck_core::hub::bar_step(first_key(&plain)), 5);
    // Each odd value is named, and the key keeps the rest
    let found = problems(&with_key(json!({
        "do": "volume.slider", "source": "Mic", "barStep": "7", "saved": "300",
        "letGo": "yes", "tall": "4", "tap": "Explode"
    })));
    for name in ["barStep", "saved", "letGo", "tall", "tap"] {
        assert!(
            found
                .iter()
                .any(|problem| problem.contains(&format!(".{name}:"))),
            "{name}: {found:?}"
        );
    }
    // A key that isn't a bar takes none of them
    let scene = problems(&with_key(
        json!({"do": "scene", "scene": "Game", "tall": "2"}),
    ));
    assert!(
        scene.iter().any(|problem| problem.contains("doesn't take")),
        "{scene:?}"
    );
}

#[test]
fn wide_screen_columns_hidden_are_kept_and_unknown_ones_dropped() {
    let settings = read(&with_key(json!({"do": "replay.save"})));
    assert!(settings.wide_hidden.is_empty());
    assert!(settings.to_json().get("wideHidden").is_none());
    let mut data = settings.to_json();
    data["wideHidden"] = json!(["chat", "sidebar", "deck"]);
    let hidden = read(&data);
    assert_eq!(
        hidden.wide_hidden,
        vec!["chat".to_string(), "deck".to_string()]
    );
    assert_eq!(hidden.to_json()["wideHidden"], json!(["chat", "deck"]));
}

#[test]
fn a_folded_sidebar_is_kept_and_open_is_not_written() {
    let settings = read(&with_key(json!({"do": "replay.save"})));
    assert!(!settings.sidebar_folded);
    assert!(settings.to_json().get("sidebarFolded").is_none());
    let mut folded = settings.clone();
    folded.sidebar_folded = true;
    let data = folded.to_json();
    assert_eq!(data["sidebarFolded"], true);
    assert!(read(&data).sidebar_folded);
}

#[test]
fn deck_panels_start_with_the_mic_and_choices_are_kept() {
    // An older settings file, without panels: the mic, beside the phone
    let settings = read(&with_key(json!({"do": "replay.save"})));
    assert_eq!(settings.deck_panels, ["mic"]);
    assert!(!settings.panels_below);
    assert!(settings.to_json().get("deckPanels").is_none());
    // None at all is a choice, kept; odd names are dropped; the order is the page's
    let mut data = settings.to_json();
    data["deckPanels"] = json!([]);
    assert!(read(&data).deck_panels.is_empty());
    // What happened left the Deck page (plan 6.14): an older file's "log" is dropped
    data["deckPanels"] = json!(["check", "web", "log", "sounds"]);
    data["panelsBelow"] = json!(true);
    let chosen = read(&data);
    assert_eq!(chosen.deck_panels, ["sounds", "check"]);
    assert!(chosen.panels_below);
    let again = chosen.to_json();
    assert_eq!(again["deckPanels"], json!(["sounds", "check"]));
    assert_eq!(again["panelsBelow"], true);
}

#[test]
fn the_text_starts_as_big_as_windows_own() {
    let like = deck_core::deck::text_size_like;
    assert_eq!([like(0), like(100), like(109)], [100; 3]);
    assert_eq!([like(110), like(130), like(140)], [110, 120, 135]);
    assert_eq!([like(150), like(225)], [150, 150]);
}

#[test]
fn text_size_and_put_away_modules_are_kept_and_odd_ones_dropped() {
    let settings = read(&with_key(json!({"do": "replay.save"})));
    assert_eq!(settings.text_size, 100);
    assert!(settings.hidden_modules.is_empty());
    assert!(settings.to_json().get("textSize").is_none());
    let mut bigger = settings.clone();
    bigger.text_size = 150;
    bigger.hidden_modules = vec!["chat".into(), "games".into(), "giveaway".into()];
    let data = bigger.to_json();
    let back = read(&data);
    assert_eq!(back.text_size, 150);
    assert_eq!(back.hidden_modules, ["chat", "games", "giveaway"]);
    let mut odd = data.clone();
    odd["textSize"] = json!(500);
    odd["hiddenModules"] = json!(["chat", "obs", 3]);
    let back = read(&odd);
    assert_eq!(back.text_size, 100, "only the steps");
    assert_eq!(
        back.hidden_modules,
        ["chat"],
        "only modules that can be put away"
    );
}

#[test]
fn windows_own_title_bar_is_kept_and_the_apps_bar_is_not_written() {
    let settings = read(&with_key(json!({"do": "replay.save"})));
    assert!(!settings.windows_bar);
    assert!(settings.to_json().get("windowsBar").is_none());
    let mut plain = settings.clone();
    plain.windows_bar = true;
    let data = plain.to_json();
    assert_eq!(data["windowsBar"], true);
    assert!(read(&data).windows_bar);
}

#[test]
fn the_mini_deck_and_where_it_was_left_are_kept() {
    let settings = read(&with_key(json!({"do": "replay.save"})));
    assert!(!settings.mini_deck);
    assert_eq!(settings.mini_deck_at, None);
    let mut shown = settings.clone();
    shown.mini_deck = true;
    shown.mini_deck_at = Some((-1200, 340));
    let data = shown.to_json();
    assert_eq!(data["miniDeck"], true);
    assert_eq!(data["miniDeckAt"], json!([-1200, 340]));
    let back = read(&data);
    assert!(back.mini_deck);
    assert_eq!(
        back.mini_deck_at,
        Some((-1200, 340)),
        "a screen on the left is fine"
    );
    let mut odd = data.clone();
    odd["miniDeckAt"] = json!(["a", 3]);
    assert_eq!(read(&odd).mini_deck_at, None);
}

#[test]
fn the_start_menu_lists_apps_once_each_without_uninstallers() {
    use deck_core::laptop::apps_in;
    let root = std::env::temp_dir().join(format!("deck-start-menu-{}", deck::new_id()));
    let games = root.join("Games");
    std::fs::create_dir_all(&games).unwrap();
    for file in [
        root.join("Spotify.lnk"),
        root.join("Uninstall Spotify.lnk"),
        root.join("notes.txt"),
        games.join("Skyline Racer.url"),
        games.join("spotify.lnk"),
    ] {
        std::fs::write(file, b"").unwrap();
    }
    let names: Vec<String> = apps_in(&[root.clone(), root.join("missing")])
        .into_iter()
        .map(|app| app.name)
        .collect();
    assert_eq!(names, ["Skyline Racer", "Spotify"]);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_app_key_that_finds_a_window_must_know_its_program() {
    use deck_core::deck::app_problem;
    let open = Action::new("app", &[("path", r"C:\Music.lnk")]);
    assert_eq!(app_problem(&open), None, "keys from before modes just open");
    let front = Action::new("app", &[("path", r"C:\Music.lnk"), ("mode", "front")]);
    assert!(app_problem(&front).is_some());
    let key = Key::new(
        "x",
        Action::new("app", &[("path", "a.exe"), ("mode", "fly")]),
    );
    let wrong = Settings {
        profiles: vec![deck_core::deck::Profile::new(
            "A",
            vec![deck_core::deck::Page::new("P", vec![key])],
        )],
        ..Settings::default()
    };
    assert!(deck::parse(&wrong.to_json()).is_err());
}

#[test]
fn a_picked_picture_is_made_key_sized_and_kept_by_the_app() {
    use deck_core::pictures;
    let folder = std::env::temp_dir().join(format!("deck-pictures-{}", deck::new_id()));
    std::fs::create_dir_all(&folder).unwrap();
    let big = folder.join("photo.png");
    image::RgbaImage::from_pixel(400, 200, image::Rgba([200, 40, 90, 255]))
        .save(&big)
        .unwrap();
    let icon = pictures::add_file(&folder, &big).unwrap();
    let id = pictures::id_of(&icon).expect("a picture id").to_string();
    std::fs::remove_file(&big).unwrap(); // the original can go: the key keeps its copy
    let (width, height, rgba) = pictures::pixels(&folder, &id).unwrap();
    assert_eq!((width, height), (96, 48), "fits the key, keeps its shape");
    assert_eq!(&rgba[..4], &[200, 40, 90, 255]);
    // The same picture twice is kept once
    let again = pictures::add_pixels(&folder, 96, 48, rgba).unwrap();
    assert_eq!(again, icon);
    // Not a picture
    let text = folder.join("notes.png");
    std::fs::write(&text, "hello").unwrap();
    assert!(pictures::add_file(&folder, &text).is_err());
    assert_eq!(pictures::png(&folder, "../photo"), None);
    std::fs::remove_dir_all(folder).unwrap();
}

/// A GIF of these frames: colour, then how long it shows in hundredths of a second.
fn gif(width: u16, height: u16, frames: &[([u8; 4], u16)]) -> Vec<u8> {
    use image::codecs::gif::GifEncoder;
    use image::{Delay, Frame};
    let mut bytes = Vec::new();
    {
        let mut encoder = GifEncoder::new(&mut bytes);
        for (colour, hundredths) in frames {
            let picture = image::RgbaImage::from_pixel(
                u32::from(width),
                u32::from(height),
                image::Rgba(*colour),
            );
            let delay = Delay::from_numer_denom_ms(u32::from(*hundredths) * 10, 1);
            encoder
                .encode_frame(Frame::from_parts(picture, 0, 0, delay))
                .unwrap();
        }
    }
    bytes
}

#[test]
fn a_gif_moves_on_its_key_and_shows_its_first_frame_where_pictures_stand_still() {
    use deck_core::pictures::{self, Motion};
    let folder = std::env::temp_dir().join(format!("deck-gifs-{}", deck::new_id()));
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("party.gif");
    let red = [220, 30, 30, 255];
    let blue = [30, 30, 220, 255];
    std::fs::write(&file, gif(200, 100, &[(red, 10), (blue, 10), (red, 10)])).unwrap();
    let icon = pictures::add_file(&folder, &file).unwrap();
    let id = pictures::id_of(&icon).unwrap().to_string();
    assert_eq!(
        pictures::motion(&folder, &id),
        Some(Motion { frames: 3, ms: 100 })
    );
    // The strip: three key-sized frames, one under another
    let (width, height, rgba) = pictures::pixels(&folder, &id).unwrap();
    assert_eq!((width, height), (96, 144));
    let at = |row: u32| &rgba[(row * width * 4) as usize..][..3];
    assert_eq!((at(0), at(48), at(96)), (&red[..3], &blue[..3], &red[..3]));
    // Still, it's the first frame
    let (w, h, first) = pictures::still_pixels(&folder, &id).unwrap();
    assert_eq!((w, h, &first[..3]), (96, 48, &red[..3]));
    // A GIF of one frame is a still picture; a delay of 0 plays as browsers play it
    std::fs::write(&file, gif(40, 40, &[(blue, 0)])).unwrap();
    let still = pictures::add_file(&folder, &file).unwrap();
    assert_eq!(
        pictures::motion(&folder, pictures::id_of(&still).unwrap()),
        None
    );
    std::fs::write(&file, gif(40, 40, &[(blue, 0), (red, 0)])).unwrap();
    let fast = pictures::add_file(&folder, &file).unwrap();
    let fast = pictures::motion(&folder, pictures::id_of(&fast).unwrap()).unwrap();
    assert_eq!(fast, Motion { frames: 2, ms: 100 });
    // A long GIF keeps every second frame (or fewer) and plays as long
    let many: Vec<([u8; 4], u16)> = (0..120u8).map(|n| ([n * 2, 255 - n, n, 255], 5)).collect();
    std::fs::write(&file, gif(64, 64, &many)).unwrap();
    let long = pictures::add_file(&folder, &file).unwrap();
    let long = pictures::motion(&folder, pictures::id_of(&long).unwrap()).unwrap();
    assert!(long.frames <= pictures::MAX_FRAMES as u32, "{long:?}");
    assert_eq!(long.frames * long.ms, 120 * 50, "{long:?}");
    // Not a GIF inside
    std::fs::write(&file, "GIF89a and then nothing").unwrap();
    assert!(pictures::add_file(&folder, &file).is_err());
    std::fs::remove_dir_all(folder).unwrap();
}

// The tab strip: pages with Sounds and Chat among them

fn three_pages() -> Profile {
    Profile::new(
        "Streaming",
        vec![
            Page::new("Main", Vec::new()),
            Page::new("Vertical", Vec::new()),
            Page::new("Talk", Vec::new()),
        ],
    )
}

#[test]
fn tabs_put_sounds_and_chat_after_the_pages_at_first() {
    let profile = three_pages();
    assert_eq!(
        profile.tabs(),
        vec![
            Tab::Page(0),
            Tab::Page(1),
            Tab::Page(2),
            Tab::Extra("sounds"),
            Tab::Extra("chat"),
            Tab::Extra("preview"),
            Tab::Extra("plan"),
            Tab::Extra("focus"),
            Tab::Extra("levels"),
            Tab::Extra("stats")
        ]
    );
}

#[test]
fn tabs_follow_the_order_and_keep_pages_left_out() {
    let mut profile = three_pages();
    profile.tab_order = vec!["chat".into(), "page".into(), "sounds".into()];
    assert_eq!(
        profile.tabs(),
        vec![
            Tab::Extra("chat"),
            Tab::Page(0),
            Tab::Extra("sounds"),
            Tab::Page(1),
            Tab::Page(2),
            Tab::Extra("preview"),
            Tab::Extra("plan"),
            Tab::Extra("focus"),
            Tab::Extra("levels"),
            Tab::Extra("stats")
        ]
    );
}

#[test]
fn moving_sounds_earlier_passes_a_page() {
    let mut profile = three_pages();
    assert_eq!(profile.move_tab(3, -1), Some(2));
    assert_eq!(profile.tabs()[2], Tab::Extra("sounds"));
    assert_eq!(profile.tabs()[3], Tab::Page(2));
    assert_eq!(profile.pages[2].name, "Talk");
}

#[test]
fn moving_a_page_past_a_page_swaps_them_in_the_deck() {
    let mut profile = three_pages();
    assert_eq!(profile.move_tab(0, 1), Some(1));
    assert_eq!(profile.pages[0].name, "Vertical");
    assert_eq!(profile.pages[1].name, "Main");
}

#[test]
fn a_tab_never_moves_off_the_ends() {
    let mut profile = three_pages();
    assert_eq!(profile.move_tab(0, -1), None);
    // Ten tabs: three pages, Sounds, Chat and the five tools
    assert_eq!(profile.move_tab(9, 1), None);
    assert_eq!(profile.move_tab(10, -1), None);
    assert!(profile.tab_order.is_empty());
}

#[test]
fn the_order_survives_saving_and_reading() {
    let mut profile = three_pages();
    profile.move_tab(4, -1);
    profile.toggle_tab("sounds");
    let settings = Settings {
        profiles: vec![profile.clone()],
        ..Settings::default()
    };
    let read = read(&settings.to_json());
    assert_eq!(read.profiles[0].tabs(), profile.tabs());
    assert_eq!(read.profiles[0].hide_tabs, vec!["sounds".to_string()]);
}

#[test]
fn a_line_goes_after_a_tab_and_comes_away() {
    let mut profile = three_pages();
    assert_eq!(profile.add_line(4), Some(5));
    assert_eq!(profile.tabs()[5], Tab::Line);
    // Never two side by side
    assert_eq!(profile.add_line(4), None);
    assert_eq!(profile.add_line(5), None);
    let settings = Settings {
        profiles: vec![profile.clone()],
        ..Settings::default()
    };
    assert_eq!(read(&settings.to_json()).profiles[0].tabs(), profile.tabs());
    assert!(!profile.remove_line(0));
    assert!(profile.remove_line(5));
    assert!(!profile.tabs().contains(&Tab::Line));
}

#[test]
fn a_new_page_lands_before_the_tools() {
    let mut profile = three_pages();
    profile.move_tab(8, -1);
    profile.pages.push(Page::new("Extra", Vec::new()));
    let tabs = profile.tabs();
    let page = tabs.iter().position(|t| *t == Tab::Page(3)).unwrap();
    let first_tool = tabs
        .iter()
        .position(|t| *t == Tab::Extra("preview"))
        .unwrap();
    assert!(page < first_tool);
}

#[test]
fn tools_hide_like_sounds_and_chat() {
    let mut profile = three_pages();
    profile.toggle_tab("levels");
    assert_eq!(profile.hide_tabs, vec!["levels".to_string()]);
}

#[test]
fn only_sounds_and_chat_can_be_hidden() {
    let mut profile = three_pages();
    profile.toggle_tab("chat");
    profile.toggle_tab("page");
    assert_eq!(profile.hide_tabs, vec!["chat".to_string()]);
    profile.toggle_tab("chat");
    assert!(profile.hide_tabs.is_empty());
}

#[test]
fn what_the_deck_is_for_is_kept_in_order_and_obs_follows_streaming() {
    let mut settings = read(&with_key(json!({"do": "replay.save"})));
    assert!(settings.uses.is_empty());
    deck_core::deck::toggle_use(&mut settings, "gaming");
    deck_core::deck::toggle_use(&mut settings, "work");
    deck_core::deck::toggle_use(&mut settings, "nonsense");
    assert_eq!(settings.uses, ["work", "gaming"], "the question's order");
    assert!(
        !settings.use_obs,
        "no streaming: the app never looks for OBS"
    );
    deck_core::deck::toggle_use(&mut settings, "streaming");
    assert!(settings.use_obs);
    let back = read(&settings.to_json());
    assert_eq!(back.uses, ["work", "streaming", "gaming"]);
    deck_core::deck::toggle_use(&mut settings, "streaming");
    assert!(!settings.use_obs);
    let mut data = settings.to_json();
    data["uses"] = json!(["gaming", "gaming", "bowling"]);
    assert_eq!(read(&data).uses, ["gaming"]);
}

#[test]
fn app_keys_on_the_plain_icon_get_their_programs_icon_once() {
    // Plan 7.2: app keys made before keys had pictures, in folders too
    let app = |label: &str, path: &str| Key::new(label, Action::new("app", &[("path", path)]));
    let mut own = app("Mine", "C:\\mine.exe");
    own.icon = "star".into();
    let mut folder = Key::new("Apps", Action::new("app", &[]));
    folder.body = Body::Folder(vec![Page::new("Inside", vec![app("OBS", "C:\\obs.exe")])]);
    let mut profiles = vec![Profile::new(
        "Work",
        vec![Page::new(
            "Main",
            vec![
                app("Spotify", "C:\\spotify.exe"),
                own,
                folder,
                app("Unknown", "C:\\gone.exe"),
            ],
        )],
    )];
    let mut asked = Vec::new();
    let changed = deck::give_app_keys_their_icons(&mut profiles, |path| {
        asked.push(path.to_string());
        (path != "C:\\gone.exe").then(|| format!("picture:{:016x}", path.len()))
    });
    assert!(changed);
    assert_eq!(
        asked,
        ["C:\\spotify.exe", "C:\\obs.exe", "C:\\gone.exe"],
        "never a key with its own icon"
    );
    let keys = &profiles[0].pages[0].keys;
    assert!(keys[0].icon.starts_with("picture:"));
    assert_eq!(keys[1].icon, "star");
    let Body::Folder(pages) = &keys[2].body else {
        panic!("a folder")
    };
    assert!(
        pages[0].keys[0].icon.starts_with("picture:"),
        "inside a folder too"
    );
    assert!(
        keys[3].icon.is_empty(),
        "no icon from Windows: left as it was"
    );
    // Run again: the keys with a logo are not asked about again
    let mut again = Vec::new();
    deck::give_app_keys_their_icons(&mut profiles, |path| {
        again.push(path.to_string());
        None
    });
    assert_eq!(again, ["C:\\gone.exe"]);
}

#[test]
fn macro_steps_are_checked() {
    let with_steps = |steps: Value| json!({"version": 1, "pages": [{"name": "Main", "keys": [{"label": "K", "steps": steps}]}]});
    let good = with_steps(json!([
        {"do": "only.if", "program": "zoom.exe", "when": "is in front"},
        {"do": "keys.down", "keys": "shift"},
        {"do": "hotkey", "keys": "a"},
        {"do": "keys.up", "keys": "shift"},
        {"do": "repeat", "times": "3"},
    ]));
    assert_eq!(first_key(&read(&good)).steps().len(), 5);
    for (step, says) in [
        (json!({"do": "repeat", "times": "1"}), "2 to 20"),
        (json!({"do": "repeat", "times": "50"}), "2 to 20"),
        (
            json!({"do": "only.if", "program": "C:\\zoom.exe", "when": "is open"}),
            "zoom.exe",
        ),
        (
            json!({"do": "only.if", "program": "zoom", "when": "is open"}),
            "zoom.exe",
        ),
        (
            json!({"do": "only.if", "program": "zoom.exe", "when": "maybe"}),
            "is in front",
        ),
    ] {
        let found = problems(&with_steps(
            json!([{"do": "hotkey", "keys": "a"}, step.clone()]),
        ));
        assert_eq!(found.len(), 1, "{step}: {found:?}");
        assert!(found[0].contains(says), "{} should say {says}", found[0]);
    }
}

#[test]
fn a_macro_cannot_leave_a_key_held_or_wait_too_long() {
    // A Hold keys down step alone would never let go, so it is refused
    let found = problems(&with_key(json!({"do": "keys.down", "keys": "shift"})));
    assert!(
        found[0].contains("Hold keys down can only be one of several steps"),
        "{found:?}"
    );
    let alone = json!({"version": 1, "pages": [{"name": "Main", "keys": [
        {"label": "K", "steps": [{"do": "keys.down", "keys": "shift"}]}]}]});
    assert!(problems(&alone)[0].contains("at least one step that does something"));
    // A Repeat counts its waits each time round: 10 s × 7 is over the minute
    let long = json!({"version": 1, "pages": [{"name": "Main", "keys": [{"label": "K", "steps": [
        {"do": "hotkey", "keys": "a"}, {"do": "wait", "seconds": "10"}, {"do": "repeat", "times": "7"}]}]}]});
    assert!(problems(&long)[0].contains("seconds of waiting"));
}

#[test]
fn other_apps_stay_on_this_pc() {
    let data = json!({"version": 1, "pages": [{"name": "Main", "keys": []}],
        "connections": {"vmix": "127.0.0.1:8088", "streamlabs.token": "t0k", "evil": "x"}});
    let settings = read(&data);
    assert_eq!(settings.connections.len(), 2);
    assert_eq!(settings.to_json()["connections"]["streamlabs.token"], "t0k");
    // A deck file never carries them
    let file = deck_core::share::export(&settings, None);
    assert!(file.get("connections").is_none());
}

#[test]
fn the_persons_picture_is_kept_only_when_it_names_a_picture_this_pc_made() {
    let mut data = current_app_file();
    data["me"] = json!({"name": "Riya", "color": "", "picture": "picture:0123456789abcdef"});
    let settings = read(&data);
    assert_eq!(settings.me_picture, "picture:0123456789abcdef");
    assert_eq!(read(&settings.to_json()), settings);
    // A picture with no name is still written
    let mut alone = settings.clone();
    alone.me_name.clear();
    assert_eq!(read(&alone.to_json()).me_picture, alone.me_picture);
    for bad in [
        "C:/Users/me/face.png",
        "picture:../secret",
        "https://x.example/a.png",
    ] {
        data["me"]["picture"] = json!(bad);
        assert_eq!(read(&data).me_picture, "", "{bad} is dropped");
    }
}

#[test]
fn a_web_request_key_is_made_on_the_pc_only() {
    let step = Action::new("web.request", &[("url", "http://192.168.1.20/on")]);
    assert!(step.laptop_only(), "a phone can press it, never make it");
}

#[test]
fn pins_are_links_old_copies_still_load_and_a_page_may_have_its_own() {
    use deck_core::deck::Pin;
    let key = json!({"id": "k1", "label": "Clip", "action": {"do": "replay.save"}});
    let old_copy = json!({"label": "Old", "action": {"do": "replay.save"}});
    let data = json!({"version": 2, "profiles": [{"name": "S", "barPer": "page",
        "pages": [{"name": "M", "keys": [key], "bar": [{"key": "k1"}]}],
        "bar": [{"key": "k1"}, old_copy]}]});
    let settings = read(&data);
    let profile = &settings.profiles[0];
    assert!(profile.bar_per_page);
    assert_eq!(profile.bar[0], Pin::Link("k1".into()));
    assert!(matches!(&profile.bar[1], Pin::Key(old) if old.label == "Old"));
    assert_eq!(profile.pages[0].bar, Some(vec![Pin::Link("k1".into())]));
    assert_eq!(profile.bar_keys(0).len(), 1, "the page's own pins");
    // Written back the same way
    let again = read(&settings.to_json());
    assert_eq!(again.profiles[0], *profile);
    // A link to a folder stays off the bar, with a problem in words
    let folder = json!({"id": "f1", "label": "F", "folder": [{"name": "In", "keys": []}]});
    let data = json!({"version": 2, "profiles": [{"name": "S",
        "pages": [{"name": "M", "keys": [folder]}], "bar": [{"key": "f1"}]}]});
    let settings = read(&data);
    assert!(settings.profiles[0].bar_keys(0).is_empty());
    assert!(settings.profiles[0].bar_problems()[0].contains("folder"));
}

#[test]
fn every_plan_template_loads_and_takes_obs_scenes_by_name() {
    use deck_core::plan::{from_template, TEMPLATES};
    for (name, _) in TEMPLATES {
        let parts = from_template(name, &[]).unwrap();
        let settings = Settings {
            plan: parts,
            ..Settings::default()
        };
        read(&settings.to_json()); // passes the deck checks
    }
    let night = from_template("Gaming night", &["BREAK".to_string()]).unwrap();
    assert_eq!(night[2].scene, "BREAK");
    assert!(from_template("Nope", &[]).is_none());
    // The scenes people really have: each part finds its own, whatever its exact name
    let mine: Vec<String> = [
        "Just chatting",
        "Gameplay",
        "BRB",
        "Starting soon",
        "Weekend",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let scenes = |name: &str| -> Vec<String> {
        from_template(name, &mine)
            .unwrap()
            .into_iter()
            .map(|part| part.scene)
            .collect()
    };
    assert_eq!(
        scenes("Gaming night"),
        ["Starting soon", "Gameplay", "BRB", "Gameplay", ""]
    );
    assert_eq!(
        scenes("Just chatting"),
        ["Starting soon", "Just chatting", ""]
    );
}

#[test]
fn closed_tips_are_kept() {
    let settings = Settings {
        seen_tips: vec!["deck".into(), "sounds".into()],
        ..Settings::default()
    };
    let back = deck_core::deck::parse(&settings.to_json())
        .unwrap()
        .settings;
    assert_eq!(back.seen_tips, ["deck", "sounds"]);
    assert!(Settings::default().to_json().get("seenTips").is_none());
}

// Show on and On the watch (final design, the key menu)

#[test]
fn where_a_key_shows_is_kept_and_read_back() {
    let data = json!({"version": 1, "pages": [{"name": "Main", "keys": [
        {"label": "Clip", "action": {"do": "replay.save"}, "hide_on": ["watch", "phone"], "on_watch": true},
        {"label": "Mark", "action": {"do": "chapter.add"}},
    ]}]});
    let settings = read(&data);
    let clip = first_key(&settings);
    assert!(!clip.shows_on("phone") && !clip.shows_on("watch"));
    assert!(clip.shows_on("pc") && clip.shows_on("mini") && clip.shows_on("tablet"));
    assert!(clip.on_watch);
    // Written in the menu's order, and only for a key that has them
    let written = clip.to_json();
    assert_eq!(written["hide_on"], json!(["phone", "watch"]));
    assert_eq!(written["on_watch"], true);
    let mark = settings.profiles[0].pages[0].keys[1].to_json();
    assert!(mark.get("hide_on").is_none() && mark.get("on_watch").is_none());
    // A copy shows where the key it came from shows
    let copy = clip.with_new_ids();
    assert_eq!(copy.hidden_on(), clip.hidden_on());
    assert!(copy.on_watch);
}

#[test]
fn a_key_is_shown_again_and_an_unknown_screen_is_left_alone() {
    let mut key = Key::new("Clip", Action::new("replay.save", &[]));
    key.set_shown_on("pc", false);
    key.set_shown_on("phone", false);
    key.set_shown_on("phone", false);
    assert_eq!(key.hidden_on(), ["phone", "pc"]);
    key.set_shown_on("phone", true);
    assert_eq!(key.hidden_on(), ["pc"]);
    key.set_shown_on("fridge", false);
    assert_eq!(key.hidden_on(), ["pc"]);
    assert!(
        key.shows_on("fridge"),
        "a screen it doesn't know shows every key"
    );
}

#[test]
fn a_wrong_show_on_list_is_refused_with_the_screens_it_takes() {
    let bad = json!({"version": 1, "pages": [{"name": "Main", "keys": [
        {"label": "Clip", "action": {"do": "replay.save"}, "hide_on": ["fridge"]},
    ]}]});
    assert!(problems(&bad)[0].contains("phone, tablet, mini, watch, pc, widgets"));
    let bad = json!({"version": 1, "pages": [{"name": "Main", "keys": [
        {"label": "Clip", "action": {"do": "replay.save"}, "on_watch": "yes"},
    ]}]});
    assert!(problems(&bad)[0].contains("true or false"));
}

#[test]
fn recent_actions_are_kept_and_unknown_ones_dropped() {
    let settings = read(&with_key(json!({"do": "replay.save"})));
    assert!(settings.to_json().get("recentActions").is_none());
    let mut data = settings.to_json();
    // One this version doesn't have, and one that left the list but works in older decks
    data["recentActions"] = json!(["replay.save", "gone.action", "zoom.mute", "scene"]);
    let kept = read(&data);
    assert_eq!(kept.recent_actions, ["replay.save", "scene"]);
    assert_eq!(
        kept.to_json()["recentActions"],
        json!(["replay.save", "scene"])
    );
}
