//! Ready decks for your apps (plan 9.3): deck files in `pc/app/gallery/`, in the format
//! Decks › Save to a file makes, built into the app. Adding one goes through the same
//! checks as a deck file from anyone: fresh ids, built-in actions only, nothing run.

use deck_core::deck::{Profile, Settings};
use serde_json::Value;

mod files {
    include!(concat!(env!("OUT_DIR"), "/gallery.rs"));
}

/// The headings the gallery shows, in order: a deck file names one as its "group".
pub const GROUPS: [&str; 5] = ["Streaming", "Editing apps", "Office", "Gaming", "Everyday"];

/// One ready deck: its id (the file's name), heading, line, and its deck.
pub struct Ready {
    pub id: String,
    pub group: String,
    pub line: String,
    pub deck: Profile,
}

impl Ready {
    /// The names on its keys, in order, for the preview.
    pub fn preview(&self) -> Vec<String> {
        self.deck
            .pages
            .iter()
            .flat_map(|page| page.keys.iter().map(|key| key.label.clone()))
            .collect()
    }

    /// Needs OBS Studio for any of its keys.
    pub fn needs_obs(&self) -> bool {
        self.deck.pages.iter().flat_map(|page| &page.keys).any(|key| {
            key.steps().iter().any(|step| {
                deck_core::actions::action_type(&step.id).is_some_and(|kind| kind.needs_obs)
            })
        })
    }
}

/// Every ready deck that reads, by heading and then by name. A file that doesn't read is
/// left out (tests/gallery.rs fails on it first).
pub fn all() -> Vec<Ready> {
    let mut list: Vec<Ready> = files::FILES.iter().filter_map(|(id, text)| read(id, text).ok()).collect();
    let rank = |group: &str| GROUPS.iter().position(|g| *g == group).unwrap_or(GROUPS.len());
    list.sort_by(|a, b| (rank(&a.group), &a.deck.name).cmp(&(rank(&b.group), &b.deck.name)));
    list
}

/// One ready deck by its id, with fresh ids.
pub fn get(id: &str) -> Option<Ready> {
    files::FILES
        .iter()
        .find(|(file, _)| *file == id)
        .and_then(|(id, text)| read(id, text).ok())
}

/// The ids of every file, read or not (for the tests).
pub fn ids() -> Vec<&'static str> {
    files::FILES.iter().map(|(id, _)| *id).collect()
}

/// A gallery file, read as a deck file is: one deck, its heading and line.
pub fn read(id: &str, text: &str) -> Result<Ready, String> {
    let data: Value = serde_json::from_str(text).map_err(|e| format!("{id}: {e}"))?;
    let words = |name: &str| data[name].as_str().unwrap_or_default().to_string();
    let mut incoming = deck_core::share::read(text.as_bytes(), &Settings::default())?;
    if incoming.decks.len() != 1 {
        return Err(format!("{id}: a gallery file holds one deck"));
    }
    Ok(Ready {
        id: id.to_string(),
        group: words("group"),
        line: words("about"),
        deck: incoming.decks.remove(0),
    })
}
