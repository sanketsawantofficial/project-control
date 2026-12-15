//! Festive touches (plan 4.34): a Christmas look that comes on by itself from 1 December to
//! 6 January, by this PC's own date, and goes away on 7 January with no release. It only
//! decorates: no key, word, colour of state or safety screen changes. Settings › Look ›
//! Festive touches turns it off, on the PC and on paired phones. The phone and the website
//! use the same dates; tests/apps.test.mjs checks the three agree.

use std::sync::Mutex;

use chrono::{Datelike, NaiveDate};

/// A day the pictures pin, so they look the same whatever the calendar says.
static PINNED: Mutex<Option<NaiveDate>> = Mutex::new(None);

/// The first day, as (month, day).
pub const FROM: (u32, u32) = (12, 1);
/// The last day, as (month, day): the window runs over New Year.
pub const TO: (u32, u32) = (1, 6);

/// Whether a date falls inside the festive window.
pub fn in_window(date: NaiveDate) -> bool {
    let day = (date.month(), date.day());
    day >= FROM || day <= TO
}

/// Pins the day for pictures and tests; None goes back to this PC's own date.
pub fn pin_today(day: Option<NaiveDate>) {
    if let Ok(mut pinned) = PINNED.lock() {
        *pinned = day;
    }
}

/// Today, by this PC's clock, unless the pictures pinned a day.
pub fn today() -> NaiveDate {
    PINNED
        .lock()
        .ok()
        .and_then(|pinned| *pinned)
        .unwrap_or_else(|| chrono::Local::now().date_naive())
}

/// Whether the festive touches show today: the switch is on and the date is in the window.
pub fn on(festive: bool, today: NaiveDate) -> bool {
    festive && in_window(today)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn the_window_runs_over_new_year() {
        assert!(!in_window(date(2026, 11, 30)));
        assert!(in_window(date(2026, 12, 1)));
        assert!(in_window(date(2026, 12, 25)));
        assert!(in_window(date(2026, 12, 31)));
        assert!(in_window(date(2027, 1, 1)));
        assert!(in_window(date(2027, 1, 6)));
        assert!(!in_window(date(2027, 1, 7)));
        assert!(!in_window(date(2027, 7, 15)));
    }

    #[test]
    fn the_switch_turns_it_off() {
        assert!(on(true, date(2026, 12, 24)));
        assert!(!on(false, date(2026, 12, 24)));
        assert!(!on(true, date(2027, 3, 1)));
    }
}
