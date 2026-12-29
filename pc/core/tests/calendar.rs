//! The calendar file as Google Calendar and Outlook write it (final design: Tomorrow on
//! Home, the next call on a tablet): one-off and repeating events, time zones and their
//! clock changes, skipped and moved repeats, cancelled ones, and links.

use chrono::{Local, NaiveDate, TimeZone, Utc};
use deck_core::calendar::{self, call_to_join, link, next_call, read};

fn utc(y: i32, m: u32, d: u32, h: u32, min: u32) -> i64 {
    Utc.with_ymd_and_hms(y, m, d, h, min, 0)
        .unwrap()
        .timestamp()
}

fn file(events: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Google Inc//Google Calendar 70.9054//EN\r\n\
BEGIN:VTIMEZONE\r\nTZID:America/New_York\r\n\
BEGIN:DAYLIGHT\r\nTZOFFSETFROM:-0500\r\nTZOFFSETTO:-0400\r\nTZNAME:EDT\r\nDTSTART:19700308T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=3;BYDAY=2SU\r\nEND:DAYLIGHT\r\n\
BEGIN:STANDARD\r\nTZOFFSETFROM:-0400\r\nTZOFFSETTO:-0500\r\nTZNAME:EST\r\nDTSTART:19701101T020000\r\nRRULE:FREQ=YEARLY;BYMONTH=11;BYDAY=1SU\r\nEND:STANDARD\r\n\
END:VTIMEZONE\r\n\
BEGIN:VTIMEZONE\r\nTZID:Asia/Kolkata\r\nBEGIN:STANDARD\r\nTZOFFSETFROM:+0530\r\nTZOFFSETTO:+0530\r\nTZNAME:IST\r\nDTSTART:19700101T000000\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n\
{events}END:VCALENDAR\r\n"
    )
}

#[test]
fn links_are_https_and_webcal_reads_as_https() {
    assert_eq!(link("  "), Ok(String::new()));
    assert_eq!(
        link("webcal://p01-calendars.icloud.com/x.ics"),
        Ok("https://p01-calendars.icloud.com/x.ics".into())
    );
    assert_eq!(
        link("https://calendar.google.com/calendar/ical/me/private-abc/basic.ics"),
        Ok("https://calendar.google.com/calendar/ical/me/private-abc/basic.ics".into())
    );
    assert!(
        link("http://example.com/cal.ics").is_err(),
        "never plain http"
    );
    assert!(link("-o C:/x https://a").is_err());
    assert!(link("https://a b").is_err());
    assert!(link("file:///C:/cal.ics").is_err());
}

#[test]
fn one_off_events_in_utc_and_in_a_zone() {
    let text = file(
        "BEGIN:VEVENT\r\nUID:a\r\nDTSTART:20261222T150000Z\r\nDTEND:20261222T153000Z\r\nSUMMARY:Design review\r\n\
LOCATION:https://meet.google.com/abc-defg-hij\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:b\r\nDTSTART;TZID=Asia/Kolkata:20261222T093000\r\nDTEND;TZID=Asia/Kolkata:20261222T100000\r\n\
SUMMARY:Team stand\\, up\r\n  daily\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:c\r\nDTSTART;TZID=America/New_York:20260710T090000\r\nDURATION:PT1H\r\nSUMMARY:Summer\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:d\r\nDTSTART:20261222T180000Z\r\nSUMMARY:Gone\r\nSTATUS:CANCELLED\r\nEND:VEVENT\r\n",
    );
    let events = read(&text, utc(2026, 12, 22, 0, 0), utc(2026, 12, 23, 0, 0)).unwrap();
    let titles: Vec<&str> = events.iter().map(|e| e.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Team stand, up daily", "Design review"],
        "a folded line joins; cancelled is left out"
    );
    assert_eq!(
        events[0].start,
        utc(2026, 12, 22, 4, 0),
        "9:30 in Kolkata is 4:00 UTC"
    );
    assert_eq!(events[0].end - events[0].start, 1800);
    assert!(events[1].call, "a Meet link is a call");
    assert!(!events[0].call);
    let summer = read(&text, utc(2026, 7, 10, 0, 0), utc(2026, 7, 11, 0, 0)).unwrap();
    assert_eq!(
        summer[0].start,
        utc(2026, 7, 10, 13, 0),
        "New York in July is UTC-4"
    );
    assert_eq!(summer[0].end - summer[0].start, 3600);
}

