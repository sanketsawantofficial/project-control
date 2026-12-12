//! After the stream (module 70): what happened in one stream, kept on this PC only. The
//! marks become YouTube chapters; the clips are the replays OBS said it saved; the
//! catches are Mic Guard's warnings while live. Nothing here leaves the PC.

use serde_json::{json, Value};

/// YouTube's rules for chapters: the first at 0:00, three or more, each 10 s or longer.
pub const CHAPTER_MIN_SECONDS: i64 = 10;
pub const CHAPTERS_NEEDED: usize = 3;
/// How long a stream's recap is kept.
pub const KEEP_DAYS: i64 = 7;

/// One moment of a stream, in seconds from the start.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub at: i64,
    pub name: String,
    /// Where it came from, like "Mark key" or a saved file.
    pub from: String,
}

impl Moment {
    fn to_json(&self) -> Value {
        json!({"at": self.at, "name": self.name, "from": self.from})
    }

    fn from_json(value: &Value) -> Option<Moment> {
        Some(Moment {
            at: value["at"].as_i64()?.max(0),
            name: value["name"].as_str().unwrap_or_default().to_string(),
            from: value["from"].as_str().unwrap_or_default().to_string(),
        })
    }
}

/// One stream: from when OBS said it went live to when it said it ended.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recap {
    /// Seconds since 1970, from OBS's live time.
    pub started: i64,
    pub ended: Option<i64>,
    pub marks: Vec<Moment>,
    pub clips: Vec<Moment>,
    pub catches: Vec<Moment>,
    /// The scene on air, each time OBS said it changed: when, and its name.
    pub scenes: Vec<Moment>,
    /// The vertical stream (plan 6.23): when it went live, in seconds since 1970, and its
    /// scene each time it changed, timed from that start.
    pub vertical_started: Option<i64>,
    pub vertical: Vec<Moment>,
}

/// One stretch of a stream on one scene: its name and how many seconds it lasted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stretch {
    pub scene: String,
    pub seconds: i64,
}

fn moments(value: &Value) -> Vec<Moment> {
    value
        .as_array()
        .map(|list| list.iter().filter_map(Moment::from_json).collect())
        .unwrap_or_default()
}

impl Recap {
    pub fn new(started: i64) -> Recap {
        Recap {
            started,
            ..Recap::default()
        }
    }

    /// Seconds from the start to `now`, never below zero.
    pub fn offset(&self, now: i64) -> i64 {
        (now - self.started).max(0)
    }

    /// A mark at `now`, named "Mark 1", "Mark 2"… until it is renamed.
    pub fn mark(&mut self, now: i64, from: &str) {
        let name = format!("Mark {}", self.marks.len() + 1);
        self.marks.push(Moment {
            at: self.offset(now),
            name,
            from: from.to_string(),
        });
    }

    /// A replay OBS saved, named after its file.
    pub fn clip(&mut self, now: i64, path: &str) {
        let file = path.rsplit(['\\', '/']).next().unwrap_or(path);
        let name = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
        let name = if name.is_empty() { "Clip" } else { name };
        self.clips.push(Moment {
            at: self.offset(now),
            name: name.to_string(),
            from: path.to_string(),
        });
    }

    pub fn catch(&mut self, now: i64, what: &str) {
        self.catches.push(Moment {
            at: self.offset(now),
            name: what.to_string(),
            from: String::new(),
        });
    }

    /// Rename a mark; an empty name is kept as it was.
    pub fn rename(&mut self, index: usize, name: &str) -> bool {
        let name = name.trim();
        match self.marks.get_mut(index) {
            Some(mark) if !name.is_empty() => {
                mark.name = name.chars().take(100).collect();
                true
            }
            _ => false,
        }
    }

