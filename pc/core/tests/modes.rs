//! Modes (final design, "Settings: modes"): the first mode that fits wins, a mode picked by
//! hand holds until the next trigger, and the settings file keeps them.

use deck_core::deck::Settings;
use deck_core::modes::{
    self, add_widget, add_widget_at, gallery, move_widget, plain_home, remove_widget,
    resize_widget, rows, starting_home, widget_name, widgets_from, Modes, Moment, Starts,
};

fn at<'a>(live: bool, front: &'a str, weekday: u8, minute: u32) -> Moment<'a> {
    Moment {
        live,
        front,
        weekday,
        minute,
    }
}

#[test]
fn a_new_settings_file_starts_with_four_modes_that_stay_still() {
    let settings = Settings::default();
    let names: Vec<&str> = settings.modes.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["Streaming", "Meetings", "Work", "Evening"]);
    assert!(
        !settings.modes_auto,
        "modes switch only once that's turned on"
    );
    // Not written to the file until changed, so the file stays as it was
    let data = settings.to_json();
    assert!(data.get("modes").is_none());
    assert!(data.get("home").is_none());
}

#[test]
fn the_first_mode_that_fits_wins() {
    let list = modes::starting_modes();
    // Tuesday 21:00, live, Teams in front: Streaming is first in the list
    let now = at(true, "ms-teams.exe", 1, 21 * 60);
    assert_eq!(modes::fitting(&list, &now).unwrap().id, "streaming");
    let now = at(false, "ms-teams.exe", 1, 21 * 60);
    assert_eq!(modes::fitting(&list, &now).unwrap().id, "meetings");
    let now = at(false, "chrome.exe", 1, 10 * 60);
    assert_eq!(modes::fitting(&list, &now).unwrap().id, "work");
    let now = at(false, "", 5, 10 * 60);
    assert!(modes::fitting(&list, &now).is_none(), "Saturday morning");
    // Evening runs past midnight, into the small hours
    let now = at(false, "", 2, 2 * 60);
    assert_eq!(modes::fitting(&list, &now).unwrap().id, "evening");
}

#[test]
fn modes_switch_on_edges_and_a_hand_pick_holds_until_the_next_one() {
    let list = modes::starting_modes();
    let mut on = Modes::new();
    assert!(
        on.tick(&list, false, &at(true, "", 1, 600)).is_none(),
        "off: nothing switches by itself"
    );
    let change = on.tick(&list, true, &at(false, "", 1, 600)).unwrap();
    assert_eq!(change.to.as_deref(), Some("work"));
    assert_eq!(change.why, "It's 9 am");
    // Picked by hand: Evening holds while Work still fits
    let picked = on.pick(&list, Some("evening")).unwrap();
    assert!(picked.by_hand);
    assert_eq!(picked.from.as_deref(), Some("work"));
    assert!(on.tick(&list, true, &at(false, "", 1, 601)).is_none());
    assert_eq!(on.current(), Some("evening"));
    // Teams comes to the front: Meetings wins, the hand pick ends
    let change = on
        .tick(&list, true, &at(false, "zoom.exe", 1, 602))
        .unwrap();
    assert_eq!(change.to.as_deref(), Some("meetings"));
    assert_eq!(change.why, "Zoom came to the front");
    // An unknown mode can't be picked
    assert!(on.pick(&list, Some("nope")).is_none());
    // No mode by hand
    assert_eq!(on.pick(&list, None).unwrap().to, None);
}

#[test]
fn a_removed_mode_goes_off() {
    let mut list = modes::starting_modes();
    let mut on = Modes::new();
    on.pick(&list, Some("evening")).unwrap();
    list.retain(|mode| mode.id != "evening");
    let change = on.tick(&list, false, &at(false, "", 1, 600)).unwrap();
    assert_eq!(change.to, None);
    assert_eq!(on.current(), None);
}

#[test]
fn the_settings_file_keeps_changed_modes_and_drops_bad_ones() {
    let mut settings = Settings::default();
    settings.modes[0].accent = "teal".into();
    settings.modes[1].starts = Starts::Apps(vec!["slack.exe".into()]);
    settings.modes_auto = true;
    settings.home.reverse();
    settings.notes = "Call the venue".into();
    let mut data = settings.to_json();
    // A broken mode, a repeat and an unknown widget are dropped; the rest load
    let list = data["modes"].as_array_mut().unwrap();
    list.push(serde_json::json!({"id": "Bad Id", "name": "x", "starts": {"live": true}}));
    list.push(list[0].clone());
    list[2]["home"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"kind": "rocket", "size": "s"}));
    let back = deck_core::deck::parse(&data).unwrap().settings;
    assert_eq!(back.modes.len(), 4);
    assert_eq!(back.modes[0].accent, "teal");
    assert_eq!(back.modes[1].starts, Starts::Apps(vec!["slack.exe".into()]));
    assert_eq!(back.modes[2].home, settings.modes[2].home);
    assert!(back.modes_auto);
    assert_eq!(back.home, settings.home);
    assert_eq!(back.notes, "Call the venue");
}

