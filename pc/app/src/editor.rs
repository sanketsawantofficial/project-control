//! The deck editor's working copy. Every change is made here and checked; only Save
//! hands the result to the engine, and so to the phones. Nothing a phone shows changes
//! before then. The PC's editor may make every kind of key, laptop keys included: a
//! phone never can (CLAUDE.md).

use deck_core::actions::{action_type, ActionType, Field, FieldKind, ACTIONS, PACKS};
use deck_core::deck::{
    self, Action, Body, Key, Page, Profile, Settings, DOUBLE_TAP, KEY_COLORS, LONG_PRESS,
    MAX_BAR_KEYS, MAX_FOLDER_PAGES, MAX_KEYS_PER_PAGE, MAX_LABEL, MAX_PAGES, MAX_PROFILES,
    MAX_STEPS, SHIFT, TURNS, WATCH_KEYS,
};

/// The editor's working copy, and where the person is in it.
#[derive(Clone, Debug)]
pub struct Editor {
    settings: Settings,
    /// The settings as this copy was opened, or last saved.
    before: Settings,
    /// The deck (profile), page and key being edited.
    pub deck: usize,
    pub page: usize,
    pub key: Option<usize>,
    /// The step of the key being edited whose fields are shown.
    pub step: usize,
    /// The job being edited: None for a tap, or "long_press", "double_tap" or "shift".
    pub slot: Option<&'static str>,
    /// Inside a folder: the deck page that holds it and its place there. `page` and
    /// `key` are then the folder's own.
    pub folder: Option<(usize, usize)>,
    /// A key of the phone's bar's own being edited: its place among the pins of the page
    /// open. `key` is then None.
    pub pin: Option<usize>,
    changed: bool,
    /// The deck as it was when the key panel opened on a key: Cancel puts it back (plan 6.63).
    opened: Option<Box<Opened>>,
    /// Something to say after a change that worked, like a pin that went with its key.
    note: Option<String>,
    /// Keys picked together on the page open (plan 6.59), in order, and the last one
    /// picked (where Shift+click starts a range).
    picked: Vec<usize>,
    last_picked: Option<usize>,
    /// Decks ticked in All your decks, by id.
    ticked: Vec<String>,
    /// Keys copied with Ctrl+C (plan 6.71), ready to paste on any page or deck.
    copied: Vec<Key>,
    /// The deck before each change, newest last (plans 6.84 and 4.32): Undo steps back
    /// through them, so a removal needs no question first.
    history: Vec<Mark>,
}

/// The deck, the deck open, the page open and the folder open, kept for Undo.
pub type Mark = (Settings, usize, usize, Option<(usize, usize)>);

/// How many changes Undo can step back through.
pub const UNDO_STEPS: usize = 50;

/// Where a key is on a deck: its page, the folder that holds it (the deck page and the
/// folder key's place), and its place on that page.
type Place = (usize, Option<(usize, usize)>, usize);

/// One key that can go on the phone's bar, for "+ Add" (plan 6.61).
#[derive(Clone, Debug, PartialEq)]
pub struct BarChoice {
    pub id: String,
    pub label: String,
    /// "Main", or "Main › Scenes" for a key in a folder.
    pub place: String,
}

/// Everything Cancel in the key panel needs to put back.
#[derive(Clone, Debug)]
struct Opened {
    settings: Settings,
    changed: bool,
    deck: usize,
    page: usize,
    folder: Option<(usize, usize)>,
    key: Option<usize>,
    pin: Option<usize>,
}

/// One key found by Find a key: where it is, and how to say so.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub deck: usize,
    pub page: usize,
    pub key: usize,
    /// Inside a folder key: its page and place there.
    pub inner: Option<(usize, usize)>,
    /// "Streaming › Main › Gameplay"
    pub words: String,
}

