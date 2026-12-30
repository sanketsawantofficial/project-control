//! Your calendar (final design: Tomorrow on Home in Evening mode, and the next call on a
//! tablet in Meetings). The calendar is the private iCal link Google Calendar or Outlook
//! gives (a `.ics` address), read every 15 minutes on this PC and never sent anywhere.
//! This reads what a person's calendar app puts in that file: one-off and repeating
//! events, all-day events, time zones, skipped and moved repeats, and cancelled ones.

use std::collections::{BTreeMap, HashSet};

use chrono::{
    DateTime, Datelike, Duration, FixedOffset, Local, LocalResult, NaiveDate, NaiveDateTime,
    NaiveTime, TimeZone, Utc, Weekday,
};

/// One event in the window asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub title: String,
    /// Unix seconds; an all-day event starts at this PC's midnight
    pub start: i64,
    pub end: i64,
    pub all_day: bool,
    /// It has a video call link (Zoom, Teams, Meet, Webex)
    pub call: bool,
    /// The link that joins the call, for Join my next call; None when none could be read.
    /// It can hold the call's password, so it never leaves this PC.
    pub join: Option<String>,
}

/// The link as the app keeps it: https only; a `webcal://` link reads as https.
pub fn link(text: &str) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(String::new());
    }
    let lower = text.to_ascii_lowercase();
    let text = if lower.starts_with("webcal://") {
        format!("https://{}", &text["webcal://".len()..])
    } else {
        text.to_string()
    };
    if !text.to_ascii_lowercase().starts_with("https://")
        || text.len() > 2000
        || text.chars().any(|c| c.is_whitespace() || c.is_control())
        || text.len() <= "https://".len()
    {
        return Err(
            "Paste the calendar's private address in iCal format: it starts with https:// or webcal://"
                .into(),
        );
    }
    Ok(text)
}

/// The words in a calendar file that mean a video call.
const CALL_HOSTS: &[&str] = &[
    "zoom.us/",
    "teams.microsoft.com/",
    "teams.live.com/",
    "meet.google.com/",
    "webex.com/",
    "whereby.com/",
];

/// Whether a link joins a call, by its site (small letters) and the path after it. Invites
/// hold other links on the same sites (dial-in numbers, meeting options, help), and anyone
/// can write an invite, so only the shapes these apps make for joining count.
fn joins(host: &str, path: &str) -> bool {
    let on = |site: &str| {
        host.strip_suffix(site)
            .is_some_and(|before| before.is_empty() || before.ends_with('.'))
    };
    let starts = |starts: &[&str]| {
        starts
            .iter()
            .any(|start| path.len() > start.len() && path.starts_with(start))
    };
    let page = path.split(['?', '#']).next().unwrap_or_default();
    if on("zoom.us") {
        starts(&["/j/", "/w/", "/my/", "/s/", "/wc/join/"])
    } else if on("teams.microsoft.com") || on("teams.live.com") {
        starts(&["/l/meetup-join/", "/meet/"])
    } else if on("meet.google.com") {
        // abc-defg-hij, or a name a company gave its room
        let code: Vec<&str> = page.trim_matches('/').split('-').collect();
        starts(&["/lookup/"])
            || code.iter().map(|part| part.len()).eq([3, 4, 3])
                && code
                    .concat()
                    .chars()
                    .all(|letter| letter.is_ascii_alphabetic())
    } else if on("webex.com") {
        starts(&["/meet/", "/join/"])
            || page.ends_with("/j.php")
            || page.contains("/wbxmjs/joinservice/")
    } else if on("whereby.com") {
        let room = page.trim_matches('/');
        !room.is_empty() && !room.contains('/') && !["information", "user"].contains(&room)
    } else {
        false
    }
}

/// The first link in an event's words that joins a call: https only, on a call app's own
/// site, with nothing in it that could make it lead anywhere else.
fn join_link(words: &str) -> Option<String> {
    let mut rest = words;
    while let Some(at) = rest.find("https://") {
        let from = &rest[at..];
        let end = from
            .find(|c: char| {
                c.is_whitespace() || c.is_control() || "<>\"'`\\^{}|".contains(c) || !c.is_ascii()
            })
            .unwrap_or(from.len());
        rest = &from["https://".len()..];
        // A sentence's own full stop or bracket isn't the link's; HTML writes & as &amp;
        let link = from[..end]
            .trim_end_matches(['.', ',', ';', ':', ')', ']', '!'])
            .replace("&amp;", "&");
        let after = &link["https://".len()..];
        let (host, path) = after.split_at(after.find(['/', '?', '#']).unwrap_or(after.len()));
        // "zoom.us@elsewhere.com" and "zoom.us:8443" aren't the call app's site
        let plain = !host.is_empty()
            && host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
        if plain && link.len() <= 2000 && joins(&host.to_ascii_lowercase(), path) {
            return Some(link);
        }
    }
    None
}

