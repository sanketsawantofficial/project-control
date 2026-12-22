//! Favourites (decisions, 21 November 2026): how many times each key was pressed and
//! the day of the last press, per deck, nothing else. Kept in its own file on this PC,
//! never in the settings file, so it never goes into a backup or a shared deck.
//! Settings › Forget the counts deletes the file.
//!
//! From the counts the Deck page may suggest, rarely, moving the most pressed keys to
//! the front of the first page. It only asks; nothing moves until the person says so.

use std::collections::BTreeMap;

use serde_json::{json, Map, Value};

use crate::deck::{Key, Profile};

/// The file next to the settings file.
pub const FILE: &str = "usage.json";
/// Presses on a deck before anything is suggested.
pub const DECK_PRESSES: u32 = 30;
/// Presses a key needs to count as a favourite.
pub const KEY_PRESSES: u32 = 5;
/// Favourites needed before suggesting (one favourite isn't a pattern).
pub const MIN_FAVOURITES: usize = 2;
/// Days the deck has been counted before suggesting.
pub const DAYS_IN_USE: i64 = 14;
/// Not now rests every suggestion this many days.
pub const REST_DAYS: i64 = 14;
/// Not now this many times in a row stops the suggestion until Turn back on.
pub const SKIPS_TO_STOP: u32 = 3;
/// The most keys moved to the front at once.
pub const MAX_FAVOURITES: usize = 4;

/// One key's count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub times: u32,
    /// The day of the last press (days since 1 January 1970, by the PC's clock).
    pub last: i64,
}

/// One deck's counts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeckUsage {
    /// The day counting started for this deck.
    pub since: i64,
    pub keys: BTreeMap<String, Count>,
}

impl DeckUsage {
    pub fn total(&self) -> u32 {
        self.keys.values().map(|count| count.times).sum()
    }
}

/// Every deck's counts, and the day suggestions may show again after Not now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    pub decks: BTreeMap<String, DeckUsage>,
    pub rest_until: i64,
    /// Not now in a row: three stops the suggestion until Turn back on (final design,
    /// "Settings: tips and reminders").
    pub skips: u32,
    /// Suggestions you control: the kinds turned off with Never, and what suggestions did,
    /// newest first, each with its Undo.
    pub never: std::collections::BTreeSet<String>,
    pub done: Vec<crate::suggest::Done>,
}

/// What the Deck page offers: these keys, most pressed first, to the front of page 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Favourites {
    pub deck: String,
    /// Key ids and labels, most pressed first.
    pub keys: Vec<(String, String)>,
    /// In plain words: "You press Clip, Mute and BRB most".
    pub why: String,
}

/// A key that counts: it runs something, and it isn't a scene key (those are pressed all
/// stream long and follow OBS's order), Panic or Undo.
pub fn counts(key: &Key) -> bool {
    !key.is_folder()
        && !key.steps().is_empty()
        && !key
            .steps()
            .iter()
            .any(|step| matches!(step.id.as_str(), "scene" | "panic" | "undo"))
}

impl Usage {
    /// A real press that worked (never Try this key, never a routine).
    pub fn record(&mut self, deck: &str, key: &str, day: i64) {
        let deck = self
            .decks
            .entry(deck.to_string())
            .or_insert_with(|| DeckUsage {
                since: day,
                keys: BTreeMap::new(),
            });
        let count = deck.keys.entry(key.to_string()).or_default();
        count.times = count.times.saturating_add(1);
        count.last = day;
    }

    /// Not now: nothing is suggested for [`REST_DAYS`]; the third in a row stops it.
    pub fn not_now(&mut self, day: i64) {
        self.rest_until = day + REST_DAYS;
        self.skips = self.skips.saturating_add(1);
    }

    /// Not now [`SKIPS_TO_STOP`] times: no more suggestions until Turn back on.
    pub fn stopped(&self) -> bool {
        self.skips >= SKIPS_TO_STOP
    }

    /// Tips and reminders › Turn back on: suggestions may come again, from today.
    pub fn turn_back_on(&mut self) {
        self.skips = 0;
        self.rest_until = 0;
    }

    /// Move them: taken, so the Not nows before it no longer count.
    pub fn taken(&mut self) {
        self.skips = 0;
    }

