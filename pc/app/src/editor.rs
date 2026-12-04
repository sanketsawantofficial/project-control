//! The deck editor's working copy. Every change is made here and checked; only Save
//! hands the result to the engine, and so to the phones. Nothing a phone shows changes
//! before then. The PC's editor may make every kind of key, laptop keys included: a
//! phone never can (CLAUDE.md).

use deck_core::actions::{action_type, ActionType, FieldKind, ACTIONS, PACKS};
use deck_core::deck::{
    self, Action, Body, Key, Page, Profile, Settings, KEY_COLORS, MAX_KEYS_PER_PAGE, MAX_LABEL,
    MAX_PAGES, MAX_PROFILES,
};

/// The editor's working copy, and where the person is in it.
#[derive(Clone, Debug)]
pub struct Editor {
    settings: Settings,
    /// The deck (profile), page and key being edited.
    pub deck: usize,
    pub page: usize,
    pub key: Option<usize>,
    changed: bool,
}

/// A name as the person typed it: plain, one line, not too long.
fn clean(text: &str, what: &str) -> Result<String, String> {
    let text: String = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    if text.is_empty() {
        return Err(format!("Give the {what} a name"));
    }
    if text.chars().count() > MAX_LABEL {
        return Err(format!(
            "A {what}'s name can be {MAX_LABEL} letters at most"
        ));
    }
    Ok(text)
}

