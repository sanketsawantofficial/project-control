//! The deck file: decks (profiles) of pages of keys, the Panic steps and Mic Guard's
//! settings. Every value is checked when the file is read, so the rest of the app
//! never meets a half-made key, and every problem is named with where it is.
//!
//! The shape is the first app's (version 2) with
//! one addition, version 3: every deck, page and key has its own id, so moving a key
//! never breaks Undo, the favourites count or a phone's view. Versions 1 and 2 read
//! as they are and get their ids, which is how the current app's decks come over.

use std::collections::{BTreeMap, HashSet};
use std::fmt;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde_json::{json, Map, Value};

use crate::actions::{action_type, FieldKind, APP_MODES, MAX_WAIT_SECONDS, MEDIA_KEYS};

/// How many of the last actions picked the library keeps at hand (plan 6.70).
pub const RECENT_ACTIONS: usize = 4;

/// 3: version 2 with an id on every deck, page and key.
pub const VERSION: u64 = 3;
pub const MAX_LABEL: usize = 40;

/// A name from elsewhere (a scene, say) as a key's: one too long to keep ends in dots.
pub fn short_label(text: &str) -> String {
    if text.chars().count() <= MAX_LABEL {
        return text.to_string();
    }
    let kept: String = text.chars().take(MAX_LABEL - 1).collect();
    format!("{}…", kept.trim_end())
}
pub const MAX_PAGES: usize = 50;
pub const MAX_KEYS_PER_PAGE: usize = 48;
pub const MAX_PROFILES: usize = 20;
/// In one key.
pub const MAX_STEPS: usize = 12;
/// In one folder.
pub const MAX_FOLDER_PAGES: usize = 10;
/// Pinned beside Mic, Undo and Panic on the phone's bottom bar.
pub const MAX_BAR_KEYS: usize = 2;
/// Programs that bring one deck to the phone.
pub const MAX_SWITCH_APPS: usize = 20;
/// Seconds of waiting in one key.
pub const MAX_WAIT_TOTAL: f64 = 60.0;
/// A key's own colour: decoration only, so never green, red or yellow (on, muted,
/// warning).
pub const KEY_COLORS: [&str; 6] = ["purple", "indigo", "teal", "orange", "pink", "sand"];
/// The person's avatar colours.
pub const ME_COLORS: [&str; 6] = ["blue", "green", "purple", "orange", "pink", "teal"];
pub const DAY_NAMES: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
/// The phone pages the app adds to every deck.
pub const EXTRA_TABS: [&str; 2] = ["sounds", "chat"];
/// The phone's tools on the same row (plan 6.25): moved and hidden like Sounds and Chat.
pub const TOOL_TABS: [&str; 5] = ["preview", "plan", "focus", "levels", "stats"];
/// Everything on the row besides pages, in the order a new deck shows them.
pub const ROW_EXTRAS: [&str; 7] = [
    "sounds", "chat", "preview", "plan", "focus", "levels", "stats",
];
/// Short lines that split the row (plan 6.25), at most this many in one deck.
pub const MAX_ROW_LINES: usize = 8;
pub const DEFAULT_PROFILE: &str = "Streaming";
const MAX_FIELD: usize = 500;
const MAX_ID: usize = 24;

/// The file can't be used: every problem, each saying where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsError {
    pub problems: Vec<String>,
    /// Written by a newer version of the app: leave the file alone.
    pub too_new: bool,
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.problems.join("; "))
    }
}

impl std::error::Error for SettingsError {}

/// One thing a key does: an action from the closed list, with its fields in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub id: String,
    pub fields: Vec<(String, String)>,
}

impl Action {
    pub fn new(id: &str, fields: &[(&str, &str)]) -> Action {
        Action {
            id: id.to_string(),
            fields: fields
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
        }
    }

    pub fn field(&self, name: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(field, _)| field == name)
            .map(|(_, value)| value.as_str())
    }

    /// Runs something on the PC: a phone may never make one.
    pub fn laptop_only(&self) -> bool {
        action_type(&self.id).is_some_and(|kind| kind.laptop_only)
    }

    /// Run a routine: a key of its own, never a step of a routine.
    pub fn runs_routine(&self) -> bool {
        self.id == "routine.run"
    }

    /// Works on a key of its own only ([`crate::actions::KEY_ONLY`]).
    pub fn key_only(&self) -> bool {
        crate::actions::KEY_ONLY.contains(&self.id.as_str())
    }

    fn step_only(&self) -> bool {
        action_type(&self.id).is_some_and(|kind| kind.step_only)
    }

    pub fn to_json(&self) -> Value {
        let mut data = Map::new();
        data.insert("do".into(), json!(self.id));
        for (name, value) in &self.fields {
            data.insert(name.clone(), json!(value));
        }
        Value::Object(data)
    }
}

/// What a key does when tapped.
#[derive(Clone, Debug, PartialEq)]
pub enum Body {
    /// One action, or several steps run in order (at most [`MAX_STEPS`]).
    Steps(Vec<Action>),
    /// Pages of its own keys, opened on the phone itself; nothing is sent or run. One
    /// level only: never a folder inside a folder.
    Folder(Vec<Page>),
}

/// One key.
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub id: String,
    pub label: String,
    pub icon: String,
    /// One of [`KEY_COLORS`], or empty for none.
    pub color: String,
    pub body: Body,
    /// What later taps run in turn (plan 9.14): the second tap runs the first of these,
    /// the next tap the one after, then the key itself again. Empty for an ordinary key;
    /// one makes a two-way key. At most [`MAX_WAYS`] ways in all.
    pub turns: Vec<Key>,
    /// What a long press runs instead of the tap. Never on a key you hold to use.
    pub long_press: Option<Box<Key>>,
    /// What two quick taps run. Never anything you hold to use, like Stop stream.
    pub double_tap: Option<Box<Key>>,
    /// What a tap runs while the phone's Shift is on. Never anything you hold to use.
    pub shift: Option<Box<Key>>,
    /// A keyboard shortcut on the PC that runs this key from any app (plan 9.15), like
    /// "Ctrl+Alt+1", or empty for none. Only the deck in use listens for its keys'.
    pub shortcut: String,
    /// Where the key doesn't show (final design, "Show on"): one bit for each of [`PLACES`],
    /// in order. Its place stays, empty, so keys never move between screens. 0: everywhere.
    pub hidden: u8,
    /// Picked for the watch (final design, "On the watch"): when any key of a deck is, the
    /// watch shows those keys instead of the first page's first few.
    pub on_watch: bool,
}

/// The screens a key can be kept off (final design, the key menu's Show on): the phone, a
/// tablet, the PC's mini deck, the watch, the PC's own Deck page, and the phone's Four keys
/// home screen widget. The first five are Edit for's devices; the menu puts Widgets
/// before PC deck, as the design does. Widgets is last here so saved bits keep their place.
pub const PLACES: [&str; 6] = ["phone", "tablet", "mini", "watch", "pc", "widgets"];

/// Keys the phone's Four keys widget shows.
pub const WIDGET_KEYS: usize = 4;

/// Keys a watch shows (the phone's WATCH_KEYS): a few, big enough for a finger.
pub const WATCH_KEYS: usize = 6;

impl Key {
    /// It shows on this screen, one of [`PLACES`].
    pub fn shows_on(&self, place: &str) -> bool {
        PLACES
            .iter()
            .position(|p| *p == place)
            .is_none_or(|at| self.hidden & (1 << at) == 0)
    }

    /// The screens it's kept off, in [`PLACES`]' order.
    pub fn hidden_on(&self) -> Vec<&'static str> {
        PLACES
            .iter()
            .enumerate()
            .filter(|(at, _)| self.hidden & (1 << at) != 0)
            .map(|(_, place)| *place)
            .collect()
    }

    /// Show it on that screen, or keep it off; anything not in [`PLACES`] is left alone.
    pub fn set_shown_on(&mut self, place: &str, shown: bool) {
        let Some(at) = PLACES.iter().position(|p| *p == place) else {
            return;
        };
        if shown {
            self.hidden &= !(1 << at);
        } else {
            self.hidden |= 1 << at;
        }
    }

    /// A copy with fresh ids all through (plan 6.71: paste): its other jobs, and a
    /// folder's pages and keys, so nothing points at the key it came from.
    pub fn with_new_ids(&self) -> Key {
        let renew = |job: &Option<Box<Key>>| job.as_ref().map(|key| Box::new(key.with_new_ids()));
        Key {
            id: new_id(),
            label: self.label.clone(),
            icon: self.icon.clone(),
            color: self.color.clone(),
            body: match &self.body {
                Body::Steps(steps) => Body::Steps(steps.clone()),
                Body::Folder(pages) => Body::Folder(
                    pages
                        .iter()
                        .map(|page| Page {
                            id: new_id(),
                            keys: page.keys.iter().map(Key::with_new_ids).collect(),
                            ..page.clone()
                        })
                        .collect(),
                ),
            },
            turns: self.turns.iter().map(Key::with_new_ids).collect(),
            // A copy never takes the shortcut: one shortcut runs one key
            shortcut: String::new(),
            // It shows where the key it came from shows
            hidden: self.hidden,
            on_watch: self.on_watch,
            long_press: renew(&self.long_press),
            double_tap: renew(&self.double_tap),
            shift: renew(&self.shift),
        }
    }

    /// A key with one action and a fresh id.
    pub fn new(label: &str, action: Action) -> Key {
        Key {
            id: new_id(),
            label: label.to_string(),
            icon: String::new(),
            color: String::new(),
            body: Body::Steps(vec![action]),
            turns: Vec::new(),
            long_press: None,
            double_tap: None,
            shift: None,
            shortcut: String::new(),
            hidden: 0,
            on_watch: false,
        }
    }

    /// Any of its steps must be held to use (Stop stream, Leave call).
    pub fn holds(&self) -> bool {
        self.steps()
            .iter()
            .any(|step| action_type(&step.id).is_some_and(|kind| kind.hold))
    }

    /// The job in a slot: "long_press", "double_tap" or "shift". Anything else is none.
    pub fn slot(&self, slot: &str) -> Option<&Key> {
        match slot {
            LONG_PRESS => self.long_press.as_deref(),
            DOUBLE_TAP => self.double_tap.as_deref(),
            SHIFT => self.shift.as_deref(),
            _ => None,
        }
    }

    /// The job the key editor shows by name: a slot's, or what a later tap runs
    /// ("turn_2" is the second tap). None when it has none.
    pub fn job(&self, name: &str) -> Option<&Key> {
        match turn_index(name) {
            Some(index) => self.turns.get(index),
            None => self.slot(name),
        }
    }

    /// The same, to change it.
    pub fn job_mut(&mut self, name: &str) -> Option<&mut Key> {
        match (turn_index(name), name) {
            (Some(index), _) => self.turns.get_mut(index),
            (None, LONG_PRESS) => self.long_press.as_deref_mut(),
            (None, DOUBLE_TAP) => self.double_tap.as_deref_mut(),
            (None, SHIFT) => self.shift.as_deref_mut(),
            _ => None,
        }
    }

    /// How many ways its taps go round: 1 for an ordinary key, 2 for a two-way key.
    pub fn ways(&self) -> usize {
        1 + self.turns.len()
    }

    pub fn is_folder(&self) -> bool {
        matches!(self.body, Body::Folder(_))
    }

    /// What the key runs, in order. A folder runs nothing.
    pub fn steps(&self) -> &[Action] {
        match &self.body {
            Body::Steps(steps) => steps,
            Body::Folder(_) => &[],
        }
    }

    pub fn to_json(&self) -> Value {
        let mut data = Map::new();
        data.insert("id".into(), json!(self.id));
        data.insert("label".into(), json!(self.label));
        if !self.icon.is_empty() {
            data.insert("icon".into(), json!(self.icon));
        }
        if !self.color.is_empty() {
            data.insert("color".into(), json!(self.color));
        }
        match &self.body {
            Body::Folder(pages) => {
                data.insert("folder".into(), pages.iter().map(Page::to_json).collect());
            }
            Body::Steps(steps) if steps.len() > 1 => {
                data.insert("steps".into(), steps.iter().map(Action::to_json).collect());
            }
            Body::Steps(steps) => {
                let action = steps.first().map(Action::to_json).unwrap_or(Value::Null);
                data.insert("action".into(), action);
            }
        }
        // Written as older apps read a two-way key: "second", then any more ways
        if !self.shortcut.is_empty() {
            data.insert("shortcut".into(), json!(self.shortcut));
        }
        if self.hidden != 0 {
            data.insert("hide_on".into(), json!(self.hidden_on()));
        }
        if self.on_watch {
            data.insert("on_watch".into(), json!(true));
        }
        if let Some(second) = self.turns.first() {
            data.insert("second".into(), second.to_json());
        }
        if self.turns.len() > 1 {
            data.insert(
                "more".into(),
                self.turns[1..].iter().map(Key::to_json).collect(),
            );
        }
        if let Some(job) = &self.long_press {
            data.insert(LONG_PRESS.into(), job.to_json());
        }
        if let Some(job) = &self.double_tap {
            data.insert(DOUBLE_TAP.into(), job.to_json());
        }
        if let Some(job) = &self.shift {
            data.insert(SHIFT.into(), job.to_json());
        }
        Value::Object(data)
    }
}

/// The slot for a long press, in the deck file and in a phone's press.
pub const LONG_PRESS: &str = "long_press";

/// Most ways one key goes round (plan 9.14): five taps, each its own job, then the first again.
pub const MAX_WAYS: usize = 5;

/// The key editor's names for what later taps run: "turn_2" is the second tap.
pub const TURNS: [&str; MAX_WAYS - 1] = ["turn_2", "turn_3", "turn_4", "turn_5"];

/// Which later tap a name is, from 0 for the second tap; None for any other name.
pub fn turn_index(name: &str) -> Option<usize> {
    TURNS.iter().position(|turn| *turn == name)
}

/// What a later tap's job may not hold: it runs an action or steps, nothing more.
const TURN_FIELDS: [&str; 9] = [
    "folder", "second", "more", "shortcut", "hide_on", "on_watch", LONG_PRESS, DOUBLE_TAP, SHIFT,
];
/// The slot for two quick taps.
pub const DOUBLE_TAP: &str = "double_tap";
/// The slot for a tap while the phone's Shift is on.
pub const SHIFT: &str = "shift";