    /// OBS put this scene on air `now`: noted only when it changed.
    pub fn scene(&mut self, now: i64, name: &str) -> bool {
        if name.is_empty() || self.scenes.last().is_some_and(|last| last.name == name) {
            return false;
        }
        self.scenes.push(Moment {
            at: self.offset(now),
            name: name.to_string(),
            from: String::new(),
        });
        true
    }

    /// The vertical stream's scene `name` on air `now`, live since `since`: noted only
    /// when it changed. A new vertical start begins its list again.
    pub fn vertical_scene(&mut self, now: i64, since: i64, name: &str) -> bool {
        if self.vertical_started != Some(since) {
            self.vertical_started = Some(since);
            self.vertical.clear();
        }
        if name.is_empty() || self.vertical.last().is_some_and(|last| last.name == name) {
            return false;
        }
        self.vertical.push(Moment {
            at: (now - since).max(0),
            name: name.to_string(),
            from: String::new(),
        });
        true
    }

    /// The horizontal stream's chapters (plan 6.23): each scene change and each mark, in
    /// time order. Mic taps and other small things never make a chapter.
    pub fn chapters(&self) -> Chapters {
        let mut moments = self.scenes.clone();
        moments.extend(self.marks.iter().cloned());
        chapters(&moments, self.length())
    }

    /// The vertical stream's chapters, from its scene changes.
    pub fn vertical_chapters(&self) -> Chapters {
        let length = match (self.ended, self.vertical_started) {
            (Some(ended), Some(started)) => Some((ended - started).max(0)),
            _ => None,
        };
        chapters(&self.vertical, length)
    }