/// A name not used yet among `taken`: "Page 2", "Page 3"…
fn fresh_name(base: &str, taken: &[&str]) -> String {
    if !taken.contains(&base) {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{base} {n}"))
        .find(|name| !taken.contains(&name.as_str()))
        .unwrap_or_else(|| base.to_string())
}

impl Editor {
    pub fn new(settings: Settings) -> Editor {
        let deck = settings
            .active
            .min(settings.profiles.len().saturating_sub(1));
        Editor {
            settings,
            deck,
            page: 0,
            key: None,
            changed: false,
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Something was changed since the editor opened.
    pub fn changed(&self) -> bool {
        self.changed
    }

    pub fn profile(&self) -> &Profile {
        &self.settings.profiles[self.deck]
    }

    fn profile_mut(&mut self) -> &mut Profile {
        self.changed = true;
        &mut self.settings.profiles[self.deck]
    }

    pub fn page(&self) -> &Page {
        &self.profile().pages[self.page]
    }

    fn page_mut(&mut self) -> &mut Page {
        let page = self.page;
        &mut self.profile_mut().pages[page]
    }

    /// The key being edited.
    pub fn selected(&self) -> Option<&Key> {
        self.key.and_then(|index| self.page().keys.get(index))
    }

    fn selected_mut(&mut self) -> Result<&mut Key, String> {
        let index = self.key.ok_or("Pick a key first")?;
        self.page_mut()
            .keys
            .get_mut(index)
            .ok_or_else(|| "That key isn't there any more".to_string())
    }

    // Where the person is

    pub fn open_deck(&mut self, index: usize) {
        if index < self.settings.profiles.len() {
            self.deck = index;
            self.page = 0;
            self.key = None;
        }
    }

    pub fn open_page(&mut self, index: usize) {
        if index < self.profile().pages.len() {
            self.page = index;
            self.key = None;
        }
    }

    pub fn select(&mut self, index: Option<usize>) {
        self.key = index.filter(|index| *index < self.page().keys.len());
    }

    // Keys

    /// A new key that does `action`, named after it, at the end of the page.
    pub fn add_key(&mut self, action: &str) -> Result<(), String> {
        let kind = action_type(action).ok_or("That action isn't in the list")?;
        if kind.step_only {
            return Err(format!(
                "\"{}\" can only be one of several steps",
                kind.label
            ));
        }
        if self.page().keys.len() >= MAX_KEYS_PER_PAGE {
            return Err(format!(
                "A page holds {MAX_KEYS_PER_PAGE} keys at most. Add a page for more."
            ));
        }
        let key = Key::new(kind.label, Action::new(kind.id, &[]));
        let page = self.page_mut();
        page.keys.push(key);
        self.key = Some(self.page().keys.len() - 1);
        Ok(())
    }

    /// Remove the key being edited.
    pub fn remove_key(&mut self) -> Result<(), String> {
        let index = self.key.ok_or("Pick a key first")?;
        if index >= self.page().keys.len() {
            return Err("That key isn't there any more".into());
        }
        self.page_mut().keys.remove(index);
        self.key = None;
        Ok(())
    }

    /// Move the key being edited earlier (-1) or later (+1) on its page.
    pub fn move_key(&mut self, by: isize) {
        let Some(index) = self.key else {
            return;
        };
        let to = index as isize + by;
        if to < 0 || to as usize >= self.page().keys.len() {
            return;
        }
        let to = to as usize;
        self.page_mut().keys.swap(index, to);
        self.key = Some(to);
    }

    pub fn set_label(&mut self, label: &str) -> Result<(), String> {
        let label = clean(label, "key")?;
        self.selected_mut()?.label = label;
        Ok(())
    }

    /// One of the key colours, or "" for none.
    pub fn set_color(&mut self, color: &str) -> Result<(), String> {
        if !color.is_empty() && !KEY_COLORS.contains(&color) {
            return Err("That isn't one of the key colours".into());
        }
        self.selected_mut()?.color = color.to_string();
        Ok(())
    }

    /// What the key does: one action. Fields with the same name keep their values (a
    /// scene key changed to another scene action keeps its scene).
    pub fn set_action(&mut self, action: &str) -> Result<(), String> {
        let kind = action_type(action).ok_or("That action isn't in the list")?;
        if kind.step_only {
            return Err(format!(
                "\"{}\" can only be one of several steps",
                kind.label
            ));
        }
        let key = self.selected_mut()?;
        if key.is_folder() {
            return Err("This key is a folder: it opens its own keys on the phone".into());
        }
        let before: Vec<(String, String)> = key
            .steps()
            .first()
            .map(|action| action.fields.clone())
            .unwrap_or_default();
        let fields = kind
            .fields
            .iter()
            .filter_map(|field| {
                before
                    .iter()
                    .find(|(name, _)| name == field.name)
                    .map(|(name, value)| (name.clone(), value.clone()))
            })
            .collect();
        key.body = Body::Steps(vec![Action {
            id: kind.id.to_string(),
            fields,
        }]);
        key.second = None;
        Ok(())
    }

    /// One field of the key's action. Empty takes the field away.
    pub fn set_field(&mut self, name: &str, value: &str) -> Result<(), String> {
        let key = self.selected_mut()?;
        let Body::Steps(steps) = &mut key.body else {
            return Err("A folder has no fields".into());
        };
        let action = steps.first_mut().ok_or("This key does nothing yet")?;
        let kind = action_type(&action.id).ok_or("That action isn't in the list")?;
        if !kind.fields.iter().any(|field| field.name == name) {
            return Err(format!("\"{}\" has no {name}", kind.label));
        }
        let value = value.trim();
        action.fields.retain(|(field, _)| field != name);
        if !value.is_empty() {
            // In the order the action lists its fields, as the deck file keeps them
            let at = kind
                .fields
                .iter()
                .position(|field| field.name == name)
                .unwrap_or(0);
            let index = action
                .fields
                .iter()
                .position(|(field, _)| {
                    kind.fields.iter().position(|f| f.name == field.as_str()) > Some(at)
                })
                .unwrap_or(action.fields.len());
            action
                .fields
                .insert(index, (name.to_string(), value.to_string()));
        }
        // A new scene or source by name: OBS's old id for it would point elsewhere
        if matches!(name, "name" | "source") {
            action.fields.retain(|(field, _)| field != "uuid");
        }
        Ok(())
    }

    // Pages

    pub fn add_page(&mut self) -> Result<(), String> {
        if self.profile().pages.len() >= MAX_PAGES {
            return Err(format!("A deck holds {MAX_PAGES} pages at most"));
        }
        let taken: Vec<&str> = self
            .profile()
            .pages
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        let name = (taken.len() + 1..)
            .map(|n| format!("Page {n}"))
            .find(|name| !taken.contains(&name.as_str()))
            .unwrap_or_else(|| "Page".into());
        self.profile_mut().pages.push(Page::new(&name, Vec::new()));
        self.page = self.profile().pages.len() - 1;
        self.key = None;
        Ok(())
    }

    pub fn rename_page(&mut self, name: &str) -> Result<(), String> {
        let name = clean(name, "page")?;
        self.page_mut().name = name;
        Ok(())
    }

    /// Remove the page being edited, with its keys. A deck keeps at least one page.
    pub fn remove_page(&mut self) -> Result<(), String> {
        if self.profile().pages.len() <= 1 {
            return Err("A deck needs at least one page".into());
        }
        let page = self.page;
        self.profile_mut().pages.remove(page);
        self.page = page.saturating_sub(1);
        self.key = None;
        Ok(())
    }

    // Decks

    pub fn add_deck(&mut self) -> Result<(), String> {
        if self.settings.profiles.len() >= MAX_PROFILES {
            return Err(format!("{MAX_PROFILES} decks at most"));
        }
        let taken: Vec<&str> = self
            .settings
            .profiles
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        let name = fresh_name("New deck", &taken);
        self.settings
            .profiles
            .push(Profile::new(&name, vec![Page::new("Main", Vec::new())]));
        self.changed = true;
        self.open_deck(self.settings.profiles.len() - 1);
        Ok(())
    }

    /// Each deck's name is used once: a phone picks decks by name.
    pub fn rename_deck(&mut self, name: &str) -> Result<(), String> {
        let name = clean(name, "deck")?;
        let taken = self
            .settings
            .profiles
            .iter()
            .enumerate()
            .any(|(index, p)| index != self.deck && p.name.eq_ignore_ascii_case(&name));
        if taken {
            return Err("Another deck already has that name".into());
        }
        self.profile_mut().name = name;
        Ok(())
    }

    /// This deck comes up while live. Only one deck can be the live deck.
    pub fn set_on_live(&mut self, on: bool) {
        let deck = self.deck;
        for (index, profile) in self.settings.profiles.iter_mut().enumerate() {
            profile.on_live = on && index == deck;
        }
    }

    /// The programs that bring this deck up: names or file names, split by commas or
    /// spaces ("zoom.exe, Teams"). Empty for none.
    pub fn set_apps(&mut self, text: &str) -> Result<(), String> {
        let mut apps: Vec<String> = Vec::new();
        for word in text
            .split([',', ';'])
            .map(str::trim)
            .filter(|w| !w.is_empty())
        {
            let mut file = word.to_lowercase();
            if !file.ends_with(".exe") {
                file.push_str(".exe");
            }
            if file.len() > 64 || file.contains(['/', '\\', ':']) {
                return Err(format!("{word} isn't a program's name, like zoom.exe"));
            }
            if !apps.contains(&file) {
                apps.push(file);
            }
        }
        self.profile_mut().apps = apps;
        Ok(())
    }

    /// Working hours: days ("Mon Tue Wed Thu Fri", or empty for none) and "09:00" to
    /// "17:30".
    pub fn set_hours(&mut self, days: &str, start: &str, end: &str) -> Result<(), String> {
        let mut picked: Vec<u8> = Vec::new();
        for word in days
            .split([',', ' '])
            .map(str::trim)
            .filter(|w| !w.is_empty())
        {
            let short = word.to_lowercase().chars().take(3).collect::<String>();
            let Some(day) = deck_core::deck::DAY_NAMES.iter().position(|d| *d == short) else {
                return Err(format!("{word} isn't a day, like Mon or Tue"));
            };
            if !picked.contains(&(day as u8)) {
                picked.push(day as u8);
            }
        }
        if picked.is_empty() {
            self.profile_mut().hours = None;
            return Ok(());
        }
        picked.sort_unstable();
        let clock = |text: &str| -> Result<String, String> {
            let text = text.trim();
            let (hour, minute) = text.split_once(':').ok_or("Times look like 09:00")?;
            let (hour, minute): (u32, u32) = (
                hour.parse().map_err(|_| "Times look like 09:00")?,
                minute.parse().map_err(|_| "Times look like 09:00")?,
            );
            if hour > 23 || minute > 59 {
                return Err("Times look like 09:00".into());
            }
            Ok(format!("{hour:02}:{minute:02}"))
        };
        let (start, end) = (clock(start)?, clock(end)?);
        if start == end {
            return Err("Working hours need a start and an end".into());
        }
        self.profile_mut().hours = Some(deck_core::deck::Hours {
            days: picked,
            start,
            end,
        });
        Ok(())
    }

    /// Remove the deck being edited. There is always at least one.
    pub fn remove_deck(&mut self) -> Result<(), String> {
        if self.settings.profiles.len() <= 1 {
            return Err("You need at least one deck".into());
        }
        let deck = self.deck;
        self.settings.profiles.remove(deck);
        if self.settings.active > deck || self.settings.active >= self.settings.profiles.len() {
            self.settings.active = self.settings.active.saturating_sub(1);
        }
        self.changed = true;
        self.open_deck(deck.saturating_sub(1));
        Ok(())
    }

    // Checking

    /// The working copy, checked exactly as the deck file is. Problems are in words,
    /// with the deck, page and key they are about.
    pub fn check(&self) -> Result<Settings, Vec<String>> {
        match deck::parse(&self.settings.to_json()) {
            Ok(parsed) => Ok(parsed.settings),
            Err(error) => Err(error
                .problems
                .iter()
                .map(|problem| readable(problem, &self.settings))
                .collect()),
        }
    }
}

/// Every action matching the words (in its name or group), in one group or all ("").
pub fn library(words: &str, pack: &str) -> Vec<&'static ActionType> {
    let words = words.trim().to_lowercase();
    ACTIONS
        .iter()
        .filter(|kind| !kind.step_only)
        .filter(|kind| pack.is_empty() || kind.pack == pack)
        .filter(|kind| {
            words.is_empty()
                || kind.label.to_lowercase().contains(&words)
                || pack_name(kind.pack).to_lowercase().contains(&words)
                || kind.app.to_lowercase().contains(&words)
        })
        .collect()
}

/// A group's name for people: "obs" is "OBS".
pub fn pack_name(pack: &str) -> &'static str {
    PACKS
        .iter()
        .find(|(id, _)| *id == pack)
        .map(|(_, name)| *name)
        .unwrap_or("Other")
}

/// The fields a person fills in for an action: never OBS's own hidden ids.
pub fn visible_fields(
    kind: &ActionType,
) -> impl Iterator<Item = &'static deck_core::actions::Field> {
    kind.fields
        .iter()
        .filter(|field| field.kind != FieldKind::Hidden)
}

