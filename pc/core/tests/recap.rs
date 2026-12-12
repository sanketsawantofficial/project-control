//! After the stream: the marks as YouTube chapters, and the recap's file.

use deck_core::recap::{chapters, clock, Moment, Recap};

fn mark(at: i64, name: &str) -> Moment {
    Moment {
        at,
        name: name.into(),
        from: "Mark key".into(),
    }
}

#[test]
fn times_are_written_as_youtube_reads_them() {
    assert_eq!(clock(0), "00:00");
    assert_eq!(clock(492), "08:12");
    assert_eq!(clock(3903), "1:05:03");
    assert_eq!(clock(-5), "00:00");
}

#[test]
fn marks_become_chapters_from_00_00() {
    let found = chapters(
        &[mark(492, "First match"), mark(1900, "Clutch round")],
        Some(4000),
    );
    assert_eq!(
        found.lines,
        ["00:00 Intro", "08:12 First match", "31:40 Clutch round"]
    );
    assert!(found.notes.is_empty(), "{:?}", found.notes);
}

#[test]
fn a_mark_in_the_first_ten_seconds_starts_at_00_00() {
    let found = chapters(
        &[mark(4, "Hello"), mark(60, "Game"), mark(120, "Chat")],
        None,
    );
    assert_eq!(found.lines[0], "00:00 Hello");
    assert_eq!(found.lines.len(), 3);
}

#[test]
fn marks_too_close_together_are_left_out_and_said() {
    let found = chapters(
        &[
            mark(100, "A"),
            mark(105, "B"),
            mark(300, "C"),
            mark(395, "D"),
        ],
        Some(400),
    );
    assert_eq!(found.lines, ["00:00 Intro", "01:40 A", "05:00 C"]);
    assert_eq!(
        found.notes,
        ["2 moments were under 10 seconds after another, so they're left out."]
    );
}

#[test]
fn too_few_chapters_say_what_youtube_needs() {
    let found = chapters(&[], None);
    assert!(found.lines.is_empty());
    assert!(found.notes[0].starts_with("YouTube needs 3 chapters"));
    let found = chapters(&[mark(0, "")], None);
    assert_eq!(found.lines, ["00:00 Untitled"]);
}

#[test]
fn a_recap_survives_its_file() {
    let mut recap = Recap::new(1_800_000_000);
    recap.mark(1_800_000_060, "Mark key");
    recap.clip(1_800_000_070, r"C:\Videos\Replay 2026-12-04.mkv");
    recap.catch(1_800_000_080, "Talking while muted");
    recap.ended = Some(1_800_000_100);
    assert!(recap.rename(0, "  Boss fight "));
    assert!(!recap.rename(0, "   "));
    assert_eq!(recap.clips[0].name, "Replay 2026-12-04");
    assert_eq!(recap.length(), Some(100));
    let back = Recap::from_json(&recap.to_json()).unwrap();
    assert_eq!(back, recap);
    assert_eq!(back.marks[0].name, "Boss fight");
}

#[test]
fn recaps_are_kept_seven_days_newest_first() {
    let folder = std::env::temp_dir().join(format!("recaps-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let now = 1_800_000_000;
    for (started, ended) in [
        (now - 3600, now - 60),
        (now - 8 * 86400, now - 8 * 86400 + 60),
    ] {
        let mut recap = Recap::new(started);
        recap.ended = Some(ended);
        deck_core::recap::save(&folder, &recap).unwrap();
    }
    let mut live = Recap::new(now - 10);
    deck_core::recap::save(&folder, &live).unwrap();
    live.mark(now, "Mark key");
    deck_core::recap::save(&folder, &live).unwrap(); // the same stream, replaced
    let kept = deck_core::recap::load_all(&folder, now);
    assert_eq!(
        kept.iter().map(|r| r.started).collect::<Vec<_>>(),
        [now - 10, now - 3600]
    );
    assert_eq!(kept[0].marks.len(), 1);
    assert_eq!(
        std::fs::read_dir(&folder).unwrap().count(),
        2,
        "the old one is gone"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_recap_keeps_each_scene_once_and_how_long_it_was_on() {
    let mut recap = Recap::new(1_800_000_000);
    assert!(recap.scene(1_800_000_000, "Starting soon"));
    assert!(!recap.scene(1_800_000_010, "Starting soon")); // the same scene: not again
    assert!(recap.scene(1_800_000_300, "Gameplay"));
    assert!(!recap.scene(1_800_000_400, ""));
    assert!(recap.scene(1_800_004_900, "BRB"));
    recap.ended = Some(1_800_005_000);
    let stretches: Vec<(String, i64)> = recap
        .stretches(0)
        .into_iter()
        .map(|s| (s.scene, s.seconds))
        .collect();
    assert_eq!(
        stretches,
        [
            ("Starting soon".to_string(), 300),
            ("Gameplay".to_string(), 4600),
            ("BRB".to_string(), 100)
        ]
    );
    // While live it runs to now; the file keeps the scenes
    let mut live = recap.clone();
    live.ended = None;
    assert_eq!(live.stretches(1_800_004_950).last().unwrap().seconds, 50);
    assert_eq!(Recap::from_json(&recap.to_json()).unwrap(), recap);
}

#[test]
fn scene_changes_and_marks_make_the_chapters_and_vertical_has_its_own() {
    let mut recap = Recap::new(1000);
    recap.scene(1000, "Starting soon");
    recap.scene(1180, "Gameplay");
    recap.mark(1600, "Mark key");
    recap.scene(2200, "Just chatting");
    recap.vertical_scene(1060, 1060, "V: Talk");
    recap.vertical_scene(1500, 1060, "V: Game");
    // The same scene again is not a change
    assert!(!recap.vertical_scene(1600, 1060, "V: Game"));
    recap.ended = Some(4000);
    assert_eq!(
        recap.chapters().lines,
        [
            "00:00 Starting soon",
            "03:00 Gameplay",
            "10:00 Mark 1",
            "20:00 Just chatting"
        ]
    );
    assert_eq!(
        recap.vertical_chapters().lines,
        ["00:00 V: Talk", "07:20 V: Game"]
    );
    assert_eq!(recap.vertical_chapters().notes.len(), 1);
    let read = Recap::from_json(&recap.to_json()).unwrap();
    assert_eq!(read, recap);
    // A new vertical start begins its list again
    recap.vertical_scene(3000, 2900, "V: Outro");
    assert_eq!(recap.vertical.len(), 1);
}

#[test]
fn every_scene_change_is_listed_even_quick_ones() {
    // Chapters leave out a change under 10 s after another; the full list keeps it (plan 6.46)
    let mut recap = Recap::new(1000);
    recap.scene(1000, "Starting soon");
    recap.scene(1180, "Gameplay");
    recap.scene(1185, "BRB");
    recap.scene(1300, "Gameplay");
    recap.vertical_scene(1060, 1060, "V: Talk");
    recap.ended = Some(4000);
    assert_eq!(
        recap.scene_list(false),
        "00:00 Starting soon\n03:00 Gameplay\n03:05 BRB\n05:00 Gameplay"
    );
    assert!(!recap
        .chapters()
        .lines
        .iter()
        .any(|line| line.ends_with("BRB")));
    assert_eq!(recap.scene_list(true), "00:00 V: Talk");
    assert_eq!(Recap::new(1000).scene_list(false), "");
}
