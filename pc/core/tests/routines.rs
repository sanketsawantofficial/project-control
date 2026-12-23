//! Routines (module 76): the file format and the watcher that says when one is due.

use deck_core::deck::{parse, Action, Settings};
use deck_core::routines::{remember, Due, Routine, Run, Seen, Watcher, When};
use serde_json::{json, Value};

fn read(data: &Value) -> (Settings, bool) {
    let parsed = parse(data).unwrap_or_else(|error| panic!("{error}"));
    (parsed.settings, parsed.changed)
}

fn file(routines: Value) -> Value {
    json!({"version": 1, "pages": [{"name": "Main", "keys": []}], "routines": routines})
}

fn routine(id: &str, when: When) -> Routine {
    Routine {
        id: id.into(),
        name: format!("Routine {id}"),
        on: true,
        when,
        steps: vec![Action::new("replay.save", &[])],
        waits_while_live: false,
    }
}

fn seen() -> Seen {
    Seen {
        day: 20_000,
        minute: 9 * 60,
        weekday: 0,
        ..Seen::default()
    }
}

fn ids(due: &[Due]) -> Vec<&str> {
    due.iter().map(|due| due.id.as_str()).collect()
}

#[test]
fn routines_are_kept_in_the_settings_file() {
    let settings = Settings {
        routines: vec![
            Routine {
                id: "a".into(),
                name: "Start the day".into(),
                on: false,
                when: When::Time {
                    minute: 9 * 60 + 5,
                    days: vec![0, 1, 2, 3, 4],
                },
                steps: vec![
                    Action::new("scene", &[("name", "Desk")]),
                    Action::new("wait", &[("seconds", "2")]),
                ],
                waits_while_live: true,
            },
            routine("b", When::AppOpens("zoom.exe".into())),
            routine("c", When::GoLive),
        ],
        ..Settings::default()
    };
    let data = settings.to_json();
    assert_eq!(
        data["routines"][0]["when"],
        json!({"on": "time", "at": "09:05", "days": [0, 1, 2, 3, 4]})
    );
    assert_eq!(data["routines"][0]["on"], false);
    assert_eq!(data["routines"][0]["waitWhileLive"], true);
    assert!(
        data["routines"][1].get("on").is_none(),
        "only what's off is written"
    );
    let (back, changed) = read(&data);
    assert_eq!(back.routines, settings.routines);
    assert!(!changed);
    assert!(Settings::default().to_json().get("routines").is_none());
}

#[test]
fn a_routine_that_cant_be_used_is_left_out_and_the_rest_load() {
    let (settings, changed) = read(&file(json!([
        {"id": "ok", "name": "Good", "when": {"on": "go-live"}, "steps": [{"do": "replay.save"}]},
        {"id": "x1", "name": "No steps", "when": {"on": "go-live"}, "steps": []},
        {"id": "x2", "name": "Odd step", "when": {"on": "go-live"}, "steps": [{"do": "explode"}]},
        {"id": "x3", "name": "Odd time", "when": {"on": "time", "at": "25:00"}, "steps": [{"do": "replay.save"}]},
        {"id": "x4", "name": "", "when": {"on": "key"}, "steps": [{"do": "replay.save"}]},
        {"id": "ok", "name": "Same id", "when": {"on": "key"}, "steps": [{"do": "replay.save"}]},
    ])));
    let names: Vec<&str> = settings.routines.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["Good", "Same id"]);
    assert_ne!(settings.routines[1].id, "ok", "a taken id gets a new one");
    assert!(changed, "the file is saved again without the bad ones");
    let (none, _) = read(&file(json!("not a list")));
    assert!(none.routines.is_empty());
}

#[test]
fn every_day_is_written_as_no_days() {
    let when = When::from_json(&json!({"on": "time", "at": "7:30", "days": [6, 5, 4, 3, 2, 1, 0]}));
    assert_eq!(
        when,
        Some(When::Time {
            minute: 450,
            days: vec![]
        })
    );
    assert_eq!(
        When::from_json(&json!({"on": "time", "at": "7:30", "days": [9]})),
        None
    );
    assert_eq!(
        When::from_json(&json!({"on": "app-opens", "app": "  Zoom.EXE "})),
        Some(When::AppOpens("zoom.exe".into()))
    );
    assert_eq!(When::from_json(&json!({"on": "app-opens"})), None);
}