#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub id: String,
    pub name: String,
    pub keys: Vec<Key>,
    /// Its tab's icon by name (plan 6.30), or empty for none.
    pub icon: String,
    /// This page's own pins on the phone's bar, when the deck's bar changes with the
    /// page (plan 6.61). None: it uses the deck's.
    pub bar: Option<Vec<Pin>>,
}

/// One key on the phone's bar (plan 6.61): a link to a key on one of the deck's pages,
/// so changing the key changes the pin, or a whole key of its own (older deck files).
#[derive(Clone, Debug, PartialEq)]
pub enum Pin {
    Link(String),
    Key(Key),
}

impl Pin {
    /// The key made just for the bar; None for a link to one of the deck's.
    fn key_mut(&mut self) -> Option<&mut Key> {
        match self {
            Pin::Key(key) => Some(key),
            Pin::Link(_) => None,
        }
    }

    pub fn to_json(&self) -> Value {
        match self {
            Pin::Link(id) => json!({"key": id}),
            Pin::Key(key) => key.to_json(),
        }
    }
}

impl Page {
    pub fn new(name: &str, keys: Vec<Key>) -> Page {
        Page {
            id: new_id(),
            name: name.to_string(),
            keys,
            icon: String::new(),
            bar: None,
        }
    }

    pub fn to_json(&self) -> Value {
        let mut data = json!({
            "id": self.id,
            "name": self.name,
            "keys": self.keys.iter().map(Key::to_json).collect::<Vec<_>>(),
        });
        if !self.icon.is_empty() {
            data["icon"] = json!(self.icon);
        }
        if let Some(bar) = &self.bar {
            data["bar"] = bar.iter().map(Pin::to_json).collect();
        }
        data
    }
}

/// When a deck comes onto the phone by itself: these days, from one time to another
/// (on this PC's clock). An end earlier than the start runs past midnight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hours {
    /// 0 is Monday.
    pub days: Vec<u8>,
    /// "09:00"
    pub start: String,
    /// "17:30"
    pub end: String,
}

impl Hours {
    /// Whether a moment (weekday 0 to 6, minutes since midnight) is inside these hours.
    pub fn covers(&self, weekday: u8, minute: u32) -> bool {
        let (start, end) = (minutes(&self.start), minutes(&self.end));
        if start <= end {
            return self.days.contains(&weekday) && start <= minute && minute < end;
        }
        // Past midnight: the evening of a listed day, or the small hours after it
        (self.days.contains(&weekday) && minute >= start)
            || (self.days.contains(&((weekday + 6) % 7)) && minute < end)
    }

    pub fn to_json(&self) -> Value {
        let days: Vec<&str> = self
            .days
            .iter()
            .map(|day| DAY_NAMES[*day as usize])
            .collect();
        json!({"days": days, "from": self.start, "to": self.end})
    }
}

fn minutes(clock: &str) -> u32 {
    let (hours, minutes) = clock.split_once(':').unwrap_or(("0", "0"));
    hours.parse::<u32>().unwrap_or(0) * 60 + minutes.parse::<u32>().unwrap_or(0)
}

/// A whole deck for one purpose: Streaming, Meetings, Editing...
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    /// Its tab's icon by name (plan 6.30), or empty for the deck icon.
    pub icon: String,
    pub pages: Vec<Page>,
    /// Program file names that bring this deck to the phone when they come to the front.
    pub apps: Vec<String>,
    /// Comes to the phone while the stream is live.
    pub on_live: bool,
    /// Working hours: the deck comes up by itself.
    pub hours: Option<Hours>,
    /// Up to two keys pinned to the phone's bottom bar.
    pub bar: Vec<Pin>,
    /// The bar's keys change with the page (plan 6.61): each page may have its own
    /// pins. False: the same on every page, the default.
    pub bar_per_page: bool,
    /// The bottom bar: shown, hidden, or decided by the deck.
    pub show_bar: Option<bool>,
    /// Where Sounds and Chat sit among the pages: "page" stands for the deck's next page.
    pub tab_order: Vec<String>,
    pub hide_tabs: Vec<String>,
    /// Edit keys for every device (final design): the watch's and the mini deck's own
    /// order, by key id; empty follows the phone's.
    pub watch_order: Vec<String>,
    pub mini_order: Vec<String>,
    /// The tablet's and the PC's deck's own orders (final design, "Edit keys for every
    /// device"): key ids, each page's keys sorted by them; empty follows the phone's.
    pub tablet_order: Vec<String>,
    pub pc_order: Vec<String>,
}

/// App keys still on the plain app icon (plan 7.2), in every deck, page and folder, get
/// their program's own icon from `icon_for` (the program's path in, a picture's icon out).
/// True when any key changed. A key with an icon of its own is left alone.
pub fn give_app_keys_their_icons(
    profiles: &mut [Profile],
    mut icon_for: impl FnMut(&str) -> Option<String>,
) -> bool {
    fn visit(key: &mut Key, icon_for: &mut dyn FnMut(&str) -> Option<String>) -> bool {
        match &mut key.body {
            Body::Folder(pages) => pages
                .iter_mut()
                .flat_map(|page| page.keys.iter_mut())
                .fold(false, |changed, inner| visit(inner, icon_for) | changed),
            Body::Steps(steps) => {
                let plain = key.icon.is_empty() || key.icon == "app";
                let path = match steps.as_slice() {
                    [step] if step.id == "app" && plain => step.field("path").unwrap_or_default(),
                    _ => return false,
                };
                match (!path.is_empty()).then(|| icon_for(path)).flatten() {
                    Some(icon) => {
                        key.icon = icon;
                        true
                    }
                    None => false,
                }
            }
        }
    }
    let mut changed = false;
    for profile in profiles.iter_mut() {
        for page in &mut profile.pages {
            for k in &mut page.keys {
                changed |= visit(k, &mut icon_for);
            }
        }
    }
    changed
}

/// One tab on the phone's strip: a deck page, a page the app adds (Sounds, Chat), one of
/// the phone's tools (Preview, Plan, Focus, Levels), or a short line between them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Page(usize),
    Extra(&'static str),
    Line,
}

impl Profile {
    /// Every tab in order, hidden ones included: `tab_order`'s "page" takes the deck's
    /// next page; pages and extras it leaves out follow, pages first.
    pub fn tabs(&self) -> Vec<Tab> {
        let mut strip = Vec::new();
        let mut next = 0;
        for token in &self.tab_order {
            if token == "page" {
                if next < self.pages.len() {
                    strip.push(Tab::Page(next));
                    next += 1;
                }
            } else if token == "line" {
                strip.push(Tab::Line);
            } else if let Some(extra) = ROW_EXTRAS.iter().find(|e| **e == token) {
                if !strip.contains(&Tab::Extra(extra)) {
                    strip.push(Tab::Extra(extra));
                }
            }
        }
        // Pages left out go before the first tool, so a new page never lands among them
        let tail = (next..self.pages.len()).map(Tab::Page);
        match strip
            .iter()
            .position(|t| matches!(t, Tab::Extra(e) if TOOL_TABS.contains(e)))
        {
            Some(at) => {
                let rest = strip.split_off(at);
                strip.extend(tail);
                strip.extend(rest);
            }
            None => strip.extend(tail),
        }
        for extra in ROW_EXTRAS {
            if !strip.contains(&Tab::Extra(extra)) {
                strip.push(Tab::Extra(extra));
            }
        }
        strip
    }

    /// Move one tab earlier (`by` = -1) or later (+1). Two pages swap places in the
    /// deck itself; anything else changes `tab_order`. Says where the tab went.
    pub fn move_tab(&mut self, at: usize, by: isize) -> Option<usize> {
        let mut strip = self.tabs();
        let to = at.checked_add_signed(by).filter(|to| *to < strip.len())?;
        if at >= strip.len() {
            return None;
        }
        match (strip[at], strip[to]) {
            (Tab::Page(a), Tab::Page(b)) => self.pages.swap(a, b),
            _ => strip.swap(at, to),
        }
        self.set_strip(&strip);
        Some(to)
    }

    fn set_strip(&mut self, strip: &[Tab]) {
        self.tab_order = strip
            .iter()
            .map(|tab| match tab {
                Tab::Page(_) => "page".to_string(),
                Tab::Extra(name) => name.to_string(),
                Tab::Line => "line".to_string(),
            })
            .collect();
    }

    /// Put a short line on the row right after the tab at `at` (plan 6.25). Says where
    /// the line went; never two lines side by side, never more than [MAX_ROW_LINES].
    pub fn add_line(&mut self, at: usize) -> Option<usize> {
        let mut strip = self.tabs();
        let lines = strip.iter().filter(|t| **t == Tab::Line).count();
        if at >= strip.len() || lines >= MAX_ROW_LINES || strip[at] == Tab::Line {
            return None;
        }
        if strip.get(at + 1) == Some(&Tab::Line) {
            return None;
        }
        strip.insert(at + 1, Tab::Line);
        self.set_strip(&strip);
        Some(at + 1)
    }

    /// Take away the line at `at`.
    pub fn remove_line(&mut self, at: usize) -> bool {
        let mut strip = self.tabs();
        if strip.get(at) != Some(&Tab::Line) {
            return false;
        }
        strip.remove(at);
        self.set_strip(&strip);
        true
    }

    /// Show or hide Sounds, Chat or a tool on this deck's phones.
    pub fn toggle_tab(&mut self, name: &str) {
        if let Some(at) = self.hide_tabs.iter().position(|tab| tab == name) {
            self.hide_tabs.remove(at);
        } else if ROW_EXTRAS.contains(&name) {
            self.hide_tabs.push(name.to_string());
        }
    }
    /// Every key of this deck that runs something: folders' keys, pinned keys and
    /// two-way keys' second jobs included.
    pub fn every_key(&self) -> Vec<&Key> {
        let mut keys = Vec::new();
        for page in &self.pages {
            collect(&page.keys, &mut keys);
        }
        for key in self.own_bar_keys() {
            collect(std::slice::from_ref(key), &mut keys);
        }
        keys
    }

    /// The bar's keys of their own (older files' whole keys): a link's key is already
    /// on a page. The deck's and every page's.
    pub fn own_bar_keys(&self) -> Vec<&Key> {
        self.bar
            .iter()
            .chain(self.pages.iter().flat_map(|page| page.bar.iter().flatten()))
            .filter_map(|pin| match pin {
                Pin::Key(key) => Some(key),
                Pin::Link(_) => None,
            })
            .collect()
    }

    /// The pins page `page` shows: its own when the bar changes with the page and it
    /// has some, else the deck's.
    pub fn pins_for(&self, page: usize) -> &[Pin] {
        match self.pages.get(page).and_then(|page| page.bar.as_ref()) {
            Some(own) if self.bar_per_page => own,
            _ => &self.bar,
        }
    }

    /// The key a link points at, on any page or in any folder of this deck.
    pub fn linked_key(&self, id: &str) -> Option<&Key> {
        fn find<'a>(keys: &'a [Key], id: &str) -> Option<&'a Key> {
            keys.iter().find_map(|key| {
                if key.id == id {
                    return Some(key);
                }
                match &key.body {
                    Body::Folder(pages) => pages.iter().find_map(|page| find(&page.keys, id)),
                    _ => None,
                }
            })
        }
        self.pages.iter().find_map(|page| find(&page.keys, id))
    }

    /// The keys on page `page`'s bar, ready for a phone: links turned into the key they
    /// point at, which on the bar does one thing (no long press, two taps or Shift). A
    /// link to a key that's gone, a folder or a key held to use stays off the bar.
    pub fn bar_keys(&self, page: usize) -> Vec<Key> {
        self.resolve(self.pins_for(page))
    }

    /// Pins turned into the keys a phone shows, by the rules of [`Profile::bar_keys`].
    pub fn resolve(&self, pins: &[Pin]) -> Vec<Key> {
        pins.iter()
            .filter_map(|pin| match pin {
                Pin::Key(key) => Some(key.clone()),
                Pin::Link(id) => {
                    let key = self.linked_key(id)?;
                    if pin_problem(key).is_some() {
                        return None;
                    }
                    let mut key = key.clone();
                    key.long_press = None;
                    key.double_tap = None;
                    key.shift = None;
                    Some(key)
                }
            })
            .take(MAX_BAR_KEYS)
            .collect()
    }

    /// Pins that point at a key that's gone or can't go on the bar, in words.
    pub fn bar_problems(&self) -> Vec<String> {
        let pins = self
            .bar
            .iter()
            .chain(self.pages.iter().flat_map(|page| page.bar.iter().flatten()));
        let mut problems = Vec::new();
        for pin in pins {
            if let Pin::Link(id) = pin {
                match self.linked_key(id) {
                    None => problems.push("A key on the phone's bar was removed".to_string()),
                    Some(key) => {
                        if let Some(why) = pin_problem(key) {
                            problems.push(format!("{} is off the phone's bar: {why}", key.label));
                        }
                    }
                }
            }
        }
        problems
    }

    /// Take links to key `id` off the bar, the deck's and every page's. True if one went.
    pub fn unlink(&mut self, id: &str) -> bool {
        let link = Pin::Link(id.to_string());
        let before = self.bar.len();
        self.bar.retain(|pin| *pin != link);
        let mut gone = self.bar.len() != before;
        for page in &mut self.pages {
            if let Some(bar) = page.bar.as_mut() {
                let before = bar.len();
                bar.retain(|pin| *pin != link);
                gone |= bar.len() != before;
            }
        }
        gone
    }

    pub fn new(name: &str, pages: Vec<Page>) -> Profile {
        Profile {
            icon: String::new(),
            id: new_id(),
            name: name.to_string(),
            pages,
            apps: Vec::new(),
            on_live: false,
            hours: None,
            bar: Vec::new(),
            bar_per_page: false,
            show_bar: None,
            tab_order: Vec::new(),
            watch_order: Vec::new(),
            mini_order: Vec::new(),
            tablet_order: Vec::new(),
            pc_order: Vec::new(),
            hide_tabs: Vec::new(),
        }
    }

    pub fn to_json(&self) -> Value {
        let mut data = Map::new();
        data.insert("id".into(), json!(self.id));
        data.insert("name".into(), json!(self.name));
        if !self.icon.is_empty() {
            data.insert("icon".into(), json!(self.icon));
        }
        if !self.apps.is_empty() || self.on_live || self.hours.is_some() {
            let mut switch = json!({"apps": self.apps, "live": self.on_live});
            if let Some(hours) = &self.hours {
                switch["hours"] = hours.to_json();
            }
            data.insert("switchWhen".into(), switch);
        }
        data.insert(
            "pages".into(),
            self.pages.iter().map(Page::to_json).collect(),
        );
        if !self.bar.is_empty() {
            data.insert("bar".into(), self.bar.iter().map(Pin::to_json).collect());
        }
        if self.bar_per_page {
            data.insert("barPer".into(), json!("page"));
        }
        if let Some(show) = self.show_bar {
            data.insert("showBar".into(), json!(show));
        }
        if !self.tab_order.is_empty() {
            data.insert("tabOrder".into(), json!(self.tab_order));
        }
        if !self.hide_tabs.is_empty() {
            data.insert("hideTabs".into(), json!(self.hide_tabs));
        }
        if !self.watch_order.is_empty() {
            data.insert("watchOrder".into(), json!(self.watch_order));
        }
        if !self.mini_order.is_empty() {
            data.insert("miniOrder".into(), json!(self.mini_order));
        }
        if !self.tablet_order.is_empty() {
            data.insert("tabletOrder".into(), json!(self.tablet_order));
        }
        if !self.pc_order.is_empty() {
            data.insert("pcOrder".into(), json!(self.pc_order));
        }
        Value::Object(data)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MicGuard {
    pub on: bool,
    /// Talking this long while muted raises the alert.
    pub talk_seconds: f64,
    /// A mic this quiet for this long while live raises the alert.
    pub silent_minutes: f64,
    /// The mic input in OBS; empty means OBS's own "Mic/Auxiliary Audio".
    pub source: String,
    /// The level that counts as talking, from the first-run check. Until then a guess.
    pub threshold_db: f64,
}

impl Default for MicGuard {
    fn default() -> MicGuard {
        MicGuard {
            on: true,
            talk_seconds: 3.0,
            silent_minutes: 2.0,
            source: String::new(),
            threshold_db: -40.0,
        }
    }
}

/// The longest After the stream › Next time note, in characters.
pub const NOTE_MAX: usize = 200;

/// Settings › Look › Text size's steps, in percent (plan 6.9).
pub const TEXT_SIZES: [u16; 6] = [90, 100, 110, 120, 135, 150];

/// The step nearest under Windows' own Text size (100 to 225): someone who already told
/// Windows they need bigger words gets them here from the first screen.
pub fn text_size_like(windows: u32) -> u16 {
    let fits = |size: &&u16| u32::from(**size) <= windows.max(100);
    *TEXT_SIZES.iter().rfind(fits).unwrap_or(&100)
}

/// What a deck can be for (the first run's question, plan 9.2), in the order it asks.

/// The panels the Deck page can show beside the phone (plan 6.10), in the order drawn.
/// What happened stays on Home only (owner, 11 December 2026, plan 6.14).
pub const DECK_PANELS: [&str; 3] = ["mic", "sounds", "check"];

/// The panel shown at first: the mic.
pub const DEFAULT_DECK_PANELS: [&str; 1] = ["mic"];

/// The finer switches that can be turned off and are kept in `hiddenModules` (plan 6.9;
/// overlay, giveaway and chapters: plan 6.108). Use OBS Studio keeps its own setting.
pub const MODULES: [&str; 8] = [
    "chat",
    "plan",
    "alerts",
    "games",
    "shortcuts",
    "overlay",
    "giveaway",
    "chapters",
];

pub const USES: [&str; 7] = [
    "work",
    "editing",
    "streaming",
    "sounds",
    "gaming",
    "everyday",
    "presenting",
];

/// A use in words.
pub fn use_name(id: &str) -> &'static str {
    match id {
        "work" => "Work",
        "editing" => "Editing",
        "sounds" => "Sounds",
        "streaming" => "Streaming",
        "gaming" => "Gaming",
        "everyday" => "Everyday",
        _ => "Presenting",
    }
}

