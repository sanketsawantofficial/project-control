//! Modes (final design, "Settings: modes"): the app changes itself to fit the moment, like
//! Focus on an iPhone. A mode names what starts it (going live, a program in front, the
//! clock) and what it changes: the deck on the phones, quiet alerts, the accent, and its
//! own Home. The first mode that fits wins; a mode picked by hand holds until the next
//! thing that starts one.
//!
//! Only the program's file name is read for a mode that waits for one, never a window
//! title or anything on the screen, and it never leaves the PC.

use serde_json::{json, Value};

use crate::autoswitch::app_name;
use crate::deck::{Hours, DAY_NAMES};

/// At most this many modes.
pub const MAX_MODES: usize = 8;

/// What starts a mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Starts {
    /// The stream goes live, as OBS confirms it.
    Live,
    /// One of these programs (file names, lower case) comes to the front.
    Apps(Vec<String>),
    /// These days, between two times on this PC's clock.
    Hours(Hours),
}

/// One widget on a mode's Home, and its size: "s", "m" or "l".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Widget {
    pub kind: String,
    pub size: String,
}

/// The widgets Home can show (Arrange Home's gallery), and their names.
pub const WIDGETS: &[(&str, &str)] = &[
    ("live", "Live timer"),
    ("panic", "Panic"),
    ("health", "Stream health"),
    ("check", "Before you go live"),
    ("keys", "Quick keys"),
    ("chat", "Chat"),
    ("plan", "Next show part"),
    ("song", "Now playing"),
    ("call", "This call"),
    ("lights", "Lights"),
    ("tomorrow", "Tomorrow"),
    ("stats", "Stats chart"),
    ("mic", "Mic level"),
    ("phones", "Phones"),
    ("notes", "Notes"),
    ("happened", "What happened"),
    ("last", "Last stream"),
    ("week", "This week"),
];

/// One mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mode {
    pub id: String,
    pub name: String,
    pub starts: Starts,
    /// The deck the phones show in this mode, by name; empty leaves the deck alone.
    pub deck: String,
    /// Windows pop-ups wait while this mode is on (Mic Guard still warns).
    pub quiet: bool,
    /// The accent in this mode, by id; empty keeps the one in Look and feel.
    pub accent: String,
    /// This mode's own Home.
    pub home: Vec<Widget>,
}

fn widgets(list: &[(&str, &str)]) -> Vec<Widget> {
    list.iter()
        .map(|(kind, size)| Widget {
            kind: kind.to_string(),
            size: size.to_string(),
        })
        .collect()
}

/// Home with no mode on: the cards Home has always had.
pub fn plain_home() -> Vec<Widget> {
    widgets(&[
        ("live", "m"),
        ("panic", "s"),
        ("health", "l"),
        ("check", "m"),
        ("mic", "s"),
        ("happened", "m"),
        ("phones", "s"),
        ("last", "l"),
    ])
}

/// A mode's Home when it starts: what that moment needs first. Every Home has Panic.
pub fn starting_home(id: &str) -> Vec<Widget> {
    match id {
        "streaming" => widgets(&[
            ("live", "m"),
            ("panic", "s"),
            ("health", "l"),
            ("keys", "m"),
            ("mic", "s"),
            ("chat", "m"),
            ("plan", "s"),
        ]),
        "meetings" => widgets(&[
            ("call", "m"),
            ("mic", "s"),
            ("notes", "m"),
            ("keys", "s"),
            ("panic", "s"),
            ("happened", "m"),
        ]),
        "work" => widgets(&[
            ("keys", "m"),
            ("song", "s"),
            ("notes", "m"),
            ("panic", "s"),
            ("happened", "l"),
        ]),
        "evening" => widgets(&[
            ("song", "m"),
            ("lights", "s"),
            ("keys", "m"),
            ("tomorrow", "s"),
            ("panic", "s"),
            ("week", "l"),
        ]),
        _ => plain_home(),
    }
}

/// A widget's width out of [`ROW`]: a third, two thirds or the whole row.
pub fn units(size: &str) -> u32 {
    match size {
        "s" => 2,
        "l" => 6,
        _ => 4,
    }
}

/// A row of Home is this many units wide.
pub const ROW: u32 = 6;