#[test]
fn the_when_line_reads_plainly() {
    let weekdays = When::Time {
        minute: 540,
        days: vec![0, 1, 2, 3, 4],
    };
    assert_eq!(weekdays.words(), "At 9:00 AM on weekdays");
    assert_eq!(
        When::Time {
            minute: 1290,
            days: vec![5, 6]
        }
        .words(),
        "At 9:30 PM at weekends"
    );
    assert_eq!(
        When::Time {
            minute: 0,
            days: vec![0, 2]
        }
        .words(),
        "At 12:00 AM on Mon, Wed"
    );
    assert_eq!(When::AppOpens("zoom.exe".into()).words(), "When Zoom opens");
    assert_eq!(
        When::AppFront("obs64.exe".into()).words(),
        "When OBS comes to the front"
    );
    assert_eq!(When::KeyOnly.words(), "Only when you run it");
}

#[test]
fn the_first_look_only_records() {
    let routines = vec![
        routine("live", When::GoLive),
        routine("zoom", When::AppOpens("zoom.exe".into())),
        routine("front", When::AppFront("zoom.exe".into())),
        routine("phone", When::PhoneConnects),
        routine(
            "nine",
            When::Time {
                minute: 540,
                days: vec![],
            },
        ),
    ];
    let mut watcher = Watcher::new();
    let mut now = seen();
    now.live = true;
    now.front = "zoom.exe".into();
    now.running = Some(vec!["zoom.exe".into()]);
    now.phones = vec!["p1".into()];
    assert!(
        watcher.tick(&routines, &now).is_empty(),
        "already live, Zoom open: nothing runs"
    );
    assert!(watcher.tick(&routines, &now).is_empty(), "nothing new");
}

#[test]
fn each_when_fires_once_on_its_edge() {
    let routines = vec![
        routine("live", When::GoLive),
        routine("ended", When::StreamEnds),
        routine("zoom", When::AppOpens("zoom.exe".into())),
        routine("front", When::AppFront("zoom.exe".into())),
        routine("phone", When::PhoneConnects),
        routine("key", When::KeyOnly),
    ];
    let mut watcher = Watcher::new();
    let mut now = seen();
    now.running = Some(vec![]);
    watcher.tick(&routines, &now);

    now.live = true;
    assert_eq!(ids(&watcher.tick(&routines, &now)), ["live"]);
    assert!(watcher.tick(&routines, &now).is_empty());

    now.running = Some(vec!["Zoom.exe".into()]);
    let due = watcher.tick(&routines, &now);
    assert_eq!(ids(&due), ["zoom"]);
    assert_eq!(due[0].why, "Zoom opened");
    // A look without the running list changes nothing
    now.running = None;
    assert!(watcher.tick(&routines, &now).is_empty());
    now.running = Some(vec!["zoom.exe".into()]);
    assert!(
        watcher.tick(&routines, &now).is_empty(),
        "still open: not again"
    );

    now.front = "zoom.exe".into();
    assert_eq!(ids(&watcher.tick(&routines, &now)), ["front"]);
    now.front = String::new(); // unknown for a moment
    assert!(watcher.tick(&routines, &now).is_empty());
    now.front = "zoom.exe".into();
    assert!(
        watcher.tick(&routines, &now).is_empty(),
        "it never left the front"
    );

    now.phones = vec!["p1".into()];
    assert_eq!(ids(&watcher.tick(&routines, &now)), ["phone"]);
    now.phones = vec![];
    assert!(watcher.tick(&routines, &now).is_empty());

    now.live = false;
    assert_eq!(ids(&watcher.tick(&routines, &now)), ["ended"]);
}