#[derive(Clone, Debug)]
struct Prop {
    name: String,
    params: Vec<(String, String)>,
    value: String,
}

impl Prop {
    fn param(&self, name: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// Lines with their folds joined (a line starting with a space or tab goes on the last).
fn unfold(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if (raw.starts_with(' ') || raw.starts_with('\t')) && !lines.is_empty() {
            if let Some(last) = lines.last_mut() {
                last.push_str(&raw[1..]);
            }
        } else {
            lines.push(raw.to_string());
        }
    }
    lines
}

fn prop(line: &str) -> Option<Prop> {
    // The name and parameters end at the first colon outside quotes
    let mut quoted = false;
    let at = line.char_indices().find_map(|(at, c)| {
        if c == '"' {
            quoted = !quoted;
        }
        (c == ':' && !quoted).then_some(at)
    })?;
    let (head, value) = (&line[..at], &line[at + 1..]);
    let mut parts = head.split(';');
    let name = parts.next()?.trim().to_ascii_uppercase();
    let params = parts
        .filter_map(|part| {
            let (key, value) = part.split_once('=')?;
            Some((
                key.trim().to_ascii_uppercase(),
                value.trim().trim_matches('"').to_string(),
            ))
        })
        .collect();
    Some(Prop {
        name,
        params,
        value: value.to_string(),
    })
}

/// A text value as written: \n, \, \; and \\ put back.
fn text_value(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n' | 'N') => out.push(' '),
                Some(other) => out.push(other),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// One change of a time zone's offset: from when, by its own rule, to what.
#[derive(Clone, Debug)]
struct Turn {
    from: i32,
    to: i32,
    start: NaiveDateTime,
    month: Option<u32>,
    /// The nth weekday of the month (-1 for the last)
    day: Option<(i32, Weekday)>,
}

impl Turn {
    /// When it happens in a year, in the local time before it.
    fn in_year(&self, year: i32) -> Option<NaiveDateTime> {
        if year < self.start.year() {
            return None;
        }
        match (self.month, self.day) {
            (Some(month), Some((nth, weekday))) => {
                nth_weekday(year, month, nth, weekday).map(|date| date.and_time(self.start.time()))
            }
            _ if year == self.start.year() => Some(self.start),
            _ => None,
        }
    }
}

type Zones = BTreeMap<String, Vec<Turn>>;

/// The offset a zone has at a local time, by its turns; None when the zone isn't known.
fn offset_at(zones: &Zones, tzid: &str, at: NaiveDateTime) -> Option<FixedOffset> {
    let turns = zones.get(tzid)?;
    let mut best: Option<(NaiveDateTime, i32)> = None;
    for turn in turns {
        for year in [at.year() - 1, at.year()] {
            if let Some(when) = turn.in_year(year) {
                if when <= at && best.is_none_or(|(seen, _)| when > seen) {
                    best = Some((when, turn.to));
                }
            }
        }
    }
    let seconds = match best {
        Some((_, to)) => to,
        // Before the first turn: the first turn's "from"
        None => turns.iter().min_by_key(|turn| turn.start)?.from,
    };
    FixedOffset::east_opt(seconds)
}

fn nth_weekday(year: i32, month: u32, nth: i32, weekday: Weekday) -> Option<NaiveDate> {
    if nth > 0 {
        let first = NaiveDate::from_ymd_opt(year, month, 1)?;
        let shift = (7 + weekday.num_days_from_monday() as i64
            - first.weekday().num_days_from_monday() as i64)
            % 7;
        let date = first + Duration::days(shift + 7 * (nth as i64 - 1));
        (date.month() == month).then_some(date)
    } else {
        let next = if month == 12 {
            NaiveDate::from_ymd_opt(year + 1, 1, 1)?
        } else {
            NaiveDate::from_ymd_opt(year, month + 1, 1)?
        };
        let last = next - Duration::days(1);
        let shift = (7 + last.weekday().num_days_from_monday() as i64
            - weekday.num_days_from_monday() as i64)
            % 7;
        let date = last - Duration::days(shift + 7 * (-(nth as i64) - 1));
        (date.month() == month).then_some(date)
    }
}

fn weekday(text: &str) -> Option<Weekday> {
    Some(match text {
        "MO" => Weekday::Mon,
        "TU" => Weekday::Tue,
        "WE" => Weekday::Wed,
        "TH" => Weekday::Thu,
        "FR" => Weekday::Fri,
        "SA" => Weekday::Sat,
        "SU" => Weekday::Sun,
        _ => return None,
    })
}

/// "2SU", "-1FR" or "MO": the nth (0 for every) and the weekday.
fn by_day(text: &str) -> Option<(i32, Weekday)> {
    let text = text.trim();
    let split = text.len().checked_sub(2)?;
    let (nth, day) = text.split_at_checked(split)?;
    let nth = if nth.is_empty() {
        0
    } else {
        nth.trim_start_matches('+').parse().ok()?
    };
    Some((nth, weekday(day)?))
}

/// "+0530" or "-0800" in seconds.
fn utc_offset(text: &str) -> Option<i32> {
    let text = text.trim();
    let sign = match text.chars().next()? {
        '+' => 1,
        '-' => -1,
        _ => return None,
    };
    // Someone else's calendar can hold any letters here: `get`, never a slice that panics
    let hours: i32 = text.get(1..3)?.parse().ok()?;
    let minutes: i32 = text.get(3..5)?.parse().ok()?;
    let seconds: i32 = text.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(0);
    Some(sign * (hours * 3600 + minutes * 60 + seconds))
}

fn rule_map(value: &str) -> BTreeMap<String, String> {
    value
        .split(';')
        .filter_map(|part| {
            let (key, value) = part.split_once('=')?;
            Some((
                key.trim().to_ascii_uppercase(),
                value.trim().to_ascii_uppercase(),
            ))
        })
        .collect()
}

/// A time as written: a date (all day), UTC with Z, in a zone, or floating (this PC's).
#[derive(Clone, Copy, Debug)]
enum When {
    Date(NaiveDate),
    Utc(NaiveDateTime),
    Local(NaiveDateTime),
}

/// Where an event's times are: a zone from the file, or this PC's own.
#[derive(Clone, Debug)]
enum Place {
    Utc,
    Zone(String),
    Here,
}

fn when(value: &str, date_only: bool) -> Option<When> {
    let value = value.trim();
    if date_only || value.len() == 8 {
        return NaiveDate::parse_from_str(value.get(..8).unwrap_or(value), "%Y%m%d")
            .ok()
            .map(When::Date);
    }
    if let Some(utc) = value.strip_suffix('Z') {
        return NaiveDateTime::parse_from_str(utc, "%Y%m%dT%H%M%S")
            .ok()
            .map(When::Utc);
    }
    NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S")
        .ok()
        .map(When::Local)
}

fn place_of(prop: &Prop, zones: &Zones) -> Place {
    if prop.value.trim().ends_with('Z') {
        return Place::Utc;
    }
    match prop.param("TZID") {
        Some(tzid) if zones.contains_key(tzid) => Place::Zone(tzid.to_string()),
        _ => Place::Here,
    }
}

/// A local time in a place, as unix seconds (a time skipped by a clock change moves on an
/// hour; one that happens twice is the first).
fn seconds_at(at: NaiveDateTime, place: &Place, zones: &Zones) -> i64 {
    match place {
        Place::Utc => Utc.from_utc_datetime(&at).timestamp(),
        Place::Zone(tzid) => match offset_at(zones, tzid, at) {
            Some(offset) => match offset.from_local_datetime(&at) {
                LocalResult::Single(at) | LocalResult::Ambiguous(at, _) => at.timestamp(),
                LocalResult::None => at.and_utc().timestamp() - i64::from(offset.local_minus_utc()),
            },
            None => here(at),
        },
        Place::Here => here(at),
    }
}

fn here(at: NaiveDateTime) -> i64 {
    match Local.from_local_datetime(&at) {
        LocalResult::Single(at) | LocalResult::Ambiguous(at, _) => at.timestamp(),
        LocalResult::None => match Local.from_local_datetime(&(at + Duration::hours(1))) {
            LocalResult::Single(at) | LocalResult::Ambiguous(at, _) => at.timestamp(),
            LocalResult::None => at.and_utc().timestamp(),
        },
    }
}

/// "PT1H30M", "P1D": an event's length in seconds.
fn duration(text: &str) -> Option<i64> {
    let text = text.trim().trim_start_matches('+');
    let text = text.strip_prefix('P')?;
    let (days_part, time_part) = text.split_once('T').unwrap_or((text, ""));
    let mut total: i64 = 0;
    let mut number = String::new();
    for c in days_part.chars() {
        match c {
            '0'..='9' => number.push(c),
            'W' => total += number.drain(..).as_str().parse::<i64>().ok()? * 7 * 86_400,
            'D' => total += number.drain(..).as_str().parse::<i64>().ok()? * 86_400,
            _ => return None,
        }
    }
    for c in time_part.chars() {
        match c {
            '0'..='9' => number.push(c),
            'H' => total += number.drain(..).as_str().parse::<i64>().ok()? * 3600,
            'M' => total += number.drain(..).as_str().parse::<i64>().ok()? * 60,
            'S' => total += number.drain(..).as_str().parse::<i64>().ok()?,
            _ => return None,
        }
    }
    Some(total)
}

/// One VEVENT, read.
struct Raw {
    uid: String,
    title: String,
    start: When,
    place: Place,
    length: i64,
    all_day: bool,
    call: bool,
    join: Option<String>,
    rule: Option<BTreeMap<String, String>>,
    skipped: HashSet<i64>,
    moved_from: Option<i64>,
    cancelled: bool,
}

fn naive(at: When) -> NaiveDateTime {
    match at {
        When::Date(date) => date.and_time(NaiveTime::MIN),
        When::Utc(at) | When::Local(at) => at,
    }
}

fn seconds(at: When, place: &Place, zones: &Zones) -> i64 {
    match at {
        When::Date(date) => here(date.and_time(NaiveTime::MIN)),
        When::Utc(at) => Utc.from_utc_datetime(&at).timestamp(),
        When::Local(at) => seconds_at(at, place, zones),
    }
}

fn raw_event(props: &[Prop], zones: &Zones) -> Option<Raw> {
    let find = |name: &str| props.iter().find(|prop| prop.name == name);
    let start_prop = find("DTSTART")?;
    let date_only = start_prop.param("VALUE") == Some("DATE");
    let start = when(&start_prop.value, date_only)?;
    let place = place_of(start_prop, zones);
    let all_day = matches!(start, When::Date(_));
    let start_seconds = seconds(start, &place, zones);
    let length = if let Some(end) = find("DTEND") {
        let end_place = place_of(end, zones);
        let end_at = when(&end.value, end.param("VALUE") == Some("DATE"))?;
        (seconds(end_at, &end_place, zones) - start_seconds).max(0)
    } else if let Some(length) = find("DURATION").and_then(|prop| duration(&prop.value)) {
        length.max(0)
    } else if all_day {
        86_400
    } else {
        0
    };
    let mut skipped = HashSet::new();
    for exdate in props.iter().filter(|prop| prop.name == "EXDATE") {
        let exdate_place = place_of(exdate, zones);
        for value in exdate.value.split(',') {
            if let Some(at) = when(value, exdate.param("VALUE") == Some("DATE")) {
                skipped.insert(seconds(at, &exdate_place, zones));
            }
        }
    }
    let moved_from = find("RECURRENCE-ID").and_then(|prop| {
        let at = when(&prop.value, prop.param("VALUE") == Some("DATE"))?;
        Some(seconds(at, &place_of(prop, zones), zones))
    });
    let searched: String = [
        "LOCATION",
        "DESCRIPTION",
        "URL",
        "X-GOOGLE-CONFERENCE",
        "CONFERENCE",
    ]
    .iter()
    .filter_map(|name| find(name))
    .map(|prop| prop.value.to_ascii_lowercase())
    .collect::<Vec<_>>()
    .join(" ");
    // The call's own fields first, then the place, then the words around it
    let join = [
        "X-GOOGLE-CONFERENCE",
        "CONFERENCE",
        "LOCATION",
        "URL",
        "DESCRIPTION",
    ]
    .iter()
    .filter_map(|name| find(name))
    .find_map(|prop| join_link(&text_value(&prop.value)));
    let title = find("SUMMARY")
        .map(|prop| text_value(&prop.value))
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| "Busy".into());
    Some(Raw {
        uid: find("UID")
            .map(|prop| prop.value.clone())
            .unwrap_or_default(),
        title: title.chars().take(80).collect(),
        start,
        place,
        length,
        all_day,
        call: CALL_HOSTS.iter().any(|host| searched.contains(host)),
        join,
        rule: find("RRULE").map(|prop| rule_map(&prop.value)),
        skipped,
        moved_from,
        cancelled: find("STATUS")
            .is_some_and(|prop| prop.value.trim().eq_ignore_ascii_case("CANCELLED")),
    })
}

/// The starts of a repeating event, in its own local time, from its first up to `until`
/// (unix seconds), at most 5000 looked at. A daily or weekly one with no count starts near
/// `from`, so one that began years ago still reaches today.
fn repeats(raw: &Raw, zones: &Zones, from: i64, until: i64) -> Vec<i64> {
    let first = naive(raw.start);
    let at_seconds = |at: NaiveDateTime| match raw.start {
        When::Date(_) => here(at),
        When::Utc(_) => Utc.from_utc_datetime(&at).timestamp(),
        When::Local(_) => seconds_at(at, &raw.place, zones),
    };
    let Some(rule) = &raw.rule else {
        return vec![at_seconds(first)];
    };
    let every: i64 = rule
        .get("INTERVAL")
        .and_then(|n| n.parse().ok())
        .filter(|n| *n >= 1)
        .unwrap_or(1);
    let count: Option<usize> = rule.get("COUNT").and_then(|n| n.parse().ok());
    let last: Option<i64> = rule
        .get("UNTIL")
        .and_then(|value| match when(value, false)? {
            When::Date(date) => Some(here(date.and_time(NaiveTime::MIN)) + 86_399),
            When::Utc(at) => Some(Utc.from_utc_datetime(&at).timestamp()),
            When::Local(at) => Some(at_seconds(at)),
        });
    let days: Vec<(i32, Weekday)> = rule
        .get("BYDAY")
        .map(|list| list.split(',').filter_map(by_day).collect())
        .unwrap_or_default();
    let month_days: Vec<i32> = rule
        .get("BYMONTHDAY")
        .map(|list| {
            list.split(',')
                .filter_map(|n| n.trim().parse().ok())
                .collect()
        })
        .unwrap_or_default();
    let time = first.time();
    // Whole steps that end before `from` (with two days to spare), skipped at once
    let behind = (from - 2 * 86_400 - at_seconds(first)).max(0) / 86_400;
    let skip_days = |step_days: i64| -> i64 {
        if count.is_some() || step_days <= 0 {
            0
        } else {
            behind / step_days * step_days
        }
    };
    let mut out = Vec::new();
    let mut looked = 0;
    let mut push = |date: NaiveDate, out: &mut Vec<i64>| -> bool {
        let at = date.and_time(time);
        if at < first {
            return true;
        }
        looked += 1;
        let seconds = at_seconds(at);
        if looked > 5000 || seconds > until || last.is_some_and(|last| seconds > last) {
            return false;
        }
        if count.is_some_and(|count| out.len() >= count) {
            return false;
        }
        out.push(seconds);
        true
    };
    match rule.get("FREQ").map(String::as_str) {
        Some("DAILY") => {
            let mut date = first.date() + Duration::days(skip_days(every));
            while push(date, &mut out) {
                date += Duration::days(every);
            }
        }
        Some("WEEKLY") => {
            let mut weekdays: Vec<Weekday> = days.iter().map(|(_, day)| *day).collect();
            if weekdays.is_empty() {
                weekdays.push(first.weekday());
            }
            weekdays.sort_by_key(|day| day.num_days_from_monday());
            let mut monday = first.date()
                - Duration::days(i64::from(first.weekday().num_days_from_monday()))
                + Duration::days(skip_days(7 * every));
            'weeks: loop {
                for day in &weekdays {
                    let date = monday + Duration::days(i64::from(day.num_days_from_monday()));
                    if !push(date, &mut out) {
                        break 'weeks;
                    }
                }
                monday += Duration::weeks(every);
            }
        }
        Some("MONTHLY") => {
            let (mut year, mut month) = (first.year(), first.month());
            'months: loop {
                let mut dates: Vec<NaiveDate> = if !month_days.is_empty() {
                    month_days
                        .iter()
                        .filter_map(|day| month_day(year, month, *day))
                        .collect()
                } else if !days.is_empty() {
                    days.iter()
                        .flat_map(|(nth, day)| {
                            if *nth == 0 {
                                (1..=5)
                                    .filter_map(|n| nth_weekday(year, month, n, *day))
                                    .collect()
                            } else {
                                nth_weekday(year, month, *nth, *day)
                                    .into_iter()
                                    .collect::<Vec<_>>()
                            }
                        })
                        .collect()
                } else {
                    month_day(year, month, first.day() as i32)
                        .into_iter()
                        .collect()
                };
                dates.sort();
                for date in dates {
                    if !push(date, &mut out) {
                        break 'months;
                    }
                }
                let next = month as i64 - 1 + every;
                year += (next / 12) as i32;
                month = (next % 12) as u32 + 1;
                if year > first.year() + 50 {
                    break;
                }
            }
        }
        Some("YEARLY") => {
            let mut year = first.year();
            loop {
                if let Some(date) = NaiveDate::from_ymd_opt(year, first.month(), first.day()) {
                    if !push(date, &mut out) {
                        break;
                    }
                }
                year += every as i32;
                if year > first.year() + 200 {
                    break;
                }
            }
        }
        // A rule this doesn't read: its first time only, never a guess
        _ => out.push(at_seconds(first)),
    }
    out
}