    /// The suggestion for this deck, if there is one worth making today. None while
    /// live, while resting, before enough presses and days, or when the favourites
    /// already lead the first page.
    pub fn suggest(&self, profile: &Profile, day: i64, live: bool) -> Option<Favourites> {
        if live || day < self.rest_until || self.stopped() {
            return None;
        }
        let usage = self.decks.get(&profile.id)?;
        if day - usage.since < DAYS_IN_USE || usage.total() < DECK_PRESSES {
            return None;
        }
        // Only keys on the deck's own pages can move; not a folder's keys or the bar's
        let on_pages: Vec<&Key> = profile.pages.iter().flat_map(|page| &page.keys).collect();
        let mut favourites: Vec<(&Key, u32)> = on_pages
            .iter()
            .filter(|key| counts(key))
            .filter_map(|key| {
                let times = usage.keys.get(&key.id)?.times;
                (times >= KEY_PRESSES).then_some((*key, times))
            })
            .collect();
        favourites.sort_by_key(|(_, times)| std::cmp::Reverse(*times));
        favourites.truncate(MAX_FAVOURITES);
        if favourites.len() < MIN_FAVOURITES {
            return None;
        }
        let first: Vec<&str> = profile
            .pages
            .first()
            .map(|page| page.keys.iter().map(|key| key.id.as_str()).collect())
            .unwrap_or_default();
        let lead = favourites
            .iter()
            .all(|(key, _)| first.iter().take(favourites.len()).any(|id| *id == key.id));
        if lead {
            return None;
        }
        let names: Vec<&str> = favourites
            .iter()
            .map(|(key, _)| key.label.as_str())
            .collect();
        Some(Favourites {
            deck: profile.id.clone(),
            keys: favourites
                .iter()
                .map(|(key, _)| (key.id.clone(), key.label.clone()))
                .collect(),
            why: format!("You press {} most", and_list(&names)),
        })
    }
}

/// "A", "A and B", "A, B and C".
fn and_list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Put these keys, in this order, at the front of the first page. Each swaps places
/// with the key it lands on, so every page keeps as many keys as it had and a full page
/// never overflows. False if the deck has no pages.
pub fn move_to_front(profile: &mut Profile, keys: &[String]) -> bool {
    if profile.pages.is_empty() {
        return false;
    }
    for (slot, id) in keys.iter().enumerate() {
        let found = profile.pages.iter().enumerate().find_map(|(page, keys)| {
            let at = keys.keys.iter().position(|key| &key.id == id)?;
            Some((page, at))
        });
        let Some((page, at)) = found else {
            continue; // gone since the suggestion was made
        };
        if page == 0 && at == slot {
            continue;
        }
        if slot >= profile.pages[0].keys.len() {
            // A short first page: the favourite moves to its end, and nothing is pushed
            let key = profile.pages[page].keys.remove(at);
            profile.pages[0].keys.push(key);
        } else if page == 0 {
            profile.pages[0].keys.swap(slot, at);
        } else {
            let (first, rest) = profile.pages.split_at_mut(1);
            std::mem::swap(&mut first[0].keys[slot], &mut rest[page - 1].keys[at]);
        }
    }
    true
}

pub fn write(usage: &Usage) -> String {
    let mut decks = Map::new();
    for (id, deck) in &usage.decks {
        let mut keys = Map::new();
        for (key, count) in &deck.keys {
            keys.insert(
                key.clone(),
                json!({"times": count.times, "last": count.last}),
            );
        }
        decks.insert(id.clone(), json!({"since": deck.since, "keys": keys}));
    }
    let mut data = json!({"version": 1, "decks": decks});
    if usage.rest_until > 0 {
        data["restUntil"] = json!(usage.rest_until);
    }
    if usage.skips > 0 {
        data["skips"] = json!(usage.skips);
    }
    if !usage.never.is_empty() {
        data["never"] = crate::suggest::write_never(&usage.never);
    }
    if !usage.done.is_empty() {
        data["done"] = crate::suggest::write_done(&usage.done);
    }
    serde_json::to_string_pretty(&data).unwrap_or_default()
}

