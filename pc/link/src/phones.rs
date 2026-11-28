//! The phones paired with this PC: a name, an id, and the secret each signs in with.
//! Kept in the app's own folder (`phones.json`), written whole or not at all.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::pairing::random_text;

/// One paired phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairedPhone {
    pub id: String,
    /// The phone's own name, like "Asus ZenFone 5".
    pub name: String,
    pub secret: String,
    /// When it was paired, and last signed in: seconds since 1970.
    pub paired: i64,
    pub seen: i64,
}

/// Every paired phone, saved to disk after each change (or kept in memory for tests).
pub struct Phones {
    path: Option<PathBuf>,
    list: Vec<PairedPhone>,
}

impl Phones {
    pub fn in_memory() -> Phones {
        Phones {
            path: None,
            list: Vec::new(),
        }
    }

    /// The phones in `path`. A missing or unreadable file means none: they pair again,
    /// nothing else breaks.
    pub fn load(path: &Path) -> Phones {
        let list = std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|data| data["phones"].as_array().cloned())
            .map(|phones| phones.iter().filter_map(read_phone).collect())
            .unwrap_or_default();
        Phones {
            path: Some(path.to_path_buf()),
            list,
        }
    }

    pub fn all(&self) -> &[PairedPhone] {
        &self.list
    }

    pub fn find(&self, id: &str) -> Option<&PairedPhone> {
        self.list.iter().find(|phone| phone.id == id)
    }

    /// A newly paired phone, with a fresh id and secret.
    pub fn add(&mut self, name: &str) -> PairedPhone {
        let now = now();
        let phone = PairedPhone {
            id: random_text(9),
            name: clean_name(name),
            secret: deck_core::link::new_secret(),
            paired: now,
            seen: now,
        };
        self.list.push(phone.clone());
        self.save();
        phone
    }

    /// The phone signed in just now.
    pub fn seen(&mut self, id: &str) {
        if let Some(phone) = self.list.iter_mut().find(|phone| phone.id == id) {
            phone.seen = now();
            self.save();
        }
    }

    /// Give a phone a new name, as the person typed it. Each name is used once, so two
    /// phones never look the same on the screen.
    pub fn rename(&mut self, id: &str, name: &str) -> Result<String, &'static str> {
        let name = clean_name(name);
        let taken = self
            .list
            .iter()
            .any(|phone| phone.id != id && phone.name.eq_ignore_ascii_case(&name));
        if taken {
            return Err("Another phone already has that name");
        }
        let phone = self
            .list
            .iter_mut()
            .find(|phone| phone.id == id)
            .ok_or("That phone isn't paired any more")?;
        phone.name = name.clone();
        self.save();
        Ok(name)
    }

    /// Unpair a phone. It can't sign in again until it pairs again.
    pub fn forget(&mut self, id: &str) -> bool {
        let before = self.list.len();
        self.list.retain(|phone| phone.id != id);
        let gone = self.list.len() < before;
        if gone {
            self.save();
        }
        gone
    }

    fn save(&self) {
        let Some(path) = &self.path else {
            return;
        };
        let phones: Vec<Value> = self
            .list
            .iter()
            .map(|p| json!({"id": p.id, "name": p.name, "secret": p.secret, "paired": p.paired, "seen": p.seen}))
            .collect();
        let text = serde_json::to_string_pretty(&json!({"version": 1, "phones": phones}))
            .unwrap_or_default();
        // A phone that can't be saved still works now; it pairs again after a restart
        let _ = deck_core::store::write_whole_file(path, format!("{text}\n").as_bytes());
    }
}

fn read_phone(data: &Value) -> Option<PairedPhone> {
    Some(PairedPhone {
        id: data["id"].as_str()?.to_string(),
        name: data["name"].as_str().unwrap_or("Phone").to_string(),
        secret: data["secret"].as_str()?.to_string(),
        paired: data["paired"].as_i64().unwrap_or(0),
        seen: data["seen"].as_i64().unwrap_or(0),
    })
}

/// A phone's name as people will see it: plain, short, never empty.
pub fn clean_name(name: &str) -> String {
    let plain: String = name
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(40)
        .collect();
    if plain.is_empty() {
        "Phone".into()
    } else {
        plain
    }
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
