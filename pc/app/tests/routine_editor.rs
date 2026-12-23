//! The Routines page's editor (module 76).

use deck_app::routine_editor::{days_words, when_words, RoutineEditor, DAYS_WORDS, WHEN_WORDS};
use deck_core::routines::When;

#[test]
fn a_new_routine_needs_a_step_before_it_saves() {
    let editor = RoutineEditor::new_routine();
    assert!(editor.new);
    assert_eq!(editor.draft.when, When::KeyOnly);
    let problems = editor.check().unwrap_err();
    assert_eq!(problems, ["Add a step: what the routine does"]);
}

#[test]
fn steps_are_filled_in_and_checked_like_a_keys() {
    let mut editor = RoutineEditor::new_routine();
    editor.set_name("  Start the show ");
    editor.add_step("scene").unwrap();
    let problems = editor.check().unwrap_err();
    assert!(problems[0].starts_with("Step 1: "), "{problems:?}");
    editor.set_field("name", "Starting soon").unwrap();
    editor.add_step("wait").unwrap();
    editor.set_field("seconds", "3").unwrap();
    editor.add_step("replay.save").unwrap();
    assert_eq!(editor.step, 2);
    editor.move_step(-1);
    assert_eq!(editor.draft.steps[1].id, "replay.save");
    editor.select_step(2);
    editor.set_field("seconds", "9999").unwrap();
    let problems = editor.check().unwrap_err();
    assert!(problems[0].starts_with("Step 3: seconds"), "{problems:?}");
    editor.set_field("seconds", "2").unwrap();
    let routine = editor.check().unwrap();
    assert_eq!(routine.name, "Start the show");
    assert_eq!(routine.steps.len(), 3);
    editor.remove_step();
    assert_eq!(editor.draft.steps.len(), 2);
    assert!(editor.set_field("nope", "x").is_err());
}

#[test]
fn when_a_time_or_program_is_typed() {
    let mut editor = RoutineEditor::new_routine();
    editor.add_step("replay.save").unwrap();
    editor.set_when("At a time of day");
    editor.set_time("21:3");
    assert!(editor.check().is_err(), "not a whole time yet");
    editor.set_time("21:03");
    editor.set_days("Weekdays");
    assert_eq!(
        editor.draft.when,
        When::Time {
            minute: 21 * 60 + 3,
            days: vec![0, 1, 2, 3, 4]
        }
    );
    editor.set_time("25:00");
    assert!(editor.check().is_err(), "a time that isn't one");
    editor.set_time("21:30");
    assert_eq!(
        editor.check().unwrap().when.words(),
        "At 9:30 PM on weekdays"
    );

    editor.set_when("A program opens");
    assert!(editor.check().is_err(), "no program yet");
    editor.set_app("Zoom");
    assert_eq!(editor.draft.when, When::AppOpens("zoom.exe".into()));
    editor.set_when("A program comes to the front");
    assert_eq!(
        editor.draft.when,
        When::AppFront("zoom.exe".into()),
        "kept when the kind changes"
    );
    editor.set_when("I go live");
    assert_eq!(editor.draft.when, When::GoLive);
}

#[test]
fn every_when_and_days_choice_reads_back() {
    let mut editor = RoutineEditor::new_routine();
    editor.set_app("obs64.exe");
    for words in WHEN_WORDS {
        editor.set_when(words);
        assert_eq!(when_words(&editor.draft.when), words);
    }
    editor.set_when("At a time of day");
    for words in DAYS_WORDS {
        editor.set_days(words);
        let When::Time { days, .. } = &editor.draft.when else {
            unreachable!()
        };
        assert_eq!(days_words(days), words);
    }
}

#[test]
fn an_existing_routine_opens_with_what_it_had() {
    let mut first = RoutineEditor::new_routine();
    first.add_step("replay.save").unwrap();
    first.set_when("At a time of day");
    first.set_time("07:15");
    let saved = first.check().unwrap();
    let editor = RoutineEditor::edit(&saved);
    assert!(!editor.new);
    assert_eq!(editor.time, "7:15 AM", "as this PC's clock writes it");
    assert_eq!(editor.draft, saved);
}

#[test]
fn every_starter_routine_has_a_when_and_one_known_step() {
    use deck_app::routine_editor::{starter, STARTERS};
    for (i, words) in STARTERS.iter().enumerate() {
        let routine = starter(i, &[]).expect("a starter");
        assert_eq!(routine.name, *words);
        assert!(routine.on);
        assert_eq!(routine.steps.len(), 1);
        assert!(
            deck_core::actions::action_type(&routine.steps[0].id).is_some(),
            "{words}"
        );
        assert_ne!(routine.when, deck_core::routines::When::KeyOnly);
    }
    assert!(starter(STARTERS.len(), &[]).is_none());
}