    /// Every scene change, each with its time from when OBS went live (plan 6.46): kept by
    /// itself, so nothing is lost when Mark was forgotten. Unlike chapters, none is left
    /// out for being short. One line each: "08:12 Gameplay".
    pub fn scene_list(&self, vertical: bool) -> String {
        let scenes = if vertical {
            &self.vertical
        } else {
            &self.scenes
        };
        scenes
            .iter()
            .map(|scene| format!("{} {}", clock(scene.at), scene.name))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The stream scene by scene, in order, up to its end (or `now` while live).
    pub fn stretches(&self, now: i64) -> Vec<Stretch> {
        let end = self.length().unwrap_or_else(|| self.offset(now));
        self.scenes
            .iter()
            .enumerate()
            .map(|(index, scene)| {
                let until = self.scenes.get(index + 1).map_or(end, |next| next.at);
                Stretch {
                    scene: scene.name.clone(),
                    seconds: (until.min(end) - scene.at).max(0),
                }
            })
            .filter(|stretch| stretch.seconds > 0)
            .collect()
    }

    /// How long it was live, once it ended.
    pub fn length(&self) -> Option<i64> {
        self.ended.map(|ended| (ended - self.started).max(0))
    }

    pub fn to_json(&self) -> Value {
        let list = |moments: &[Moment]| moments.iter().map(Moment::to_json).collect::<Vec<_>>();
        json!({
            "started": self.started,
            "ended": self.ended,
            "marks": list(&self.marks),
            "clips": list(&self.clips),
            "catches": list(&self.catches),
            "scenes": list(&self.scenes),
            "verticalStarted": self.vertical_started,
            "vertical": list(&self.vertical),
        })
    }

    pub fn from_json(value: &Value) -> Option<Recap> {
        Some(Recap {
            started: value["started"].as_i64()?,
            ended: value["ended"].as_i64(),
            marks: moments(&value["marks"]),
            clips: moments(&value["clips"]),
            catches: moments(&value["catches"]),
            scenes: moments(&value["scenes"]),
            vertical_started: value["verticalStarted"].as_i64(),
            vertical: moments(&value["vertical"]),
        })
    }
}

/// A time as YouTube writes it: 00:00, 08:12, 1:05:03.
pub fn clock(seconds: i64) -> String {
    let seconds = seconds.max(0);
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// The chapters for a video's description, and what keeps YouTube from using them.
#[derive(Clone, Debug, PartialEq)]
pub struct Chapters {
    /// One line each: "08:12 First match".
    pub lines: Vec<String>,
    /// Plain words; empty when YouTube will take them as they are.
    pub notes: Vec<String>,
}

impl Chapters {
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }
}

/// Moments (marks, scene changes) as YouTube chapters. The first starts at 00:00 (a mark in the first 10 s
/// moves there; otherwise "Intro" is added); a mark under 10 s after the one before is
/// left out, and the notes say so.
pub fn chapters(marks: &[Moment], length: Option<i64>) -> Chapters {
    let mut sorted: Vec<&Moment> = marks.iter().collect();
    sorted.sort_by_key(|mark| mark.at);
    let mut kept: Vec<(i64, String)> = Vec::new();
    let mut too_close = 0;
    for mark in sorted {
        let name = if mark.name.trim().is_empty() {
            "Untitled".to_string()
        } else {
            mark.name.trim().to_string()
        };
        let at = if kept.is_empty() && mark.at < CHAPTER_MIN_SECONDS {
            0
        } else {
            mark.at
        };
        if kept.is_empty() && at > 0 {
            kept.push((0, "Intro".into()));
        }
        match kept.last() {
            Some((last, _)) if at - last < CHAPTER_MIN_SECONDS => too_close += 1,
            _ => kept.push((at, name)),
        }
    }
    // The last chapter runs to the end: it must be 10 s long too
    if let (Some(length), true) = (length, kept.len() > 1) {
        if let Some((last, _)) = kept.last() {
            if length - last < CHAPTER_MIN_SECONDS {
                kept.pop();
                too_close += 1;
            }
        }
    }
    let mut notes = Vec::new();
    if too_close == 1 {
        notes.push("One moment was under 10 seconds after another, so it's left out.".into());
    } else if too_close > 1 {
        notes.push(format!(
            "{too_close} moments were under 10 seconds after another, so they're left out."
        ));
    }
    if kept.len() < CHAPTERS_NEEDED {
        notes.push(format!(
            "YouTube needs {CHAPTERS_NEEDED} chapters or more: change scenes, or tap Mark this moment, during the stream."
        ));
    }
    Chapters {
        lines: kept
            .iter()
            .map(|(at, name)| format!("{} {name}", clock(*at)))
            .collect(),
        notes,
    }
}

/// The folder the recaps are kept in, inside the app's own folder.
pub const FOLDER: &str = "streams";

fn file(folder: &std::path::Path, started: i64) -> std::path::PathBuf {
    folder.join(format!("{started}.json"))
}

/// Keep a recap on this PC, replacing the one for the same stream.
pub fn save(folder: &std::path::Path, recap: &Recap) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let bytes = serde_json::to_vec_pretty(&recap.to_json()).map_err(std::io::Error::other)?;
    crate::store::write_whole_file(&file(folder, recap.started), &bytes)
}

/// Every kept recap, newest first. Recaps over [`KEEP_DAYS`] old are deleted.
pub fn load_all(folder: &std::path::Path, now: i64) -> Vec<Recap> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let oldest = now - KEEP_DAYS * 24 * 3600;
    let mut kept = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let recap = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|value| Recap::from_json(&value));
        match recap {
            Some(recap) if recap.ended.unwrap_or(recap.started) >= oldest => kept.push(recap),
            Some(_) => {
                let _ = std::fs::remove_file(&path);
            }
            None => {}
        }
    }
    kept.sort_by_key(|recap| std::cmp::Reverse(recap.started));
    kept
}

/// After the stream › Make it a key: something the stream did that the deck in use has
/// no key for. `fields` go into the new key's one action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub label: String,
    pub action: &'static str,
    pub fields: Vec<(String, String)>,
    /// Why, in plain words: "You put Just chatting on air 3 times".
    pub why: String,
}

/// The most it suggests at once.
pub const MAX_SUGGESTIONS: usize = 3;