#[test]
fn a_time_fires_once_in_its_minute_on_its_days() {
    let routines = vec![routine(
        "nine",
        When::Time {
            minute: 540,
            days: vec![0],
        },
    )];
    let mut watcher = Watcher::new();
    let mut now = seen();
    now.minute = 539;
    watcher.tick(&routines, &now);
    now.minute = 540;
    let due = watcher.tick(&routines, &now);
    assert_eq!(ids(&due), ["nine"]);
    assert_eq!(due[0].why, "At 9:00 AM");
    assert!(
        watcher.tick(&routines, &now).is_empty(),
        "once a minute, not every second"
    );
    // Tuesday, same time: not its day
    now.day += 1;
    now.weekday = 1;
    assert!(watcher.tick(&routines, &now).is_empty());
    // Next Monday
    now.day += 6;
    now.weekday = 0;
    assert_eq!(ids(&watcher.tick(&routines, &now)), ["nine"]);
}

#[test]
fn starting_up_inside_the_minute_runs_nothing() {
    let routines = vec![routine(
        "nine",
        When::Time {
            minute: 540,
            days: vec![],
        },
    )];
    let mut watcher = Watcher::new();
    assert!(watcher.tick(&routines, &seen()).is_empty());
    assert!(watcher.tick(&routines, &seen()).is_empty());
}

#[test]
fn a_routine_turned_off_never_fires() {
    let mut off = routine("live", When::GoLive);
    off.on = false;
    let routines = vec![off];
    let mut watcher = Watcher::new();
    let mut now = seen();
    watcher.tick(&routines, &now);
    now.live = true;
    assert!(watcher.tick(&routines, &now).is_empty());
    assert!(!Watcher::wants_running(&[routine("z", When::GoLive)]));
    assert!(Watcher::wants_running(&[routine(
        "z",
        When::AppOpens("zoom.exe".into())
    )]));
}

#[test]
fn a_routine_not_for_streaming_waits_while_live_then_runs_once() {
    let mut work = routine("work", When::AppOpens("zoom.exe".into()));
    work.waits_while_live = true;
    let routines = vec![work, routine("ended", When::StreamEnds)];
    let mut watcher = Watcher::new();
    let mut now = seen();
    now.live = true;
    now.running = Some(vec![]);
    watcher.tick(&routines, &now);

    now.running = Some(vec!["zoom.exe".into()]);
    let due = watcher.tick(&routines, &now);
    assert_eq!(ids(&due), ["work"]);
    assert!(due[0].held, "said as waiting, not run");
    assert_eq!(watcher.waiting(), ["work"]);
    // Zoom closes and opens again: still one wait
    now.running = Some(vec![]);
    watcher.tick(&routines, &now);
    now.running = Some(vec!["zoom.exe".into()]);
    assert!(watcher.tick(&routines, &now).is_empty());

    now.live = false;
    let due = watcher.tick(&routines, &now);
    assert_eq!(
        ids(&due),
        ["work", "ended"],
        "the one that waited runs first"
    );
    assert!(!due[0].held);
    assert_eq!(due[0].why, "Zoom opened; waited for the stream to end");
    assert!(watcher.waiting().is_empty());
}

#[test]
fn a_go_live_routine_runs_as_you_go_live_even_if_set_to_wait() {
    let mut live = routine("live", When::GoLive);
    live.waits_while_live = true;
    let routines = vec![live];
    let mut watcher = Watcher::new();
    let mut now = seen();
    watcher.tick(&routines, &now);
    now.live = true;
    let due = watcher.tick(&routines, &now);
    assert_eq!(ids(&due), ["live"]);
    assert!(!due[0].held);
    assert!(watcher.waiting().is_empty());
}

#[test]
fn recent_runs_keep_the_last_twenty_newest_first() {
    let mut runs = Vec::new();
    for at in 0..25 {
        remember(
            &mut runs,
            Run {
                name: "R".into(),
                why: "You ran it".into(),
                at,
                ok: true,
                text: "Done".into(),
            },
        );
    }
    assert_eq!(runs.len(), 20);
    assert_eq!(runs[0].at, 24);
}