/// Home's rows: the widgets by their place in `sizes`, in order, a row filled until the
/// next one doesn't fit. In a narrow window every widget has a row of its own.
pub fn rows(sizes: &[&str], wide: bool) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut used = ROW;
    for (index, size) in sizes.iter().enumerate() {
        let width = if wide { units(size) } else { ROW };
        if used + width > ROW {
            rows.push(Vec::new());
            used = 0;
        }
        used += width;
        if let Some(row) = rows.last_mut() {
            row.push(index);
        }
    }
    rows
}

/// A widget's name, as the gallery shows it.
pub fn widget_name(kind: &str) -> &'static str {
    WIDGETS
        .iter()
        .find(|(known, _)| *known == kind)
        .map_or("Widget", |(_, name)| *name)
}

/// The widgets not on this Home yet, in the gallery's order.
pub fn gallery(home: &[Widget]) -> Vec<&'static str> {
    WIDGETS
        .iter()
        .map(|(kind, _)| *kind)
        .filter(|kind| !home.iter().any(|widget| widget.kind == *kind))
        .collect()
}

/// Add a widget from the gallery, at the end, medium; false when it's unknown or there.
pub fn add_widget(home: &mut Vec<Widget>, kind: &str) -> bool {
    if !gallery(home).contains(&kind) {
        return false;
    }
    home.push(Widget {
        kind: kind.into(),
        size: if kind == "panic" { "s" } else { "m" }.into(),
    });
    true
}

/// Add a widget from the gallery in another's place (a drop on it); at the end when
/// `index` is past the last. False when it's unknown or there.
pub fn add_widget_at(home: &mut Vec<Widget>, kind: &str, index: usize) -> bool {
    if !add_widget(home, kind) {
        return false;
    }
    let last = home.len() - 1;
    if index < last {
        home[index..].rotate_right(1);
    }
    true
}

/// Take a widget off Home; Panic can be moved, never removed.
pub fn remove_widget(home: &mut Vec<Widget>, index: usize) -> bool {
    if home.get(index).is_none_or(|widget| widget.kind == "panic") {
        return false;
    }
    home.remove(index);
    true
}

/// Move a widget earlier (negative) or later; false at either end.
pub fn move_widget(home: &mut [Widget], index: usize, by: i32) -> bool {
    let to = index as i64 + i64::from(by);
    if index >= home.len() || to < 0 || to as usize >= home.len() {
        return false;
    }
    let to = to as usize;
    if to < index {
        home[to..=index].rotate_right(1);
    } else {
        home[index..=to].rotate_left(1);
    }
    true
}

/// Set a widget's size: "s", "m" or "l".
pub fn resize_widget(home: &mut [Widget], index: usize, size: &str) -> bool {
    match home.get_mut(index) {
        Some(widget) if matches!(size, "s" | "m" | "l") && widget.size != size => {
            widget.size = size.into();
            true
        }
        _ => false,
    }
}

/// The four modes a person starts with (final design): Streaming, Meetings, Work and
/// Evening. They switch by themselves only once that's turned on.
pub fn starting_modes() -> Vec<Mode> {
    let mode = |id: &str, name: &str, starts: Starts, deck: &str, quiet: bool, accent: &str| Mode {
        id: id.into(),
        name: name.into(),
        starts,
        deck: deck.into(),
        quiet,
        accent: accent.into(),
        home: starting_home(id),
    };
    vec![
        mode(
            "streaming",
            "Streaming",
            Starts::Live,
            "Streaming",
            false,
            "",
        ),
        mode(
            "meetings",
            "Meetings",
            Starts::Apps(
                ["ms-teams.exe", "teams.exe", "zoom.exe"]
                    .map(String::from)
                    .to_vec(),
            ),
            "Meetings",
            true,
            "",
        ),
        mode(
            "work",
            "Work",
            Starts::Hours(Hours {
                days: vec![0, 1, 2, 3, 4],
                start: "09:00".into(),
                end: "18:00".into(),
            }),
            "Work",
            false,
            "",
        ),
        mode(
            "evening",
            "Evening",
            Starts::Hours(Hours {
                days: vec![0, 1, 2, 3, 4, 5, 6],
                start: "20:00".into(),
                end: "06:00".into(),
            }),
            "Everyday",
            false,
            "",
        ),
    ]
}