fn month_day(year: i32, month: u32, day: i32) -> Option<NaiveDate> {
    if day > 0 {
        NaiveDate::from_ymd_opt(year, month, day as u32)
    } else {
        let next = if month == 12 {
            NaiveDate::from_ymd_opt(year + 1, 1, 1)?
        } else {
            NaiveDate::from_ymd_opt(year, month + 1, 1)?
        };
        let date = next + Duration::days(day as i64);
        (date.month() == month).then_some(date)
    }
}

/// Read a calendar file: the events that overlap `from` to `until` (unix seconds), in
/// order. Err when it isn't a calendar.
pub fn read(text: &str, from: i64, until: i64) -> Result<Vec<Event>, String> {
    if !text.contains("BEGIN:VCALENDAR") {
        return Err(
            "That link didn't give a calendar. Copy the private address in iCal format again"
                .into(),
        );
    }
    let mut zones: Zones = BTreeMap::new();
    let mut events: Vec<Vec<Prop>> = Vec::new();
    let mut stack: Vec<String> = Vec::new();
    let mut current: Vec<Prop> = Vec::new();
    let mut zone_id = String::new();
    let mut turn: Vec<Prop> = Vec::new();
    for line in unfold(text) {
        let Some(prop) = prop(&line) else { continue };
        match prop.name.as_str() {
            "BEGIN" => {
                let kind = prop.value.trim().to_ascii_uppercase();
                if kind == "VEVENT" && stack.last().map(String::as_str) == Some("VCALENDAR") {
                    current.clear();
                }
                if kind == "STANDARD" || kind == "DAYLIGHT" {
                    turn.clear();
                }
                stack.push(kind);
            }
            "END" => {
                let kind = stack.pop().unwrap_or_default();
                match kind.as_str() {
                    "VEVENT" if stack.last().map(String::as_str) == Some("VCALENDAR") => {
                        events.push(std::mem::take(&mut current));
                    }
                    "STANDARD" | "DAYLIGHT" => {
                        if let Some(read) = read_turn(&turn) {
                            zones.entry(zone_id.clone()).or_default().push(read);
                        }
                    }
                    _ => {}
                }
            }
            _ => match stack.last().map(String::as_str) {
                Some("VEVENT") if stack.len() == 2 => current.push(prop),
                Some("VTIMEZONE") if prop.name == "TZID" => zone_id = prop.value.trim().to_string(),
                Some("STANDARD" | "DAYLIGHT") => turn.push(prop),
                _ => {}
            },
        }
    }
    let raws: Vec<Raw> = events
        .iter()
        .filter_map(|props| raw_event(props, &zones))
        .collect();
    // Repeats moved or cancelled one at a time: the first time they replace
    let moved: HashSet<(String, i64)> = raws
        .iter()
        .filter_map(|raw| raw.moved_from.map(|at| (raw.uid.clone(), at)))
        .collect();
    let mut out: Vec<Event> = Vec::new();
    for raw in &raws {
        if raw.cancelled {
            continue;
        }
        let starts = if raw.moved_from.is_some() {
            vec![seconds(raw.start, &raw.place, &zones)]
        } else {
            repeats(raw, &zones, from, until)
        };
        for start in starts {
            if raw.moved_from.is_none()
                && (raw.skipped.contains(&start) || moved.contains(&(raw.uid.clone(), start)))
            {
                continue;
            }
            let end = start + raw.length;
            let overlaps = if raw.length == 0 {
                start >= from && start < until
            } else {
                end > from && start < until
            };
            if overlaps {
                out.push(Event {
                    title: raw.title.clone(),
                    start,
                    end,
                    all_day: raw.all_day,
                    call: raw.call,
                    join: raw.join.clone(),
                });
            }
        }
    }
    out.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| a.title.cmp(&b.title)));
    out.truncate(200);
    Ok(out)
}