/// What's worth a key, from what OBS said happened: a scene put on air at least twice,
/// clips saved, marks. Only what the deck in use doesn't have a key for already.
pub fn make_it_a_key(recap: &Recap, settings: &crate::deck::Settings) -> Vec<Suggestion> {
    let keys = settings.profile().every_key();
    let has = |action: &str, name: Option<&str>| {
        keys.iter().flat_map(|key| key.steps()).any(|step| {
            step.id == action && name.is_none_or(|name| step.field("name") == Some(name))
        })
    };
    let mut found = Vec::new();
    let mut counted: Vec<(&str, usize)> = Vec::new();
    for (index, scene) in recap.scenes.iter().enumerate() {
        if index == 0 || scene.name.is_empty() {
            continue; // the first is where the stream started, not a switch
        }
        match counted.iter_mut().find(|(name, _)| *name == scene.name) {
            Some((_, times)) => *times += 1,
            None => counted.push((scene.name.as_str(), 1)),
        }
    }
    counted.sort_by_key(|seen| std::cmp::Reverse(seen.1));
    for (name, times) in counted {
        if times >= 2 && !has("scene", Some(name)) {
            found.push(Suggestion {
                label: name.chars().take(crate::deck::MAX_LABEL).collect(),
                action: "scene",
                fields: vec![("name".into(), name.to_string())],
                why: format!("You put {name} on air {times} times"),
            });
        }
    }
    if !recap.clips.is_empty() && !has("replay.save", None) {
        let clips = recap.clips.len();
        found.push(Suggestion {
            label: "Save a clip".into(),
            action: "replay.save",
            fields: Vec::new(),
            why: if clips == 1 {
                "You saved a clip".into()
            } else {
                format!("You saved {clips} clips")
            },
        });
    }
    if !has("chapter.add", None) {
        found.push(Suggestion {
            label: "Mark".into(),
            action: "chapter.add",
            fields: Vec::new(),
            why: if recap.marks.is_empty() {
                "A mark while live becomes a YouTube chapter".into()
            } else {
                "Your marks came from chat: a key is one tap".into()
            },
        });
    }
    found.truncate(MAX_SUGGESTIONS);
    found
}

#[cfg(test)]
mod make_it_a_key_tests {
    use super::*;
    use crate::deck::{Action, Key, Page, Profile, Settings};

    fn settings(keys: Vec<Key>) -> Settings {
        Settings {
            profiles: vec![Profile::new("Streaming", vec![Page::new("Main", keys)])],
            ..Settings::default()
        }
    }

    fn stream() -> Recap {
        let mut recap = Recap::new(1_000);
        for (at, name) in [
            (0, "Starting soon"),
            (60, "Gaming"),
            (600, "Chatting"),
            (700, "Gaming"),
            (900, "Chatting"),
        ] {
            recap.scene(1_000 + at, name);
        }
        recap.clip(1_300, "C:/clips/a.mkv");
        recap
    }

    #[test]
    fn it_suggests_scenes_used_twice_clips_and_marks() {
        let found = make_it_a_key(&stream(), &settings(Vec::new()));
        let labels: Vec<&str> = found.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(
            labels,
            vec!["Gaming", "Chatting", "Save a clip"],
            "three at most"
        );
        assert_eq!(found[1].why, "You put Chatting on air 2 times");
        assert_eq!(
            found[1].fields,
            vec![("name".to_string(), "Chatting".to_string())]
        );
    }

    #[test]
    fn nothing_the_deck_already_has() {
        let keys = vec![
            Key::new("Chat", Action::new("scene", &[("name", "Chatting")])),
            Key::new("Game", Action::new("scene", &[("name", "Gaming")])),
            Key::new("Clip", Action::new("replay.save", &[])),
            Key::new("Mark", Action::new("chapter.add", &[])),
        ];
        assert!(make_it_a_key(&stream(), &settings(keys)).is_empty());
    }
}