/// "When OBS starts streaming", "When Teams or Zoom is in front", "Weekdays 9 AM to 6 PM".
pub fn starts_words(starts: &Starts) -> String {
    match starts {
        Starts::Live => "When OBS starts streaming".into(),
        Starts::Apps(apps) => {
            let mut names: Vec<String> = Vec::new();
            for app in apps {
                let name = app_name(app);
                // Teams and Teams (classic) read as one
                let short = name.split(" (").next().unwrap_or(&name).to_string();
                if !names.contains(&short) {
                    names.push(short);
                }
            }
            match names.as_slice() {
                [] => "When a program you pick is in front".into(),
                [one] => format!("When {one} is in front"),
                [rest @ .., last] => format!("When {} or {last} is in front", rest.join(", ")),
            }
        }
        Starts::Hours(hours) => format!(
            "{} {} to {}",
            days_words(&hours.days),
            clock_words(&hours.start),
            clock_words(&hours.end)
        ),
    }
}

fn days_words(days: &[u8]) -> String {
    let mut sorted = days.to_vec();
    sorted.sort_unstable();
    match sorted.as_slice() {
        [0, 1, 2, 3, 4, 5, 6] => "Every day".into(),
        [0, 1, 2, 3, 4] => "Weekdays".into(),
        [5, 6] => "Weekends".into(),
        _ => sorted
            .iter()
            .map(|day| {
                let name = DAY_NAMES[*day as usize];
                let mut letters = name.chars();
                letters
                    .next()
                    .map(|first| first.to_uppercase().chain(letters).collect::<String>())
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(", "),
    }
}

/// "20:00" as "8 PM", "09:30" as "9:30 AM"; as they are on a PC with a 24-hour clock.
pub fn clock_words(clock: &str) -> String {
    if crate::times::twenty_four() {
        return crate::times::shown(clock);
    }
    let (hours, minutes) = clock.split_once(':').unwrap_or(("0", "0"));
    let hours: u32 = hours.parse().unwrap_or(0);
    let minutes: u32 = minutes.parse().unwrap_or(0);
    let half = if hours < 12 { "AM" } else { "PM" };
    let twelve = match hours % 12 {
        0 => 12,
        other => other,
    };
    if minutes == 0 {
        format!("{twelve} {half}")
    } else {
        format!("{twelve}:{minutes:02} {half}")
    }
}

/// What starts a mode now: the stream live, the program in front, the clock.
pub struct Moment<'a> {
    pub live: bool,
    pub front: &'a str,
    pub weekday: u8,
    pub minute: u32,
}

impl Starts {
    pub fn fits(&self, now: &Moment) -> bool {
        match self {
            Starts::Live => now.live,
            Starts::Apps(apps) => {
                let front = now.front.to_lowercase();
                !front.is_empty() && apps.contains(&front)
            }
            Starts::Hours(hours) => hours.covers(now.weekday, now.minute),
        }
    }

    /// Why this mode came on, said on the phone's banner: "Teams came to the front".
    pub fn why(&self, now: &Moment) -> String {
        match self {
            Starts::Live => "You went live".into(),
            Starts::Apps(_) => format!("{} came to the front", app_name(now.front)),
            Starts::Hours(hours) => format!("It's {}", clock_words(&hours.start).to_lowercase()),
        }
    }
}

/// The first mode that fits this moment, by its place in the list.
pub fn fitting<'a>(modes: &'a [Mode], now: &Moment) -> Option<&'a Mode> {
    modes.iter().find(|mode| mode.starts.fits(now))
}

/// A mode coming on or going off, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The mode now on, by id; None for no mode.
    pub to: Option<String>,
    /// The mode before, by id.
    pub from: Option<String>,
    pub why: String,
    /// Picked by hand, not by a trigger.
    pub by_hand: bool,
}

/// Which mode is on, between ticks. Changes happen on edges: a mode picked by hand stays
/// until what fits changes.
#[derive(Default)]
pub struct Modes {
    current: Option<String>,
    last_fit: Option<Option<String>>,
    /// The mode last offered while live, so each offer comes once.
    offered: Option<String>,
}

impl Modes {
    pub fn new() -> Modes {
        Modes::default()
    }

    /// The mode on now, by id.
    pub fn current(&self) -> Option<&str> {
        self.current.as_deref()
    }