fn read_turn(props: &[Prop]) -> Option<Turn> {
    let find = |name: &str| props.iter().find(|prop| prop.name == name);
    let start = match when(&find("DTSTART")?.value, false)? {
        When::Local(at) | When::Utc(at) => at,
        When::Date(date) => date.and_time(NaiveTime::MIN),
    };
    let to = utc_offset(&find("TZOFFSETTO")?.value)?;
    let from = find("TZOFFSETFROM")
        .and_then(|prop| utc_offset(&prop.value))
        .unwrap_or(to);
    let rule = find("RRULE").map(|prop| rule_map(&prop.value));
    let month = rule
        .as_ref()
        .and_then(|rule| rule.get("BYMONTH"))
        .and_then(|month| month.parse().ok());
    let day = rule
        .as_ref()
        .and_then(|rule| rule.get("BYDAY"))
        .and_then(|day| by_day(day))
        .filter(|(nth, _)| *nth != 0);
    Some(Turn {
        from,
        to,
        start,
        month,
        day,
    })
}

/// Tomorrow's events on this PC's calendar day: all-day ones first.
pub fn tomorrow(events: &[Event], now: DateTime<Local>) -> Vec<&Event> {
    let day = now.date_naive() + Duration::days(1);
    let start = here(day.and_time(NaiveTime::MIN));
    let end = here((day + Duration::days(1)).and_time(NaiveTime::MIN));
    let mut list: Vec<&Event> = events
        .iter()
        .filter(|event| event.start < end && (event.end > start || event.start >= start))
        .collect();
    list.sort_by_key(|event| (!event.all_day, event.start));
    list
}