/// Picks or unpicks a use, keeping [`USES`]'s order; OBS follows Streaming. The first
/// run's module cards (plan 6.35): once anything is picked, the modules not picked are
/// off; with nothing picked (or setup skipped) every module stays on.
pub fn toggle_use(settings: &mut Settings, id: &str) {
    if !USES.contains(&id) {
        return;
    }
    let mut picked: Vec<&str> = settings.uses.iter().map(String::as_str).collect();
    if let Some(at) = picked.iter().position(|u| *u == id) {
        picked.remove(at);
    } else {
        picked.push(id);
    }
    settings.uses = USES
        .iter()
        .filter(|u| picked.contains(u))
        .map(|u| u.to_string())
        .collect();
    settings.use_obs = settings.uses.iter().any(|u| u == "streaming");
    let picked: Vec<&str> = settings
        .uses
        .iter()
        .map(|u| crate::modules::module_of_use(u))
        .collect();
    settings.modules_off = if picked.is_empty() {
        Vec::new()
    } else {
        crate::modules::MODULES
            .iter()
            .filter(|m| !m.always_on && !picked.contains(&m.id))
            .map(|m| m.id.to_string())
            .collect()
    };
}

/// Everything in the deck file.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub profiles: Vec<Profile>,
    /// Which profile the phone shows.
    pub active: usize,
    /// One Panic for every profile: safety doesn't change.
    pub panic: Vec<Action>,
    pub mic_guard: MicGuard,
    /// The "What will you use it for?" question was answered.
    pub welcomed: bool,
    /// What the deck is for, picked at the first run (plan 9.2): any of [`USES`], in that
    /// order. Streaming among them turns OBS on; without it the app never looks for OBS.
    pub uses: Vec<String>,
    /// Off: a control deck for work only; the app never looks for OBS.
    pub use_obs: bool,
    pub chat_twitch: String,
    pub chat_youtube: String,
    pub chat_kick: String,
    /// The person's own name, for "Good evening, Riya".
    pub me_name: String,
    pub me_color: String,
    /// Settings › Profile: the person's own picture on their phones, as
    /// "picture:<id>" (kept small in the app's own folder); empty for none.
    pub me_picture: String,
    /// The sound board plays on the speakers, not into OBS.
    pub sounds_on_laptop: bool,
    /// Sounds › Where sounds play › Into my mic (final design): sounds also reach calls and
    /// Discord, through OBS's monitoring and a virtual cable. Off: Stream.
    pub sounds_into_mic: bool,
    /// Settings › Effects: our own short tones on this PC's speakers when Panic or a
    /// press is confirmed (plan 4.29). Off unless turned on.
    pub tones: bool,
    /// Settings › Effects: small pictures of OBS's scenes on scene keys in the PC
    /// window, taken when a scene goes on air (off: no pictures asked of OBS).
    pub scene_pictures: bool,
    /// Settings › Effects: nothing slides or moves in the PC window.
    pub reduce_motion: bool,
    /// Ask the website for a newer version (off unless turned on).
    pub check_updates: bool,
    /// Settings › Beta versions: offer test versions too, not only stable ones (plan 10.1).
    /// On by itself while this app is a test version, so a tester hears of the next one.
    pub beta_updates: bool,
    /// After the stream › Next time: a note the check before going live shows.
    pub next_time: String,
    /// The phone asks "Hide the stream now?" before Panic (off: one tap hides).
    pub panic_ask_first: bool,
    /// Seconds counted down on the PC before the stream starts (0: none).
    pub countdown: u32,
    /// How many days Home's "What happened" keeps, on this PC only (0: until the app quits).
    pub log_days: u32,
    /// The PC window's effects: "auto" (Light on a PC that asks for it), "full" or "light".
    pub effects: String,
    /// The PC window's look and accent (Settings › Look): "system" and "orange" unless
    /// picked. Only ids the app knows are kept; the app falls back to the default otherwise.
    pub look: String,
    pub accent: String,
    /// "soft", "normal" or "high": how strongly words and lines stand out.
    pub contrast: String,
    /// The hue of "Your own" accent (accent "custom"), in degrees.
    pub accent_hue: u16,
    /// Its shade from the grid (plan 4.31), as a lightness percentage; 0 for the first
    /// choice, the lightest that white words read on.
    pub accent_light: u8,
    /// How keys are drawn (plan 4.5): "soft" (a gentle fall of their colour, the default),
    /// "solid" (one flat tone) or "outline" (a thin line on the background).
    pub key_style: String,
    /// The keys' corners (final design, Look and feel): "square", "rounded" (the default)
    /// or "round"; and the room between keys: "compact", "normal" (the default) or "roomy".
    /// Phones that follow the PC's look take both.
    pub key_shape: String,
    pub key_spacing: String,
    /// The PC's sidebar folded to icons (plan 6.3), kept after a restart.
    pub sidebar_folded: bool,
    /// Home's columns hidden on a wide screen (final design, PC app on a wide screen):
    /// "figures", "deck" or "chat".
    pub wide_hidden: Vec<String>,
    /// The last actions picked for a key, newest first (plan 6.70), kept on this PC only:
    /// at most RECENT_ACTIONS of them.
    pub recent_actions: Vec<String>,
    /// The sidebar's groups folded shut (plan 6.108: Streaming), kept after a restart; a
    /// group starts open, so its pages show where they did before.
    pub closed_groups: Vec<String>,
    /// The Deck page's panels beside the phone (plan 6.10), from DECK_PANELS.
    pub deck_panels: Vec<String>,
    /// The panels sit under the phone instead of beside it.
    pub panels_below: bool,
    /// Windows' own title bar instead of the app's (plan 6.6): a way back if the
    /// app's bar gives trouble on some PC. Off: the app's bar.
    pub windows_bar: bool,
    /// Settings › Look › Text size (plan 6.9), in percent: one of TEXT_SIZES, 100
    /// unless Windows' own text size is bigger at the first start.
    pub text_size: u16,
    /// Settings' modules switched off (plan 6.9): their settings are put away. "chat",
    /// "plan", "alerts", "games", "shortcuts"; OBS and Mic Guard have their own switches.
    pub hidden_modules: Vec<String>,
    /// First-time tips already closed with Got it (plan 6.73), by page: "deck", "sounds"…
    pub seen_tips: Vec<String>,
    /// The product modules switched off (plan 6.35): their things are hidden, never
    /// deleted. Core and Safety can never be off; missing means every module is on.
    pub modules_off: Vec<String>,
    /// Settings › Look: phones take the accent and contrast too.
    pub look_on_phones: bool,
    /// Settings › Look: a soft accent glow behind each page (plan 6.28). Off unless turned
    /// on: the final design draws flat pages with no glow (19 December 2026).
    pub glow: bool,
    /// Settings › Look › Festive touches (plan 4.34): the Christmas look from 1 December
    /// to 6 January (`season`), on the PC and phones; on unless turned off.
    pub festive: bool,
    /// Festive touches set to Calm (final design, seasonal touches: Off, Calm, Full): the
    /// lights and the hat, never the snow.
    pub festive_calm: bool,
    /// While live, a tray pop-up when OBS stops answering (on unless turned off).
    pub alert_obs: bool,
    /// While live and the window is closed, a tray pop-up when OBS saves a clip; clicking
    /// it shows the file in its folder (on unless turned off).
    pub alert_clips: bool,
    /// Closing the window: "ask" (Keep running or Quit), "tray" (keeps running) or "quit".
    pub on_close: String,
    /// The mic light (module 77): "off", "always" or "muted" (only while OBS says the mic
    /// is muted); and its corner of the main screen: "top-right", "top-left",
    /// "bottom-right" or "bottom-left".
    pub mic_light: String,
    pub mic_light_at: String,
    /// The mini deck (module 77): shown or not, and where it was left (physical pixels).
    pub mini_deck: bool,
    pub mini_deck_at: Option<(i32, i32)>,
    /// Settings › On top of your games › See-through: the mini deck lets the game show
    /// through it a little.
    pub mini_see_through: bool,
    /// The page of the deck in use whose keys the mini deck shows, by id; empty for the
    /// first page.
    pub mini_page: String,
    /// Chat on top of your games (plan 7.4): "off", "always" or "live" (only while OBS
    /// says the stream is live). Chat comes from a phone that reads it; the PC never reads
    /// chat sites itself.
    pub chat_overlay: String,
    /// Where it was left (physical pixels) and its size (logical pixels).
    pub chat_overlay_at: Option<(i32, i32)>,
    pub chat_overlay_size: Option<(i32, i32)>,
    /// How solid it is, in percent: 100, 85, 70 or 55.
    pub chat_overlay_opacity: u8,
    /// Its text size: "small", "medium" or "large".
    pub chat_overlay_text: String,
    /// Streaming › Giveaway (plan 7.8): the keyword, the time limit in minutes (0 for
    /// none) and the sites a new giveaway takes entries from (empty for every site with a
    /// channel).
    pub giveaway_keyword: String,
    pub giveaway_minutes: u32,
    pub giveaway_platforms: Vec<String>,
    /// The Never pick list; None until it's changed, which means your own channel names
    /// and common chat bots (`giveaway::first_never`).
    pub giveaway_never: Option<Vec<String>>,
    /// The giveaway wheel: who wins ("first" name it lands on, or "last" one left), how
    /// long it spins in seconds, and whether the stream page ticks as it turns.
    pub giveaway_mode: String,
    pub giveaway_spin: u32,
    pub giveaway_ticks: bool,
    /// Edit deck shows every tool (More tools): the devices to edit for, Select, the phone's
    /// other tabs, and a key's hold, taps and shortcut. Off, only what a first deck needs.
    pub edit_all_tools: bool,
    /// Panic was given its first steps when OBS first connected (or by hand before that):
    /// only ever once, so steps taken out stay out.
    pub panic_started: bool,
    /// The deck (by its id) the first run made before OBS was there: its scene, mic and
    /// sound keys come with OBS's first list. Empty once they did.
    pub deck_waits_for_obs: String,
    /// Settings › Privacy › Suggest my favourites turned off: no presses are counted.
    pub suggestions_off: bool,
    /// Settings › Tips and reminders (final design): page tips turned off, Quiet mode
    /// (holds every tip, suggestion and reminder; never a problem with the stream), and
    /// the newer version put away with Later until the next one.
    pub tips_off: bool,
    pub quiet_mode: bool,
    /// Settings › Battery and speed › Saver on battery (final design): on unless turned off.
    pub saver_on_battery: bool,
    pub update_later: String,
    /// Settings › Test report (plan 8.14): the apps time taps and Panic and this app's
    /// CPU and memory, kept on this PC only. Off unless turned on.
    pub test_report: bool,
    /// When this happens, run these steps (module 76). Made on this PC only.
    pub routines: Vec<crate::routines::Routine>,
    /// Modes (final design): what starts each and what it changes, in order; the first
    /// that fits wins. A file that names none starts with Streaming, Meetings, Work and
    /// Evening.
    pub modes: Vec<crate::modes::Mode>,
    /// Settings › Modes › Switch by themselves. Off unless turned on.
    pub modes_auto: bool,
    /// Home with no mode on, as Arrange Home left it.
    pub home: Vec<crate::modes::Widget>,
    /// The Notes widget's words, on this PC only.
    pub notes: String,
    /// Your calendar's private iCal address (final design: Tomorrow on Home, the next
    /// call on a tablet), https only; empty when none. Read on this PC every 15 minutes.
    pub calendar_link: String,
    /// The show plan (module 52): made on the PC or a phone, the same for every phone.
    pub plan: Vec<crate::plan::Part>,
    /// What each paired phone opens on, by phone id. A phone not listed shows the deck.
    pub phone_jobs: BTreeMap<String, PhoneJob>,
    /// Where other apps are (plan 9.6): "vmix" → "127.0.0.1:8088", "streamlabs.token" →
    /// its token. On this PC only: never in a deck file, a key or a phone.
    pub connections: BTreeMap<String, String>,
}