    /// Once a second. `auto`: modes switch by themselves.
    pub fn tick(&mut self, modes: &[Mode], auto: bool, now: &Moment) -> Option<Change> {
        // A mode removed from the list goes off
        if let Some(on) = &self.current {
            if !modes.iter().any(|mode| &mode.id == on) {
                let from = self.current.take();
                return Some(Change {
                    to: None,
                    from,
                    why: "That mode was removed".into(),
                    by_hand: false,
                });
            }
        }
        if !auto {
            self.last_fit = None;
            return None;
        }
        let fit = fitting(modes, now);
        let fit_id = fit.map(|mode| mode.id.clone());
        if self.last_fit.as_ref() == Some(&fit_id) {
            return None;
        }
        self.last_fit = Some(fit_id.clone());
        if self.current == fit_id {
            return None;
        }
        // Live in a mode that starts with going live: a program's mode is offered, never
        // switched to by itself ([`Modes::offer_while_live`])
        let on_live = self
            .current
            .as_deref()
            .and_then(|id| modes.iter().find(|mode| mode.id == id))
            .is_some_and(|mode| mode.starts == Starts::Live);
        if now.live && on_live && fit.is_some_and(|mode| matches!(mode.starts, Starts::Apps(_))) {
            // Looked at again each tick, so it comes on once the stream ends
            self.last_fit = None;
            return None;
        }
        let from = std::mem::replace(&mut self.current, fit_id.clone());
        let why = match fit {
            Some(mode) => mode.starts.why(now),
            None => "Nothing starts a mode now".into(),
        };
        Some(Change {
            to: fit_id,
            from,
            why,
            by_hand: false,
        })
    }

    /// A call while live (final design, "Phone: mode switched by itself"): while a mode that
    /// starts with going live is on and the stream is live, a program's mode that would fit
    /// (Teams opening) never takes over; it is offered once instead, by id.
    pub fn offer_while_live<'a>(&mut self, modes: &'a [Mode], now: &Moment) -> Option<&'a Mode> {
        let on_live = self
            .current
            .as_deref()
            .and_then(|id| modes.iter().find(|mode| mode.id == id))
            .is_some_and(|mode| mode.starts == Starts::Live);
        let other = if now.live && on_live {
            modes.iter().find(|mode| {
                Some(mode.id.as_str()) != self.current.as_deref()
                    && matches!(mode.starts, Starts::Apps(_))
                    && mode.starts.fits(now)
            })
        } else {
            None
        };
        let id = other.map(|mode| mode.id.clone());
        if id == self.offered {
            return None;
        }
        self.offered = id;
        other
    }

    /// Picked by hand from the status bar or a phone's banner: holds until the next
    /// thing that starts a mode.
    pub fn pick(&mut self, modes: &[Mode], id: Option<&str>) -> Option<Change> {
        let to = id
            .filter(|id| modes.iter().any(|mode| mode.id == *id))
            .map(String::from);
        if id.is_some() && to.is_none() {
            return None;
        }
        if self.current == to {
            return None;
        }
        let from = std::mem::replace(&mut self.current, to.clone());
        Some(Change {
            to,
            from,
            why: "Picked by hand".into(),
            by_hand: true,
        })
    }
}

impl Mode {
    pub fn to_json(&self) -> Value {
        let mut data = serde_json::Map::new();
        data.insert("id".into(), json!(self.id));
        data.insert("name".into(), json!(self.name));
        data.insert(
            "starts".into(),
            match &self.starts {
                Starts::Live => json!({"live": true}),
                Starts::Apps(apps) => json!({"apps": apps}),
                Starts::Hours(hours) => json!({"hours": hours.to_json()}),
            },
        );
        if !self.deck.is_empty() {
            data.insert("deck".into(), json!(self.deck));
        }
        if self.quiet {
            data.insert("quiet".into(), json!(true));
        }
        if !self.accent.is_empty() {
            data.insert("accent".into(), json!(self.accent));
        }
        data.insert("home".into(), widgets_json(&self.home));
        Value::Object(data)
    }