/// Today's calls (final design, Home in a meeting): today's timed events with a call
/// link, in order.
pub fn today_calls(events: &[Event], now: DateTime<Local>) -> Vec<&Event> {
    let day = now.date_naive();
    let start = here(day.and_time(NaiveTime::MIN));
    let end = here((day + Duration::days(1)).and_time(NaiveTime::MIN));
    let mut list: Vec<&Event> = events
        .iter()
        .filter(|event| event.call && !event.all_day && event.start >= start && event.start < end)
        .collect();
    list.sort_by_key(|event| event.start);
    list
}

/// The next call: an event with a call link starting in the next 12 hours, or one that
/// started in the last 10 minutes.
pub fn next_call(events: &[Event], now: i64) -> Option<&Event> {
    events
        .iter()
        .filter(|event| event.call && !event.all_day)
        .find(|event| event.start >= now - 600 && event.start <= now + 12 * 3600)
}

/// The call Join my next call opens: one starting in 10 minutes or that started in the last
/// 10; else the one going on now, for someone who comes late; else the next in 12 hours.
pub fn call_to_join(events: &[Event], now: i64) -> Option<&Event> {
    let next = next_call(events, now);
    if next.is_some_and(|event| event.start <= now + 600) {
        return next;
    }
    events
        .iter()
        .filter(|event| event.call && !event.all_day && event.start <= now && now < event.end)
        .max_by_key(|event| event.start)
        .or(next)
}

/// "9:30 AM" or "09:30", as this PC's clock shows it.
pub fn clock(seconds: i64) -> String {
    crate::times::at(seconds)
}
