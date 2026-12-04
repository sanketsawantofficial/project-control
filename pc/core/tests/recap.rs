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
        ["2 marks were under 10 seconds after another, so they're left out."]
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
    recap.dropped = Some(3);
    assert!(recap.rename(0, "  Boss fight "));
    assert!(!recap.rename(0, "   "));
    assert_eq!(recap.clips[0].name, "Replay 2026-12-04");
    assert_eq!(recap.length(), Some(100));
    let back = Recap::from_json(&recap.to_json()).unwrap();
    assert_eq!(back, recap);
    assert_eq!(back.marks[0].name, "Boss fight");
}