/// A phone's job, picked on the PC (module 67): its keys, its chat, a tally light for one
/// scene, or a desk sign. Its keys stay one tap away on the phone. Deck is kept too: a
/// phone that was away when it was picked hears it when it signs in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhoneJob {
    Deck,
    Chat,
    Tally(String),
    Sign(String),
    /// Stream time, the show plan's timer and breaks, in big numbers.
    Clock,
    /// Only Mic Guard's alerts and Panic: nothing else to press by mistake.
    Helper,
    /// A presenter's talk timer (final design, "Phone: talk timer"): time left, slides
    /// a minute, Previous, Next and Black screen.
    Talk,
}

/// The desk signs a phone can show; the phone has the same four.
pub const DESK_SIGNS: [&str; 4] = ["In a meeting", "Focus", "Free", "Back soon"];

impl PhoneJob {
    pub fn to_json(&self) -> Value {
        match self {
            PhoneJob::Deck => json!({"job": "deck"}),
            PhoneJob::Chat => json!({"job": "chat"}),
            PhoneJob::Tally(scene) => json!({"job": "tally", "scene": scene}),
            PhoneJob::Sign(words) => json!({"job": "sign", "sign": words}),
            PhoneJob::Clock => json!({"job": "clock"}),
            PhoneJob::Helper => json!({"job": "helper"}),
            PhoneJob::Talk => json!({"job": "talk"}),
        }
    }

    /// A job as saved, or None when it isn't one this PC knows or is missing its part.
    pub fn from_json(data: &Value) -> Option<PhoneJob> {
        let part = |name: &str| {
            data.get(name)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty() && text.chars().count() <= 100)
                .map(str::to_string)
        };
        match data.get("job").and_then(Value::as_str)? {
            "deck" => Some(PhoneJob::Deck),
            "chat" => Some(PhoneJob::Chat),
            "clock" => Some(PhoneJob::Clock),
            "helper" => Some(PhoneJob::Helper),
            "talk" => Some(PhoneJob::Talk),
            "tally" => part("scene").map(PhoneJob::Tally),
            "sign" => part("sign")
                .filter(|sign| DESK_SIGNS.contains(&sign.as_str()))
                .map(PhoneJob::Sign),
            _ => None,
        }
    }
}

/// The countdown choices before going live, in seconds; 0 is Off.
pub const COUNTDOWNS: [u32; 4] = [0, 3, 5, 10];
/// What "What happened" may keep, in days (0: until the app quits).
pub const LOG_DAYS: [u32; 3] = [0, 1, 7];

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            profiles: vec![Profile::new(
                DEFAULT_PROFILE,
                vec![Page::new("Main", Vec::new())],
            )],
            active: 0,
            panic: Vec::new(),
            mic_guard: MicGuard::default(),
            welcomed: false,
            uses: Vec::new(),
            use_obs: true,
            chat_twitch: String::new(),
            chat_youtube: String::new(),
            chat_kick: String::new(),
            me_name: String::new(),
            me_color: String::new(),
            me_picture: String::new(),
            sounds_on_laptop: false,
            sounds_into_mic: false,
            tones: false,
            scene_pictures: false,
            reduce_motion: false,
            check_updates: false,
            beta_updates: crate::VERSION.contains('-'),
            next_time: String::new(),
            panic_ask_first: false,
            countdown: 0,
            log_days: 7,
            effects: "auto".into(),
            look: crate::looks::DEFAULT_LOOK.into(),
            // Orange, the brand colour (owner, 11 Dec)
            accent: "orange".into(),
            contrast: "normal".into(),
            accent_hue: 260,
            accent_light: 0,
            key_style: "soft".into(),
            key_shape: "rounded".into(),
            key_spacing: "normal".into(),
            sidebar_folded: false,
            wide_hidden: Vec::new(),
            recent_actions: Vec::new(),
            closed_groups: Vec::new(),
            deck_panels: DEFAULT_DECK_PANELS
                .iter()
                .map(|name| name.to_string())
                .collect(),
            panels_below: false,
            windows_bar: false,
            text_size: 100,
            hidden_modules: Vec::new(),
            seen_tips: Vec::new(),
            modules_off: Vec::new(),
            look_on_phones: true,
            glow: false,
            festive: true,
            festive_calm: false,
            alert_obs: true,
            alert_clips: true,
            on_close: "ask".into(),
            mic_light: "off".into(),
            mic_light_at: "top-right".into(),
            mini_deck: false,
            mini_deck_at: None,
            mini_see_through: false,
            mini_page: String::new(),
            chat_overlay: "off".into(),
            chat_overlay_at: None,
            chat_overlay_size: None,
            chat_overlay_opacity: 85,
            chat_overlay_text: "medium".into(),
            giveaway_keyword: crate::giveaway::KEYWORD.into(),
            giveaway_minutes: 2,
            giveaway_platforms: Vec::new(),
            giveaway_never: None,
            giveaway_mode: "first".into(),
            giveaway_spin: 6,
            giveaway_ticks: true,
            edit_all_tools: false,
            panic_started: false,
            deck_waits_for_obs: String::new(),
            suggestions_off: false,
            tips_off: false,
            quiet_mode: false,
            saver_on_battery: true,
            update_later: String::new(),
            test_report: false,
            routines: Vec::new(),
            modes: crate::modes::starting_modes(),
            modes_auto: false,
            home: crate::modes::plain_home(),
            notes: String::new(),
            calendar_link: String::new(),
            plan: Vec::new(),
            phone_jobs: BTreeMap::new(),
            connections: BTreeMap::new(),
        }
    }
}

impl Key {
    /// Every action this key can run: its steps, a folder's keys, later taps, and what a
    /// long press, two taps and Shift run.
    fn each_action(&mut self, change: &mut dyn FnMut(&mut Action)) {
        match &mut self.body {
            Body::Steps(steps) => steps.iter_mut().for_each(&mut *change),
            Body::Folder(pages) => {
                for key in pages.iter_mut().flat_map(|page| &mut page.keys) {
                    key.each_action(change);
                }
            }
        }
        for key in &mut self.turns {
            key.each_action(change);
        }
        let others = [&mut self.long_press, &mut self.double_tap, &mut self.shift];
        for key in others.into_iter().flatten() {
            key.each_action(change);
        }
    }
}

impl Settings {
    /// Keys and routines that name a deck or a sound follow it when it gets a new name.
    /// True when one did.
    pub fn follow_rename(&mut self, action: &str, field: &str, was: &str, now: &str) -> bool {
        let mut changed = false;
        let mut change = |step: &mut Action| {
            if step.id != action {
                return;
            }
            for (name, value) in &mut step.fields {
                if name == field && value == was {
                    *value = now.to_string();
                    changed = true;
                }
            }
        };
        for profile in &mut self.profiles {
            let own = profile.pages.iter_mut().flat_map(|page| {
                let pinned = page.bar.iter_mut().flatten();
                page.keys.iter_mut().chain(pinned.filter_map(Pin::key_mut))
            });
            for key in own.chain(profile.bar.iter_mut().filter_map(Pin::key_mut)) {
                key.each_action(&mut change);
            }
        }
        for routine in &mut self.routines {
            routine.steps.iter_mut().for_each(&mut change);
        }
        changed
    }

    /// The profile the phone shows.
    pub fn profile(&self) -> &Profile {
        &self.profiles[self.active.min(self.profiles.len() - 1)]
    }

    /// Every key that runs something, in every profile: folders' keys, pinned keys
    /// and two-way keys' second jobs included.
    pub fn every_key(&self) -> Vec<&Key> {
        self.profiles
            .iter()
            .flat_map(|profile| profile.every_key())
            .collect()
    }

    /// The key with this id, anywhere.
    pub fn key(&self, id: &str) -> Option<&Key> {
        self.every_key().into_iter().find(|key| key.id == id)
    }

    pub fn to_json(&self) -> Value {
        let mut data = Map::new();
        data.insert("version".into(), json!(VERSION));
        data.insert("activeProfile".into(), json!(self.profile().name));
        data.insert("welcomed".into(), json!(self.welcomed));
        if !self.uses.is_empty() {
            data.insert("uses".into(), json!(self.uses));
        }
        if !self.use_obs {
            data.insert("useObs".into(), json!(false)); // written only when turned off
        }
        if !self.me_name.is_empty() || !self.me_picture.is_empty() {
            let mut me = json!({"name": self.me_name, "color": self.me_color});
            if !self.me_picture.is_empty() {
                me["picture"] = json!(self.me_picture);
            }
            data.insert("me".into(), me);
        }
        if self.sounds_into_mic {
            data.insert("soundsIntoMic".into(), json!(true));
        }
        if self.sounds_on_laptop {
            data.insert("soundsOnLaptop".into(), json!(true));
        }
        if self.tones {
            data.insert("tones".into(), json!(true));
        }
        if self.scene_pictures {
            data.insert("scenePictures".into(), json!(true));
        }
        if self.reduce_motion {
            data.insert("reduceMotion".into(), json!(true));
        }
        if self.check_updates {
            data.insert("checkUpdates".into(), json!(true));
        }
        // Written only when it differs from what this version starts with
        if self.beta_updates != crate::VERSION.contains('-') {
            data.insert("betaUpdates".into(), json!(self.beta_updates));
        }
        if !self.next_time.trim().is_empty() {
            data.insert("nextTime".into(), json!(self.next_time.trim()));
        }
        if self.panic_ask_first {
            data.insert("panicAskFirst".into(), json!(true));
        }
        if self.countdown > 0 {
            data.insert("countdown".into(), json!(self.countdown));
        }
        if self.log_days != 7 {
            data.insert("logDays".into(), json!(self.log_days));
        }
        if !self.alert_obs {
            data.insert("alertObs".into(), json!(false));
        }
        if !self.alert_clips {
            data.insert("alertClips".into(), json!(false));
        }
        if !self.routines.is_empty() {
            let list: Vec<Value> = self.routines.iter().map(|r| r.to_json()).collect();
            data.insert("routines".into(), Value::Array(list));
        }
        if !self.plan.is_empty() {
            let parts: Vec<Value> = self.plan.iter().map(|p| p.to_json()).collect();
            data.insert("plan".into(), Value::Array(parts));
        }
        if self.mic_light != "off" {
            data.insert("micLight".into(), json!(self.mic_light));
        }
        if self.mini_deck {
            data.insert("miniDeck".into(), json!(true));
        }
        if self.mini_see_through {
            data.insert("miniSeeThrough".into(), json!(true));
        }
        if !self.mini_page.is_empty() {
            data.insert("miniPage".into(), json!(self.mini_page));
        }
        if self.chat_overlay != "off" {
            data.insert("chatOverlay".into(), json!(self.chat_overlay));
        }
        if self.giveaway_keyword != crate::giveaway::KEYWORD {
            data.insert("giveawayKeyword".into(), json!(self.giveaway_keyword));
        }
        if self.giveaway_minutes != 2 {
            data.insert("giveawayMinutes".into(), json!(self.giveaway_minutes));
        }
        if !self.giveaway_platforms.is_empty() {
            data.insert("giveawayPlatforms".into(), json!(self.giveaway_platforms));
        }
        if let Some(never) = &self.giveaway_never {
            data.insert("giveawayNever".into(), json!(never));
        }
        if self.giveaway_mode != "first" {
            data.insert("giveawayMode".into(), json!(self.giveaway_mode));
        }
        if self.giveaway_spin != 6 {
            data.insert("giveawaySpin".into(), json!(self.giveaway_spin));
        }
        if !self.giveaway_ticks {
            data.insert("giveawayTicks".into(), json!(false));
        }
        if let Some((x, y)) = self.chat_overlay_at {
            data.insert("chatOverlayAt".into(), json!([x, y]));
        }
        if let Some((w, h)) = self.chat_overlay_size {
            data.insert("chatOverlaySize".into(), json!([w, h]));
        }
        if self.chat_overlay_opacity != 85 {
            data.insert(
                "chatOverlayOpacity".into(),
                json!(self.chat_overlay_opacity),
            );
        }
        if self.chat_overlay_text != "medium" {
            data.insert("chatOverlayText".into(), json!(self.chat_overlay_text));
        }
        if self.edit_all_tools {
            data.insert("editAllTools".into(), json!(true));
        }
        if self.panic_started {
            data.insert("panicStarted".into(), json!(true));
        }
        if !self.deck_waits_for_obs.is_empty() {
            data.insert("deckWaitsForObs".into(), json!(self.deck_waits_for_obs));
        }
        if self.suggestions_off {
            data.insert("suggestionsOff".into(), json!(true));
        }
        if self.tips_off {
            data.insert("tipsOff".into(), json!(true));
        }
        if self.quiet_mode {
            data.insert("quietMode".into(), json!(true));
        }
        if !self.saver_on_battery {
            data.insert("saverOnBattery".into(), json!(false));
        }
        if !self.update_later.is_empty() {
            data.insert("updateLater".into(), json!(self.update_later));
        }
        if self.test_report {
            data.insert("testReport".into(), json!(true));
        }
        if self.modes != crate::modes::starting_modes() {
            let list: Vec<Value> = self.modes.iter().map(|m| m.to_json()).collect();
            data.insert("modes".into(), Value::Array(list));
        }
        if self.modes_auto {
            data.insert("modesAuto".into(), json!(true));
        }
        if self.home != crate::modes::plain_home() {
            data.insert("home".into(), crate::modes::widgets_json(&self.home));
        }
        if !self.calendar_link.is_empty() {
            data.insert("calendarLink".into(), json!(self.calendar_link));
        }
        if !self.notes.is_empty() {
            data.insert("notes".into(), json!(self.notes));
        }
        if let Some((x, y)) = self.mini_deck_at {
            data.insert("miniDeckAt".into(), json!([x, y]));
        }
        if self.mic_light_at != "top-right" {
            data.insert("micLightAt".into(), json!(self.mic_light_at));
        }
        if self.on_close != "ask" {
            data.insert("onClose".into(), json!(self.on_close));
        }
        if !self.phone_jobs.is_empty() {
            let jobs: Map<String, Value> = self
                .phone_jobs
                .iter()
                .map(|(phone, job)| (phone.clone(), job.to_json()))
                .collect();
            data.insert("phoneJobs".into(), Value::Object(jobs));
        }
        if !self.connections.is_empty() {
            data.insert("connections".into(), json!(self.connections));
        }
        if self.look != crate::looks::DEFAULT_LOOK {
            data.insert("look".into(), json!(self.look));
        }
        if self.accent != "orange" {
            data.insert("accent".into(), json!(self.accent));
        }
        if self.contrast != "normal" {
            data.insert("contrast".into(), json!(self.contrast));
        }
        if !self.look_on_phones {
            data.insert("lookOnPhones".into(), json!(false));
        }
        if self.glow {
            data.insert("glow".into(), json!(true));
        }
        if !self.festive {
            data.insert("festive".into(), json!(false));
        }
        if self.festive_calm {
            data.insert("festiveCalm".into(), json!(true));
        }
        if self.key_style != "soft" {
            data.insert("keyStyle".into(), json!(self.key_style));
        }
        if self.key_shape != "rounded" {
            data.insert("keyShape".into(), json!(self.key_shape));
        }
        if self.key_spacing != "normal" {
            data.insert("keySpacing".into(), json!(self.key_spacing));
        }
        if self.windows_bar {
            data.insert("windowsBar".into(), json!(true));
        }
        if self.text_size != 100 {
            data.insert("textSize".into(), json!(self.text_size));
        }
        if !self.hidden_modules.is_empty() {
            data.insert("hiddenModules".into(), json!(self.hidden_modules));
        }
        if !self.modules_off.is_empty() {
            data.insert("modulesOff".into(), json!(self.modules_off));
        }
        if !self.seen_tips.is_empty() {
            data.insert("seenTips".into(), json!(self.seen_tips));
        }
        if !self.wide_hidden.is_empty() {
            data.insert("wideHidden".into(), json!(self.wide_hidden));
        }
        if !self.recent_actions.is_empty() {
            data.insert("recentActions".into(), json!(self.recent_actions));
        }
        if self.sidebar_folded {
            data.insert("sidebarFolded".into(), json!(true));
        }
        if !self.closed_groups.is_empty() {
            data.insert("closedGroups".into(), json!(self.closed_groups));
        }
        if self.deck_panels != DEFAULT_DECK_PANELS {
            data.insert("deckPanels".into(), json!(self.deck_panels));
        }
        if self.panels_below {
            data.insert("panelsBelow".into(), json!(true));
        }
        if self.accent_light != 0 {
            data.insert("accentLight".into(), json!(self.accent_light));
        }
        if self.accent_hue != 260 {
            data.insert("accentHue".into(), json!(self.accent_hue));
        }
        if self.effects != "auto" {
            data.insert("effects".into(), json!(self.effects));
        }
        if !(self.chat_twitch.is_empty()
            && self.chat_youtube.is_empty()
            && self.chat_kick.is_empty())
        {
            let mut chat = json!({"twitch": self.chat_twitch, "youtube": self.chat_youtube});
            if !self.chat_kick.is_empty() {
                chat["kick"] = json!(self.chat_kick);
            }
            data.insert("chat".into(), chat);
        }
        data.insert(
            "profiles".into(),
            self.profiles.iter().map(Profile::to_json).collect(),
        );
        data.insert(
            "panic".into(),
            self.panic.iter().map(Action::to_json).collect(),
        );
        let mut mic = json!({
            "on": self.mic_guard.on,
            "talkSeconds": self.mic_guard.talk_seconds,
            "silentMinutes": self.mic_guard.silent_minutes,
        });
        if !self.mic_guard.source.is_empty() {
            mic["source"] = json!(self.mic_guard.source);
        }
        mic["thresholdDb"] = json!(self.mic_guard.threshold_db);
        data.insert("micGuard".into(), mic);
        Value::Object(data)
    }
}

