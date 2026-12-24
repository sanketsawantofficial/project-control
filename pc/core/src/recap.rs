//! After the stream (module 70): what happened in one stream, kept on this PC only. The
//! marks become YouTube chapters; the clips are the replays OBS said it saved; the
//! catches are Mic Guard's warnings while live. Nothing here leaves the PC.
//!
//! One recap is one show: from the first stream that went live to the last that ended
//! (plan 6.68). It keeps the horizontal stream (OBS's own) and the vertical one (the
//! Aitum Vertical plugin) apart, each with its own start, end and scenes, so a show that
//! was vertical only, horizontal only or both at once gets chapters for what was on air.

use serde_json::{json, Value};

/// YouTube's rules for chapters: the first at 0:00, three or more, each 10 s or longer.
pub const CHAPTER_MIN_SECONDS: i64 = 10;
pub const CHAPTERS_NEEDED: usize = 3;
/// How many streams are kept: the newest, however old (owner, 17 Dec: a week's limit
/// deleted the last stream for anyone who streams once a week).
pub const KEEP_STREAMS: usize = 100;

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
            at: value["at"].as_i64()?.clamp(0, LAST_SECOND),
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
    /// The horizontal stream's scene, each time OBS said it changed while that stream
    /// was live: when (from `started`), and its name.
    pub scenes: Vec<Moment>,
    /// The horizontal stream (OBS's own): when it first went live and when it last
    /// stopped, in seconds since 1970. `None` with scenes kept: a recap from before
    /// these were kept, when the horizontal stream started the show.
    pub main_started: Option<i64>,
    pub main_ended: Option<i64>,
    /// The vertical stream (plan 6.23): when it first went live, in seconds since 1970,
    /// and its scene each time it changed, timed from that start.
    pub vertical_started: Option<i64>,
    pub vertical_ended: Option<i64>,
    pub vertical: Vec<Moment>,
    /// Scene changes left out of the chapters by hand (Home's and Chapters' bars), by
    /// their place in `scenes` and `vertical`: the chapter before runs on over them.
    pub left_out_scenes: Vec<usize>,
    pub left_out_vertical: Vec<usize>,
}

/// One stretch of a stream on one scene: its name and how many seconds it lasted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stretch {
    pub scene: String,
    pub seconds: i64,
    /// Its scene change's place in the stream's scenes, to leave it out or put it back.
    pub index: usize,
    /// Left out of the chapters by hand.
    pub left_out: bool,
    /// When it started, in seconds from that stream's start.
    pub at: i64,
}

fn places(value: &Value) -> Vec<usize> {
    value
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|place| place.as_u64().map(|place| place as usize))
                .collect()
        })
        .unwrap_or_default()
}

/// The end of the year 9999: no stream is later.
const LAST_SECOND: i64 = 253_402_300_799;