/// Keys whose name or action matches the words, in every deck, page and folder.
pub fn find(settings: &Settings, words: &str) -> Vec<Spot> {
    let words = words.trim().to_lowercase();
    if words.is_empty() {
        return Vec::new();
    }
    let matches = |key: &Key| {
        key.label.to_lowercase().contains(&words)
            || key.steps().iter().any(|action| {
                action_type(&action.id)
                    .is_some_and(|kind| kind.label.to_lowercase().contains(&words))
                    || action
                        .fields
                        .iter()
                        .any(|(_, value)| value.to_lowercase().contains(&words))
            })
    };
    let mut found = Vec::new();
    for (d, profile) in settings.profiles.iter().enumerate() {
        for (p, page) in profile.pages.iter().enumerate() {
            for (k, key) in page.keys.iter().enumerate() {
                if matches(key) {
                    found.push(Spot {
                        deck: d,
                        page: p,
                        key: k,
                        inner: None,
                        words: format!("{} › {} › {}", profile.name, page.name, key.label),
                    });
                }
                if let Body::Folder(pages) = &key.body {
                    for (ip, inner) in pages.iter().enumerate() {
                        for (ik, inner_key) in inner.keys.iter().enumerate() {
                            if matches(inner_key) {
                                found.push(Spot {
                                    deck: d,
                                    page: p,
                                    key: k,
                                    inner: Some((ip, ik)),
                                    words: format!(
                                        "{} › {} › {} › {}",
                                        profile.name, page.name, key.label, inner_key.label
                                    ),
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    found.truncate(50);
    found
}

/// The decks as edited, over everything else as it is `now`. Edit deck works on a copy of
/// all the settings, and may stay open for an hour: a setting changed meanwhile, a deck a
/// phone switched to or a key made elsewhere stays. `before`: the copy as it was opened, or
/// last saved. A deck changed on both sides keeps what was edited here.
pub fn over(before: &Settings, edited: Settings, now: Settings) -> Settings {
    let named = |settings: &Settings, name: &str| -> Option<Profile> {
        let found = settings.profiles.iter().find(|deck| deck.name == name);
        found.cloned()
    };
    let deck_in_use = |settings: &Settings| -> Option<String> {
        let deck = settings.profiles.get(settings.active);
        deck.map(|deck| deck.name.clone())
    };
    let mut joined = now;
    let in_use = if edited.active == before.active {
        deck_in_use(&joined)
    } else {
        deck_in_use(&edited)
    };
    if edited.profiles != before.profiles {
        // A deck made elsewhere meanwhile isn't in the copy, and isn't lost with it
        let elsewhere: Vec<Profile> = joined
            .profiles
            .iter()
            .filter(|deck| {
                named(before, &deck.name).is_none() && named(&edited, &deck.name).is_none()
            })
            .cloned()
            .collect();
        let decks = edited.profiles.into_iter().map(|deck| {
            if named(before, &deck.name).as_ref() == Some(&deck) {
                named(&joined, &deck.name).unwrap_or(deck)
            } else {
                deck
            }
        });
        joined.profiles = decks.chain(elsewhere).take(MAX_PROFILES).collect();
    }
    let at = |name: String| joined.profiles.iter().position(|deck| deck.name == name);
    joined.active = in_use
        .and_then(at)
        .unwrap_or(edited.active.min(joined.profiles.len().saturating_sub(1)));
    if edited.edit_all_tools != before.edit_all_tools {
        joined.edit_all_tools = edited.edit_all_tools;
    }
    if edited.recent_actions != before.recent_actions {
        joined.recent_actions = edited.recent_actions;
    }
    joined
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
    // Too long: its first letters, never nothing (beta.10's hand test lost all that was typed)
    let cut: String = text.chars().take(MAX_LABEL).collect();
    Ok(cut.trim_end().to_string())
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
            before: settings.clone(),
            settings,
            deck,
            page: 0,
            key: None,
            step: 0,
            slot: None,
            folder: None,
            pin: None,
            changed: false,
            opened: None,
            note: None,
            picked: Vec::new(),
            last_picked: None,
            copied: Vec::new(),
            ticked: Vec::new(),
            history: Vec::new(),
        }
    }

    // Undo (plans 6.84 and 4.32)

    /// Where the deck is now, to keep if the next change changes it.
    pub fn mark(&self) -> Mark {
        (self.settings.clone(), self.deck, self.page, self.folder)
    }

    /// Keeps the deck as it was before a change, if the change did change it.
    pub fn keep_for_undo(&mut self, before: Mark) {
        if before.0 == self.settings {
            return;
        }
        self.history.push(before);
        if self.history.len() > UNDO_STEPS {
            self.history.remove(0);
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    /// Puts the deck back as it was before the last change, on the page it was on.
    pub fn undo(&mut self) -> Result<(), String> {
        let Some((settings, deck, page, folder)) = self.history.pop() else {
            return Err("Nothing to undo".into());
        };
        self.settings = settings;
        self.deck = deck.min(self.settings.profiles.len().saturating_sub(1));
        self.folder = folder;
        self.page = page;
        self.key = None;
        self.pin = None;
        self.step = 0;
        self.slot = None;
        self.picked.clear();
        self.last_picked = None;
        self.opened = None;
        self.changed = true;
        if self.page >= self.pages().len() {
            self.folder = None;
            self.page = 0;
        }
        Ok(())
    }

    // Keys from OBS (plan 6.71)

    /// OBS's scenes that no key on this deck switches to yet, in OBS's order.
    pub fn missing_scenes(&self, scenes: &[String]) -> Vec<String> {
        let on_keys: Vec<String> = self
            .profile()
            .every_key()
            .into_iter()
            .flat_map(|key| key.steps())
            .filter(|step| step.id == "scene")
            .filter_map(|step| step.field("name").map(str::to_string))
            .collect();
        scenes
            .iter()
            .filter(|scene| !on_keys.contains(scene))
            .cloned()
            .collect()
    }

    /// Keys on this deck that switch to a scene OBS no longer has (plan 6.105), by name;
    /// none while OBS's scenes aren't known.
    pub fn lost_scene_keys(&self, scenes: &[String]) -> Vec<String> {
        if scenes.is_empty() {
            return Vec::new();
        }
        let mut lost: Vec<String> = self
            .profile()
            .every_key()
            .into_iter()
            .filter(|key| {
                key.steps().iter().any(|step| {
                    step.id == "scene"
                        && step.field("name").is_some_and(|name| {
                            !name.is_empty() && !scenes.iter().any(|s| s == name)
                        })
                })
            })
            .map(|key| key.label.clone())
            .collect();
        lost.dedup();
        lost
    }

    /// One key for each of OBS's scenes not on a key yet, named after its scene, at the
    /// end of the page open. A full page takes what fits and says so.
    pub fn add_scene_keys(&mut self, scenes: &[String]) -> Result<(), String> {
        let missing = self.missing_scenes(scenes);
        if missing.is_empty() {
            return Err("Every scene in OBS is on a key already".into());
        }
        let room = MAX_KEYS_PER_PAGE.saturating_sub(self.page().keys.len());
        if room == 0 {
            return Err(format!(
                "This page is full: it holds {MAX_KEYS_PER_PAGE} keys"
            ));
        }
        let adding: Vec<Key> = missing
            .iter()
            .take(room)
            .map(|scene| {
                let label = deck_core::deck::short_label(scene);
                Key::new(&label, Action::new("scene", &[("name", scene)]))
            })
            .collect();
        let count = adding.len();
        self.page_mut().keys.extend(adding);
        self.note = Some(if count == missing.len() {
            format!(
                "Added {count} scene {}",
                if count == 1 { "key" } else { "keys" }
            )
        } else {
            format!(
                "Added {count} of {} scenes: a page holds {MAX_KEYS_PER_PAGE} keys",
                missing.len()
            )
        });
        Ok(())
    }

    // Copy and paste (plan 6.71)

    /// Copy the picked keys, or the key being edited.
    pub fn copy_keys(&mut self) -> Result<(), String> {
        let keys: Vec<Key> = if self.picked.is_empty() {
            self.selected().into_iter().cloned().collect()
        } else {
            self.picked
                .iter()
                .filter_map(|at| self.page().keys.get(*at).cloned())
                .collect()
        };
        if keys.is_empty() {
            return Err("Pick a key to copy first".into());
        }
        self.note = Some(format!(
            "Copied {}. Ctrl+V pastes on any page",
            Self::picked_words(keys.len())
        ));
        self.copied = keys;
        Ok(())
    }

    /// How many keys are copied, ready to paste.
    pub fn copied_count(&self) -> usize {
        self.copied.len()
    }

    /// Paste the copied keys at the end of the page open, with new ids. A page that
    /// fills up takes what fits; a folder never goes inside a folder.
    pub fn paste_keys(&mut self) -> Result<(), String> {
        if self.copied.is_empty() {
            return Err("Copy a key first (Ctrl+C)".into());
        }
        let in_folder = self.folder.is_some();
        let fits: Vec<Key> = self
            .copied
            .iter()
            .filter(|key| !(in_folder && key.is_folder()))
            .map(Key::with_new_ids)
            .collect();
        let room = MAX_KEYS_PER_PAGE.saturating_sub(self.page().keys.len());
        if room == 0 {
            return Err(format!(
                "This page is full: it holds {MAX_KEYS_PER_PAGE} keys"
            ));
        }
        let wanted = self.copied.len();
        let pasted: Vec<Key> = fits.into_iter().take(room).collect();
        let count = pasted.len();
        self.page_mut().keys.extend(pasted);
        self.note = Some(if count == wanted {
            format!("Pasted {}", Self::picked_words(count))
        } else {
            format!("Pasted {count} of {wanted}: a page holds {MAX_KEYS_PER_PAGE} keys, and a folder can't go in a folder")
        });
        Ok(())
    }

    // Several keys at once (plan 6.59)

    /// The keys picked on the page open, by place.
    pub fn picked(&self) -> &[usize] {
        &self.picked
    }

    /// Pick or unpick one key (Ctrl+click), or every key from the last one picked to
    /// this one (Shift+click).
    pub fn pick(&mut self, at: usize, range: bool) {
        if at >= self.page().keys.len() {
            return;
        }
        match (range, self.last_picked) {
            (true, Some(from)) => {
                let (low, high) = (from.min(at), from.max(at));
                for each in low..=high {
                    if !self.picked.contains(&each) {
                        self.picked.push(each);
                    }
                }
            }
            _ => {
                if let Some(place) = self.picked.iter().position(|each| *each == at) {
                    self.picked.remove(place);
                } else {
                    self.picked.push(at);
                }
            }
        }
        self.picked.sort_unstable();
        self.last_picked = Some(at);
    }

    pub fn pick_all(&mut self) {
        self.picked = (0..self.page().keys.len()).collect();
    }

    pub fn clear_picked(&mut self) {
        self.picked.clear();
        self.last_picked = None;
    }

    fn picked_words(count: usize) -> String {
        if count == 1 {
            "1 key".to_string()
        } else {
            format!("{count} keys")
        }
    }

    /// Move the picked keys to another page, in their order. A page that fills up takes
    /// what fits, and the words say so: "Moved 2 of 3 to Gaming: a page holds 48 keys".
    pub fn move_picked(&mut self, to: usize) -> Result<(), String> {
        if self.picked.is_empty() {
            return Err("Pick some keys first".into());
        }
        if to >= self.pages().len() {
            return Err("That page isn't there any more".into());
        }
        if to == self.page {
            return Err("They're on that page already".into());
        }
        let room = MAX_KEYS_PER_PAGE.saturating_sub(self.pages()[to].keys.len());
        let wanted = self.picked.len();
        let moving: Vec<usize> = self.picked.iter().copied().take(room).collect();
        if moving.is_empty() {
            return Err(format!(
                "{} is full: a page holds {MAX_KEYS_PER_PAGE} keys",
                self.pages()[to].name
            ));
        }
        let from = self.page;
        let mut keys = Vec::new();
        for at in moving.iter().rev() {
            keys.push(self.pages_mut()[from].keys.remove(*at));
        }
        keys.reverse();
        self.pages_mut()[to].keys.extend(keys);
        let name = self.pages()[to].name.clone();
        self.note = Some(if moving.len() == wanted {
            format!("Moved {} to {name}", Self::picked_words(wanted))
        } else {
            format!(
                "Moved {} of {wanted} to {name}: a page holds {MAX_KEYS_PER_PAGE} keys",
                moving.len()
            )
        });
        self.key = None;
        self.pin = None;
        self.clear_picked();
        Ok(())
    }

    /// A key let go on a page's tab (flow review item 8): it moves to that page of this
    /// level, with the other picked keys when it's one of them.
    pub fn move_key_to_page(&mut self, key: usize, to: usize) -> Result<(), String> {
        if key >= self.page().keys.len() {
            return Err("That key isn't there any more".into());
        }
        if !self.picked.contains(&key) {
            self.picked = vec![key];
        }
        self.picked.sort_unstable();
        self.move_picked(to)
    }

    /// Give every picked key one colour ("" for none).
    /// Where picked keys can go (plan 6.59): the pages of this level, then, inside a
    /// folder, out of it, or, on a deck page, into each folder on the page.
    pub fn move_choices(&self) -> Vec<String> {
        let mut choices: Vec<String> = self.pages().iter().map(|p| p.name.clone()).collect();
        if self.folder.is_some() {
            choices.push("Out of the folder".into());
        } else {
            for (at, key) in self.page().keys.iter().enumerate() {
                if key.is_folder() && !self.picked.contains(&at) {
                    choices.push(format!("Into {}", key.label));
                }
            }
        }
        choices
    }

    /// Move the picked keys to the place `choice` names in [`move_choices`].
    pub fn move_picked_choice(&mut self, choice: usize) -> Result<(), String> {
        let pages = self.pages().len();
        if choice < pages {
            return self.move_picked(choice);
        }
        if self.picked.is_empty() {
            return Err("Pick some keys first".into());
        }
        if let Some((deck_page, _)) = self.folder {
            if choice != pages {
                return Err("That place isn't there any more".into());
            }
            let room = MAX_KEYS_PER_PAGE.saturating_sub(self.profile().pages[deck_page].keys.len());
            let moving: Vec<usize> = self.picked.iter().copied().take(room).collect();
            if moving.is_empty() {
                return Err(format!("The page that holds this folder is full: a page holds {MAX_KEYS_PER_PAGE} keys"));
            }
            let mut keys = Vec::new();
            for at in moving.iter().rev() {
                keys.push(self.page_mut().keys.remove(*at));
            }
            keys.reverse();
            let count = keys.len();
            self.profile_mut().pages[deck_page].keys.extend(keys);
            self.note = Some(format!(
                "Moved {} out of the folder",
                Self::picked_words(count)
            ));
        } else {
            let folders: Vec<usize> = self
                .page()
                .keys
                .iter()
                .enumerate()
                .filter(|(at, key)| key.is_folder() && !self.picked.contains(at))
                .map(|(at, _)| at)
                .collect();
            let target = *folders
                .get(choice - pages)
                .ok_or("That folder isn't there any more")?;
            let name = self.page().keys[target].label.clone();
            let room = match &self.page().keys[target].body {
                Body::Folder(inner) => {
                    MAX_KEYS_PER_PAGE.saturating_sub(inner.first().map_or(0, |p| p.keys.len()))
                }
                Body::Steps(_) => 0,
            };
            // A folder can't go inside a folder
            let moving: Vec<usize> = self
                .picked
                .iter()
                .copied()
                .filter(|at| !self.page().keys[*at].is_folder())
                .take(room)
                .collect();
            if moving.is_empty() {
                return Err(format!("{name} has no room, or the picked keys are folders, which can't go in a folder"));
            }
            let wanted = self.picked.len();
            let mut keys = Vec::new();
            for at in moving.iter().rev() {
                keys.push(self.page_mut().keys.remove(*at));
            }
            keys.reverse();
            let count = keys.len();
            let target = target - moving.iter().filter(|at| **at < target).count();
            if let Body::Folder(inner) = &mut self.page_mut().keys[target].body {
                if inner.is_empty() {
                    inner.push(Page::new("Page 1", Vec::new()));
                }
                inner[0].keys.extend(keys);
            }
            self.note = Some(if count == wanted {
                format!("Moved {} into {name}", Self::picked_words(count))
            } else {
                format!("Moved {count} of {wanted} into {name}: a folder holds no folders, and its page holds {MAX_KEYS_PER_PAGE} keys")
            });
        }
        self.key = None;
        self.pin = None;
        self.clear_picked();
        Ok(())
    }

    pub fn color_picked(&mut self, color: &str) -> Result<(), String> {
        if !color.is_empty() && !KEY_COLORS.contains(&color) {
            return Err("That isn't one of the key colours".into());
        }
        if self.picked.is_empty() {
            return Err("Pick some keys first".into());
        }
        let picked = self.picked.clone();
        for at in picked {
            self.page_mut().keys[at].color = color.to_string();
        }
        Ok(())
    }

    /// Remove the picked keys, and their pins on the phone's bar. Cancel puts them back.
    pub fn remove_picked(&mut self) -> Result<(), String> {
        if self.picked.is_empty() {
            return Err("Pick some keys first".into());
        }
        let picked = self.picked.clone();
        let mut gone = Vec::new();
        for at in picked.iter().rev() {
            gone.push(self.page_mut().keys.remove(*at));
        }
        for key in &gone {
            self.profile_mut().unlink(&key.id);
        }
        self.note = Some(format!(
            "Removed {}. Cancel puts them back",
            Self::picked_words(gone.len())
        ));
        self.key = None;
        self.pin = None;
        self.clear_picked();
        Ok(())
    }

    /// What to say about the last change, once.
    pub fn take_note(&mut self) -> Option<String> {
        self.note.take()
    }

    /// After Save in the key panel (plan 6.63): a fresh editor on the saved deck, at the
    /// same deck, folder and page, with the panel closed. Edit deck stays open.
    pub fn reopen(&self, saved: Settings) -> Editor {
        let mut editor = Editor::new(saved);
        editor.open_deck(self.deck);
        if let Some((page, key)) = self.folder {
            editor.open_page(page);
            editor.select(Some(key));
            if editor.open_folder().is_err() {
                editor.close_folder();
            }
        }
        editor.open_page(self.page);
        editor.select(None);
        editor
    }

    /// More tools or Fewer tools, chosen while editing: no change to the deck, so there's
    /// nothing to save or undo, and Undo and Cancel keep the choice.
    pub fn all_tools(&mut self, on: bool) {
        self.settings.edit_all_tools = on;
        for mark in &mut self.history {
            mark.0.edit_all_tools = on;
        }
        if let Some(opened) = &mut self.opened {
            opened.settings.edit_all_tools = on;
        }
    }

    /// Remember the deck as it is now, for Cancel in the key panel.
    fn remember(&mut self, key: Option<usize>) {
        self.opened = Some(Box::new(Opened {
            settings: self.settings.clone(),
            changed: self.changed,
            deck: self.deck,
            page: self.page,
            folder: self.folder,
            key,
            pin: self.pin,
        }));
    }

    /// Cancel in the key panel: everything changed since it opened on this key goes back,
    /// and the key is shown as it was. A key that was new goes away. False when there's
    /// nothing to put back.
    pub fn revert_key(&mut self) -> bool {
        let Some(opened) = self.opened.take() else {
            return false;
        };
        let Opened {
            settings,
            changed,
            deck,
            page,
            folder,
            key,
            pin,
        } = *opened;
        self.settings = settings;
        self.changed = changed;
        self.deck = deck;
        self.folder = folder;
        self.page = page.min(self.pages().len().saturating_sub(1));
        self.select(key);
        if key.is_none() && pin.is_some() {
            self.pin = pin.filter(|at| self.own_pin(*at).is_some());
        }
        true
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// The working copy was saved as `saved` (final design: Edit deck saves itself), so
    /// nothing is waiting. Where the person is, Undo and the key panel stay as they were.
    pub fn mark_saved(&mut self, saved: Settings) {
        self.before = saved;
        self.changed = false;
    }

    /// The settings as this copy was opened, or last saved: what `over` compares with.
    pub fn before(&self) -> &Settings {
        &self.before
    }

    /// The decks changed elsewhere (a key made from a clip, a phone's switch) while nothing
    /// here waits to be saved: the copy takes them, at the same deck, page and key.
    pub fn follow(&mut self, now: &Settings) {
        let same = now.profiles == self.before.profiles && now.active == self.before.active;
        if self.changed || same {
            return;
        }
        let deck = self.profile().name.clone();
        let Some(deck) = now.profiles.iter().position(|other| other.name == deck) else {
            return;
        };
        let open_key = |editor: &Editor| -> Option<String> {
            let page = editor.pages().get(editor.page)?;
            page.keys.get(editor.key?).map(|key| key.id.clone())
        };
        let was = open_key(self);
        self.settings = now.clone();
        let before = std::mem::replace(&mut self.before, now.clone());
        // Undo and Cancel go back over what was edited here, not over what came from elsewhere
        let marks = self.history.iter_mut().map(|mark| &mut mark.0);
        for settings in marks.chain(self.opened.iter_mut().map(|opened| &mut opened.settings)) {
            *settings = over(&before, settings.clone(), now.clone());
        }
        self.deck = deck;
        let folder_there = self.folder.is_none_or(|(page, key)| {
            let keys = self.profile().pages.get(page).map(|page| &page.keys);
            keys.and_then(|keys| keys.get(key))
                .is_some_and(|key| matches!(key.body, Body::Folder(_)))
        });
        if !folder_there {
            self.folder = None;
        }
        self.page = self.page.min(self.pages().len().saturating_sub(1));
        // Another key in its place, or none: the panel closes rather than show a stranger
        if open_key(self) != was {
            self.select(None);
        }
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

    /// The pages being edited: the deck's, or the open folder's.
    pub fn pages(&self) -> &[Page] {
        match self.folder {
            Some((page, key)) => match &self.profile().pages[page].keys[key].body {
                Body::Folder(pages) => pages,
                Body::Steps(_) => &[],
            },
            None => &self.profile().pages,
        }
    }

    fn pages_mut(&mut self) -> &mut Vec<Page> {
        match self.folder {
            Some((page, key)) => {
                let body = &mut self.profile_mut().pages[page].keys[key].body;
                match body {
                    Body::Folder(pages) => pages,
                    Body::Steps(_) => unreachable!("an open folder is always a folder"),
                }
            }
            None => &mut self.profile_mut().pages,
        }
    }

    pub fn page(&self) -> &Page {
        &self.pages()[self.page]
    }

    fn page_mut(&mut self) -> &mut Page {
        let page = self.page;
        &mut self.pages_mut()[page]
    }

    /// The open folder's name, if one is open.
    pub fn folder_name(&self) -> Option<&str> {
        self.folder
            .map(|(page, key)| self.profile().pages[page].keys[key].label.as_str())
    }

    /// The key being edited.
    pub fn selected(&self) -> Option<&Key> {
        if let Some(at) = self.pin {
            return self.own_pin(at);
        }
        self.key.and_then(|index| self.page().keys.get(index))
    }

    /// The bar's own key at `at` among the pins of the page open (not a link).
    fn own_pin(&self, at: usize) -> Option<&Key> {
        match self.profile().pins_for(self.deck_page()).get(at) {
            Some(deck::Pin::Key(key)) => Some(key),
            _ => None,
        }
    }

    fn selected_mut(&mut self) -> Result<&mut Key, String> {
        if let Some(at) = self.pin {
            return match self.pins_mut().get_mut(at) {
                Some(deck::Pin::Key(key)) => Ok(key),
                _ => Err("That key isn't on the bar any more".to_string()),
            };
        }
        let index = self.key.ok_or("Pick a key first")?;
        self.page_mut()
            .keys
            .get_mut(index)
            .ok_or_else(|| "That key isn't there any more".to_string())
    }

    // Where the person is

    pub fn open_deck(&mut self, index: usize) {
        if index < self.settings.profiles.len() {
            self.opened = None;
            self.deck = index;
            self.page = 0;
            self.key = None;
            self.pin = None;
            self.step = 0;
            self.folder = None;
            self.clear_picked();
        }
    }

    pub fn open_page(&mut self, index: usize) {
        if index < self.pages().len() {
            self.opened = None;
            self.page = index;
            self.key = None;
            self.pin = None;
            self.step = 0;
            self.clear_picked();
        }
    }

    pub fn select(&mut self, index: Option<usize>) {
        let key = index.filter(|index| *index < self.page().keys.len());
        // Another key, or the same one opened again: Cancel puts back what it is now
        match key {
            Some(_) if self.key != key || self.opened.is_none() => self.remember(key),
            Some(_) => {}
            None => self.opened = None,
        }
        self.key = key;
        self.pin = None;
        self.step = 0;
        self.slot = None;
    }

    /// Edit a key on the phone's bar (owner, 16 Dec: a pin gets the same options as any
    /// key). A pin that links to a key opens that key, on its page or in its folder, so
    /// the change shows on the page and on the bar. A key of the bar's own opens here.
    pub fn select_pin(&mut self, at: usize) -> Result<(), String> {
        let pin = self
            .profile()
            .pins_for(self.deck_page())
            .get(at)
            .cloned()
            .ok_or("That key isn't on the bar any more")?;
        match pin {
            deck::Pin::Link(id) => {
                let (page, folder, key) = self
                    .find_key(&id)
                    .ok_or("That key isn't on this deck any more")?;
                self.clear_picked();
                if (self.folder, self.page) != (folder, page) {
                    self.opened = None;
                    self.key = None;
                }
                self.folder = folder;
                self.page = page;
                self.select(Some(key));
            }
            deck::Pin::Key(_) => {
                self.clear_picked();
                let again = self.pin == Some(at) && self.opened.is_some();
                self.key = None;
                self.pin = Some(at);
                self.step = 0;
                self.slot = None;
                // Cancel puts back what it is now, as for a key on a page
                if !again {
                    self.remember(None);
                }
            }
        }
        Ok(())
    }

    /// Where the key with `id` is on this deck: its page, the folder that holds it (the
    /// deck page and the folder key's place), and its place on that page.
    fn find_key(&self, id: &str) -> Option<Place> {
        for (page_at, page) in self.profile().pages.iter().enumerate() {
            for (key_at, key) in page.keys.iter().enumerate() {
                if key.id == id {
                    return Some((page_at, None, key_at));
                }
                if let Body::Folder(inner) = &key.body {
                    for (inner_at, inner_page) in inner.iter().enumerate() {
                        if let Some(found) = inner_page.keys.iter().position(|k| k.id == id) {
                            return Some((inner_at, Some((page_at, key_at)), found));
                        }
                    }
                }
            }
        }
        None
    }

    // Tap, long press, two taps

    /// Edit what a tap does (None), or a long press or two taps, or what a later tap
    /// runs ("turn_2"): one already there, or the next one to add.
    pub fn pick_slot(&mut self, slot: Option<&str>) {
        let turns = self
            .selected()
            .filter(|key| !key.is_folder())
            .map_or(0, |key| key.turns.len() + 1);
        self.slot = match slot {
            Some(LONG_PRESS) => Some(LONG_PRESS),
            Some(DOUBLE_TAP) => Some(DOUBLE_TAP),
            Some(SHIFT) => Some(SHIFT),
            Some(name) => deck::turn_index(name)
                .filter(|index| *index < turns)
                .map(|index| TURNS[index]),
            None => None,
        };
        self.step = 0;
    }

    /// The shown job is a later tap's: its name and icon are its own, shown on the
    /// phone while it's next.
    fn on_turn(&self) -> bool {
        self.slot.and_then(deck::turn_index).is_some()
    }

    /// What the name and icon boxes change: a later tap's own, or the key's.
    fn face_mut(&mut self) -> Result<&mut Key, String> {
        let slot = self.slot.filter(|_| self.on_turn());
        let key = self.selected_mut()?;
        match slot {
            Some(slot) => key
                .job_mut(slot)
                .ok_or_else(|| "Pick what it does first".into()),
            None => Ok(key),
        }
    }

    /// What the shown job runs: the key itself for a tap, or its slot's job (None while
    /// that slot is empty).
    pub fn doing(&self) -> Option<&Key> {
        let key = self.selected()?;
        match self.slot {
            None => Some(key),
            Some(slot) => key.job(slot),
        }
    }

    /// The key being edited may have a long press: it isn't held to use, or a folder.
    pub fn can_long_press(&self) -> bool {
        self.selected()
            .is_some_and(|key| !key.is_folder() && !key.holds())
    }

    /// Empty the shown slot: the key does nothing extra on a long press or two taps.
    pub fn clear_slot(&mut self) -> Result<(), String> {
        let slot = self.slot.ok_or("A tap always does something")?;
        let key = self.selected_mut()?;
        match (slot, deck::turn_index(slot)) {
            (_, Some(index)) => {
                // The taps after it move up one; the editor goes back to the first tap
                if index < key.turns.len() {
                    key.turns.remove(index);
                }
                self.slot = None;
            }
            (LONG_PRESS, _) => key.long_press = None,
            (DOUBLE_TAP, _) => key.double_tap = None,
            _ => key.shift = None,
        }
        self.step = 0;
        Ok(())
    }

    /// Change the key through the shown job, then check the key's rules for slots
    /// before keeping it: nothing held becomes two taps, a held key has no long press.
    fn change_doing(
        &mut self,
        change: impl FnOnce(&mut Key) -> Result<(), String>,
    ) -> Result<(), String> {
        let slot = self.slot;
        let mut key = self.selected().ok_or("Pick a key first")?.clone();
        match slot {
            None => change(&mut key)?,
            Some(slot) => {
                if key.is_folder() {
                    return Err("A folder opens on a tap, nothing more".into());
                }
                let job = key.job_mut(slot).ok_or("Pick what it does first")?;
                change(job)?;
            }
        }
        key_rules(&key)?;
        *self.selected_mut()? = key;
        Ok(())
    }

    /// Go to a key Find a key found.
    pub fn go_to(&mut self, spot: &Spot) {
        self.open_deck(spot.deck);
        self.open_page(spot.page);
        self.select(Some(spot.key));
        if let Some((page, key)) = spot.inner {
            if self.open_folder().is_ok() {
                self.open_page(page);
                self.select(Some(key));
            }
        }
    }

    // Folders

    /// Edit the picked folder key's own pages.
    pub fn open_folder(&mut self) -> Result<(), String> {
        if self.folder.is_some() {
            return Err("A folder can't hold another folder".into());
        }
        let key = self.key.ok_or("Pick a key first")?;
        if !self.selected().is_some_and(Key::is_folder) {
            return Err("This key isn't a folder".into());
        }
        self.folder = Some((self.page, key));
        self.page = 0;
        self.key = None;
        self.pin = None;
        self.opened = None;
        self.step = 0;
        Ok(())
    }

    /// Back to the deck's pages, with the folder key picked.
    pub fn close_folder(&mut self) {
        if let Some((page, key)) = self.folder.take() {
            self.page = page;
            self.key = Some(key);
            self.pin = None;
            self.remember(Some(key));
            self.step = 0;
        }
    }

    /// The picked key becomes a folder with one empty page; what it did goes.
    pub fn make_folder(&mut self) -> Result<(), String> {
        if self.pin.is_some() {
            return Err("A key on the phone's bar can't be a folder".into());
        }
        if self.folder.is_some() {
            return Err("A folder can't hold another folder".into());
        }
        let key = self.selected_mut()?;
        if key.is_folder() {
            return Ok(());
        }
        // What the key did isn't lost: it becomes the folder's first key
        let kept = (!key.steps().is_empty() || !key.turns.is_empty()).then(|| key.with_new_ids());
        let had = kept.is_some();
        key.body = Body::Folder(vec![Page::new("Page 1", kept.into_iter().collect())]);
        key.turns.clear();
        key.long_press = None;
        key.double_tap = None;
        key.shift = None;
        key.icon = "folder".into();
        self.slot = None;
        if had {
            self.note =
                Some("It's a folder now. What the key did is the first key inside it".into());
        }
        Ok(())
    }

    /// Show a key of this page on a screen, or keep it off (the key menu's Show on). A key
    /// kept off the watch is no longer picked for it either.
    pub fn toggle_shown_on(&mut self, index: usize, place: &str) -> Result<(), String> {
        let key = self
            .page_mut()
            .keys
            .get_mut(index)
            .ok_or("That key isn't there any more")?;
        let shown = key.shows_on(place);
        key.set_shown_on(place, !shown);
        if place == "watch" && shown {
            key.on_watch = false;
        }
        Ok(())
    }

    /// Pick a key of this page for the watch, or take it off (the key menu's On the watch).
    /// The watch holds [`WATCH_KEYS`]; a key picked for it shows there.
    pub fn toggle_on_watch(&mut self, index: usize) -> Result<(), String> {
        let picked = self
            .profile()
            .pages
            .iter()
            .flat_map(|page| &page.keys)
            .flat_map(|key| {
                let inside: Vec<&Key> = match &key.body {
                    Body::Folder(pages) => pages.iter().flat_map(|page| &page.keys).collect(),
                    Body::Steps(_) => Vec::new(),
                };
                std::iter::once(key).chain(inside)
            })
            .filter(|key| key.on_watch)
            .count();
        let key = self
            .page_mut()
            .keys
            .get_mut(index)
            .ok_or("That key isn't there any more")?;
        if key.on_watch {
            key.on_watch = false;
            return Ok(());
        }
        if key.is_folder() {
            return Err("A folder can't go on the watch: pick the keys in it".into());
        }
        if picked >= WATCH_KEYS {
            return Err(format!(
                "The watch holds {WATCH_KEYS} keys. Take one off it first"
            ));
        }
        key.on_watch = true;
        key.set_shown_on("watch", true);
        Ok(())
    }

    /// Edit keys for every device (final design): the watch takes the phone's first keys,
    /// the first [`WATCH_KEYS`] of the deck's first page that can go there, in place of
    /// what it had.
    pub fn watch_from_phone(&mut self) -> Result<(), String> {
        let profile = self.profile_mut();
        for page in &mut profile.pages {
            for key in &mut page.keys {
                key.on_watch = false;
                if let Body::Folder(inner) = &mut key.body {
                    for key in inner.iter_mut().flat_map(|page| &mut page.keys) {
                        key.on_watch = false;
                    }
                }
            }
        }
        let first = profile
            .pages
            .first_mut()
            .ok_or("This deck has no pages yet")?;
        let mut given = 0;
        for key in first.keys.iter_mut().filter(|key| !key.is_folder()) {
            if given == WATCH_KEYS {
                break;
            }
            key.on_watch = true;
            key.set_shown_on("watch", true);
            given += 1;
        }
        if given == 0 {
            return Err("The first page has no keys for the watch yet".into());
        }
        Ok(())
    }

    /// Edit for › Tablet, Watch, Mini deck or PC deck (final design): its own order, starting from the
    /// order it has now (`ids`), or back to the phone's.
    pub fn set_own_order(
        &mut self,
        device: &str,
        own: bool,
        ids: Vec<String>,
    ) -> Result<(), String> {
        let profile = self.profile_mut();
        let order = match device {
            "watch" => &mut profile.watch_order,
            "mini" => &mut profile.mini_order,
            "tablet" => &mut profile.tablet_order,
            "pc" => &mut profile.pc_order,
            _ => return Err("Only the tablet, the watch, the mini deck and the PC's deck have an order of their own".into()),
        };
        if own {
            if ids.is_empty() {
                return Err("There are no keys for it yet".into());
            }
            *order = ids;
        } else {
            order.clear();
        }
        Ok(())
    }

    /// Move a key earlier (negative) or later in a device's own order.
    pub fn move_in_order(&mut self, device: &str, id: &str, by: i32) -> Result<(), String> {
        let profile = self.profile_mut();
        let order = match device {
            "watch" => &mut profile.watch_order,
            "mini" => &mut profile.mini_order,
            "tablet" => &mut profile.tablet_order,
            "pc" => &mut profile.pc_order,
            _ => return Err("Only the tablet, the watch, the mini deck and the PC's deck have an order of their own".into()),
        };
        // A key added since the order was made joins it at the end first
        let at = match order.iter().position(|each| each == id) {
            Some(at) => at,
            None => {
                order.push(id.to_string());
                order.len() - 1
            }
        };
        let to = at as i64 + i64::from(by);
        if to < 0 || to as usize >= order.len() {
            return Err("It's already at the end".into());
        }
        let item = order.remove(at);
        order.insert(to as usize, item);
        Ok(())
    }

    /// A copy of the key being edited, right after it, picked to edit (Ctrl+D).
    pub fn duplicate_key(&mut self) -> Result<(), String> {
        if self.pin.is_some() {
            return Err("Pick a key on the deck to duplicate".into());
        }
        let index = self.key.ok_or("Pick a key first")?;
        let copy = self
            .page()
            .keys
            .get(index)
            .ok_or("That key isn't there any more")?
            .with_new_ids();
        if self.page().keys.len() >= MAX_KEYS_PER_PAGE {
            return Err(format!(
                "This page is full: it holds {MAX_KEYS_PER_PAGE} keys"
            ));
        }
        self.clear_picked();
        self.page_mut().keys.insert(index + 1, copy);
        self.key = Some(index + 1);
        self.slot = None;
        self.step = 0;
        self.note = Some("Duplicated. You're editing the copy".into());
        Ok(())
    }

    // Steps

    pub fn select_step(&mut self, index: usize) {
        if index < self.doing().map(|key| key.steps().len()).unwrap_or(0) {
            self.step = index;
        }
    }

    /// Another step after the last: any action, Wait included.
    pub fn add_step(&mut self, action: &str) -> Result<(), String> {
        let kind = action_type(action).ok_or("That action isn't in the list")?;
        let mut last = 0;
        self.change_doing(|key| {
            let Body::Steps(steps) = &mut key.body else {
                return Err("A folder opens its own keys; it has no steps".into());
            };
            if steps.len() >= MAX_STEPS {
                return Err(format!("A key runs {MAX_STEPS} steps at most"));
            }
            if kind.id == "routine.run" || steps.iter().any(Action::runs_routine) {
                return Err("Run a routine works on a key of its own".into());
            }
            if deck_core::actions::KEY_ONLY.contains(&kind.id) || steps.iter().any(Action::key_only)
            {
                return Err("That one works on a key of its own".into());
            }
            steps.push(new_action(kind));
            last = steps.len() - 1;
            Ok(())
        })?;
        self.step = last;
        Ok(())
    }

    /// Remove the step shown. A key keeps at least one.
    pub fn remove_step(&mut self) -> Result<(), String> {
        let step = self.step;
        self.change_doing(|key| {
            let Body::Steps(steps) = &mut key.body else {
                return Err("A folder opens its own keys; it has no steps".into());
            };
            if steps.len() <= 1 {
                return Err("A key needs one step. Remove the key instead.".into());
            }
            steps.remove(step.min(steps.len() - 1));
            Ok(())
        })?;
        self.step = step.saturating_sub(1);
        Ok(())
    }

    /// Move the step shown earlier (-1) or later (+1).
    pub fn move_step(&mut self, by: isize) -> Result<(), String> {
        let step = self.step;
        let mut moved = step;
        self.change_doing(|key| {
            let Body::Steps(steps) = &mut key.body else {
                return Err("A folder opens its own keys; it has no steps".into());
            };
            let to = step as isize + by;
            // A drag moves a step past others: the steps between close up
            if to >= 0 && (to as usize) < steps.len() && step < steps.len() {
                let held = steps.remove(step);
                steps.insert(to as usize, held);
                moved = to as usize;
            }
            Ok(())
        })?;
        self.step = moved;
        Ok(())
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
        let key = Key::new(&kind.key_name(), new_action(kind));
        // Cancel takes a new key away again
        self.remember(None);
        let page = self.page_mut();
        page.keys.push(key);
        self.key = Some(self.page().keys.len() - 1);
        self.pin = None;
        self.step = 0;
        Ok(())
    }

    /// A ready-made key (templates::READY_KEYS) at the end of the page, every part of it
    /// changeable like any other key's.
    pub fn add_ready_key(&mut self, key: Key) -> Result<(), String> {
        if self.page().keys.len() >= MAX_KEYS_PER_PAGE {
            return Err(format!(
                "A page holds {MAX_KEYS_PER_PAGE} keys at most. Add a page for more."
            ));
        }
        self.remember(None);
        self.page_mut().keys.push(key);
        self.key = Some(self.page().keys.len() - 1);
        self.pin = None;
        self.step = 0;
        Ok(())
    }

    /// An action was picked in the library: it leads the recent ones (plan 6.70).
    pub fn note_recent(&mut self, id: &str) {
        let recent = &mut self.settings.recent_actions;
        recent.retain(|old| old != id);
        recent.insert(0, id.to_string());
        recent.truncate(deck::RECENT_ACTIONS);
    }

    /// Move one key into a folder on the same page: the way of a drag (plan 6.60); Move to
    /// does the same for several.
    pub fn move_key_to_folder(&mut self, key: usize, folder: usize) -> Result<(), String> {
        let keys = &self.page().keys;
        if key >= keys.len() || !keys.get(folder).is_some_and(Key::is_folder) || key == folder {
            return Err("That folder isn't there any more".into());
        }
        if keys[key].is_folder() {
            return Err("A folder can't go inside a folder".into());
        }
        if !self.picked.contains(&key) {
            self.picked = vec![key];
        }
        self.picked.sort_unstable();
        let before = self.page().keys[..folder]
            .iter()
            .enumerate()
            .filter(|(at, key)| key.is_folder() && !self.picked.contains(at))
            .count();
        self.move_picked_choice(self.pages().len() + before)
    }

    /// Fill the empty page open with one of PAGE_STARTERS (plan 6.83). A page with keys
    /// keeps them: the sets only start an empty page off.
    pub fn fill_page(&mut self, index: usize) -> Result<(), String> {
        let keys = page_starter(index).ok_or("That set isn't known")?;
        if !self.page().keys.is_empty() {
            return Err("This page already has keys".into());
        }
        self.remember(None);
        for (id, fields) in keys {
            let kind = action_type(id).ok_or("That action isn't in the list")?;
            let action = Action::new(kind.id, &fields);
            let icon = deck_core::actions::icon_of(&action);
            let name = action.field("key").and_then(deck_core::actions::media_name);
            let mut key = Key::new(name.unwrap_or(&kind.key_name()), action);
            key.icon = icon.to_string();
            self.page_mut().keys.push(key);
        }
        self.key = None;
        self.pin = None;
        Ok(())
    }

    /// The deck page open, or the one holding the open folder.
    fn deck_page(&self) -> usize {
        self.folder.map_or(self.page, |(page, _)| page)
    }

    /// The keys on the phone's bar for the page open, beside Mic, Undo and Panic, as the
    /// phone shows them (plan 6.61: pins are links, so they follow their key).
    pub fn bar(&self) -> Vec<Key> {
        self.profile().bar_keys(self.deck_page())
    }

    /// The bar's keys change with the page (plan 6.61). Off: the same on every page.
    pub fn bar_per_page(&self) -> bool {
        self.profile().bar_per_page
    }

    /// This page has pins of its own, when the bar changes with the page.
    pub fn page_has_own_bar(&self) -> bool {
        let page = self.deck_page();
        self.profile().pages[page].bar.is_some()
    }

    pub fn set_bar_per_page(&mut self, per_page: bool) {
        self.profile_mut().bar_per_page = per_page;
    }

    /// The pins being changed: the page's own when the bar changes with the page (a
    /// page starts from the deck's), else the deck's.
    fn pins_mut(&mut self) -> &mut Vec<deck::Pin> {
        let page = self.deck_page();
        let profile = self.profile_mut();
        if profile.bar_per_page {
            let deck_pins = profile.bar.clone();
            profile.pages[page].bar.get_or_insert(deck_pins)
        } else {
            &mut profile.bar
        }
    }

    /// Pin the key being edited to the phone's bar: at most two, no folders.
    pub fn pin(&mut self) -> Result<(), String> {
        let id = self.selected().ok_or("Pick a key first")?.id.clone();
        self.link(&id)
    }

    /// Pin a key of this deck to the phone's bar by its id (plan 6.61: "+ Add"). The pin
    /// is a link: changing the key changes the pin.
    pub fn link(&mut self, id: &str) -> Result<(), String> {
        let key = self
            .profile()
            .linked_key(id)
            .ok_or("That key isn't on this deck any more")?;
        if let Some(why) = deck::pin_problem(key) {
            let mut why = why.to_string();
            why[..1].make_ascii_uppercase();
            return Err(why);
        }
        let page = self.deck_page();
        let pins = self.profile().pins_for(page);
        if pins.contains(&deck::Pin::Link(id.to_string())) {
            return Err(format!("{} is on the bar already", key.label));
        }
        if pins.len() >= MAX_BAR_KEYS {
            return Err(format!(
                "The phone's bar holds {MAX_BAR_KEYS} keys. Unpin one first."
            ));
        }
        self.pins_mut().push(deck::Pin::Link(id.to_string()));
        Ok(())
    }

    /// A new key just for the bar (plan 6.78): any action that needs nothing filled in and
    /// isn't held to use, made here on the PC. Its id in [`BarChoice`] is "new:" and the
    /// action's id.
    pub fn bar_new(&mut self, kind: &str) -> Result<(), String> {
        let action = action_type(kind).ok_or("That action isn't known")?;
        if action.hold || action.fields.iter().any(|field| field.required) {
            return Err(format!(
                "{} needs setting up: add it to a page first, then pin it",
                action.label
            ));
        }
        let page = self.deck_page();
        if self.profile().pins_for(page).len() >= MAX_BAR_KEYS {
            return Err(format!(
                "The phone's bar holds {MAX_BAR_KEYS} keys. Unpin one first."
            ));
        }
        let mut key = Key::new(&action.key_name(), Action::new(action.id, &[]));
        key.icon = action.icon.to_string();
        self.pins_mut().push(deck::Pin::Key(key));
        Ok(())
    }

    /// The new keys "+ Add" offers under the deck's own (plan 6.78), by group.
    pub fn bar_new_choices(&self) -> Vec<BarChoice> {
        step_library("", "")
            .into_iter()
            .filter(|kind| !kind.hold && kind.fields.iter().all(|field| !field.required))
            .map(|kind| BarChoice {
                id: format!("new:{}", kind.id),
                label: kind.label.to_string(),
                place: format!("New key · {}", pack_name(kind.pack)),
            })
            .collect()
    }

    /// The keys "+ Add" offers: every key of this deck that can go on the bar and isn't
    /// on it yet, by page.
    pub fn bar_choices(&self) -> Vec<BarChoice> {
        let profile = self.profile();
        let pinned = profile.pins_for(self.deck_page());
        let mut choices = Vec::new();
        for page in &profile.pages {
            for key in &page.keys {
                if let Body::Folder(inner) = &key.body {
                    for folder_page in inner {
                        for each in &folder_page.keys {
                            choices.push((each, format!("{} › {}", page.name, key.label)));
                        }
                    }
                } else {
                    choices.push((key, page.name.clone()));
                }
            }
        }
        choices
            .into_iter()
            .filter(|(key, _)| deck::pin_problem(key).is_none())
            .filter(|(key, _)| !pinned.contains(&deck::Pin::Link(key.id.clone())))
            .map(|(key, place)| BarChoice {
                id: key.id.clone(),
                label: key.label.clone(),
                place,
            })
            .collect()
    }

    /// Take a key off the phone's bar (the page's own pins, when it has them).
    pub fn unpin(&mut self, index: usize) -> Result<(), String> {
        let page = self.deck_page();
        if index >= self.profile().pins_for(page).len() {
            return Err("That key isn't on the bar any more".into());
        }
        self.pins_mut().remove(index);
        // The bar's own key open in the key panel keeps its place, or closes with its pin
        self.pin = match self.pin {
            Some(at) if at == index => None,
            Some(at) if at > index => Some(at - 1),
            other => other,
        };
        Ok(())
    }

    /// A pin dragged along the bar to another place (owner, 16 Dec).
    pub fn move_pin(&mut self, from: usize, to: usize) -> Result<(), String> {
        let count = self.profile().pins_for(self.deck_page()).len();
        if from >= count || to >= count {
            return Err("That key isn't on the bar any more".into());
        }
        if from == to {
            return Ok(());
        }
        let pins = self.pins_mut();
        let pin = pins.remove(from);
        pins.insert(to, pin);
        self.pin = self.pin.map(|at| deck_core::order::follow(at, from, to));
        Ok(())
    }

    /// A pin dragged up off the bar, back to the deck (owner, 16 Dec). A link's key is on
    /// the deck already, so it just comes off the bar; a key of the bar's own goes to the
    /// end of the page open, keeping what it does, so nothing made is lost.
    pub fn pin_to_deck(&mut self, at: usize) -> Result<(), String> {
        let pin = self
            .profile()
            .pins_for(self.deck_page())
            .get(at)
            .cloned()
            .ok_or("That key isn't on the bar any more")?;
        if let deck::Pin::Key(key) = pin {
            if self.page().keys.len() >= MAX_KEYS_PER_PAGE {
                return Err(format!(
                    "This page holds {MAX_KEYS_PER_PAGE} keys. Make room, or unpin it with ×"
                ));
            }
            self.page_mut().keys.push(key);
            self.unpin(at)?;
            self.select(Some(self.page().keys.len() - 1));
            self.note = Some("It's off the phone's bar, at the end of this page".into());
            return Ok(());
        }
        self.unpin(at)
    }

    pub fn remove_key(&mut self) -> Result<(), String> {
        if let Some(at) = self.pin.take() {
            return self.unpin(at);
        }
        let index = self.key.ok_or("Pick a key first")?;
        if index >= self.page().keys.len() {
            return Err("That key isn't there any more".into());
        }
        let gone = self.page_mut().keys.remove(index);
        self.key = None;
        self.pin = None;
        // Its pins go with it (plan 6.61), and a folder's keys' pins too
        let mut ids = vec![gone.id.clone()];
        if let Body::Folder(pages) = &gone.body {
            ids.extend(pages.iter().flat_map(|p| &p.keys).map(|k| k.id.clone()));
        }
        let mut unpinned = false;
        for id in ids {
            unpinned |= self.profile_mut().unlink(&id);
        }
        if unpinned {
            self.note = Some(format!(
                "{} was on the phone's bar; it's off the bar too",
                gone.label
            ));
        }
        Ok(())
    }

    /// Move the key being edited earlier (-1) or later (+1) on its page.
    pub fn move_key(&mut self, by: isize) {
        let Some(index) = self.key else {
            return;
        };
        let to = index as isize + by;
        if to >= 0 {
            self.move_key_to(index, to as usize);
        }
    }

    /// Drag and drop (plan 7.1): the key at `from` goes to `to` on the page open, the
    /// keys between close up, and the key being edited stays picked.
    pub fn move_key_to(&mut self, from: usize, to: usize) -> bool {
        self.clear_picked();
        let moved = deck_core::order::move_to(&mut self.page_mut().keys, from, to);
        if moved {
            self.key = self.key.map(|at| deck_core::order::follow(at, from, to));
        }
        moved
    }

    /// Quick edit (final design, "Quick edit on a key"): a key's name changed in its menu,
    /// where it is, without picking it.
    pub fn rename_key(&mut self, index: usize, label: &str) -> Result<(), String> {
        let label = clean(label, "key")?;
        self.page_mut()
            .keys
            .get_mut(index)
            .ok_or("That key isn't there any more")?
            .label = label;
        Ok(())
    }

    pub fn set_label(&mut self, label: &str) -> Result<(), String> {
        let label = clean(label, "key")?;
        self.face_mut()?.label = label;
        Ok(())
    }

    /// A shortcut on the PC that runs this key from any app (plan 9.15), as typed, or ""
    /// for none. Kept the one way the app writes it once it reads as a shortcut; until
    /// then it stays as typed and the box says what's wrong.
    pub fn set_shortcut(&mut self, keys: &str) -> Result<(), String> {
        let keys: String = keys.trim().chars().take(MAX_LABEL).collect();
        let key = self.selected_mut()?;
        if key.is_folder() && !keys.is_empty() {
            return Err("A folder opens on the phone, so it has no shortcut".into());
        }
        key.shortcut = deck_system::keys::name(&keys).unwrap_or(keys);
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

    /// One of the built-in icons, or "" for the action's own icon.
    pub fn set_icon(&mut self, icon: &str) -> Result<(), String> {
        let built_in = crate::icons::ICONS.iter().any(|(name, _)| *name == icon);
        if !icon.is_empty() && !built_in && deck_core::pictures::id_of(icon).is_none() {
            return Err("That isn't one of the icons".into());
        }
        self.face_mut()?.icon = icon.to_string();
        Ok(())
    }

    /// What the key does: one action. Fields with the same name keep their values (a
    /// scene key changed to another scene action keeps its scene). With a long press or
    /// two taps shown, it's what that does; an empty slot gets a job named after it.
    pub fn set_action(&mut self, action: &str) -> Result<(), String> {
        let kind = action_type(action).ok_or("That action isn't in the list")?;
        if self.pin.is_some() && kind.hold {
            return Err(format!(
                "{} is held to use, so it stays on the deck, off the bar",
                kind.label
            ));
        }
        let step = self.step;
        if let Some(slot) = self.slot {
            let key = self.selected().ok_or("Pick a key first")?;
            if slot == LONG_PRESS && !self.can_long_press() {
                return Err(if key.is_folder() {
                    "A folder opens on a tap, nothing more".to_string()
                } else {
                    "This key is held to use, so its long press is taken".to_string()
                });
            }
            if key.job(slot).is_none() {
                if key.is_folder() {
                    return Err("A folder opens on a tap, nothing more".into());
                }
                if kind.step_only {
                    return Err(format!(
                        "\"{}\" can only be one of several steps",
                        kind.label
                    ));
                }
                let job = Key::new(&kind.key_name(), new_action(kind));
                if job.holds() && slot == DOUBLE_TAP {
                    return Err(
                        "Something you hold to use, like Stop stream, can't be two taps".into(),
                    );
                }
                if job.holds() && slot == SHIFT {
                    return Err(
                        "Something you hold to use, like Stop stream, can't be on Shift".into(),
                    );
                }
                let mut key = key.clone();
                match (slot, deck::turn_index(slot)) {
                    (_, Some(_)) => key.turns.push(job),
                    (LONG_PRESS, _) => key.long_press = Some(Box::new(job)),
                    (DOUBLE_TAP, _) => key.double_tap = Some(Box::new(job)),
                    _ => key.shift = Some(Box::new(job)),
                }
                key_rules(&key)?;
                *self.selected_mut()? = key;
                self.step = 0;
                return Ok(());
            }
        }
        let several = self.doing().is_some_and(|key| key.steps().len() > 1);
        if kind.step_only && !several {
            return Err(format!(
                "\"{}\" can only be one of several steps",
                kind.label
            ));
        }
        self.change_doing(|key| {
            if key.is_folder() {
                return Err("This key is a folder: it opens its own keys on the phone".into());
            }
            let before: Vec<(String, String)> = key
                .steps()
                .get(step)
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
            let action = Action {
                id: kind.id.to_string(),
                fields,
            };
            match &mut key.body {
                Body::Steps(steps) if steps.len() > 1 => steps[step] = action,
                body => {
                    *body = Body::Steps(vec![action]);
                }
            }
            Ok(())
        })
    }

    /// A program, file or folder picked on this PC. A key still named after its action
    /// ("Open an app") takes the program's name instead ("Spotify").
    pub fn set_path(&mut self, name: &str, path: &str) -> Result<(), String> {
        self.set_field(name, path)?;
        // Windows' separators, read the same on any PC (tests run on Linux)
        let file = path.trim().rsplit(['\\', '/']).next().unwrap_or_default();
        let stem = file
            .rsplit_once('.')
            .map_or(file, |(stem, _)| stem)
            .chars()
            .take(MAX_LABEL)
            .collect::<String>();
        let stem = Some(stem).filter(|stem| !stem.trim().is_empty());
        let Some(stem) = stem else {
            return Ok(());
        };
        if self.slot.is_some() {
            return Ok(());
        }
        let key = self.selected_mut()?;
        let named_after_action = key
            .steps()
            .first()
            .and_then(|step| action_type(&step.id))
            .is_some_and(|kind| kind.named(&key.label));
        if named_after_action && key.steps().len() == 1 {
            key.label = stem;
        }
        Ok(())
    }

    /// An app or game for an app key, from the list or Browse…: its path, a name for a
    /// new key, and its program (worked out by Windows for a shortcut) so the key can
    /// find its window. A program file is its own program.
    pub fn set_app(&mut self, path: &str, program: Option<&str>) -> Result<(), String> {
        self.set_path("path", path)?;
        let program = deck_core::runner::program_of(path, program.unwrap_or_default());
        self.set_field("program", &program)
    }

    /// An app key takes its program's own icon, unless the person gave it another icon
    /// (a picture an earlier app gave it is replaced).
    pub fn use_program_icon(&mut self, icon: Option<&str>) -> Result<(), String> {
        let Some(icon) = icon else {
            return Ok(());
        };
        if self.slot.is_some() {
            return Ok(());
        }
        let key = self.selected_mut()?;
        if key.icon.is_empty() || deck_core::pictures::id_of(&key.icon).is_some() {
            key.icon = icon.to_string();
        }
        Ok(())
    }

    /// The action shown in the editor now (its step, in its job), by id.
    pub fn shown_action(&self) -> Option<&str> {
        self.doing()?
            .steps()
            .get(self.step)
            .map(|step| step.id.as_str())
    }

    /// One field of the key's action. Empty takes the field away.
    pub fn set_field(&mut self, name: &str, value: &str) -> Result<(), String> {
        let step = self.step;
        self.change_doing(|key| set_field_of(key, step, name, value))
    }
}

/// One field of a key's step: the work of [`Editor::set_field`].
pub(crate) fn set_field_of(
    key: &mut Key,
    step: usize,
    name: &str,
    value: &str,
) -> Result<(), String> {
    // For naming the key after what it does (plan 6.71): the action, the field's kind
    // and what it was before
    let mut named_from: Option<(&'static ActionType, FieldKind, String)> = None;
    {
        let one_step = matches!(&key.body, Body::Steps(steps) if steps.len() == 1);
        let Body::Steps(steps) = &mut key.body else {
            return Err("A folder has no fields".into());
        };
        let at = step.min(steps.len().saturating_sub(1));
        let action = steps.get_mut(at).ok_or("This key does nothing yet")?;
        let kind = action_type(&action.id).ok_or("That action isn't in the list")?;
        if !kind.fields.iter().any(|field| field.name == name) {
            return Err(format!("\"{}\" has no {name}", kind.label));
        }
        let value = value.trim();
        if let Some(field) = kind.fields.iter().find(|field| field.name == name) {
            if one_step && action.id != "vertical.scene" {
                let before = action.field(name).unwrap_or_default().to_string();
                named_from = Some((kind, field.kind, before));
            }
        }
        // What an app key does: the editor shows words, the deck keeps the id
        let value = match kind.fields.iter().find(|field| field.name == name) {
            Some(field) => word_id(field.kind, value),
            _ => value,
        };
        action.fields.retain(|(field, _)| field != name);
        if action.id == "app" && name == "path" {
            // A program found for the old app would find the wrong window
            action.fields.retain(|(field, _)| field != "program");
        }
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
    }
    // A key named after what it does (plan 6.71): while its name is still the action's
    // own, or what it was set to before, picking a scene, source or sound names it.
    // A name you typed stays
    if let Some((kind, field_kind, before)) = named_from {
        let shown = |text: &str| match field_kind {
            FieldKind::File => std::path::Path::new(text.trim())
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_default(),
            _ => text.trim().to_string(),
        };
        let names = matches!(
            field_kind,
            FieldKind::Scene
                | FieldKind::Source
                | FieldKind::File
                | FieldKind::BoardSound
                | FieldKind::Transition
                | FieldKind::Deck
        );
        let still_ours =
            kind.named(&key.label) || (!before.is_empty() && key.label == shown(&before));
        let new_name = shown(value);
        if names && still_ours && !new_name.is_empty() {
            key.label = new_name.chars().take(deck_core::deck::MAX_LABEL).collect();
        }
    }
    // A vertical scene key is named "V: " and its scene (owner, 11 Dec), so the vertical
    // keys read as one set; a name of your own stays
    if name == "name" && !value.trim().is_empty() {
        if let Some(kind) = action_type("vertical.scene") {
            let vertical = matches!(&key.body, Body::Steps(steps) if steps.len() == 1 && steps[0].id == "vertical.scene");
            if vertical && (kind.named(&key.label) || key.label.starts_with("V: ")) {
                key.label = format!("V: {}", value.trim())
                    .chars()
                    .take(deck_core::deck::MAX_LABEL)
                    .collect();
            }
        }
    }
    Ok(())
}

/// Ready-made sets an empty deck page offers, added in one click (plan 6.83)
pub const PAGE_STARTERS: [&str; 8] = [
    "Streaming keys",
    "Work keys",
    "Music keys",
    "Call keys",
    "PC keys",
    "Browser keys",
    "Game clip keys",
    "Timers and scores",
];

/// One ready-made key: its action, and the action's fields
pub type StarterKey = (&'static str, Vec<(&'static str, &'static str)>);

/// One of PAGE_STARTERS as its keys: an action and its fields each
pub fn page_starter(index: usize) -> Option<Vec<StarterKey>> {
    let none = Vec::new;
    let media = |key| ("media", vec![("key", key)]);
    Some(match index {
        0 => vec![
            ("stream.start", none()),
            ("stream.stop", none()),
            ("record.toggle", none()),
            ("replay.save", none()),
            ("mic.all.toggle", none()),
            ("number.live", none()),
        ],
        1 => vec![
            ("work.copy", none()),
            ("work.paste", none()),
            ("work.undo", none()),
            ("work.switch_app", none()),
            ("work.show_desktop", none()),
            ("lock", none()),
        ],
        2 => vec![
            media("previous"),
            media("play_pause"),
            media("next"),
            media("volume_down"),
            media("volume_mute"),
            media("volume_up"),
        ],
        3 => vec![
            ("call.mute", none()),
            ("call.camera", none()),
            ("call.hand", none()),
            ("call.share", none()),
            ("call.chat", none()),
            ("call.leave", none()),
        ],
        4 => vec![
            ("pc.volume.slider", none()),
            ("work.screenshot", none()),
            ("work.quick_settings", none()),
            ("lock", none()),
            ("pc.sleep", none()),
            ("pc.shutdown", none()),
        ],
        5 => vec![
            ("browser.back", none()),
            ("browser.forward", none()),
            ("browser.reload", none()),
            ("browser.previous_tab", none()),
            ("browser.next_tab", none()),
            ("work.new_tab", none()),
        ],
        6 => vec![
            ("gamebar.clip", none()),
            ("gamebar.record", none()),
            ("gamebar.picture", none()),
            ("discord.mute", none()),
            ("discord.deafen", none()),
            ("app.volume.slider", vec![("program", "front")]),
        ],
        7 => vec![
            ("counter", none()),
            ("countdown", vec![("minutes", "10")]),
            ("stopwatch", none()),
            ("value.random", vec![("from", "1 to 6")]),
            ("value.random", vec![("from", "Heads, Tails")]),
            ("clock.now", none()),
        ],
        _ => return None,
    })
}

impl Editor {
    // Pages

    pub fn add_page(&mut self) -> Result<(), String> {
        if self.folder.is_some() && self.pages().len() >= MAX_FOLDER_PAGES {
            return Err(format!("A folder holds {MAX_FOLDER_PAGES} pages at most"));
        }
        if self.pages().len() >= MAX_PAGES {
            return Err(format!("A deck holds {MAX_PAGES} pages at most"));
        }
        let taken: Vec<&str> = self.pages().iter().map(|p| p.name.as_str()).collect();
        let name = (taken.len() + 1..)
            .map(|n| format!("Page {n}"))
            .find(|name| !taken.contains(&name.as_str()))
            .unwrap_or_else(|| "Page".into());
        self.pages_mut().push(Page::new(&name, Vec::new()));
        self.page = self.pages().len() - 1;
        self.key = None;
        self.pin = None;
        Ok(())
    }

    /// Move one of the phone's tabs (a page, Sounds or Chat) earlier or later. Inside a
    /// folder there are only the folder's pages, and they don't move.
    pub fn move_tab(&mut self, at: usize, by: isize) -> Result<(), String> {
        if self.folder.is_some() {
            return Err("A folder's pages keep their order".into());
        }
        let strip = self.profile().tabs();
        let moved = self
            .profile_mut()
            .move_tab(at, by)
            .ok_or("That tab is already at the end")?;
        // Two pages swapped: the page open follows its keys
        if let (Some(deck::Tab::Page(a)), Some(deck::Tab::Page(b))) =
            (strip.get(at), strip.get(moved))
        {
            if self.page == *a {
                self.page = *b;
            } else if self.page == *b {
                self.page = *a;
            }
        }
        Ok(())
    }

    /// Show or hide Sounds, Chat or a tool on this deck's phones.
    pub fn toggle_tab(&mut self, name: &str) -> Result<(), String> {
        self.profile_mut().toggle_tab(name);
        Ok(())
    }

    /// A short line on the phone's row right after the tab at `at` (plan 6.25).
    pub fn add_line(&mut self, at: usize) -> Result<(), String> {
        if self.folder.is_some() {
            return Err("A folder's pages have no lines".into());
        }
        self.profile_mut()
            .add_line(at)
            .map(|_| ())
            .ok_or_else(|| "A line is already there, or the row has enough lines".into())
    }

    /// Take away the line at `at`.
    pub fn remove_line(&mut self, at: usize) -> Result<(), String> {
        if self.profile_mut().remove_line(at) {
            Ok(())
        } else {
            Err("That isn't a line".into())
        }
    }

    pub fn rename_page(&mut self, name: &str) -> Result<(), String> {
        let name = clean(name, "page")?;
        self.page_mut().name = name;
        Ok(())
    }

    /// The page's tab icon (plan 6.30): one of the tab icons, or empty for none.
    pub fn set_page_icon(&mut self, name: &str) -> Result<(), String> {
        if !name.is_empty() && !crate::icons::TAB_ICONS.contains(&name) {
            return Err("That icon can't be used on a tab".into());
        }
        self.page_mut().icon = name.to_string();
        Ok(())
    }

    /// The deck's tab icon (plan 6.30): one of the tab icons, or empty for the deck icon.
    pub fn set_deck_icon(&mut self, name: &str) -> Result<(), String> {
        if !name.is_empty() && !crate::icons::TAB_ICONS.contains(&name) {
            return Err("That icon can't be used on a tab".into());
        }
        self.profile_mut().icon = name.to_string();
        Ok(())
    }

    /// Remove the page being edited, with its keys. A deck keeps at least one page.
    pub fn remove_page(&mut self) -> Result<(), String> {
        if self.pages().len() <= 1 {
            return Err(if self.folder.is_some() {
                "A folder needs at least one page".into()
            } else {
                "A deck needs at least one page".into()
            });
        }
        let page = self.page;
        self.pages_mut().remove(page);
        self.page = page.saturating_sub(1);
        self.key = None;
        self.pin = None;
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

    /// A new deck from a template, with the name typed (or the template's), opened to change.
    /// A ready deck from the gallery (plan 9.3) is "gallery:<its file>".
    pub fn add_deck_from(
        &mut self,
        id: &str,
        name: &str,
        found: &crate::templates::Found,
    ) -> Result<(), String> {
        let (default_name, pages) = match id.strip_prefix("gallery:") {
            Some(file) => {
                let ready = crate::gallery::get(file).ok_or("That deck isn't in the gallery")?;
                (ready.deck.name, ready.deck.pages)
            }
            None => {
                let template =
                    crate::templates::template(id).ok_or("That template isn't in the list")?;
                (template.name.to_string(), template.pages(found))
            }
        };
        if self.settings.profiles.len() >= MAX_PROFILES {
            return Err(format!("{MAX_PROFILES} decks at most"));
        }
        let taken: Vec<&str> = self
            .settings
            .profiles
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        let name = if name.trim().is_empty() {
            fresh_name(&default_name, &taken)
        } else {
            let name = clean(name, "deck")?;
            if taken.iter().any(|t| t.eq_ignore_ascii_case(&name)) {
                return Err("Another deck already has that name".into());
            }
            name
        };
        self.settings.profiles.push(Profile::new(&name, pages));
        self.changed = true;
        self.open_deck(self.settings.profiles.len() - 1);
        Ok(())
    }

    /// The deck open comes up by itself when an app its keys are for is in front, unless
    /// another deck already does.
    pub fn follow_its_app(&mut self) {
        let taken: Vec<String> = self
            .settings
            .profiles
            .iter()
            .flat_map(|profile| profile.apps.clone())
            .collect();
        let mut programs = crate::templates::programs_for(self.pages());
        programs.retain(|program| !taken.contains(program));
        self.profile_mut().apps = programs;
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
        let was = std::mem::replace(&mut self.profile_mut().name, name.clone());
        self.settings
            .follow_rename("deck.open", "name", &was, &name);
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
            deck_core::times::parse(text)
                .map(deck_core::times::stored)
                .ok_or_else(|| format!("Times look like {}", deck_core::times::example()))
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
    /// Move the deck at `at` one place left (-1) or right (+1) (plan 6.60); the deck in use
    /// and the one open follow it.
    pub fn move_deck(&mut self, at: usize, by: isize) -> Result<(), String> {
        let to = at as isize + by;
        let count = self.settings.profiles.len();
        if at >= count || to < 0 || to as usize >= count {
            return Err("That deck can't move further".into());
        }
        let to = to as usize;
        deck_core::order::move_to(&mut self.settings.profiles, at, to);
        self.settings.active = deck_core::order::follow(self.settings.active, at, to);
        self.deck = deck_core::order::follow(self.deck, at, to);
        self.opened = None;
        self.changed = true;
        Ok(())
    }

    /// Tick or untick a deck in All your decks (plan 6.59).
    pub fn tick_deck(&mut self, id: &str) {
        match self.ticked.iter().position(|ticked| ticked == id) {
            Some(at) => {
                self.ticked.remove(at);
            }
            None => self.ticked.push(id.to_string()),
        }
    }

    /// The ticked decks still there, by their ids: moving one never ticks another.
    pub fn is_ticked(&self, id: &str) -> bool {
        self.ticked.iter().any(|ticked| ticked == id)
    }

    /// Remove every ticked deck; one deck always stays.
    pub fn remove_ticked_decks(&mut self) -> Result<(), String> {
        let going = |deck: &Profile, ticked: &[String]| ticked.contains(&deck.id);
        let count = self
            .settings
            .profiles
            .iter()
            .filter(|deck| going(deck, &self.ticked))
            .count();
        if count == 0 {
            return Err("Tick some decks first".into());
        }
        if count == self.settings.profiles.len() {
            return Err("You need at least one deck".into());
        }
        let open = self.profile().id.clone();
        let active = self.settings.profiles[self.settings.active].id.clone();
        let ticked = std::mem::take(&mut self.ticked);
        self.settings.profiles.retain(|deck| !going(deck, &ticked));
        let at = |id: &str| {
            self.settings
                .profiles
                .iter()
                .position(|deck| deck.id == id)
                .unwrap_or(0)
        };
        let (open, active) = (at(&open), at(&active));
        self.settings.active = active;
        self.changed = true;
        self.open_deck(open);
        Ok(())
    }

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
        // A shortcut that can't be pressed, or runs something else already (plan 9.15)
        let wrong: Vec<String> = self
            .settings
            .profiles
            .iter()
            .flat_map(|profile| {
                profile.every_key().into_iter().filter_map(|key| {
                    shortcut_problem(profile, key)
                        .map(|problem| format!("{}: {problem}", key.label))
                })
            })
            .collect();
        if !wrong.is_empty() {
            return Err(wrong);
        }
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

/// An action as it's added: its boxes empty, but for one that has a usual answer, so the
/// key works before anyone types. A dice, and a volume in the middle.
pub fn new_action(kind: &ActionType) -> Action {
    let filled: &[(&str, &str)] = match kind.id {
        "value.random" => &[("from", "1 to 6")],
        id if id.ends_with("volume.set") => &[("level", "50")],
        _ => &[],
    };
    Action::new(kind.id, filled)
}

/// Every action matching the words (in its name or group), in one group or all ("").
pub fn library(words: &str, pack: &str) -> Vec<&'static ActionType> {
    actions_matching(words, pack, false)
}

/// The same, for one step of several: Wait is one too.
pub fn step_library(words: &str, pack: &str) -> Vec<&'static ActionType> {
    actions_matching(words, pack, true)
}

fn actions_matching(words: &str, pack: &str, steps: bool) -> Vec<&'static ActionType> {
    let kinds = ACTIONS
        .iter()
        .filter(|kind| steps || !kind.step_only)
        .filter(|kind| !steps || !deck_core::actions::KEY_ONLY.contains(&kind.id)) // keys of their own only
        .filter(|kind| pack.is_empty() || kind.pack == pack)
        .collect();
    crate::find_action::find(kinds, words, pack_name)
}

/// One step in words, for its card (plan 6.70): the action and what it's set to, like
/// "Switch scene: Gameplay". OBS's hidden ids never show.
pub fn step_summary(action: &Action) -> String {
    let label = action_type(&action.id)
        .map(|kind| kind.label)
        .unwrap_or("?");
    let detail = action
        .fields
        .iter()
        .filter(|(name, _)| !name.ends_with("Uuid") && !name.ends_with("_id") && name != "id")
        .map(|(_, value)| value.trim())
        .find(|value| !value.is_empty());
    match detail {
        Some(value) => format!("{label}: {value}"),
        None => label.to_string(),
    }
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
/// What an app key can do, in the editor's words, by id ([`deck_core::actions::APP_MODES`]).
pub const APP_MODE_WORDS: [(&str, &str); 3] = [
    ("open", "Open it"),
    ("scene", "Open it, then switch scene"),
    ("front", "Bring it to the front"),
];

/// What an on/off key's tap does ([`deck_core::actions::TURNS`]); empty is both in turn.
pub const TURN_WORDS: [(&str, &str); 3] = [
    ("", "Turns it on, then off"),
    ("on", "Always turns it on"),
    ("off", "Always turns it off"),
];

/// What a media source key does ([`deck_core::actions::MEDIA_JOBS`]).
pub const MEDIA_JOB_WORDS: [(&str, &str); 3] = [
    ("play or pause", "Plays, then pauses"),
    ("start again", "Starts it again"),
    ("stop", "Stops it"),
];

/// The words a field's choices are shown in, by the id the deck keeps; empty for a field
/// that keeps what it shows. The first is what an empty field does.
pub fn choice_words(kind: FieldKind) -> &'static [(&'static str, &'static str)] {
    match kind {
        FieldKind::AppMode => &APP_MODE_WORDS,
        FieldKind::Turn => &TURN_WORDS,
        FieldKind::MediaJob => &MEDIA_JOB_WORDS,
        _ => &[],
    }
}

/// What the deck keeps for a choice picked by its words.
fn word_id(kind: FieldKind, words: &str) -> &str {
    choice_words(kind)
        .iter()
        .find(|(id, said)| *said == words || *id == words)
        .map_or(words, |(id, _)| id)
}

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
    let words = empty_box(words).unwrap_or_else(|| words.to_string());
    if place.is_empty() {
        format!("{field}{words}")
    } else {
        format!("{}: {field}{words}", place.join(" › "))
    }
}

/// "'wait' needs 'seconds'." in words anyone can act on: which box to fill in, by the
/// names the editor shows. None for any other problem.
fn empty_box(words: &str) -> Option<String> {
    let (id, field) = words.split_once(" needs ")?;
    let bare = |text: &str| text.trim_end_matches('.').trim_matches('\'').to_string();
    let kind = action_type(&bare(id))?;
    let field = kind.fields.iter().find(|f| f.name == bare(field))?;
    Some(match field.kind {
        FieldKind::Seconds => "type how many seconds to wait.".into(),
        _ => format!("fill in {} for {}.", box_name(field), kind.label),
    })
}

/// A box's own name, without the example after it: "Program, like zoom.exe" is "Program".
fn box_name(field: &Field) -> &'static str {
    field.label.split(", like").next().unwrap_or(field.label)
}

/// What a box says under it when it was left empty and a save needs it: "Type how many
/// seconds to wait." Empty when the box may stay empty.
pub fn ask_for(action: &str, name: &str) -> String {
    let field = action_type(action)
        .and_then(|kind| kind.fields.iter().find(|field| field.name == name))
        .filter(|field| field.required);
    match field {
        Some(field) if field.kind == FieldKind::Seconds => "Type how many seconds to wait.".into(),
        Some(field) => format!("Fill in {}.", box_name(field)),
        None => String::new(),
    }
}

/// A key's rules for its other jobs, checked before a change is kept: nothing held
/// becomes two taps or Shift, a held key has no long press, and a key that takes turns
/// (plan 9.14) holds nothing and no job that works on a key of its own.
fn key_rules(key: &Key) -> Result<(), String> {
    if key.long_press.is_some() && key.holds() {
        return Err(
                "A key you hold to use, like Stop stream, can't do something else on a long press. Remove the long press first."
                    .into(),
            );
    }
    if key.double_tap.as_ref().is_some_and(|job| job.holds()) {
        return Err("Something you hold to use, like Stop stream, can't be two taps".into());
    }
    if key.shift.as_ref().is_some_and(|job| job.holds()) {
        return Err("Something you hold to use, like Stop stream, can't be on Shift".into());
    }
    if !key.turns.is_empty() {
        let jobs = || std::iter::once(key).chain(&key.turns);
        if jobs().any(Key::holds) {
            return Err(
                "Something you hold to use, like Stop stream, can't take turns with other jobs"
                    .into(),
            );
        }
        if jobs().any(|job| job.steps().iter().any(takes_no_turns)) {
            return Err("That one works on a key of its own, not one that takes turns".into());
        }
    }
    Ok(())
}

/// A step a key taking turns can't run: one that works on a key of its own, or a slider
/// or push to talk, which the phone opens or holds instead of a tap.
fn takes_no_turns(step: &Action) -> bool {
    step.key_only()
        || step.id.ends_with(".slider")
        || step.id == deck_core::hub::PUSH_TO_TALK
        || step.id == deck_core::hub::HOLD_KEYS
}

/// What's wrong with a key's shortcut, or None when it has none or it's fine: it must
/// read as a shortcut, not be one of the app's own, and run no other key of its deck.
pub fn shortcut_problem(deck: &Profile, key: &Key) -> Option<String> {
    if key.shortcut.is_empty() {
        return None;
    }
    let Ok(keys) = deck_system::keys::name(&key.shortcut) else {
        return Some(
            "Write a shortcut like Ctrl+Alt+1: Ctrl, Alt or Win, then a letter, a digit or F1 to F24".into(),
        );
    };
    if let Some((_, what, _)) = crate::shortcuts::ALL
        .iter()
        .find(|(own, _, _)| deck_system::keys::name(own).ok().as_ref() == Some(&keys))
    {
        return Some(format!("{keys} runs {what} already"));
    }
    deck.every_key()
        .into_iter()
        .find(|other| {
            other.id != key.id
                && deck_system::keys::name(&other.shortcut).ok().as_ref() == Some(&keys)
        })
        .map(|other| format!("{keys} runs {} already", other.label))
}