fn collect<'a>(keys: &'a [Key], into: &mut Vec<&'a Key>) {
    for key in keys {
        match &key.body {
            Body::Folder(pages) => {
                for page in pages {
                    collect(&page.keys, into);
                }
            }
            Body::Steps(_) => {
                into.push(key);
                into.extend(&key.turns);
            }
        }
    }
}

/// Keys a phone tried to add or change that run a program, shortcut or website.
///
/// An edit from a phone is refused if this isn't empty. Moving, relabelling, copying
/// or deleting such a key is fine: it runs nothing new. Making one, or changing what
/// it runs, happens on the PC only.
pub fn laptop_only_changes(before: &Settings, after: &Settings) -> Vec<String> {
    let existing: HashSet<&Action> = before
        .every_key()
        .into_iter()
        .flat_map(|key| key.steps())
        .filter(|step| step.laptop_only())
        .collect();
    after
        .every_key()
        .into_iter()
        .filter(|key| {
            key.steps()
                .iter()
                .any(|step| step.laptop_only() && !existing.contains(step))
        })
        .map(|key| key.label.clone())
        .collect()
}

impl std::hash::Hash for Action {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
        let mut fields = self.fields.clone();
        fields.sort();
        fields.hash(state);
    }
}

/// A fresh id: 6 random bytes as base64url, like "x3Fq_9Ab".
/// The chat overlay's smallest and largest size, in logical pixels (plan 7.4): a few lines
/// at least, and never most of a 1080p screen.
pub const CHAT_OVERLAY_MIN: (i32, i32) = (240, 160);
pub const CHAT_OVERLAY_MAX: (i32, i32) = (720, 900);
/// Its size when nothing was saved.
pub const CHAT_OVERLAY_SIZE: (i32, i32) = (320, 380);

/// A chat overlay size kept between the smallest and largest.
pub fn chat_overlay_size((width, height): (i32, i32)) -> (i32, i32) {
    (
        width.clamp(CHAT_OVERLAY_MIN.0, CHAT_OVERLAY_MAX.0),
        height.clamp(CHAT_OVERLAY_MIN.1, CHAT_OVERLAY_MAX.1),
    )
}

/// Two whole numbers saved as `[x, y]`.
fn pair(raw: Option<&Value>) -> Option<(i32, i32)> {
    let at = raw?.as_array().filter(|at| at.len() == 2)?;
    let x = i32::try_from(at[0].as_i64()?).ok()?;
    let y = i32::try_from(at[1].as_i64()?).ok()?;
    Some((x, y))
}

pub fn new_id() -> String {
    let mut bytes = [0u8; 6];
    getrandom::fill(&mut bytes).expect("the computer gives random bytes");
    URL_SAFE_NO_PAD.encode(bytes)
}

// Reading

/// What reading has found so far: the problems, and the ids already taken.
struct Reader {
    problems: Vec<String>,
    ids: HashSet<String>,
    /// How many ids reading had to make (missing, broken or taken twice).
    made: usize,
}

impl Reader {
    fn problem(&mut self, text: impl Into<String>) {
        self.problems.push(text.into());
    }

    fn id(&mut self, raw: Option<&Value>) -> String {
        if let Some(Value::String(id)) = raw {
            let good = !id.is_empty()
                && id.len() <= MAX_ID
                && id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
            if good && self.ids.insert(id.clone()) {
                return id.clone();
            }
        }
        self.made += 1;
        loop {
            let id = new_id();
            if self.ids.insert(id.clone()) {
                return id;
            }
        }
    }
}

/// Settings read from a deck file, and whether reading had to give anything an id.
#[derive(Debug)]
pub struct Parsed {
    pub settings: Settings,
    /// The file needs saving again: it is an older version, or ids were made.
    pub changed: bool,
}