/// A time a stream can have: a damaged file's others count as none.
fn seconds(value: &Value) -> Option<i64> {
    value.as_i64().filter(|at| (0..=LAST_SECOND).contains(at))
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

    /// The vertical canvas saved a clip (its Backtrack): the plugin names no file.
    pub fn vertical_clip(&mut self, now: i64) {
        let number = self.clips.iter().filter(|c| c.from.is_empty()).count() + 1;
        self.clips.push(Moment {
            at: self.offset(now),
            name: format!("Vertical clip {number}"),
            from: String::new(),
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

    /// Leave one scene change out of a stream's chapters, or put it back (`out` false).
    /// False when there's no such scene change, or nothing changed.
    pub fn leave_out(&mut self, vertical: bool, index: usize, out: bool) -> bool {
        let (count, list) = if vertical {
            (self.vertical.len(), &mut self.left_out_vertical)
        } else {
            (self.scenes.len(), &mut self.left_out_scenes)
        };
        if index >= count || list.contains(&index) == out {
            return false;
        }
        if out {
            list.push(index);
            list.sort_unstable();
        } else {
            list.retain(|kept| *kept != index);
        }
        true
    }

    /// The scene changes still in a stream's chapters, in order.
    fn kept_scenes(&self, vertical: bool) -> Vec<Moment> {
        let (scenes, out) = if vertical {
            (&self.vertical, &self.left_out_vertical)
        } else {
            (&self.scenes, &self.left_out_scenes)
        };
        scenes
            .iter()
            .enumerate()
            .filter(|(index, _)| !out.contains(index))
            .map(|(_, scene)| scene.clone())
            .collect()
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

    /// OBS's own (horizontal) stream is live, since `since`: the first start is kept, and
    /// a stop before is forgotten (it went live again in the same show).
    pub fn main_live(&mut self, since: i64) {
        self.main_started.get_or_insert(since);
        self.main_ended = None;
    }

    /// OBS's own stream stopped at `now` while the show goes on.
    pub fn main_stopped(&mut self, now: i64) {
        if self.main_started.is_some() && self.main_ended.is_none() {
            self.main_ended = Some(now);
        }
    }

    /// The vertical stream stopped at `now` while the show goes on.
    pub fn vertical_stopped(&mut self, now: i64) {
        if self.vertical_started.is_some() && self.vertical_ended.is_none() {
            self.vertical_ended = Some(now);
        }
    }

    /// The vertical stream's scene `name` on air `now`, live since `since`: noted only
    /// when it changed. A second start in the same show carries on the same list, timed
    /// from the first, so nothing kept is lost (OBS reconnecting gives a new start).
    pub fn vertical_scene(&mut self, now: i64, since: i64, name: &str) -> bool {
        let started = *self.vertical_started.get_or_insert(since);
        self.vertical_ended = None;
        if name.is_empty() || self.vertical.last().is_some_and(|last| last.name == name) {
            return false;
        }
        self.vertical.push(Moment {
            at: (now - started).max(0),
            name: name.to_string(),
            from: String::new(),
        });
        true
    }

    /// When the horizontal stream started, if this show had one. A recap from before
    /// the two were kept apart, or with no vertical stream, counts as horizontal from
    /// the show's start.
    pub fn main_start(&self) -> Option<i64> {
        self.main_started.or_else(|| {
            (!self.scenes.is_empty() || self.vertical_started.is_none()).then_some(self.started)
        })
    }

    /// This show had a horizontal stream, a vertical one, or both.
    pub fn had_main(&self) -> bool {
        self.main_start().is_some()
    }

    pub fn had_vertical(&self) -> bool {
        self.vertical_started.is_some()
    }

    /// Which streams the show had, in words: "Horizontal", "Vertical" or "Horizontal and
    /// vertical"; empty when neither said a scene yet.
    pub fn kind_words(&self) -> &'static str {
        match (self.had_main(), self.had_vertical()) {
            (true, true) => "Horizontal and vertical",
            (true, false) => "Horizontal",
            (false, true) => "Vertical",
            (false, false) => "",
        }
    }

    /// The marks within one stream's time, retimed from that stream's start.
    fn marks_within(&self, start: i64, end: Option<i64>) -> impl Iterator<Item = Moment> + '_ {
        self.marks
            .iter()
            .filter(move |mark| {
                let at = self.started + mark.at;
                at >= start && end.is_none_or(|end| at <= end)
            })
            .map(move |mark| Moment {
                at: self.started + mark.at - start,
                ..mark.clone()
            })
    }

    /// When the last thing kept happened, in seconds since 1970: for ending a show that
    /// was left open when the app or OBS went away.
    pub fn last_seen(&self) -> i64 {
        let from_start = [&self.marks, &self.clips, &self.catches, &self.scenes]
            .into_iter()
            .flatten()
            .map(|moment| self.started + moment.at);
        let vertical = self
            .vertical_started
            .into_iter()
            .flat_map(|start| self.vertical.iter().map(move |moment| start + moment.at));
        from_start
            .chain(vertical)
            .chain(self.main_started)
            .chain(self.main_ended)
            .chain(self.vertical_started)
            .chain(self.vertical_ended)
            .fold(self.started, i64::max)
    }

    /// The horizontal stream's chapters (plan 6.23): each scene change and each mark, in
    /// time order, timed from when that stream went live. Mic taps and other small things
    /// never make a chapter. None when the show had no horizontal stream.
    pub fn chapters(&self) -> Chapters {
        let Some(start) = self.main_start() else {
            return Chapters::default();
        };
        let shift = start - self.started;
        let end = self.main_ended.or(self.ended);
        let mut moments: Vec<Moment> = self
            .kept_scenes(false)
            .into_iter()
            .map(|scene| Moment {
                at: (scene.at - shift).max(0),
                ..scene
            })
            .collect();
        moments.extend(self.marks_within(start, end));
        chapters(&moments, end.map(|end| (end - start).max(0)))
    }

    /// The vertical stream's chapters: its scene changes and the marks made while it was
    /// live, timed from its start. None when the show had no vertical stream.
    pub fn vertical_chapters(&self) -> Chapters {
        let Some(start) = self.vertical_started else {
            return Chapters::default();
        };
        let end = self.vertical_ended.or(self.ended);
        let mut moments = self.kept_scenes(true);
        moments.extend(self.marks_within(start, end));
        chapters(&moments, end.map(|end| (end - start).max(0)))
    }

    /// Every scene change, each with its time from when OBS went live (plan 6.46): kept by
    /// itself, so nothing is lost when Mark was forgotten. Unlike chapters, none is left
    /// out for being short, but those left out by hand stay out. One line each:
    /// "08:12 Gameplay".
    pub fn scene_list(&self, vertical: bool) -> String {
        let shift = if vertical {
            0
        } else {
            self.main_start().map_or(0, |start| start - self.started)
        };
        let scenes = self.kept_scenes(vertical);
        scenes
            .iter()
            .map(|scene| format!("{} {}", clock((scene.at - shift).max(0)), scene.name))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// How many scene changes the chapters left out for being too quick: when none, the
    /// chapters already hold every scene change and the page shows one list, not two.
    pub fn left_out(&self, vertical: bool) -> usize {
        let scenes = self.kept_scenes(vertical);
        let found = if vertical {
            self.vertical_chapters()
        } else {
            self.chapters()
        };
        let mut names: Vec<&str> = found
            .lines
            .iter()
            .map(|line| line.split_once(' ').map_or("", |(_, name)| name))
            .collect();
        scenes
            .iter()
            .filter(
                |scene| match names.iter().position(|name| *name == scene.name.trim()) {
                    Some(at) => {
                        names.remove(at);
                        false
                    }
                    None => true,
                },
            )
            .count()
    }

    /// The horizontal stream scene by scene, in order, up to its end (or `now` while
    /// live).
    pub fn stretches(&self, now: i64) -> Vec<Stretch> {
        let end = self
            .main_ended
            .or(self.ended)
            .map_or_else(|| self.offset(now), |end| self.offset(end));
        // Each start timed from when this stream went live, as its chapters are
        let shift = self.main_start().map_or(0, |start| start - self.started);
        scene_stretches(&self.scenes, end, &self.left_out_scenes)
            .into_iter()
            .map(|stretch| Stretch {
                at: (stretch.at - shift).max(0),
                ..stretch
            })
            .collect()
    }

    /// The vertical stream scene by scene, the same way.
    pub fn vertical_stretches(&self, now: i64) -> Vec<Stretch> {
        let Some(start) = self.vertical_started else {
            return Vec::new();
        };
        let end = self.vertical_ended.or(self.ended).unwrap_or(now);
        scene_stretches(
            &self.vertical,
            (end - start).max(0),
            &self.left_out_vertical,
        )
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
            "mainStarted": self.main_started,
            "mainEnded": self.main_ended,
            "verticalStarted": self.vertical_started,
            "verticalEnded": self.vertical_ended,
            "vertical": list(&self.vertical),
            "leftOutScenes": self.left_out_scenes,
            "leftOutVertical": self.left_out_vertical,
        })
    }

    pub fn from_json(value: &Value) -> Option<Recap> {
        Some(Recap {
            started: seconds(&value["started"])?,
            ended: seconds(&value["ended"]),
            marks: moments(&value["marks"]),
            clips: moments(&value["clips"]),
            catches: moments(&value["catches"]),
            scenes: moments(&value["scenes"]),
            main_started: seconds(&value["mainStarted"]),
            main_ended: seconds(&value["mainEnded"]),
            vertical_started: seconds(&value["verticalStarted"]),
            vertical_ended: seconds(&value["verticalEnded"]),
            vertical: moments(&value["vertical"]),
            left_out_scenes: places(&value["leftOutScenes"]),
            left_out_vertical: places(&value["leftOutVertical"]),
        })
    }
}

/// Scenes in order, each until the next or `end` (seconds on the same clock), with
/// those left out of the chapters marked.
fn scene_stretches(scenes: &[Moment], end: i64, left_out: &[usize]) -> Vec<Stretch> {
    scenes
        .iter()
        .enumerate()
        .map(|(index, scene)| {
            let until = scenes.get(index + 1).map_or(end, |next| next.at);
            Stretch {
                scene: scene.name.clone(),
                seconds: (until.min(end) - scene.at).max(0),
                index,
                left_out: left_out.contains(&index),
                at: scene.at,
            }
        })
        .filter(|stretch| stretch.seconds > 0)
        .collect()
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
#[derive(Clone, Debug, Default, PartialEq)]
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

/// Every kept recap, newest first. Only the newest [`KEEP_STREAMS`] are kept, however
/// old: the rest are deleted.
pub fn load_all(folder: &std::path::Path) -> Vec<Recap> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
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
        if let Some(recap) = recap {
            kept.push(recap);
        }
    }
    kept.sort_by_key(|recap| std::cmp::Reverse(recap.started));
    for old in kept.drain(KEEP_STREAMS.min(kept.len())..) {
        let _ = std::fs::remove_file(file(folder, old.started));
    }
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
    // Each stream's scenes: a vertical one becomes a vertical scene key
    for (scenes, action, whose) in [
        (&recap.scenes, "scene", ""),
        (&recap.vertical, "vertical.scene", " on the vertical stream"),
    ] {
        let mut counted: Vec<(&str, usize)> = Vec::new();
        for (index, scene) in scenes.iter().enumerate() {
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
            if times >= 2 && !has(action, Some(name)) {
                found.push(Suggestion {
                    label: name.chars().take(crate::deck::MAX_LABEL).collect(),
                    action,
                    fields: vec![("name".into(), name.to_string())],
                    why: format!("You put {name} on air {times} times{whose}"),
                });
            }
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
