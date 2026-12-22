//! Suggestions you control (final design): up to three small improvements from how the
//! person works, each with its reason, Not now, Never and the action; a list of what was
//! done, each with Undo; and one switch for learning, which deletes what was learned when
//! it goes off. Learning stays on this PC, in the favourites' counts file. A suggestion
//! never changes anything until it's taken.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use crate::deck::{Profile, Settings};
use crate::recap::{make_it_a_key, Recap, Suggestion};
use crate::usage::{Favourites, Usage};

/// The kinds of suggestion, each of which Never hides for good: favourites first, and
/// keys for what the last stream did.
pub const FAVOURITES: &str = "favourites";
pub const MAKE_KEY: &str = "make_key";
pub const KINDS: [&str; 2] = [FAVOURITES, MAKE_KEY];

/// The most suggestions shown at once, and the most things kept in the done list.
pub const MAX_OFFERS: usize = 3;
pub const MAX_DONE: usize = 10;

/// One suggestion as the page shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// Which kind it is, for Never: [`FAVOURITES`] or [`MAKE_KEY`].
    pub kind: &'static str,
    pub title: String,
    /// Why, in plain words, from what was learned.
    pub why: String,
    /// The action's button: "Move them", "Add the key".
    pub act: &'static str,
    pub favourites: Option<Favourites>,
    pub key: Option<Suggestion>,
}

/// How to put back something a suggestion did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Undo {
    /// The first page's keys, by id, in the order they had before.
    Order { deck: String, keys: Vec<String> },
    /// The key a suggestion added, by id.
    Remove { deck: String, key: String },
}

/// One thing a suggestion did, newest first in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    pub words: String,
    pub undo: Undo,
}

/// Up to three suggestions now: never while live, Quiet mode or learning off, never a
/// kind turned off with Never, and none during a Not now's rest.
pub fn offers(
    usage: &Usage,
    settings: &Settings,
    recap: Option<&Recap>,
    day: i64,
    live: bool,
) -> Vec<Offer> {
    if live || settings.suggestions_off || settings.quiet_mode || settings.profiles.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    if !usage.never.contains(FAVOURITES) {
        if let Some(favourites) = usage.suggest(settings.profile(), day, live) {
            found.push(Offer {
                kind: FAVOURITES,
                title: "Put your favourites first".into(),
                why: favourites.why.clone(),
                act: "Move them",
                favourites: Some(favourites),
                key: None,
            });
        }
    }
    if !usage.never.contains(MAKE_KEY) && day >= usage.rest_until && !usage.stopped() {
        if let Some(recap) = recap {
            for key in make_it_a_key(recap, settings) {
                found.push(Offer {
                    kind: MAKE_KEY,
                    title: format!("A key for {}", key.label),
                    why: key.why.clone(),
                    act: "Add the key",
                    favourites: None,
                    key: Some(key),
                });
            }
        }
    }
    found.truncate(MAX_OFFERS);
    found
}

/// The first page's key ids, in order: what an Undo of a move puts back.
pub fn first_page_order(profile: &Profile) -> Vec<String> {
    profile
        .pages
        .first()
        .map(|page| page.keys.iter().map(|key| key.id.clone()).collect())
        .unwrap_or_default()
}

/// Put back what a suggestion did. False when there's nothing left to put back (the deck
/// or the key went since).
pub fn undo(settings: &mut Settings, undo: &Undo) -> bool {
    match undo {
        Undo::Order { deck, keys } => {
            let Some(page) = settings
                .profiles
                .iter_mut()
                .find(|profile| profile.id == *deck)
                .and_then(|profile| profile.pages.first_mut())
            else {
                return false;
            };
            let place = |id: &str| keys.iter().position(|key| key == id).unwrap_or(usize::MAX);
            page.keys.sort_by_key(|key| place(&key.id));
            true
        }
        Undo::Remove { deck, key } => {
            let Some(profile) = settings
                .profiles
                .iter_mut()
                .find(|profile| profile.id == *deck)
            else {
                return false;
            };
            for page in &mut profile.pages {
                if let Some(at) = page.keys.iter().position(|found| found.id == *key) {
                    page.keys.remove(at);
                    return true;
                }
            }
            false
        }
    }
}

/// Keep a thing done at the top of the list, ten at most.
pub fn record(usage: &mut Usage, done: Done) {
    usage.done.insert(0, done);
    usage.done.truncate(MAX_DONE);
}

/// The kinds turned off with Never, as written to the counts file.
pub fn write_never(never: &BTreeSet<String>) -> Value {
    json!(never.iter().collect::<Vec<_>>())
}

pub fn write_done(done: &[Done]) -> Value {
    json!(done
        .iter()
        .map(|done| match &done.undo {
            Undo::Order { deck, keys } => json!({"words": done.words, "deck": deck, "order": keys}),
            Undo::Remove { deck, key } => json!({"words": done.words, "deck": deck, "remove": key}),
        })
        .collect::<Vec<_>>())
}

/// Read back what [`write_never`] wrote: only the kinds there are.
pub fn read_never(data: &Value) -> BTreeSet<String> {
    data.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|kind| KINDS.contains(kind))
        .map(String::from)
        .collect()
}

/// Read back what [`write_done`] wrote; anything else is left out.
pub fn read_done(data: &Value) -> Vec<Done> {
    data.as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let words = item["words"].as_str()?.chars().take(120).collect();
            let deck = item["deck"].as_str()?.to_string();
            let undo = if let Some(key) = item["remove"].as_str() {
                Undo::Remove {
                    deck,
                    key: key.to_string(),
                }
            } else {
                let keys = item["order"]
                    .as_array()?
                    .iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect();
                Undo::Order { deck, keys }
            };
            Some(Done { words, undo })
        })
        .take(MAX_DONE)
        .collect()
}