/// A file that can't be read is an empty count: counts are a nicety, never a problem.
pub fn read(text: &str) -> Usage {
    let Ok(data) = serde_json::from_str::<Value>(text) else {
        return Usage::default();
    };
    let mut usage = Usage {
        rest_until: data["restUntil"].as_i64().unwrap_or(0),
        skips: data["skips"].as_u64().unwrap_or(0).min(99) as u32,
        never: crate::suggest::read_never(&data["never"]),
        done: crate::suggest::read_done(&data["done"]),
        ..Usage::default()
    };
    if let Some(decks) = data["decks"].as_object() {
        for (id, deck) in decks {
            let mut found = DeckUsage {
                since: deck["since"].as_i64().unwrap_or(0),
                keys: BTreeMap::new(),
            };
            if let Some(keys) = deck["keys"].as_object() {
                for (key, count) in keys {
                    let times = count["times"].as_u64().unwrap_or(0).min(u32::MAX as u64);
                    if times > 0 {
                        found.keys.insert(
                            key.clone(),
                            Count {
                                times: times as u32,
                                last: count["last"].as_i64().unwrap_or(0),
                            },
                        );
                    }
                }
            }
            usage.decks.insert(id.clone(), found);
        }
    }
    usage
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deck::{Action, Page};

    fn key(id: &str, action: &str) -> Key {
        let mut key = Key::new(id, Action::new(action, &[]));
        key.id = id.into();
        key
    }

    fn deck() -> Profile {
        let mut profile = Profile::new(
            "Streaming",
            vec![
                Page::new(
                    "Main",
                    vec![key("Live", "scene"), key("Mute", "mute"), key("BRB", "brb")],
                ),
                Page::new(
                    "More",
                    vec![key("Clip", "replay.save"), key("Mark", "chapter.add")],
                ),
            ],
        );
        profile.id = "d1".into();
        profile
    }

    fn pressed(usage: &mut Usage, key: &str, times: u32, day: i64) {
        for _ in 0..times {
            usage.record("d1", key, day);
        }
    }

    fn ready() -> Usage {
        let mut usage = Usage::default();
        pressed(&mut usage, "Clip", 12, 0);
        pressed(&mut usage, "Mark", 8, 0);
        pressed(&mut usage, "Mute", 6, 0);
        pressed(&mut usage, "Live", 40, 0); // a scene key: never counted as a favourite
        usage
    }

    #[test]
    fn it_suggests_the_most_pressed_keys_after_two_weeks() {
        let usage = ready();
        let found = usage.suggest(&deck(), 14, false).expect("a suggestion");
        let ids: Vec<&str> = found.keys.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, ["Clip", "Mark", "Mute"]);
        assert_eq!(found.why, "You press Clip, Mark and Mute most");
    }

    #[test]
    fn nothing_before_two_weeks_while_live_or_resting() {
        let mut usage = ready();
        assert!(usage.suggest(&deck(), 13, false).is_none());
        assert!(usage.suggest(&deck(), 20, true).is_none());
        usage.not_now(20);
        assert!(usage.suggest(&deck(), 33, false).is_none());
        assert!(usage.suggest(&deck(), 34, false).is_some());
    }

    #[test]
    fn nothing_from_too_few_presses_or_one_favourite() {
        let mut usage = Usage::default();
        pressed(&mut usage, "Clip", 25, 0);
        pressed(&mut usage, "Mark", 4, 0);
        assert!(usage.suggest(&deck(), 30, false).is_none(), "29 presses");
        pressed(&mut usage, "Mark", 1, 1);
        pressed(&mut usage, "BRB", 1, 1);
        // 31 presses, but only Clip and Mark have 5 or more: two favourites, enough
        assert!(usage.suggest(&deck(), 30, false).is_some());
        let mut one = Usage::default();
        pressed(&mut one, "Clip", 40, 0);
        assert!(one.suggest(&deck(), 30, false).is_none(), "one favourite");
    }

    #[test]
    fn scene_keys_never_count() {
        let mut usage = Usage::default();
        pressed(&mut usage, "Live", 50, 0);
        pressed(&mut usage, "Clip", 10, 0);
        assert!(usage.suggest(&deck(), 30, false).is_none());
    }

    #[test]
    fn nothing_once_the_favourites_lead_the_first_page() {
        let usage = ready();
        let mut profile = deck();
        let found = usage.suggest(&profile, 14, false).unwrap();
        let ids: Vec<String> = found.keys.iter().map(|(id, _)| id.clone()).collect();
        assert!(move_to_front(&mut profile, &ids));
        let first: Vec<&str> = profile.pages[0]
            .keys
            .iter()
            .map(|k| k.id.as_str())
            .collect();
        assert_eq!(first, ["Clip", "Mark", "Mute"]);
        let second: Vec<&str> = profile.pages[1]
            .keys
            .iter()
            .map(|k| k.id.as_str())
            .collect();
        assert_eq!(
            second,
            ["Live", "BRB"],
            "the keys they replaced took their places"
        );
        assert!(usage.suggest(&profile, 14, false).is_none());
    }

    #[test]
    fn a_full_first_page_never_overflows() {
        let mut profile = deck();
        profile.pages[0].keys = (0..crate::deck::MAX_KEYS_PER_PAGE)
            .map(|n| key(&format!("k{n}"), "mute"))
            .collect();
        let ids = vec!["Clip".to_string(), "Mark".to_string()];
        assert!(move_to_front(&mut profile, &ids));
        assert_eq!(profile.pages[0].keys.len(), crate::deck::MAX_KEYS_PER_PAGE);
        assert_eq!(profile.pages[0].keys[0].id, "Clip");
        assert_eq!(profile.pages[0].keys[1].id, "Mark");
        let second: Vec<&str> = profile.pages[1]
            .keys
            .iter()
            .map(|k| k.id.as_str())
            .collect();
        assert_eq!(second, ["k0", "k1"]);
    }

    #[test]
    fn the_file_keeps_counts_and_the_rest() {
        let mut usage = ready();
        usage.not_now(3);
        let back = read(&write(&usage));
        assert_eq!(back, usage);
        assert_eq!(read("not json"), Usage::default());
        let text = write(&usage);
        assert!(!text.contains("label"), "only ids, counts and days: {text}");
    }

    #[test]
    fn not_now_three_times_stops_it_until_turned_back_on() {
        let mut usage = ready();
        usage.not_now(14);
        usage.not_now(28);
        assert!(
            usage.suggest(&deck(), 42, false).is_some(),
            "two Not nows only rest it"
        );
        usage.not_now(42);
        assert!(usage.stopped());
        assert!(
            usage.suggest(&deck(), 400, false).is_none(),
            "the third stops it"
        );
        let kept = read(&write(&usage));
        assert_eq!(kept.skips, 3, "kept in the file");
        usage.turn_back_on();
        assert!(usage.suggest(&deck(), 43, false).is_some());
        usage.not_now(43);
        usage.taken();
        assert_eq!(usage.skips, 0, "moving them resets the count");
    }
}