/// A deck file problem in the person's words: "profiles[0].pages[1].keys[2].action.name:
/// must be text." becomes "Streaming › Scenes › Gameplay: scene must be text."
pub fn readable(problem: &str, settings: &Settings) -> String {
    let (path, words) = problem.split_once(": ").unwrap_or(("", problem));
    let mut place: Vec<String> = Vec::new();
    let mut field = String::new();
    let (mut profile, mut page): (Option<&Profile>, Option<&Page>) = (None, None);
    for part in path.split('.') {
        let (name, index) = match part.split_once('[') {
            Some((name, rest)) => (name, rest.trim_end_matches(']').parse::<usize>().ok()),
            None => (part, None),
        };
        match (name, index) {
            ("profiles", Some(i)) => {
                profile = settings.profiles.get(i);
                place.push(profile.map(|p| p.name.clone()).unwrap_or_default());
            }
            ("pages", Some(i)) => {
                page = profile.and_then(|p| p.pages.get(i));
                place.push(page.map(|p| p.name.clone()).unwrap_or_default());
            }
            ("keys", Some(i)) => {
                let key = page.and_then(|p| p.keys.get(i));
                place.push(key.map(|k| k.label.clone()).unwrap_or_default());
            }
            ("action" | "steps" | "folder", _) => {}
            (other, _) => field = other.to_string(),
        }
    }
    place.retain(|part| !part.is_empty());
    let field = match field.as_str() {
        "name" => "scene ",
        "source" => "source ",
        "" => "",
        _ => "",
    };
    if place.is_empty() {
        format!("{field}{words}")
    } else {
        format!("{}: {field}{words}", place.join(" › "))
    }
}