#[test]
fn modes_say_what_starts_them_in_plain_words() {
    let list = modes::starting_modes();
    let words: Vec<String> = list
        .iter()
        .map(|m| modes::starts_words(&m.starts))
        .collect();
    assert_eq!(
        words,
        [
            "When OBS starts streaming",
            "When Teams or Zoom is in front",
            "Weekdays 9 AM to 6 PM",
            "Every day 8 PM to 6 AM",
        ]
    );
    assert_eq!(modes::clock_words("09:30"), "9:30 AM");
    assert_eq!(modes::clock_words("00:00"), "12 AM");
}

#[test]
fn every_starting_home_has_panic_and_fills_its_rows() {
    for id in ["", "streaming", "meetings", "work", "evening"] {
        let home = starting_home(id);
        assert!(home.iter().any(|widget| widget.kind == "panic"), "{id}");
        for widget in &home {
            assert_ne!(widget_name(&widget.kind), "Widget", "{id}: {}", widget.kind);
        }
    }
    // The plain Home keeps today's look: the live timer beside Panic, then the figures,
    // the check beside the mic, What happened beside the phones, then the last stream
    let plain = plain_home();
    let sizes: Vec<&str> = plain.iter().map(|widget| widget.size.as_str()).collect();
    assert_eq!(
        rows(&sizes, true),
        vec![vec![0, 1], vec![2], vec![3, 4], vec![5, 6], vec![7]]
    );
    assert_eq!(rows(&sizes, false).len(), plain.len(), "narrow: one a row");
}

#[test]
fn rows_start_again_when_the_next_widget_doesnt_fit() {
    assert_eq!(
        rows(&["s", "s", "s", "m"], true),
        vec![vec![0, 1, 2], vec![3]]
    );
    assert_eq!(rows(&["m", "m", "s"], true), vec![vec![0], vec![1, 2]]);
    assert!(rows(&[], true).is_empty());
}

#[test]
fn arranging_moves_resizes_adds_and_never_removes_panic() {
    let mut home = starting_home("evening");
    let panic = home
        .iter()
        .position(|widget| widget.kind == "panic")
        .unwrap();
    assert!(!remove_widget(&mut home, panic), "Panic stays");
    assert!(move_widget(&mut home, panic, -1), "Panic can move");
    assert_eq!(home[panic - 1].kind, "panic");
    assert!(!move_widget(&mut home, 0, -1), "nothing before the first");
    let last = home.len() - 1;
    assert!(!move_widget(&mut home, last, 1), "nothing after the last");
    assert!(move_widget(&mut home, 0, 2));
    assert_eq!(home[2].kind, "song");
    assert!(resize_widget(&mut home, 2, "l"));
    assert!(!resize_widget(&mut home, 2, "l"), "already large");
    assert!(!resize_widget(&mut home, 2, "xl"));
    assert!(gallery(&home).contains(&"chat"));
    assert!(add_widget(&mut home, "chat"));
    assert!(!add_widget(&mut home, "chat"), "one of each");
    assert!(!add_widget(&mut home, "clock"), "unknown");
    let chat = home.len() - 1;
    assert_eq!(home[chat].size, "m");
    assert!(remove_widget(&mut home, chat));
    assert!(!gallery(&home).contains(&"song"));
}

#[test]
fn a_widget_dropped_from_the_gallery_takes_that_place() {
    let mut home = starting_home("evening");
    let count = home.len();
    assert!(add_widget_at(&mut home, "chat", 1));
    assert_eq!(home.len(), count + 1);
    assert_eq!(home[1].kind, "chat", "in the place it was dropped on");
    assert_eq!(home[2].kind, "lights", "the widget there moves on one");
    assert!(!add_widget_at(&mut home, "chat", 0), "one of each");
    assert!(
        add_widget_at(&mut home, "notes", 99),
        "past the last: at the end"
    );
    assert_eq!(home.last().unwrap().kind, "notes");
    assert!(!add_widget_at(&mut home, "clock", 0), "unknown");
}

#[test]
fn a_home_read_back_without_panic_gets_it_back() {
    let home = widgets_from(&serde_json::json!([{"kind": "song", "size": "l"}]));
    assert_eq!(home.len(), 2);
    assert_eq!(home[1].kind, "panic");
}

#[test]
fn a_call_while_live_is_offered_never_switched_to() {
    // Final design, "Phone: mode switched by itself": asks before switching away from
    // Streaming when a call starts while live. Meetings first in the list, to be sure.
    let mut list = modes::starting_modes();
    list.swap(0, 1);
    let mut on = Modes::new();
    let change = on.tick(&list, true, &at(true, "", 1, 1200)).unwrap();
    assert_eq!(change.to.as_deref(), Some("streaming"));
    assert!(on.offer_while_live(&list, &at(true, "", 1, 1200)).is_none());
    // Teams comes to the front while live: Streaming stays, Meetings is offered once
    assert!(on
        .tick(&list, true, &at(true, "ms-teams.exe", 1, 1201))
        .is_none());
    assert_eq!(on.current(), Some("streaming"));
    let offered = on.offer_while_live(&list, &at(true, "ms-teams.exe", 1, 1201));
    assert_eq!(offered.map(|mode| mode.id.as_str()), Some("meetings"));
    assert!(
        on.offer_while_live(&list, &at(true, "ms-teams.exe", 1, 1202))
            .is_none(),
        "once"
    );
    // The stream ends: Meetings fits, and comes on as usual
    let change = on
        .tick(&list, true, &at(false, "ms-teams.exe", 1, 1210))
        .unwrap();
    assert_eq!(change.to.as_deref(), Some("meetings"));
}