#[test]
fn repeats_follow_their_rule_and_the_clock_change() {
    let text = file(
        "BEGIN:VEVENT\r\nUID:weekly\r\nDTSTART;TZID=America/New_York:20200106T100000\r\nDTEND;TZID=America/New_York:20200106T103000\r\n\
RRULE:FREQ=WEEKLY;BYDAY=MO,WE,FR\r\nSUMMARY:Standup\r\nDESCRIPTION:Join: https://us02web.zoom.us/j/123\r\n\
EXDATE;TZID=America/New_York:20261104T100000\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:weekly\r\nRECURRENCE-ID;TZID=America/New_York:20261106T100000\r\n\
DTSTART;TZID=America/New_York:20261106T140000\r\nDTEND;TZID=America/New_York:20261106T143000\r\nSUMMARY:Standup (moved)\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:monthly\r\nDTSTART:20260105T120000Z\r\nRRULE:FREQ=MONTHLY;BYDAY=1TH;COUNT=24\r\nSUMMARY:Board\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:daily\r\nDTSTART:20101101T080000Z\r\nRRULE:FREQ=DAILY;INTERVAL=2\r\nSUMMARY:Pills\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:until\r\nDTSTART:20261101T090000Z\r\nRRULE:FREQ=DAILY;UNTIL=20261103T090000Z\r\nSUMMARY:Short\r\nEND:VEVENT\r\n",
    );
    // Monday 2 to Saturday 7 November 2026: the clock changes on Sunday 1 November
    let events = read(&text, utc(2026, 11, 2, 0, 0), utc(2026, 11, 7, 0, 0)).unwrap();
    let standups: Vec<(i64, &str)> = events
        .iter()
        .filter(|e| e.title.starts_with("Standup"))
        .map(|e| (e.start, e.title.as_str()))
        .collect();
    assert_eq!(
        standups,
        [
            (utc(2026, 11, 2, 15, 0), "Standup"),
            (utc(2026, 11, 6, 19, 0), "Standup (moved)"),
        ],
        "10:00 New York after the change is 15:00 UTC; Wednesday skipped; Friday moved to 2 PM"
    );
    assert!(
        events.iter().find(|e| e.title == "Standup").unwrap().call,
        "a Zoom link"
    );
    let board: Vec<i64> = events
        .iter()
        .filter(|e| e.title == "Board")
        .map(|e| e.start)
        .collect();
    assert_eq!(board, [utc(2026, 11, 5, 12, 0)], "the first Thursday");
    let pills = events.iter().filter(|e| e.title == "Pills").count();
    assert!(
        (2..=3).contains(&pills),
        "every other day, from 2010, still reaches 2026"
    );
    let short: Vec<i64> = events
        .iter()
        .filter(|e| e.title == "Short")
        .map(|e| e.start)
        .collect();
    assert_eq!(
        short,
        [utc(2026, 11, 2, 9, 0), utc(2026, 11, 3, 9, 0)],
        "until the 3rd"
    );
    // Before the change, 10:00 New York is 14:00 UTC
    let october = read(&text, utc(2026, 10, 26, 0, 0), utc(2026, 10, 27, 0, 0)).unwrap();
    assert_eq!(
        october.iter().find(|e| e.title == "Standup").unwrap().start,
        utc(2026, 10, 26, 14, 0)
    );
}

#[test]
fn tomorrow_the_next_call_and_all_day_events() {
    let now = Local.with_ymd_and_hms(2026, 12, 21, 20, 0, 0).unwrap();
    let tomorrow = |h: u32, m: u32| {
        Local
            .from_local_datetime(
                &NaiveDate::from_ymd_opt(2026, 12, 22)
                    .unwrap()
                    .and_hms_opt(h, m, 0)
                    .unwrap(),
            )
            .unwrap()
            .format("%Y%m%dT%H%M%S")
            .to_string()
    };
    let text = file(&format!(
        "BEGIN:VEVENT\r\nUID:x\r\nDTSTART:{}\r\nDTEND:{}\r\nSUMMARY:Dentist\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:y\r\nDTSTART;VALUE=DATE:20261222\r\nDTEND;VALUE=DATE:20261223\r\nSUMMARY:Holiday\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:z\r\nDTSTART:{}\r\nDTEND:{}\r\nSUMMARY:Call with Sam\r\nLOCATION:https://teams.microsoft.com/l/meetup-join/1\r\nEND:VEVENT\r\n",
        tomorrow(9, 30),
        tomorrow(10, 0),
        tomorrow(7, 0),
        tomorrow(7, 30),
    ));
    let from = now.timestamp();
    let events = read(&text, from, from + 2 * 86_400).unwrap();
    let list: Vec<&str> = calendar::tomorrow(&events, now)
        .iter()
        .map(|e| e.title.as_str())
        .collect();
    assert_eq!(
        list,
        ["Holiday", "Call with Sam", "Dentist"],
        "all-day first, then by time"
    );
    let call = next_call(&events, from).expect("the Teams call is within 12 hours");
    assert_eq!(call.title, "Call with Sam");
    assert!(
        next_call(&events, from + 13 * 3600).is_none(),
        "it started too long ago"
    );
    assert_eq!(calendar::clock(call.start), "7:00 AM");
}

/// The link one invite's words give, read as the app reads the calendar.
fn joined(lines: &str) -> Option<String> {
    let text = file(&format!(
        "BEGIN:VEVENT\r\nUID:a\r\nDTSTART:20261222T150000Z\r\nDTEND:20261222T153000Z\r\nSUMMARY:Call\r\n{lines}\r\nEND:VEVENT\r\n"
    ));
    let events = read(&text, utc(2026, 12, 22, 0, 0), utc(2026, 12, 23, 0, 0)).unwrap();
    events[0].join.clone()
}

