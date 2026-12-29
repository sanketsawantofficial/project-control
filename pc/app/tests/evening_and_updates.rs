//! Small lines the final design asks for: Home's line in Evening mode, and Settings'
//! line on when the update check last heard from the website.

use chrono::{Local, TimeZone};
use deck_app::view::View;
use deck_app::words::{evening_line, update_checked_words};
use deck_core::calendar::Event;

#[test]
fn the_evening_line_names_tomorrows_first_event() {
    let now = Local.with_ymd_and_hms(2026, 12, 21, 20, 0, 0).unwrap();
    let mut view = View::default();
    assert_eq!(
        evening_line(&view, now),
        "Your evening. The deck, lights and music are below."
    );
    std::sync::Arc::make_mut(&mut view.settings).calendar_link =
        "https://example.com/cal.ics".into();
    assert_eq!(
        evening_line(&view, now),
        "Nothing on your calendar tomorrow."
    );
    let at = |h: u32| {
        Local
            .with_ymd_and_hms(2026, 12, 22, h, 30, 0)
            .unwrap()
            .timestamp()
    };
    view.calendar = vec![
        Event {
            title: "Holiday".into(),
            start: at(0) - 1800,
            end: at(23),
            all_day: true,
            call: false,
            join: None,
        },
        Event {
            title: "Lunch".into(),
            start: at(13),
            end: at(14),
            all_day: false,
            call: false,
            join: None,
        },
        Event {
            title: "Standup".into(),
            start: at(9),
            end: at(10),
            all_day: false,
            call: true,
            join: None,
        },
    ];
    assert_eq!(
        evening_line(&view, now),
        "Tomorrow starts with Standup at 9:30 AM."
    );
}

#[test]
fn the_update_line_says_when_it_last_checked_or_that_there_is_no_internet() {
    let now = Local.with_ymd_and_hms(2026, 12, 21, 20, 0, 0).unwrap();
    let today = Local
        .with_ymd_and_hms(2026, 12, 21, 9, 5, 0)
        .unwrap()
        .timestamp();
    let before = Local
        .with_ymd_and_hms(2026, 12, 19, 18, 0, 0)
        .unwrap()
        .timestamp();
    assert_eq!(update_checked_words(false, Some(today), false, now), "");
    assert_eq!(update_checked_words(true, None, false, now), "");
    assert_eq!(
        update_checked_words(true, Some(today), false, now),
        "Last checked today at 9:05 AM"
    );
    assert_eq!(
        update_checked_words(true, Some(before), true, now),
        "Couldn't check: no internet. Last checked 19 Dec at 6:00 PM"
    );
    assert_eq!(
        update_checked_words(true, None, true, now),
        "Couldn't check: no internet. Not checked yet"
    );
}
