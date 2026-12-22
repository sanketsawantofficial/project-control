//! Times of day as this PC's own clock shows them: 9:30 PM or 21:30. Every time a person
//! reads or types goes through here, so the window never mixes the two. What is kept in a
//! file is always "21:30" (`stored`), whatever the PC shows.

use chrono::Timelike;
use std::sync::atomic::{AtomicBool, Ordering};

static TWENTY_FOUR: AtomicBool = AtomicBool::new(false);

/// Follow this PC's clock: true when Windows shows 21:30 instead of 9:30 PM.
pub fn follow(twenty_four: bool) {
    TWENTY_FOUR.store(twenty_four, Ordering::Relaxed);
}

/// Whether this PC shows 21:30 instead of 9:30 PM.
pub fn twenty_four() -> bool {
    TWENTY_FOUR.load(Ordering::Relaxed)
}

/// A time of day from minutes after midnight.
pub fn minute(minute: u32) -> String {
    written(minute, twenty_four())
}

/// The time of day of a moment on this PC's clock.
pub fn of(at: &impl Timelike) -> String {
    minute(at.hour() * 60 + at.minute())
}

/// The time of day of a moment in seconds since 1970; empty when there is no such moment.
pub fn at(seconds: i64) -> String {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_opt(seconds, 0)
        .single()
        .map(|at| of(&at))
        .unwrap_or_default()
}

/// A time kept as "21:30", as this PC shows it. Anything else comes back as it was.
pub fn shown(stored: &str) -> String {
    parse(stored).map_or_else(|| stored.to_string(), minute)
}

/// Minutes after midnight as they are kept in a file: "09:05".
pub fn stored(minute: u32) -> String {
    format!("{:02}:{:02}", minute / 60 % 24, minute % 60)
}

/// A time to show as an example of what to type, as this PC writes it.
pub fn example() -> String {
    minute(21 * 60 + 30)
}

/// Minutes after midnight from what a person types: "9:05", "09.05", "21:30", "9 pm",
/// "9:30 PM". None for anything else.
pub fn parse(text: &str) -> Option<u32> {
    let text = text.trim().to_lowercase().replace('.', ":");
    // "a.m." has become "a:m:"
    let text = text.replace("a:m:", "am").replace("p:m:", "pm");
    let (digits, half) = match (text.strip_suffix("am"), text.strip_suffix("pm")) {
        (Some(rest), _) => (rest.trim(), Some(false)),
        (_, Some(rest)) => (rest.trim(), Some(true)),
        _ => (text.as_str(), None),
    };
    let (hours, minutes) = match digits.split_once(':') {
        Some((hours, minutes)) if minutes.len() == 2 => (hours, minutes),
        Some(_) => return None,
        // An hour alone only says enough with am or pm after it
        None if half.is_some() => (digits, "0"),
        None => return None,
    };
    let number = |word: &str| -> Option<u32> {
        (!word.is_empty() && word.len() <= 2 && word.bytes().all(|b| b.is_ascii_digit()))
            .then(|| word.parse().ok())
            .flatten()
    };
    let (hours, minutes) = (number(hours)?, number(minutes)?);
    if minutes > 59 {
        return None;
    }
    let hours = match half {
        None => (hours < 24).then_some(hours)?,
        Some(afternoon) => {
            (1..=12).contains(&hours).then_some(())?;
            hours % 12 + if afternoon { 12 } else { 0 }
        }
    };
    Some(hours * 60 + minutes)
}

fn written(minute: u32, twenty_four: bool) -> String {
    let (hour, rest) = (minute / 60 % 24, minute % 60);
    if twenty_four {
        return format!("{hour:02}:{rest:02}");
    }
    let half = if hour < 12 { "AM" } else { "PM" };
    format!("{}:{rest:02} {half}", (hour + 11) % 12 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_is_written_the_way_the_pc_writes_it() {
        for (minute, twelve, full) in [
            (0, "12:00 AM", "00:00"),
            (9 * 60 + 5, "9:05 AM", "09:05"),
            (12 * 60, "12:00 PM", "12:00"),
            (21 * 60 + 30, "9:30 PM", "21:30"),
            (23 * 60 + 59, "11:59 PM", "23:59"),
        ] {
            assert_eq!(written(minute, false), twelve);
            assert_eq!(written(minute, true), full);
            assert_eq!(stored(minute), full);
            assert_eq!(parse(twelve), Some(minute));
            assert_eq!(parse(full), Some(minute));
        }
    }

    #[test]
    fn a_time_reads_however_it_is_typed() {
        for (typed, minute) in [
            ("9:05", 545),
            (" 09.05 ", 545),
            ("9pm", 21 * 60),
            ("9 PM", 21 * 60),
            ("12 am", 0),
            ("12:15 p.m.", 12 * 60 + 15),
        ] {
            assert_eq!(parse(typed), Some(minute), "{typed}");
        }
        for typed in [
            "", "9", "24:00", "9:60", "9:5", "13 pm", "0 am", "soon", "9:05:10", "+9:05",
        ] {
            assert_eq!(parse(typed), None, "{typed}");
        }
    }
}