/// Check a deck file's contents and turn them into Settings.
pub fn parse(data: &Value) -> Result<Parsed, SettingsError> {
    let refuse = |problem: String, too_new: bool| SettingsError {
        problems: vec![problem],
        too_new,
    };
    let Value::Object(data) = data else {
        return Err(refuse(
            "The settings file isn't a JSON object.".into(),
            false,
        ));
    };
    let version = data.get("version");
    let number = version
        .and_then(Value::as_u64)
        .filter(|_| version.is_some_and(Value::is_u64));
    match number {
        Some(number) if number > VERSION => {
            let problem = "These settings come from a newer version of the app.";
            return Err(refuse(problem.into(), true));
        }
        Some(1..=VERSION) => {}
        _ => {
            let shown = version.map_or("None".to_string(), python_repr);
            return Err(refuse(format!("Unknown settings version: {shown}."), false));
        }
    }
    let number = number.unwrap_or(VERSION);
    let upgraded;
    let data = if number == 1 {
        upgraded = upgrade_v1(data);
        &upgraded
    } else {
        data
    };

    let mut reader = Reader {
        problems: Vec::new(),
        ids: HashSet::new(),
        made: 0,
    };
    let profiles = profiles(data.get("profiles"), &mut reader);
    let active = data
        .get("activeProfile")
        .and_then(Value::as_str)
        .and_then(|name| profiles.iter().position(|p| p.name == name))
        .unwrap_or(0);
    let panic = panic(data.get("panic").unwrap_or(&json!([])), &mut reader);
    let mic_guard = mic_guard(data.get("micGuard").unwrap_or(&json!({})), &mut reader);
    let welcomed = boolean(data.get("welcomed"), false, "welcomed", &mut reader);
    // Known uses only, in their own order, each once
    let picked: Vec<&str> = data
        .get("uses")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let uses: Vec<String> = USES
        .iter()
        .filter(|choice| picked.contains(choice))
        .map(|choice| choice.to_string())
        .collect();
    let use_obs = boolean(data.get("useObs"), true, "useObs", &mut reader);
    let empty = Map::new();
    let chat = match data.get("chat") {
        None => &empty,
        Some(Value::Object(chat))
            if ["twitch", "youtube", "kick"]
                .iter()
                .all(|field| match chat.get(*field) {
                    None => true,
                    Some(Value::String(text)) => text.chars().count() <= 200,
                    _ => false,
                }) =>
        {
            chat
        }
        Some(_) => {
            reader.problem("chat: a Twitch channel, a YouTube link and a Kick channel, as text.");
            &empty
        }
    };
    let me = match data.get("me") {
        None => &empty,
        Some(Value::Object(me))
            if matches!(me.get("name"), None | Some(Value::String(_)))
                && match me.get("color") {
                    None => true,
                    Some(Value::String(color)) => {
                        color.is_empty() || ME_COLORS.contains(&color.as_str())
                    }
                    _ => false,
                } =>
        {
            me
        }
        Some(_) => {
            reader.problem(format!("me: a name and one of {}.", ME_COLORS.join(", ")));
            &empty
        }
    };
    if !reader.problems.is_empty() {
        return Err(SettingsError {
            problems: reader.problems,
            too_new: false,
        });
    }
    let text = |map: &Map<String, Value>, field: &str| {
        map.get(field)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let me_name: String = text(me, "name")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MAX_LABEL)
        .collect();
    let settings = Settings {
        profiles,
        active,
        panic,
        mic_guard,
        welcomed,
        uses,
        use_obs,
        chat_twitch: text(chat, "twitch"),
        chat_youtube: text(chat, "youtube"),
        chat_kick: text(chat, "kick"),
        me_name,
        me_color: text(me, "color"),
        // Only a picture this PC made; anything else is dropped, never followed
        me_picture: Some(text(me, "picture"))
            .filter(|icon| crate::pictures::id_of(icon).is_some())
            .unwrap_or_default(),
        sounds_on_laptop: data.get("soundsOnLaptop") == Some(&json!(true)),
        sounds_into_mic: data.get("soundsIntoMic") == Some(&json!(true)),
        tones: data.get("tones") == Some(&json!(true)),
        scene_pictures: data.get("scenePictures") == Some(&json!(true)),
        reduce_motion: data.get("reduceMotion") == Some(&json!(true)),
        check_updates: data.get("checkUpdates") == Some(&json!(true)),
        beta_updates: data
            .get("betaUpdates")
            .and_then(Value::as_bool)
            .unwrap_or_else(|| crate::VERSION.contains('-')),
        next_time: data
            .get("nextTime")
            .and_then(Value::as_str)
            .map(|note| note.chars().take(NOTE_MAX).collect())
            .unwrap_or_default(),
        panic_ask_first: data.get("panicAskFirst") == Some(&json!(true)),
        countdown: data
            .get("countdown")
            .and_then(Value::as_u64)
            .filter(|seconds| COUNTDOWNS.contains(&(*seconds as u32)))
            .unwrap_or(0) as u32,
        log_days: data
            .get("logDays")
            .and_then(Value::as_u64)
            .filter(|days| LOG_DAYS.contains(&(*days as u32)))
            .unwrap_or(7) as u32,
        // Any look the app knows is kept; an older look opens as the one that replaced it
        look: data
            .get("look")
            .and_then(Value::as_str)
            .map(crate::looks::current_id)
            .filter(|id| *id == "system" || crate::looks::LOOKS.iter().any(|look| look.id == *id))
            .unwrap_or(crate::looks::DEFAULT_LOOK)
            .to_string(),
        // Any accent the app knows is kept; none is Orange, the default (owner, 11 Dec)
        accent: data
            .get("accent")
            .and_then(Value::as_str)
            .filter(|id| *id == "custom" || crate::looks::ACCENTS.iter().any(|a| a.id == *id))
            .unwrap_or("orange")
            .to_string(),
        contrast: match data.get("contrast").and_then(Value::as_str) {
            Some(level @ ("soft" | "high")) => level.to_string(),
            _ => "normal".to_string(),
        },
        look_on_phones: data.get("lookOnPhones") != Some(&json!(false)),
        glow: data.get("glow") == Some(&json!(true)),
        festive: data.get("festive") != Some(&json!(false)),
        festive_calm: data.get("festiveCalm") == Some(&json!(true)),
        sidebar_folded: data.get("sidebarFolded") == Some(&json!(true)),
        wide_hidden: data
            .get("wideHidden")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(Value::as_str)
                    .filter(|name| ["figures", "deck", "chat"].contains(name))
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default(),
        // Only actions this version has, so one that left never shows
        recent_actions: data
            .get("recentActions")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(Value::as_str)
                    .filter(|id| crate::actions::action_type(id).is_some())
                    .take(RECENT_ACTIONS)
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default(),
        // Only groups the sidebar has, once each
        closed_groups: crate::pages::PAGES
            .iter()
            .filter(|page| crate::pages::is_group(page))
            .filter(|page| {
                data.get("closedGroups")
                    .and_then(Value::as_array)
                    .is_some_and(|ids| ids.iter().any(|id| id.as_str() == Some(page.id)))
            })
            .map(|page| page.id.to_string())
            .collect(),
        deck_panels: match data.get("deckPanels").and_then(Value::as_array) {
            Some(names) => DECK_PANELS
                .iter()
                .filter(|panel| names.iter().any(|name| name.as_str() == Some(**panel)))
                .map(|panel| panel.to_string())
                .collect(),
            None => DEFAULT_DECK_PANELS
                .iter()
                .map(|name| name.to_string())
                .collect(),
        },
        panels_below: data.get("panelsBelow") == Some(&json!(true)),
        windows_bar: data.get("windowsBar") == Some(&json!(true)),
        text_size: data
            .get("textSize")
            .and_then(Value::as_u64)
            .filter(|size| TEXT_SIZES.contains(&(*size as u16)))
            .unwrap_or(100) as u16,
        hidden_modules: data
            .get("hiddenModules")
            .and_then(Value::as_array)
            .map(|names| {
                names
                    .iter()
                    .filter_map(Value::as_str)
                    .filter(|name| MODULES.contains(name))
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        seen_tips: data
            .get("seenTips")
            .and_then(Value::as_array)
            .map(|names| {
                names
                    .iter()
                    .filter_map(Value::as_str)
                    .take(32)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        modules_off: crate::modules::clean_off(
            &data
                .get("modulesOff")
                .and_then(Value::as_array)
                .map(|names| {
                    names
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default(),
        ),
        key_style: match data.get("keyStyle").and_then(Value::as_str) {
            Some(style @ ("solid" | "outline")) => style.to_string(),
            _ => "soft".to_string(),
        },
        key_shape: match data.get("keyShape").and_then(Value::as_str) {
            Some(shape @ ("square" | "round")) => shape.to_string(),
            _ => "rounded".to_string(),
        },
        key_spacing: match data.get("keySpacing").and_then(Value::as_str) {
            Some(spacing @ ("compact" | "roomy")) => spacing.to_string(),
            _ => "normal".to_string(),
        },
        accent_hue: data
            .get("accentHue")
            .and_then(Value::as_u64)
            .filter(|hue| (175..=335).contains(hue))
            .unwrap_or(260) as u16,
        accent_light: data
            .get("accentLight")
            .and_then(Value::as_u64)
            .filter(|light| (10..=80).contains(light))
            .unwrap_or(0) as u8,
        effects: match data.get("effects").and_then(Value::as_str) {
            Some(choice @ ("full" | "light")) => choice.to_string(),
            _ => "auto".to_string(),
        },
        alert_obs: data.get("alertObs") != Some(&json!(false)),
        alert_clips: data.get("alertClips") != Some(&json!(false)),
        routines: routines(data.get("routines"), &mut reader),
        plan: crate::plan::read(data.get("plan")),
        on_close: match data.get("onClose").and_then(Value::as_str) {
            Some(choice @ ("tray" | "quit")) => choice.to_string(),
            _ => "ask".to_string(),
        },
        mic_light: match data.get("micLight").and_then(Value::as_str) {
            Some(choice @ ("always" | "muted")) => choice.to_string(),
            _ => "off".to_string(),
        },
        mini_deck: data.get("miniDeck") == Some(&json!(true)),
        mini_see_through: data.get("miniSeeThrough") == Some(&json!(true)),
        mini_page: data
            .get("miniPage")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        chat_overlay: match data.get("chatOverlay").and_then(Value::as_str) {
            Some(choice @ ("always" | "live")) => choice.to_string(),
            _ => "off".to_string(),
        },
        giveaway_keyword: crate::giveaway::clean_keyword(
            data.get("giveawayKeyword")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        ),
        giveaway_minutes: data
            .get("giveawayMinutes")
            .and_then(Value::as_u64)
            .map(|minutes| minutes as u32)
            .filter(|minutes| crate::giveaway::MINUTES.contains(minutes))
            .unwrap_or(2),
        giveaway_platforms: data
            .get("giveawayPlatforms")
            .and_then(Value::as_array)
            .map(|sites| {
                sites
                    .iter()
                    .filter_map(Value::as_str)
                    .filter(|site| matches!(*site, "twitch" | "youtube" | "kick"))
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        giveaway_never: data
            .get("giveawayNever")
            .and_then(Value::as_array)
            .map(|names| {
                names
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|name| name.trim().chars().take(40).collect::<String>())
                    .filter(|name| !name.is_empty())
                    .take(200)
                    .collect()
            }),
        giveaway_mode: crate::giveaway::clean_mode(
            data.get("giveawayMode")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        )
        .to_string(),
        giveaway_spin: crate::giveaway::clean_spin(
            data.get("giveawaySpin")
                .and_then(Value::as_u64)
                .map_or(6, |seconds| seconds.min(60) as u32),
        ),
        giveaway_ticks: data
            .get("giveawayTicks")
            .and_then(Value::as_bool)
            .unwrap_or(true),
        chat_overlay_at: pair(data.get("chatOverlayAt")),
        chat_overlay_size: pair(data.get("chatOverlaySize")).map(chat_overlay_size),
        chat_overlay_opacity: match data.get("chatOverlayOpacity").and_then(Value::as_u64) {
            Some(percent @ (55 | 70 | 100)) => percent as u8,
            _ => 85,
        },
        chat_overlay_text: match data.get("chatOverlayText").and_then(Value::as_str) {
            Some(size @ ("small" | "large")) => size.to_string(),
            _ => "medium".to_string(),
        },
        edit_all_tools: data.get("editAllTools") == Some(&json!(true)),
        panic_started: data.get("panicStarted") == Some(&json!(true)),
        deck_waits_for_obs: data
            .get("deckWaitsForObs")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        suggestions_off: data.get("suggestionsOff") == Some(&json!(true)),
        tips_off: data.get("tipsOff") == Some(&json!(true)),
        quiet_mode: data.get("quietMode") == Some(&json!(true)),
        saver_on_battery: data.get("saverOnBattery") != Some(&json!(false)),
        update_later: data
            .get("updateLater")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        test_report: data.get("testReport") == Some(&json!(true)),
        modes: crate::modes::modes_from(data.get("modes")),
        modes_auto: data.get("modesAuto") == Some(&json!(true)),
        home: data
            .get("home")
            .map(crate::modes::widgets_from)
            .unwrap_or_else(crate::modes::plain_home),
        calendar_link: data
            .get("calendarLink")
            .and_then(Value::as_str)
            .and_then(|link| crate::calendar::link(link).ok())
            .unwrap_or_default(),
        notes: data
            .get("notes")
            .and_then(Value::as_str)
            .map(|notes| notes.chars().take(2000).collect())
            .unwrap_or_default(),
        mini_deck_at: data
            .get("miniDeckAt")
            .and_then(Value::as_array)
            .filter(|at| at.len() == 2)
            .and_then(|at| {
                let x = i32::try_from(at[0].as_i64()?).ok()?;
                let y = i32::try_from(at[1].as_i64()?).ok()?;
                Some((x, y))
            }),
        mic_light_at: match data.get("micLightAt").and_then(Value::as_str) {
            Some(corner @ ("top-left" | "bottom-right" | "bottom-left")) => corner.to_string(),
            _ => "top-right".to_string(),
        },
        phone_jobs: data
            .get("phoneJobs")
            .and_then(Value::as_object)
            .map(|jobs| {
                jobs.iter()
                    .filter_map(|(phone, job)| Some((phone.clone(), PhoneJob::from_json(job)?)))
                    .collect()
            })
            .unwrap_or_default(),
        connections: data
            .get("connections")
            .and_then(Value::as_object)
            .map(|all| {
                all.iter()
                    .filter(|(name, _)| connection_name(name))
                    .filter_map(|(name, at)| Some((name.clone(), at.as_str()?.to_string())))
                    .filter(|(_, at)| at.len() <= 500)
                    .collect()
            })
            .unwrap_or_default(),
    };
    Ok(Parsed {
        settings,
        changed: number < VERSION || reader.made > 0,
    })
}

/// Version 1 had one list of pages; it becomes the "Streaming" profile.
fn upgrade_v1(data: &Map<String, Value>) -> Map<String, Value> {
    let mut upgraded: Map<String, Value> = data
        .iter()
        .filter(|(field, _)| *field != "pages")
        .map(|(field, value)| (field.clone(), value.clone()))
        .collect();
    let pages = data.get("pages").cloned().unwrap_or(Value::Null);
    upgraded.insert(
        "profiles".into(),
        json!([{"name": DEFAULT_PROFILE, "pages": pages}]),
    );
    upgraded.insert("activeProfile".into(), json!(DEFAULT_PROFILE));
    upgraded
}

/// How Python would show a value in a message, so both apps say the same thing.
fn python_repr(value: &Value) -> String {
    match value {
        Value::String(text) if text.contains('\'') && !text.contains('"') => format!("\"{text}\""),
        Value::String(text) => format!("'{text}'"),
        Value::Null => "None".into(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        other => other.to_string(),
    }
}

fn quoted(text: &str) -> String {
    python_repr(&json!(text))
}

fn boolean(value: Option<&Value>, default: bool, field: &str, reader: &mut Reader) -> bool {
    match value {
        None => default,
        Some(Value::Bool(value)) => *value,
        Some(_) => {
            reader.problem(format!("{field}: must be true or false."));
            default
        }
    }
}

fn label(value: Option<&Value>, at: &str, reader: &mut Reader) -> String {
    match value {
        Some(Value::String(text)) if !text.trim().is_empty() => {
            if text.chars().count() > MAX_LABEL {
                reader.problem(format!("{at}: at most {MAX_LABEL} characters."));
            }
            text.trim().to_string()
        }
        _ => {
            reader.problem(format!("{at}: must be text."));
            String::new()
        }
    }
}

fn profiles(raw: Option<&Value>, reader: &mut Reader) -> Vec<Profile> {
    let Some(Value::Array(raw)) =
        raw.filter(|raw| raw.as_array().is_some_and(|list| !list.is_empty()))
    else {
        reader.problem("profiles: there must be at least one profile.");
        return Vec::new();
    };
    if raw.len() > MAX_PROFILES {
        reader.problem(format!("profiles: at most {MAX_PROFILES}."));
    }
    let mut profiles = Vec::new();
    let mut seen = HashSet::new();
    for (index, profile) in raw.iter().take(MAX_PROFILES).enumerate() {
        let at = format!("profiles[{index}]");
        let Value::Object(profile) = profile else {
            reader.problem(format!("{at}: not a profile."));
            continue;
        };
        let id = reader.id(profile.get("id"));
        let name = label(profile.get("name"), &format!("{at}.name"), reader);
        if !seen.insert(name.to_lowercase()) {
            reader.problem(format!(
                "{at}.name: two profiles are called {}.",
                quoted(&name)
            ));
        }
        let pages = pages(profile.get("pages"), &format!("{at}.pages"), false, reader);
        let empty = json!({});
        let switch = profile.get("switchWhen").unwrap_or(&empty);
        let (apps, on_live) = switch_when(switch, &format!("{at}.switchWhen"), reader);
        let hours = parse_hours(
            switch.get("hours"),
            &format!("{at}.switchWhen.hours"),
            reader,
        );
        let bar = bar(
            profile.get("bar").unwrap_or(&json!([])),
            &format!("{at}.bar"),
            reader,
        );
        let show_bar = match profile.get("showBar") {
            None | Some(Value::Null) => None,
            Some(Value::Bool(show)) => Some(*show),
            Some(_) => {
                reader.problem(format!("{at}.showBar: must be true or false."));
                None
            }
        };
        let (tab_order, hide_tabs) = tabs(profile.get("tabOrder"), profile.get("hideTabs"));
        let bar_per_page = match profile.get("barPer") {
            None | Some(Value::Null) => false,
            Some(Value::String(per)) if per == "deck" => false,
            Some(Value::String(per)) if per == "page" => true,
            Some(_) => {
                reader.problem(format!("{at}.barPer: \"deck\" or \"page\"."));
                false
            }
        };
        profiles.push(Profile {
            icon: tab_icon(profile.get("icon")),
            id,
            name,
            pages,
            apps,
            on_live,
            hours,
            bar,
            bar_per_page,
            show_bar,
            tab_order,
            hide_tabs,
            watch_order: key_ids(profile.get("watchOrder")),
            mini_order: key_ids(profile.get("miniOrder")),
            tablet_order: key_ids(profile.get("tabletOrder")),
            pc_order: key_ids(profile.get("pcOrder")),
        });
    }
    profiles
}

/// A device's own order: key ids, 200 at most; anything else is left out, never an error.
fn key_ids(raw: Option<&Value>) -> Vec<String> {
    raw.and_then(Value::as_array)
        .map(|ids| {
            ids.iter()
                .filter_map(Value::as_str)
                .filter(|id| !id.is_empty() && id.len() <= 64)
                .take(200)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Keys in a device's own order (Edit keys for every device): those in `order` first, as
/// it has them, then the rest as they were. An empty order changes nothing.
pub fn in_order(mut keys: Vec<Key>, order: &[String]) -> Vec<Key> {
    if order.is_empty() {
        return keys;
    }
    keys.sort_by_key(|key| {
        order
            .iter()
            .position(|id| *id == key.id)
            .unwrap_or(usize::MAX)
    });
    keys
}

/// A tab's icon name: short letters, digits and dashes, else none. Never an error.
fn tab_icon(raw: Option<&Value>) -> String {
    raw.and_then(Value::as_str)
        .filter(|name| {
            name.len() <= 40
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
        })
        .unwrap_or_default()
        .to_string()
}

/// A deck's tab order and hidden tabs, cleaned: unknown words dropped, never an error.
fn tabs(order: Option<&Value>, hide: Option<&Value>) -> (Vec<String>, Vec<String>) {
    let mut tokens = Vec::new();
    if let Some(Value::Array(order)) = order {
        let mut seen = HashSet::new();
        let mut lines = 0;
        for token in order.iter().take(200).filter_map(Value::as_str) {
            if token == "line" {
                // Never two side by side, never more than the most
                if lines < MAX_ROW_LINES && tokens.last().is_some_and(|t| t != "line") {
                    lines += 1;
                    tokens.push(token.to_string());
                }
            } else if token == "page" || (ROW_EXTRAS.contains(&token) && seen.insert(token)) {
                tokens.push(token.to_string());
            }
        }
    }
    let hidden = match hide {
        Some(Value::Array(hide)) => ROW_EXTRAS
            .iter()
            .filter(|tab| hide.iter().any(|value| value.as_str() == Some(**tab)))
            .map(|tab| tab.to_string())
            .collect(),
        _ => Vec::new(),
    };
    (tokens, hidden)
}

/// Why a key can't go on the phone's bar, or None if it can: a folder, or a key held to
/// use (ending a stream is held on the deck; the bar would make it one tap).
pub fn pin_problem(key: &Key) -> Option<&'static str> {
    if key.is_folder() {
        return Some("a folder can't go on the phone's bar");
    }
    if key
        .steps()
        .iter()
        .any(|step| crate::actions::action_type(&step.id).is_some_and(|kind| kind.hold))
    {
        return Some("a key you hold to use, like Stop stream, stays on the deck");
    }
    None
}

/// Pins on the phone's bottom bar: up to two, and no folders. A pin is a link,
/// `{"key": "<id>"}`, or a whole key (older files).
fn bar(raw: &Value, at: &str, reader: &mut Reader) -> Vec<Pin> {
    let Value::Array(raw) = raw else {
        reader.problem(format!("{at}: not a list."));
        return Vec::new();
    };
    if raw.len() > MAX_BAR_KEYS {
        reader.problem(format!(
            "{at}: at most {MAX_BAR_KEYS} keys on the bottom bar."
        ));
    }
    let mut keys = Vec::new();
    for (index, key) in raw.iter().take(MAX_BAR_KEYS).enumerate() {
        if let Some(Value::String(id)) = key.get("key").filter(|_| key.get("label").is_none()) {
            if id.trim().is_empty() || id.len() > 64 {
                reader.problem(format!("{at}[{index}].key: a key's id."));
            } else {
                keys.push(Pin::Link(id.clone()));
            }
            continue;
        }
        let Some(parsed) = read_key(key, &format!("{at}[{index}]"), false, reader) else {
            continue;
        };
        if parsed.is_folder() {
            reader.problem(format!(
                "{at}[{index}]: a folder can't go on the bottom bar."
            ));
            continue;
        }
        keys.push(Pin::Key(parsed));
    }
    keys
}

fn parse_hours(raw: Option<&Value>, at: &str, reader: &mut Reader) -> Option<Hours> {
    let raw = match raw {
        None | Some(Value::Null) => return None,
        Some(Value::Object(raw)) => raw,
        Some(_) => {
            reader.problem(format!("{at}: not an object."));
            return None;
        }
    };
    let Some(Value::Array(days_raw)) = raw
        .get("days")
        .filter(|days| days.as_array().is_some_and(|d| !d.is_empty()))
    else {
        reader.problem(format!("{at}.days: pick at least one day."));
        return None;
    };
    let mut days = Vec::new();
    for day in days_raw {
        let number = day.as_str().and_then(|day| {
            DAY_NAMES
                .iter()
                .position(|name| *name == day.to_lowercase())
        });
        let Some(number) = number else {
            reader.problem(format!(
                "{at}.days: {} isn't a day like \"mon\".",
                python_repr(day)
            ));
            return None;
        };
        if !days.contains(&(number as u8)) {
            days.push(number as u8);
        }
    }
    let mut times = Vec::new();
    for field in ["from", "to"] {
        match raw.get(field).and_then(Value::as_str) {
            Some(time) if is_clock(time) => times.push(time.to_string()),
            _ => {
                reader.problem(format!("{at}.{field}: a time like 09:00."));
                return None;
            }
        }
    }
    if times[0] == times[1] {
        reader.problem(format!("{at}: the start and end are the same time."));
        return None;
    }
    days.sort_unstable();
    let end = times.pop().unwrap_or_default();
    let start = times.pop().unwrap_or_default();
    Some(Hours { days, start, end })
}

/// "09:00": two digits of hours (00 to 23), a colon, two of minutes.
fn is_clock(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 5 || bytes[2] != b':' || !text.is_ascii() {
        return false;
    }
    let digits = |range: std::ops::Range<usize>| text[range].parse::<u32>().ok();
    let all_digits = [0, 1, 3, 4].iter().all(|i| bytes[*i].is_ascii_digit());
    all_digits && digits(0..2).is_some_and(|h| h <= 23) && digits(3..5).is_some_and(|m| m <= 59)
}

/// When a deck switches onto the phone by itself: programs in front, going live.
fn switch_when(raw: &Value, at: &str, reader: &mut Reader) -> (Vec<String>, bool) {
    let Value::Object(raw) = raw else {
        reader.problem(format!("{at}: not an object."));
        return (Vec::new(), false);
    };
    let empty = Vec::new();
    let apps = match raw.get("apps") {
        None => &empty,
        Some(Value::Array(apps)) if apps.len() <= MAX_SWITCH_APPS => apps,
        Some(_) => {
            reader.problem(format!(
                "{at}.apps: a list of up to {MAX_SWITCH_APPS} program names."
            ));
            &empty
        }
    };
    let mut names: Vec<String> = Vec::new();
    for app in apps {
        let good = app.as_str().filter(|app| {
            !app.trim().is_empty() && app.chars().count() <= 60 && !app.contains('|')
        });
        let Some(app) = good else {
            reader.problem(format!(
                "{at}.apps: {} isn't a program name like \"zoom.exe\".",
                python_repr(app)
            ));
            continue;
        };
        let name = app.trim().to_lowercase();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let live = boolean(raw.get("live"), false, &format!("{at}.live"), reader);
    (names, live)
}

fn pages(raw: Option<&Value>, at: &str, in_folder: bool, reader: &mut Reader) -> Vec<Page> {
    let most = if in_folder {
        MAX_FOLDER_PAGES
    } else {
        MAX_PAGES
    };
    let Some(Value::Array(raw)) =
        raw.filter(|raw| raw.as_array().is_some_and(|list| !list.is_empty()))
    else {
        reader.problem(format!("{at}: there must be at least one page."));
        return Vec::new();
    };
    if raw.len() > most {
        reader.problem(format!("{at}: at most {most}."));
    }
    let mut pages = Vec::new();
    for (index, page) in raw.iter().take(most).enumerate() {
        let here = format!("{at}[{index}]");
        let Value::Object(page) = page else {
            reader.problem(format!("{here}: not a page."));
            continue;
        };
        let id = reader.id(page.get("id"));
        let name = label(page.get("name"), &format!("{here}.name"), reader);
        let empty = Vec::new();
        let keys_raw = match page.get("keys") {
            None => &empty,
            Some(Value::Array(keys)) => keys,
            Some(_) => {
                reader.problem(format!("{here}.keys: not a list."));
                &empty
            }
        };
        if keys_raw.len() > MAX_KEYS_PER_PAGE {
            reader.problem(format!(
                "{here}.keys: at most {MAX_KEYS_PER_PAGE} on a page."
            ));
        }
        let mut keys = Vec::new();
        for (k, key) in keys_raw.iter().take(MAX_KEYS_PER_PAGE).enumerate() {
            if let Some(key) = read_key(key, &format!("{here}.keys[{k}]"), in_folder, reader) {
                keys.push(key);
            }
        }
        let icon = tab_icon(page.get("icon"));
        let bar = match page.get("bar") {
            Some(raw) if !in_folder => Some(bar(raw, &format!("{here}.bar"), reader)),
            _ => None,
        };
        pages.push(Page {
            id,
            name,
            keys,
            icon,
            bar,
        });
    }
    pages
}

fn read_key(raw: &Value, at: &str, in_folder: bool, reader: &mut Reader) -> Option<Key> {
    let Value::Object(raw) = raw else {
        reader.problem(format!("{at}: not a key."));
        return None;
    };
    let id = reader.id(raw.get("id"));
    let label = label(raw.get("label"), &format!("{at}.label"), reader);
    let icon = match raw.get("icon") {
        None => String::new(),
        Some(Value::String(icon)) if icon.chars().count() <= MAX_LABEL => icon.clone(),
        Some(_) => {
            reader.problem(format!("{at}.icon: must be a short name."));
            String::new()
        }
    };
    let color = match raw.get("color") {
        None => String::new(),
        Some(Value::String(color)) if color.is_empty() || KEY_COLORS.contains(&color.as_str()) => {
            color.clone()
        }
        Some(_) => {
            reader.problem(format!("{at}.color: one of {}.", KEY_COLORS.join(", ")));
            String::new()
        }
    };
    let body = key_body(raw, at, in_folder, reader)?;
    let mut key = Key {
        id,
        label,
        icon,
        color,
        body,
        turns: Vec::new(),
        long_press: None,
        double_tap: None,
        shift: None,
        shortcut: String::new(),
        hidden: 0,
        on_watch: false,
    };
    match raw.get("hide_on") {
        None => {}
        Some(Value::Array(places))
            if places
                .iter()
                .all(|p| p.as_str().is_some_and(|p| PLACES.contains(&p))) =>
        {
            for place in places.iter().filter_map(Value::as_str) {
                key.set_shown_on(place, false);
            }
        }
        Some(_) => reader.problem(format!("{at}.hide_on: a list of {}.", PLACES.join(", "))),
    }
    match raw.get("on_watch") {
        None => {}
        Some(Value::Bool(on)) => key.on_watch = *on,
        Some(_) => reader.problem(format!("{at}.on_watch: true or false.")),
    }
    match raw.get("shortcut") {
        None => {}
        Some(Value::String(keys)) if keys.chars().count() <= MAX_LABEL => {
            key.shortcut = keys.trim().to_string();
        }
        Some(_) => reader.problem(format!("{at}.shortcut: a short shortcut, like Ctrl+Alt+1.")),
    }
    if let Some(second) = raw.get("second") {
        let here = format!("{at}.second");
        if key.is_folder() {
            reader.problem(format!("{here}: a folder can't be two-way."));
            return None;
        }
        if second
            .as_object()
            .is_some_and(|second| TURN_FIELDS.iter().any(|inner| second.contains_key(*inner)))
        {
            reader.problem(format!(
                "{here}: the second job is an action or steps, nothing more."
            ));
            return None;
        }
        key.turns.push(read_key(second, &here, true, reader)?);
    }
    if let Some(more) = raw.get("more") {
        let here = format!("{at}.more");
        let Some(more) = more.as_array().filter(|_| !key.turns.is_empty()) else {
            reader.problem(format!(
                "{here}: a list of what more taps run, after \"second\"."
            ));
            return None;
        };
        if 2 + more.len() > MAX_WAYS {
            reader.problem(format!("{here}: a key takes {MAX_WAYS} ways at most."));
            return None;
        }
        for (index, job) in more.iter().enumerate() {
            let here = format!("{here}.{index}");
            if job
                .as_object()
                .is_some_and(|job| TURN_FIELDS.iter().any(|inner| job.contains_key(*inner)))
            {
                reader.problem(format!("{here}: an action or steps, nothing more."));
                return None;
            }
            key.turns.push(read_key(job, &here, true, reader)?);
        }
    }
    for slot in [LONG_PRESS, DOUBLE_TAP, SHIFT] {
        let Some(raw_job) = raw.get(slot) else {
            continue;
        };
        let here = format!("{at}.{slot}");
        if key.is_folder() {
            reader.problem(format!("{here}: a folder opens on a tap, nothing more."));
            return None;
        }
        if raw_job.as_object().is_some_and(|job| {
            [
                "folder", "second", "more", "shortcut", "hide_on", "on_watch", LONG_PRESS,
                DOUBLE_TAP, SHIFT,
            ]
            .iter()
            .any(|inner| job.contains_key(*inner))
        }) {
            reader.problem(format!("{here}: an action or steps, nothing more."));
            return None;
        }
        let job = read_key(raw_job, &here, true, reader)?;
        if slot == LONG_PRESS && key.holds() {
            reader.problem(format!(
                "{here}: this key is held to use already, so a long press can't do something else."
            ));
            return None;
        }
        if slot == DOUBLE_TAP && job.holds() {
            reader.problem(format!(
                "{here}: something you hold to use, like Stop stream, can't be two taps."
            ));
            return None;
        }
        if slot == SHIFT && job.holds() {
            reader.problem(format!(
                "{here}: something you hold to use, like Stop stream, can't be on Shift."
            ));
            return None;
        }
        match slot {
            LONG_PRESS => key.long_press = Some(Box::new(job)),
            DOUBLE_TAP => key.double_tap = Some(Box::new(job)),
            _ => key.shift = Some(Box::new(job)),
        }
    }
    Some(key)
}

/// What a key does: a folder of keys, several steps, or one action.
fn key_body(
    raw: &Map<String, Value>,
    at: &str,
    in_folder: bool,
    reader: &mut Reader,
) -> Option<Body> {
    if let Some(folder) = raw.get("folder") {
        if raw.contains_key("action") || raw.contains_key("steps") {
            reader.problem(format!(
                "{at}: a folder holds keys; it has no \"action\" or \"steps\"."
            ));
            return None;
        }
        if in_folder {
            reader.problem(format!("{at}: a folder can't hold another folder."));
            return None;
        }
        let before = reader.problems.len();
        let pages = pages(Some(folder), &format!("{at}.folder"), true, reader);
        return (reader.problems.len() == before).then_some(Body::Folder(pages));
    }
    if let Some(steps) = raw.get("steps") {
        if raw.contains_key("action") {
            reader.problem(format!(
                "{at}: a key has \"action\" or \"steps\", not both."
            ));
            return None;
        }
        let steps = read_steps(steps, &format!("{at}.steps"), reader);
        return (!steps.is_empty()).then_some(Body::Steps(steps));
    }
    let here = format!("{at}.action");
    let action = action_from(raw.get("action"), &here, reader)?;
    if action.step_only() {
        let label = action_type(&action.id).map_or("That", |kind| kind.label);
        reader.problem(format!("{here}: {label} can only be one of several steps."));
        return None;
    }
    Some(Body::Steps(vec![action]))
}

/// The steps of one key, run in order. Empty if they can't be used.
fn read_steps(raw: &Value, at: &str, reader: &mut Reader) -> Vec<Action> {
    let Some(raw) = raw.as_array().filter(|list| !list.is_empty()) else {
        reader.problem(format!("{at}: a list of at least one step."));
        return Vec::new();
    };
    if raw.len() > MAX_STEPS {
        reader.problem(format!("{at}: at most {MAX_STEPS} steps in one key."));
        return Vec::new();
    }
    let before = reader.problems.len();
    let steps: Vec<Option<Action>> = raw
        .iter()
        .enumerate()
        .map(|(index, step)| action_from(Some(step), &format!("{at}[{index}]"), reader))
        .collect();
    if reader.problems.len() > before {
        return Vec::new();
    }
    let steps: Vec<Action> = steps.into_iter().flatten().collect();
    if steps.len() > 1 && steps.iter().any(Action::key_only) {
        reader.problem(format!(
            "{at}: {} works on a key of its own, not as one of several steps.",
            steps
                .iter()
                .find(|s| s.key_only())
                .and_then(|s| action_type(&s.id))
                .map_or("That", |k| k.label)
        ));
        return Vec::new();
    }
    if steps.iter().all(Action::step_only) {
        reader.problem(format!(
            "{at}: needs at least one step that does something."
        ));
        return Vec::new();
    }
    let waiting = wait_total(&steps);
    if waiting > MAX_WAIT_TOTAL {
        reader.problem(format!(
            "{at}: at most {MAX_WAIT_TOTAL} seconds of waiting in one key."
        ));
        return Vec::new();
    }
    steps
}

/// Seconds of waiting in a set of steps, a Repeat counting the waits above it each time.
fn wait_total(steps: &[Action]) -> f64 {
    // A Repeat step runs the waits above it (back to the last Repeat) again
    let (mut waiting, mut since_repeat) = (0.0, 0.0);
    for step in steps {
        match step.id.as_str() {
            "wait" => {
                since_repeat += step
                    .field("seconds")
                    .and_then(|s| s.parse::<f64>().ok())
                    .unwrap_or(0.0)
            }
            "repeat" => {
                let times = step
                    .field("times")
                    .and_then(|t| t.parse::<f64>().ok())
                    .unwrap_or(1.0);
                waiting += since_repeat * times;
                since_repeat = 0.0;
            }
            _ => {}
        }
    }
    waiting + since_repeat
}

/// "vmix", or "streamlabs.token": an app there is, or its token.
pub fn connection_name(name: &str) -> bool {
    let app = name
        .strip_suffix(".token")
        .or_else(|| name.strip_suffix(".safe"))
        .unwrap_or(name);
    deck_apps::app(app).is_some()
}

fn panic(raw: &Value, reader: &mut Reader) -> Vec<Action> {
    let Value::Array(raw) = raw else {
        reader.problem("panic: not a list of steps.");
        return Vec::new();
    };
    let mut steps = Vec::new();
    for (index, step) in raw.iter().enumerate() {
        let Some(action) = action_from(Some(step), &format!("panic[{index}]"), reader) else {
            continue;
        };
        if !action_type(&action.id).is_some_and(|kind| kind.panic) {
            let mut allowed: Vec<&str> = crate::actions::panic_actions().collect();
            allowed.sort_unstable();
            reader.problem(format!(
                "panic[{index}]: Panic steps can be {}; not {}.",
                allowed.join(", "),
                quoted(&action.id)
            ));
            continue;
        }
        steps.push(action);
    }
    steps
}

/// Routines, checked one by one. One that can't be used is left out (and the file saved
/// again without it), so a bad routine never stops the decks from loading.
fn routines(raw: Option<&Value>, reader: &mut Reader) -> Vec<crate::routines::Routine> {
    use crate::routines::{Routine, When, MAX_ROUTINES, MAX_STEPS};
    let Some(raw) = raw else {
        return Vec::new();
    };
    let Value::Array(list) = raw else {
        reader.made += 1;
        return Vec::new();
    };
    let mut ids = HashSet::new();
    let mut kept = Vec::new();
    for (index, item) in list.iter().enumerate() {
        let mut inner = Reader {
            problems: Vec::new(),
            ids: HashSet::new(),
            made: 0,
        };
        let routine = (|| {
            let name = item.get("name")?.as_str()?.trim();
            if name.is_empty() || name.chars().count() > 100 {
                return None;
            }
            let when = When::from_json(item.get("when")?)?;
            let steps: Vec<Action> = item
                .get("steps")?
                .as_array()?
                .iter()
                .enumerate()
                .map(|(at, step)| {
                    action_from(
                        Some(step),
                        &format!("routines[{index}].steps[{at}]"),
                        &mut inner,
                    )
                })
                .collect::<Option<_>>()?;
            // A routine never starts another: no loops, and one set of steps at a time
            if steps.is_empty()
                || steps.len() > MAX_STEPS
                || steps.iter().any(Action::key_only)
                || wait_total(&steps) > MAX_WAIT_TOTAL
            {
                return None;
            }
            let id = item
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty() && id.len() <= 40 && !ids.contains(*id))
                .map(str::to_string)
                .unwrap_or_else(|| {
                    inner.made += 1;
                    new_id()
                });
            Some(Routine {
                id,
                name: name.to_string(),
                on: item.get("on") != Some(&json!(false)),
                when,
                steps,
                waits_while_live: item.get("waitWhileLive") == Some(&json!(true)),
            })
        })();
        match routine {
            Some(routine) if inner.problems.is_empty() && kept.len() < MAX_ROUTINES => {
                reader.made += inner.made;
                ids.insert(routine.id.clone());
                kept.push(routine);
            }
            _ => reader.made += 1,
        }
    }
    kept
}

fn mic_guard(raw: &Value, reader: &mut Reader) -> MicGuard {
    let defaults = MicGuard::default();
    let Value::Object(raw) = raw else {
        reader.problem("micGuard: not an object.");
        return defaults;
    };
    let mut number = |field: &str, default: f64, low: f64, high: f64| -> f64 {
        match raw.get(field) {
            None => default,
            Some(Value::Number(value)) => match value.as_f64() {
                Some(value) if value.is_finite() && (low..=high).contains(&value) => value,
                _ => {
                    reader.problem(format!(
                        "micGuard.{field}: must be a number from {low} to {high}."
                    ));
                    default
                }
            },
            Some(_) => {
                reader.problem(format!(
                    "micGuard.{field}: must be a number from {low} to {high}."
                ));
                default
            }
        }
    };
    let talk_seconds = number("talkSeconds", defaults.talk_seconds, 2.0, 10.0);
    let silent_minutes = number("silentMinutes", defaults.silent_minutes, 1.0, 30.0);
    let threshold_db = number("thresholdDb", defaults.threshold_db, -90.0, 0.0);
    let source = match raw.get("source") {
        None => String::new(),
        Some(Value::String(source)) if source.chars().count() <= MAX_FIELD => {
            source.trim().to_string()
        }
        Some(_) => {
            reader.problem("micGuard.source: must be the name of a sound input in OBS.");
            String::new()
        }
    };
    let on = boolean(raw.get("on"), true, "micGuard.on", reader);
    MicGuard {
        on,
        talk_seconds,
        silent_minutes,
        source,
        threshold_db,
    }
}

/// Check one action. Adds to the problems and gives None if it can't be used.
fn action_from(raw: Option<&Value>, at: &str, reader: &mut Reader) -> Option<Action> {
    let Some((raw, id)) = raw
        .and_then(Value::as_object)
        .and_then(|raw| Some((raw, raw.get("do")?.as_str()?)))
    else {
        reader.problem(format!("{at}: an action needs \"do\"."));
        return None;
    };
    let Some(kind) = action_type(id) else {
        reader.problem(format!("{at}: unknown action {}.", quoted(id)));
        return None;
    };
    let before = reader.problems.len();
    let mut fields = Vec::new();
    for field in kind.fields {
        let Some(value) = raw.get(field.name) else {
            if field.required {
                reader.problem(format!(
                    "{at}: {} needs {}.",
                    quoted(id),
                    quoted(field.name)
                ));
            }
            continue;
        };
        let value = match value {
            // A number typed into the file by hand
            Value::Number(number) if field.kind == FieldKind::Seconds => {
                json!(python_number(number.as_f64().unwrap_or(f64::NAN)))
            }
            other => other.clone(),
        };
        match field_problem(field.kind, field.name, &value) {
            Some(problem) => reader.problem(format!("{at}.{}: {problem}", field.name)),
            None => fields.push((
                field.name.to_string(),
                value.as_str().unwrap_or_default().to_string(),
            )),
        }
    }
    let mut extra: Vec<&String> = raw
        .keys()
        .filter(|name| *name != "do" && !kind.fields.iter().any(|field| field.name == *name))
        .collect();
    extra.sort();
    if !extra.is_empty() {
        let extra: Vec<&str> = extra.iter().map(|name| name.as_str()).collect();
        reader.problem(format!(
            "{at}: {} doesn't take {}.",
            quoted(id),
            extra.join(", ")
        ));
    }
    let action = Action {
        id: id.to_string(),
        fields,
    };
    if let Some(problem) = app_problem(&action) {
        reader.problem(format!("{at}: {problem}"));
    }
    (reader.problems.len() == before).then_some(action)
}

/// An app key that brings its program to the front must know the program, and one that
/// switches scene must name the scene: never a guess at either.
pub fn app_problem(action: &Action) -> Option<&'static str> {
    if action.id != "app" {
        return None;
    }
    let mode = action.field("mode").unwrap_or("open");
    let program = action.field("program").unwrap_or_default();
    if mode != "open" && program.trim().is_empty() {
        return Some("the key can't tell which window is this app's. Pick the app again from the list or with Browse….");
    }
    if mode == "scene" && action.field("scene").unwrap_or_default().trim().is_empty() {
        return Some("pick the scene to put on air.");
    }
    None
}

/// A number the way Python's "g" format writes it: 3, 1.5, 0.1.
fn python_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// A bar key's option (final design, "Edit deck: a bar key"): one of its values, a saved
/// level from 0 to 100, or "on" for Send only when I let go.
fn bar_option_problem(name: &str, text: &str) -> Option<String> {
    let values = crate::actions::bar_option_values(name);
    match name {
        "saved" if !text.trim().parse::<u8>().is_ok_and(|level| level <= 100) => {
            Some("is a level from 0 to 100.".into())
        }
        "letGo" if text != "on" => Some("is on, or left out.".into()),
        "saved" | "letGo" => None,
        _ if !values.contains(&text) => Some(format!("must be one of {}.", values.join(", "))),
        _ => None,
    }
}

fn field_problem(kind: FieldKind, name: &str, value: &Value) -> Option<String> {
    let Some(text) = value.as_str().filter(|text| !text.trim().is_empty()) else {
        return Some("must be text.".into());
    };
    if text.chars().count() > MAX_FIELD {
        return Some("too long.".into());
    }
    match kind {
        FieldKind::Cut if text != "cut" => Some("the only transition here is \"cut\".".into()),
        FieldKind::Private if text != "on" => Some("is on, or left out.".into()),
        FieldKind::BarOption => bar_option_problem(name, text),
        FieldKind::Sign if !DESK_SIGNS.contains(&text) => {
            Some(format!("must be one of {}.", DESK_SIGNS.join(", ")))
        }
        FieldKind::Minutes => {
            let minutes = text.trim().parse::<u32>().unwrap_or(0);
            (!(1..=crate::actions::MAX_BREAK_MINUTES).contains(&minutes)).then(|| {
                format!(
                    "must be whole minutes from 1 to {}.",
                    crate::actions::MAX_BREAK_MINUTES
                )
            })
        }
        FieldKind::AppMode if !APP_MODES.contains(&text) => {
            Some(format!("must be one of {}.", APP_MODES.join(", ")))
        }
        FieldKind::Media if !MEDIA_KEYS.contains(&text) => {
            Some(format!("must be one of {}.", MEDIA_KEYS.join(", ")))
        }
        FieldKind::Url if !text.starts_with("https://") && !text.starts_with("http://") => {
            Some("must start with https:// or http://.".into())
        }
        FieldKind::Name if text.chars().count() > 200 || text.chars().any(char::is_control) => {
            Some("must be a short name.".into())
        }
        FieldKind::Channel if !crate::actions::VOICEMEETER_CHANNELS.contains(&text) => {
            Some("must be a channel, like Input 1 or Output 1.".into())
        }
        FieldKind::Times => {
            let times = text.trim().parse::<u32>().unwrap_or(0);
            (!(2..=crate::actions::MAX_REPEAT).contains(&times)).then(|| {
                format!(
                    "must be a whole number from 2 to {}.",
                    crate::actions::MAX_REPEAT
                )
            })
        }
        FieldKind::When if !crate::actions::ONLY_IF.contains(&text) => Some(format!(
            "must be one of {}.",
            crate::actions::ONLY_IF.join(", ")
        )),
        FieldKind::Compare if !crate::actions::COMPARE.contains(&text) => Some(format!(
            "must be one of {}.",
            crate::actions::COMPARE.join(", ")
        )),
        FieldKind::Amount if !text.trim().parse::<f64>().is_ok_and(f64::is_finite) => {
            Some("must be a number, like 1 or -1.".into())
        }
        // "front" is the program in front (final design, Game volume)
        FieldKind::Program
            if text != crate::runner::FRONT_PROGRAM
                && (text.contains(['/', '\\', ':']) || !text.to_lowercase().ends_with(".exe")) =>
        {
            Some("must be a program's file name, like zoom.exe, or front.".into())
        }
        FieldKind::Turn if !crate::actions::TURNS.contains(&text) => {
            Some("is on or off, or left out for both.".into())
        }
        FieldKind::MediaJob if !crate::actions::MEDIA_JOBS.contains(&text) => Some(format!(
            "must be one of {}.",
            crate::actions::MEDIA_JOBS.join(", ")
        )),
        FieldKind::Level if !text.trim().parse::<u8>().is_ok_and(|level| level <= 100) => {
            Some("must be a whole number from 0 to 100.".into())
        }
        FieldKind::Seconds => {
            let seconds = text.trim().parse::<f64>().unwrap_or(f64::NAN);
            (!(0.1..=MAX_WAIT_SECONDS).contains(&seconds))
                .then(|| format!("must be a number of seconds from 0.1 to {MAX_WAIT_SECONDS}."))
        }
        _ => None,
    }
}