#[test]
fn a_routine_key_stands_alone_and_a_routine_never_starts_another() {
    let run = json!({"do": "routine.run", "name": "Start the day"});
    let (settings, _) = read(&json!({"version": 1, "pages": [{"name": "Main", "keys": [
        {"label": "Day", "action": run},
    ]}]}));
    assert_eq!(settings.profiles[0].pages[0].keys.len(), 1);
    assert!(settings.profiles[0].pages[0].keys[0].steps()[0].laptop_only());
    let error = parse(&json!({"version": 1, "pages": [{"name": "Main", "keys": [
        {"label": "Two", "steps": [run, {"do": "replay.save"}]},
    ]}]}))
    .unwrap_err();
    assert!(
        error.problems[0].contains("a key of its own"),
        "{:?}",
        error.problems
    );
    let (settings, changed) = read(&file(json!([
        {"id": "a", "name": "Loop", "when": {"on": "key"}, "steps": [run]},
    ])));
    assert!(settings.routines.is_empty());
    assert!(changed);
}

#[test]
fn recent_runs_are_kept_and_read_back() {
    let run = deck_core::routines::Run {
        name: "Start the day".into(),
        why: "At 9:00 AM".into(),
        at: 1_800_000_000,
        ok: false,
        text: "Step 2 of 4: OBS didn't answer in time".into(),
    };
    let text = deck_core::routines::write_runs(std::slice::from_ref(&run));
    assert_eq!(deck_core::routines::read_runs(&text), [run]);
    assert!(deck_core::routines::read_runs("not json").is_empty());
    assert!(deck_core::routines::read_runs("[{\"name\": 3}]").is_empty());
}

#[test]
fn routines_start_every_so_often_with_a_scene_a_recording_or_a_program_closing() {
    let routines = vec![
        routine("every", When::Every(30)),
        routine("scene", When::SceneOnAir("BRB".into())),
        routine("rec", When::RecordingStarts),
        routine("stop", When::RecordingStops),
        routine("closed", When::AppCloses("zoom.exe".into())),
    ];
    assert!(Watcher::wants_running(&routines));
    let mut watcher = Watcher::new();
    let mut now = Seen {
        scene: "Gameplay".into(),
        running: Some(vec!["Zoom.exe".into()]),
        minute: 9 * 60 + 29,
        ..seen()
    };
    assert!(watcher.tick(&routines, &now).is_empty(), "the first look");
    now.minute += 1;
    let due = watcher.tick(&routines, &now);
    assert_eq!(ids(&due), ["every"]);
    assert_eq!(due[0].why, "Every 30 minutes");
    assert!(watcher.tick(&routines, &now).is_empty(), "once a minute");
    now.scene = "BRB".into();
    now.recording = true;
    now.running = Some(vec!["notepad.exe".into()]);
    assert_eq!(
        ids(&watcher.tick(&routines, &now)),
        ["scene", "rec", "closed"]
    );
    // OBS closes and opens again on the same scene: nothing went on air
    now.scene = String::new();
    now.recording = false;
    assert_eq!(ids(&watcher.tick(&routines, &now)), ["stop"]);
    now.scene = "BRB".into();
    assert!(watcher.tick(&routines, &now).is_empty());
}

#[test]
fn the_new_starts_are_kept_and_read_back() {
    let starts = [
        When::Every(45),
        When::AppCloses("zoom.exe".into()),
        When::RecordingStarts,
        When::RecordingStops,
        When::SceneOnAir("Just Chatting".into()),
    ];
    for when in starts {
        assert_eq!(When::from_json(&when.to_json()), Some(when.clone()));
        assert!(!when.words().is_empty());
    }
    assert_eq!(When::Every(60).words(), "Every hour");
    assert_eq!(When::from_json(&json!({"on": "every", "minutes": 0})), None);
    assert_eq!(
        When::from_json(&json!({"on": "every", "minutes": 721})),
        None
    );
    assert_eq!(When::from_json(&json!({"on": "scene", "scene": " "})), None);
}