#[test]
fn an_invites_join_link_is_found_among_its_other_links() {
    for (lines, wanted) in [
        // Google: the help page comes first here, and isn't a call
        (
            "DESCRIPTION:Learn more at https://support.google.com/a/users/answer/9282720\\n\\nJoin: https://meet.google.com/abc-defg-hij\\nOr dial: +1 555",
            "https://meet.google.com/abc-defg-hij",
        ),
        (
            "X-GOOGLE-CONFERENCE:https://meet.google.com/abc-defg-hij\r\nLOCATION:https://zoom.us/j/999",
            "https://meet.google.com/abc-defg-hij",
        ),
        // Zoom: its phone numbers' page first, then the password kept whole
        (
            "DESCRIPTION:Numbers: https://us02web.zoom.us/u/kd1\\nJoin Zoom Meeting\\nhttps://us02web.zoom.us/j/123456789?pwd=aB3.1\\n",
            "https://us02web.zoom.us/j/123456789?pwd=aB3.1",
        ),
        // Teams, with its options page before it, and folded over two lines
        (
            "DESCRIPTION:<https://teams.microsoft.com/meetingOptions/?organizerId=1> Join <https://teams.microsoft.com/l/meetup-join/19%3ameeting_x%40th\r\n read.v2/0?context=%7b%22Tid%22%3a%221%22%7d>",
            "https://teams.microsoft.com/l/meetup-join/19%3ameeting_x%40thread.v2/0?context=%7b%22Tid%22%3a%221%22%7d",
        ),
        (
            "LOCATION:Microsoft Teams Meeting\\; https://teams.live.com/meet/93012?p=xyz",
            "https://teams.live.com/meet/93012?p=xyz",
        ),
        // Webex in HTML, where & is &amp;
        (
            "DESCRIPTION:<a href=\"https://acme.webex.com/acme/j.php?MTID=m1&amp;x=2\">Join</a>",
            "https://acme.webex.com/acme/j.php?MTID=m1&x=2",
        ),
        ("LOCATION:(https://whereby.com/our-room).", "https://whereby.com/our-room"),
    ] {
        assert_eq!(joined(lines).as_deref(), Some(wanted), "{lines}");
    }
}

#[test]
fn a_link_that_only_looks_like_a_call_is_never_opened() {
    for lines in [
        "LOCATION:http://zoom.us/j/123",
        "LOCATION:https://zoom.us.evil.example/j/123",
        "LOCATION:https://notzoom.us/j/123",
        "LOCATION:https://zoom.us@evil.example/j/123",
        "LOCATION:https://zoom.us:8443/j/123",
        "LOCATION:https://evil.example/?next=https:zoom.us/j/123",
        "LOCATION:https://zoom.us\\\\evil.example/j/1",
        "LOCATION:https://zoom.us/download",
        "LOCATION:https://zoom.us/j/",
        "LOCATION:https://meet.google.com/new",
        "LOCATION:https://meet.google.com/",
        "LOCATION:https://teams.microsoft.com/meetingOptions/?x=1",
        "LOCATION:Room 4",
    ] {
        assert_eq!(joined(lines), None, "{lines}");
    }
    // A link inside another's address is read by its own site
    assert_eq!(
        joined("LOCATION:https://evil.example/?next=https://zoom.us/j/123").as_deref(),
        Some("https://zoom.us/j/123")
    );
}

#[test]
fn the_call_to_join_is_the_next_one_or_the_one_already_on() {
    let hour = |h: u32, m: u32| utc(2026, 12, 22, h, m);
    let event = |title: &str, start: i64, end: i64, call: bool| calendar::Event {
        title: title.into(),
        start,
        end,
        all_day: false,
        call,
        join: None,
    };
    let events = [
        event("Standup", hour(9, 0), hour(10, 0), true),
        event("Lunch", hour(9, 30), hour(13, 0), false),
        event("Review", hour(10, 0), hour(10, 30), true),
        event("Sam", hour(15, 0), hour(15, 30), true),
    ];
    let at = |h: u32, m: u32| call_to_join(&events, hour(h, m)).map(|e| e.title.as_str());
    assert_eq!(at(7, 0), Some("Standup"), "the next one, however early");
    assert_eq!(at(9, 5), Some("Standup"));
    assert_eq!(at(9, 40), Some("Standup"), "late, and it's still on");
    assert_eq!(at(9, 55), Some("Review"), "the next one is near");
    assert_eq!(at(10, 25), Some("Review"), "late for that one");
    assert_eq!(at(11, 0), Some("Sam"));
    assert_eq!(at(16, 0), None);
}

#[test]
fn not_a_calendar_says_so() {
    assert!(read("<html>Sign in</html>", 0, 1)
        .unwrap_err()
        .contains("didn't give a calendar"));
    assert_eq!(read(&file(""), 0, i64::MAX / 2), Ok(vec![]));
}