    /// A mode from the settings file; None when it can't be read, so a bad entry is
    /// dropped and the rest load.
    pub fn from_json(data: &Value) -> Option<Mode> {
        let id = clean_id(data.get("id")?.as_str()?)?;
        let name = data.get("name")?.as_str()?.trim();
        if name.is_empty() || name.chars().count() > 40 {
            return None;
        }
        let starts = data.get("starts")?;
        let starts = if starts.get("live") == Some(&json!(true)) {
            Starts::Live
        } else if let Some(apps) = starts.get("apps").and_then(Value::as_array) {
            Starts::Apps(
                apps.iter()
                    .filter_map(Value::as_str)
                    .map(|app| app.trim().to_lowercase())
                    .filter(|app| !app.is_empty() && app.len() <= 80)
                    .take(8)
                    .collect(),
            )
        } else {
            Starts::Hours(hours_from(starts.get("hours")?)?)
        };
        let text = |field: &str, most: usize| {
            data.get(field)
                .and_then(Value::as_str)
                .map(|value| value.trim().chars().take(most).collect::<String>())
                .unwrap_or_default()
        };
        Some(Mode {
            id,
            name: name.to_string(),
            starts,
            deck: text("deck", 60),
            quiet: data.get("quiet") == Some(&json!(true)),
            accent: text("accent", 20),
            home: data
                .get("home")
                .map(widgets_from)
                .unwrap_or_else(plain_home),
        })
    }
}

fn clean_id(id: &str) -> Option<String> {
    let ok = !id.is_empty()
        && id.len() <= 40
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    ok.then(|| id.to_string())
}

fn hours_from(data: &Value) -> Option<Hours> {
    let days: Vec<u8> = data
        .get("days")?
        .as_array()?
        .iter()
        .filter_map(|day| {
            let day = day.as_str()?.to_lowercase();
            DAY_NAMES
                .iter()
                .position(|name| *name == day)
                .map(|at| at as u8)
        })
        .collect();
    let clock = |field: &str| {
        let time = data.get(field)?.as_str()?;
        let (h, m) = time.split_once(':')?;
        let ok = h.len() == 2
            && m.len() == 2
            && h.parse::<u32>().ok()? < 24
            && m.parse::<u32>().ok()? < 60;
        ok.then(|| time.to_string())
    };
    if days.is_empty() {
        return None;
    }
    Some(Hours {
        days,
        start: clock("from")?,
        end: clock("to")?,
    })
}

/// A Home's widgets as the settings file keeps them.
pub fn widgets_json(home: &[Widget]) -> Value {
    Value::Array(
        home.iter()
            .map(|widget| json!({"kind": widget.kind, "size": widget.size}))
            .collect(),
    )
}

/// A Home's widgets from the settings file: unknown kinds and repeats are dropped, a
/// size that isn't s, m or l reads as m, and Panic is never lost.
pub fn widgets_from(data: &Value) -> Vec<Widget> {
    let mut kept: Vec<Widget> = Vec::new();
    for item in data.as_array().into_iter().flatten() {
        let Some(kind) = item.get("kind").and_then(Value::as_str) else {
            continue;
        };
        if !WIDGETS.iter().any(|(known, _)| *known == kind)
            || kept.iter().any(|widget| widget.kind == kind)
        {
            continue;
        }
        let size = item
            .get("size")
            .and_then(Value::as_str)
            .filter(|size| matches!(*size, "s" | "m" | "l"))
            .unwrap_or("m");
        kept.push(Widget {
            kind: kind.to_string(),
            size: size.to_string(),
        });
    }
    // Panic can be moved, never removed: a Home without it gets it back at the end
    if !kept.is_empty() && !kept.iter().any(|widget| widget.kind == "panic") {
        kept.push(Widget {
            kind: "panic".into(),
            size: "s".into(),
        });
    }
    kept
}

/// The modes in a settings file, or the starting four when it names none.
pub fn modes_from(data: Option<&Value>) -> Vec<Mode> {
    let Some(Value::Array(list)) = data else {
        return starting_modes();
    };
    let mut kept: Vec<Mode> = Vec::new();
    for item in list {
        if let Some(mode) = Mode::from_json(item) {
            if !kept.iter().any(|other| other.id == mode.id) && kept.len() < MAX_MODES {
                kept.push(mode);
            }
        }
    }
    kept
}

/// A new mode's id, not used by another.
pub fn new_id(modes: &[Mode]) -> String {
    (1..)
        .map(|n| format!("mode-{n}"))
        .find(|id| !modes.iter().any(|mode| &mode.id == id))
        .unwrap_or_else(|| "mode".into())
}
