//! The sound board: the person's own sounds, played on stream from a phone, in the first
//! app's file format, so its sounds come over. The files stay on this PC: nothing is bundled, nothing is
//! uploaded, and a phone only ever sees a sound's id and name.
//!
//! Playing goes into OBS: one media source named after the app, put in the scene on air
//! the first time a sound plays there, heard by viewers and in the streamer's headphones.
//! Each sound's volume times the master is set on every play.

use std::path::{Path, PathBuf};

use deck_obs::protocol::status;
use deck_obs::{Client, RequestError};
use serde_json::{json, Value};

use crate::store::write_whole_file;

/// Whether this file holds a sound at all, from its first bytes: MP3, WAV, OGG, FLAC, M4A
/// or AAC, whatever its name says. A broken download says so when it's added, rather than
/// "Playing" with no sound (beta.10's hand test).
pub fn is_sound(path: &Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut head = [0u8; 10];
    let mut at = 0u64;
    // An MP3's tag (its name and picture) can be large: the sound starts after it
    if file.read_exact(&mut head).is_ok() && head.starts_with(b"ID3") {
        let size = head[6..10]
            .iter()
            .fold(0u64, |all, byte| all << 7 | u64::from(byte & 0x7F));
        at = 10 + size;
    }
    let mut data = Vec::new();
    if file.seek(SeekFrom::Start(at)).is_err()
        || file.take(128 * 1024).read_to_end(&mut data).is_err()
    {
        return false;
    }
    starts_a_sound(&data)
}

fn starts_a_sound(data: &[u8]) -> bool {
    let at = |from: usize, word: &[u8]| data.get(from..from + word.len()) == Some(word);
    if at(0, b"RIFF") && at(8, b"WAVE") {
        return data.windows(4).any(|w| w == b"data");
    }
    if at(0, b"OggS") || at(0, b"fLaC") || at(4, b"ftyp") || at(0, &[0x1A, 0x45, 0xDF, 0xA3]) {
        return true;
    }
    // MP3 has no name of its own: two frames in a row, each where the one before ends
    (0..data.len().saturating_sub(4)).any(|start| {
        mpeg_frame(&data[start..])
            .and_then(|length| data.get(start + length..))
            .is_some_and(|next| mpeg_frame(next).is_some() || next.is_empty())
    })
}

/// The length of the MP3 or AAC frame that starts here, if one does.
fn mpeg_frame(data: &[u8]) -> Option<usize> {
    let &[a, b, c, d, ..] = data else {
        return None;
    };
    if a != 0xFF || b & 0xE0 != 0xE0 {
        return None;
    }
    // AAC on its own (ADTS)
    if b & 0xF6 == 0xF0 {
        let length = (usize::from(d & 3) << 11)
            | (usize::from(*data.get(4)?) << 3)
            | (usize::from(*data.get(5)?) >> 5);
        return (length > 7).then_some(length);
    }
    let (version, layer) = (b >> 3 & 3, b >> 1 & 3);
    let (rate, sampling, padding) = (usize::from(c >> 4), c >> 2 & 3, usize::from(c >> 1 & 1));
    if version == 1 || layer == 0 || rate == 0 || rate == 15 || sampling == 3 {
        return None;
    }
    const ONE: [[usize; 15]; 3] = [
        [
            0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320,
        ], // layer 3
        [
            0, 32, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384,
        ], // layer 2
        [
            0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448,
        ], // layer 1
    ];
    const TWO: [[usize; 15]; 3] = [
        [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160],
        [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160],
        [
            0, 32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256,
        ],
    ];
    let first = version == 3;
    let kbps = if first { ONE } else { TWO }[usize::from(layer) - 1][rate];
    let hz = [44_100, 48_000, 32_000][usize::from(sampling)]
        >> match version {
            3 => 0,
            2 => 1,
            _ => 2,
        };
    Some(match layer {
        3 => (12_000 * kbps / hz + padding) * 4,
        1 if !first => 72_000 * kbps / hz + padding,
        _ => 144_000 * kbps / hz + padding,
    })
}

/// Kinds of sound file the board takes.
pub const KINDS: [&str; 5] = ["mp3", "wav", "ogg", "m4a", "flac"];
pub const MAX_BYTES: usize = 15 * 1024 * 1024;
pub const MAX_SOUNDS: usize = 60;
pub const MAX_NAME: usize = 30;
/// Volumes move in steps of 5 percent.
pub const STEP: i64 = 5;
const MONITOR_AND_OUTPUT: &str = "OBS_MONITORING_TYPE_MONITOR_AND_OUTPUT";
/// Test mode: the streamer hears it in their headphones, viewers don't.
const MONITOR_ONLY: &str = "OBS_MONITORING_TYPE_MONITOR_ONLY";
const RESTART: &str = "OBS_WEBSOCKET_MEDIA_INPUT_ACTION_RESTART";
const STOP: &str = "OBS_WEBSOCKET_MEDIA_INPUT_ACTION_STOP";

/// The one media source in OBS that plays the board's sounds.
pub fn source_name() -> String {
    format!("{} sounds", crate::APP_NAME)
}

/// The second one, for Play both: a sound tapped while another plays goes here.
pub fn second_source_name() -> String {
    format!("{} sounds 2", crate::APP_NAME)
}

/// The board's sources, first and second.
pub fn board_sources() -> [String; 2] {
    [source_name(), second_source_name()]
}

/// A group name: like a sound's name, at most 20 letters; empty is no group.
pub const MAX_GROUP: usize = 20;

/// Trim moves in steps of a tenth of a second, up to 10 minutes.
pub const TRIM_STEP_MS: u64 = 100;
pub const MAX_TRIM_MS: u64 = 600_000;

/// A second tap on the same sound this soon is a double tap: it plays once.
pub const SHORT_WAIT_MS: u64 = 600;

/// Fade in and out: half a second, in five steps.
pub const FADE_MS: u64 = 500;
pub const FADE_STEPS: u64 = 5;

/// Quieter music: OBS's desktop sound goes to this share of its volume while a board
/// sound plays, and back once none plays.
pub const DUCK_TO: f64 = 0.3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sound {
    pub id: String,
    pub name: String,
    /// The file's name inside the sounds folder.
    pub file: String,
    /// Percent, 0 to 100.
    pub volume: i64,
    /// Its group on the phone's Sounds page ("Memes", "Music"), or empty.
    pub group: String,
    /// Left off the phones' Sounds page; the PC still plays it.
    pub hidden: bool,
    /// Trim: where it starts, in ms from the file's start.
    pub start_ms: u64,
    /// Trim: where it stops, in ms from the file's start, or the end of the file.
    pub end_ms: Option<u64>,
    /// Fades in at the start and out at the end.
    pub fade: bool,
}

impl Sound {
    /// What a phone sees: never a file or a path.
    pub fn info(&self) -> Value {
        json!({"id": self.id, "name": self.name, "group": self.group})
    }

    /// How long it plays when trimmed at the end, in ms; None plays to the end.
    pub fn plays_for_ms(&self) -> Option<u64> {
        self.end_ms.map(|end| end.saturating_sub(self.start_ms))
    }
}

/// A group as kept: like a name, at most 20 letters.
pub fn clean_group(text: &str) -> String {
    clean_name(text).chars().take(MAX_GROUP).collect()
}

/// A trim point on a step of 0.1 s, at most 10 minutes.
pub fn clean_trim(ms: u64) -> u64 {
    (ms / TRIM_STEP_MS * TRIM_STEP_MS).min(MAX_TRIM_MS)
}

/// A name as shown: one line, spaces tidied, at most 30 letters.
pub fn clean_name(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_NAME)
        .collect::<String>()
        .trim_end()
        .to_string()
}

/// A file's own name as a sound's: one too long to keep ends in dots, at a word where it
/// can, so it doesn't read as a name that broke off.
pub fn short_name(text: &str) -> String {
    let name = clean_name(text);
    let whole = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if whole.chars().count() <= MAX_NAME {
        return name;
    }
    let kept: String = name.chars().take(MAX_NAME - 1).collect();
    let kept = match kept.rfind([' ', '-', '_']) {
        Some(at) if kept[..at].chars().count() >= MAX_NAME / 2 => &kept[..at],
        _ => kept.as_str(),
    };
    format!("{}…", kept.trim_end_matches([' ', '-', '_']))
}

/// A volume in percent, 0 to 100, on a step of 5.
pub fn clean_volume(value: f64) -> Option<i64> {
    if !value.is_finite() {
        return None;
    }
    let stepped = (value / STEP as f64).round() as i64 * STEP;
    Some(stepped.clamp(0, 100))
}

/// Where removed sounds' files wait while Undo can still put them back.
const TAKEN: &str = "removed";

pub struct Library {
    folder: PathBuf,
    pub sounds: Vec<Sound>,
    /// Every sound's volume is scaled by this, in percent.
    pub master: i64,
    /// Play both: a sound tapped while another plays joins it. Off: it stops the first.
    pub both: bool,
    /// The PC's Sounds page as big pads (true) or a list.
    pub pads: bool,
    /// Quieter music: OBS's desktop sound goes down while a board sound plays.
    pub duck: bool,
}

impl Library {
    /// The library in `folder` (sounds.json and the files beside it). A missing or
    /// broken list is an empty board, and the broken list is moved aside (never written
    /// over, so its names and groups can be got back); a sound whose file is gone is left out.
    pub fn open(folder: &Path) -> Library {
        let mut library = Library {
            folder: folder.to_path_buf(),
            sounds: Vec::new(),
            master: 100,
            both: false,
            pads: false,
            duck: false,
        };
        library.clear_taken();
        let Ok(text) = std::fs::read_to_string(folder.join("sounds.json")) else {
            return library;
        };
        let Ok(data) = serde_json::from_str::<Value>(&text) else {
            let list = folder.join("sounds.json");
            let aside =
                crate::store::free_name(&list, &format!("broken-{}", crate::store::timestamp()));
            let _ = std::fs::rename(&list, aside);
            return library;
        };
        library.master = data["master"]
            .as_f64()
            .and_then(clean_volume)
            .unwrap_or(100);
        library.both = data["both"].as_bool() == Some(true);
        library.pads = data["pads"].as_bool() == Some(true);
        library.duck = data["duck"].as_bool() == Some(true);
        for raw in data["sounds"].as_array().into_iter().flatten() {
            let (Some(id), Some(name), Some(file)) = (
                raw["id"].as_str(),
                raw["name"].as_str(),
                raw["file"].as_str(),
            ) else {
                continue;
            };
            // Only a plain file name: never a path out of the folder
            let file = Path::new(file)
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default();
            let sound = Sound {
                id: id.to_string(),
                name: clean_name(name),
                file,
                volume: raw["volume"].as_i64().unwrap_or(100).clamp(0, 100),
                group: clean_group(raw["group"].as_str().unwrap_or_default()),
                hidden: raw["hidden"].as_bool() == Some(true),
                start_ms: clean_trim(raw["startMs"].as_u64().unwrap_or(0)),
                end_ms: raw["endMs"].as_u64().map(clean_trim),
                fade: raw["fade"].as_bool() == Some(true),
            };
            if !sound.file.is_empty() && library.path(&sound).is_file() {
                library.sounds.push(sound);
            }
        }
        library
    }

    pub fn path(&self, sound: &Sound) -> PathBuf {
        self.folder.join(&sound.file)
    }

    pub fn get(&self, id: &str) -> Option<&Sound> {
        self.sounds.iter().find(|s| s.id == id)
    }

    /// The sound already here with the very same file, if one is.
    pub fn same_as(&self, data: &[u8]) -> Option<&Sound> {
        self.sounds.iter().find(|sound| {
            let path = self.path(sound);
            std::fs::metadata(&path).is_ok_and(|file| file.len() == data.len() as u64)
                && std::fs::read(&path).is_ok_and(|kept| kept == data)
        })
    }

    fn save(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.folder)?;
        let sounds: Vec<Value> = self
            .sounds
            .iter()
            .map(|s| {
                let mut row =
                    json!({"id": s.id, "name": s.name, "file": s.file, "volume": s.volume});
                // Only what differs from the first choices, so the current app still reads it
                if !s.group.is_empty() {
                    row["group"] = json!(s.group);
                }
                if s.hidden {
                    row["hidden"] = json!(true);
                }
                if s.start_ms > 0 {
                    row["startMs"] = json!(s.start_ms);
                }
                if let Some(end) = s.end_ms {
                    row["endMs"] = json!(end);
                }
                if s.fade {
                    row["fade"] = json!(true);
                }
                row
            })
            .collect();
        let mut body = json!({"version": 1, "master": self.master, "sounds": sounds});
        if self.both {
            body["both"] = json!(true);
        }
        if self.pads {
            body["pads"] = json!(true);
        }
        if self.duck {
            body["duck"] = json!(true);
        }
        let text = serde_json::to_string_pretty(&body).unwrap_or_default() + "\n";
        write_whole_file(&self.folder.join("sounds.json"), text.as_bytes())
    }

    /// Add a sound from the person's own file. The words are for the screen.
    pub fn add(&mut self, name: &str, original: &str, data: &[u8]) -> Result<Sound, String> {
        let kind = Path::new(original)
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !KINDS.contains(&kind.as_str()) {
            // By name (final design): which file, then what works
            let named = Path::new(original)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            return Err(if named.is_empty() {
                "Sounds can be MP3, WAV, OGG, M4A or FLAC files".into()
            } else {
                format!("Can't play {named}: sounds can be MP3, WAV, OGG, M4A or FLAC files")
            });
        }
        if data.is_empty() || data.len() > MAX_BYTES {
            return Err("A sound can be 15 MB at most".into());
        }
        if self.sounds.len() >= MAX_SOUNDS {
            return Err(format!(
                "The board holds {MAX_SOUNDS} sounds. Remove one first."
            ));
        }
        let mut bytes = [0u8; 6];
        getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
        let id: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        let name = match clean_name(name) {
            n if n.is_empty() => short_name(
                Path::new(original)
                    .file_stem()
                    .map(|s| s.to_string_lossy())
                    .unwrap_or_default()
                    .as_ref(),
            ),
            n => n,
        };
        let sound = Sound {
            id: id.clone(),
            name,
            file: format!("{id}.{kind}"),
            volume: 100,
            group: String::new(),
            hidden: false,
            start_ms: 0,
            end_ms: None,
            fade: false,
        };
        std::fs::create_dir_all(&self.folder).map_err(|e| e.to_string())?;
        write_whole_file(&self.path(&sound), data).map_err(|e| e.to_string())?;
        self.sounds.push(sound.clone());
        self.save().map_err(|e| e.to_string())?;
        Ok(sound)
    }

    pub fn rename(&mut self, id: &str, name: &str) -> Result<(), String> {
        let name = clean_name(name);
        if name.is_empty() {
            return Err("A sound needs a name".into());
        }
        let sound = self
            .sounds
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or("That sound is gone")?;
        sound.name = name;
        self.save().map_err(|e| e.to_string())
    }

    pub fn set_volume(&mut self, id: &str, volume: f64) -> Result<(), String> {
        let volume = clean_volume(volume).ok_or("That isn't a volume")?;
        let sound = self
            .sounds
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or("That sound is gone")?;
        sound.volume = volume;
        self.save().map_err(|e| e.to_string())
    }

    fn sound_mut(&mut self, id: &str) -> Result<&mut Sound, String> {
        self.sounds
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or_else(|| "That sound is gone".to_string())
    }

    /// Put a sound in a group; empty takes it out.
    pub fn set_group(&mut self, id: &str, group: &str) -> Result<(), String> {
        self.sound_mut(id)?.group = clean_group(group);
        self.save().map_err(|e| e.to_string())
    }

    /// Show a sound on the phones' Sounds page, or leave it off.
    pub fn set_hidden(&mut self, id: &str, hidden: bool) -> Result<(), String> {
        self.sound_mut(id)?.hidden = hidden;
        self.save().map_err(|e| e.to_string())
    }

    /// Trim a sound: where it starts and where it stops (None: the end of the file). The
    /// end always comes after the start.
    pub fn set_trim(&mut self, id: &str, start_ms: u64, end_ms: Option<u64>) -> Result<(), String> {
        let start = clean_trim(start_ms);
        let end = end_ms.map(clean_trim);
        if end.is_some_and(|end| end <= start) {
            return Err("The end has to come after the start".into());
        }
        let sound = self.sound_mut(id)?;
        sound.start_ms = start;
        sound.end_ms = end;
        self.save().map_err(|e| e.to_string())
    }

    /// Fade a sound in and out, or not.
    pub fn set_fade(&mut self, id: &str, fade: bool) -> Result<(), String> {
        self.sound_mut(id)?.fade = fade;
        self.save().map_err(|e| e.to_string())
    }

    /// Quieter music while a sound plays, or not.
    pub fn set_duck(&mut self, duck: bool) -> Result<(), String> {
        self.duck = duck;
        self.save().map_err(|e| e.to_string())
    }

    /// Play both, or stop the first.
    pub fn set_both(&mut self, both: bool) -> Result<(), String> {
        self.both = both;
        self.save().map_err(|e| e.to_string())
    }

    /// The PC's page as pads or a list.
    pub fn set_pads(&mut self, pads: bool) -> Result<(), String> {
        self.pads = pads;
        self.save().map_err(|e| e.to_string())
    }

    /// The groups in use, in the order their first sound comes.
    pub fn groups(&self) -> Vec<String> {
        let mut groups: Vec<String> = Vec::new();
        for sound in &self.sounds {
            if !sound.group.is_empty() && !groups.contains(&sound.group) {
                groups.push(sound.group.clone());
            }
        }
        groups
    }

    pub fn set_master(&mut self, volume: f64) -> Result<(), String> {
        self.master = clean_volume(volume).ok_or("That isn't a volume")?;
        self.save().map_err(|e| e.to_string())
    }

    /// Move a sound to a new place in the list (plan 7.1): the pads, the list and the
    /// phones' Sounds tab all follow this order.
    pub fn move_to(&mut self, id: &str, to: usize) -> Result<(), String> {
        let from = self
            .sounds
            .iter()
            .position(|s| s.id == id)
            .ok_or("That sound is gone")?;
        if crate::order::move_to(&mut self.sounds, from, to) {
            self.save().map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> Result<(), String> {
        let at = self
            .sounds
            .iter()
            .position(|s| s.id == id)
            .ok_or("That sound is gone")?;
        let sound = self.sounds.remove(at);
        let _ = std::fs::remove_file(self.path(&sound));
        self.save().map_err(|e| e.to_string())
    }

    /// Take these sounds off the board, for a moment that can be undone: each with its
    /// place, its file kept aside until [`Library::clear_taken`].
    pub fn take(&mut self, ids: &[String]) -> Result<Vec<(usize, Sound)>, String> {
        self.clear_taken();
        let mut taken = Vec::new();
        for (at, sound) in self.sounds.iter().enumerate() {
            if ids.contains(&sound.id) {
                taken.push((at, sound.clone()));
            }
        }
        if taken.is_empty() {
            return Err("That sound is gone".into());
        }
        let aside = self.folder.join(TAKEN);
        std::fs::create_dir_all(&aside).map_err(|e| e.to_string())?;
        for (_, sound) in &taken {
            // OBS may still hold the file: then a copy goes aside
            let (from, to) = (self.path(sound), aside.join(&sound.file));
            std::fs::rename(&from, &to)
                .or_else(|_| std::fs::copy(&from, &to).map(|_| ()))
                .map_err(|e| e.to_string())?;
        }
        self.sounds.retain(|sound| !ids.contains(&sound.id));
        self.save().map_err(|e| e.to_string())?;
        Ok(taken)
    }

    /// Undo of [`Library::take`]: the sounds back in their places, with their files, so
    /// the keys that play them work again.
    pub fn put_back(&mut self, taken: Vec<(usize, Sound)>) -> Result<(), String> {
        let aside = self.folder.join(TAKEN);
        for (at, sound) in taken {
            if std::fs::rename(aside.join(&sound.file), self.path(&sound)).is_err() {
                return Err(format!(
                    "{} can't be put back: its file is gone",
                    sound.name
                ));
            }
            let at = at.min(self.sounds.len());
            self.sounds.insert(at, sound);
        }
        self.save().map_err(|e| e.to_string())
    }

    /// Nothing left to undo: the files taken off the board go for good.
    pub fn clear_taken(&self) {
        let _ = std::fs::remove_dir_all(self.folder.join(TAKEN));
    }

    /// How loud OBS plays it: its volume times the master, 0 to 1.
    pub fn loudness(&self, sound: &Sound) -> f64 {
        (sound.volume as f64 / 100.0) * (self.master as f64 / 100.0)
    }

    /// What phones see: the sounds shown on phones, their ids, names and groups, in order.
    pub fn info(&self) -> Value {
        json!(self
            .sounds
            .iter()
            .filter(|s| !s.hidden)
            .map(Sound::info)
            .collect::<Vec<_>>())
    }
}

/// Play `path` into OBS at `loudness` (0 to 1), in the scene on air. With `only_me`
/// (Test mode) it goes to the streamer's headphones only, never to the stream.
pub async fn play_in_obs(
    obs: &Client,
    path: &Path,
    loudness: f64,
    only_me: bool,
    source: &str,
    start_ms: u64,
) -> Result<(), String> {
    let fail = |e: deck_obs::RequestError| format!("OBS didn't play it: {e}");
    let current = obs
        .call("GetCurrentProgramScene", json!({}))
        .await
        .map_err(fail)?;
    let scene = current["currentProgramSceneName"]
        .as_str()
        .or(current["sceneName"].as_str())
        .unwrap_or_default()
        .to_string();
    let inputs = obs.call("GetInputList", json!({})).await.map_err(fail)?;
    let exists = inputs["inputs"]
        .as_array()
        .is_some_and(|all| all.iter().any(|i| i["inputName"] == source));
    let settings = json!({
        "local_file": path.to_string_lossy(),
        "is_local_file": true,
        "looping": false,
        "restart_on_activate": false,
        "close_when_inactive": false,
    });
    if !exists {
        obs.call(
            "CreateInput",
            json!({"sceneName": scene, "inputName": source, "inputKind": "ffmpeg_source",
                   "inputSettings": settings, "sceneItemEnabled": true}),
        )
        .await
        .map_err(fail)?;
    } else {
        let here = obs
            .call(
                "GetSceneItemId",
                json!({"sceneName": scene, "sourceName": source}),
            )
            .await;
        if here.is_err() {
            obs.call(
                "CreateSceneItem",
                json!({"sceneName": scene, "sourceName": source, "sceneItemEnabled": true}),
            )
            .await
            .map_err(fail)?;
        }
        obs.call(
            "SetInputSettings",
            json!({"inputName": source, "inputSettings": settings}),
        )
        .await
        .map_err(fail)?;
    }
    // Set on every play, so Test mode turning off puts viewers back at once:
    // viewers hear it and so does the streamer, or in Test mode the streamer only
    let monitor = if only_me {
        MONITOR_ONLY
    } else {
        MONITOR_AND_OUTPUT
    };
    obs.call(
        "SetInputAudioMonitorType",
        json!({"inputName": source, "monitorType": monitor}),
    )
    .await
    .map_err(fail)?;
    obs.call(
        "SetInputVolume",
        json!({"inputName": source, "inputVolumeMul": loudness.max(0.0)}),
    )
    .await
    .map_err(fail)?;
    obs.call(
        "TriggerMediaInputAction",
        json!({"inputName": source, "mediaAction": RESTART}),
    )
    .await
    .map_err(fail)?;
    // Trimmed at the start: jump past it
    if start_ms > 0 {
        obs.call(
            "SetMediaInputCursor",
            json!({"inputName": source, "mediaCursor": start_ms}),
        )
        .await
        .map_err(fail)?;
    }
    Ok(())
}

/// Set a source's volume (a multiplier, 0 to 1).
pub async fn set_volume(obs: &Client, source: &str, mul: f64) -> Result<(), String> {
    obs.call(
        "SetInputVolume",
        json!({"inputName": source, "inputVolumeMul": mul.max(0.0)}),
    )
    .await
    .map(|_| ())
    .map_err(|e| format!("OBS didn't change the volume: {e}"))
}

/// A source's volume as OBS says (a multiplier), if OBS has it.
pub async fn volume_of(obs: &Client, source: &str) -> Option<f64> {
    obs.call("GetInputVolume", json!({"inputName": source}))
        .await
        .ok()?["inputVolumeMul"]
        .as_f64()
}

/// How long the file on a source is, in ms, as OBS says once it plays.
pub async fn length_of(obs: &Client, source: &str) -> Option<u64> {
    obs.call("GetMediaInputStatus", json!({"inputName": source}))
        .await
        .ok()?["mediaDuration"]
        .as_u64()
}

/// Stop one of the board's sources.
pub async fn stop_source(obs: &Client, source: &str) -> Result<(), String> {
    obs.call(
        "TriggerMediaInputAction",
        json!({"inputName": source, "mediaAction": STOP}),
    )
    .await
    .map(|_| ())
    .or_else(|error| match error {
        // Never made, as no sound was played yet: nothing to stop
        RequestError::Refused { code, .. } if code == status::RESOURCE_NOT_FOUND => Ok(()),
        error => Err(format!("OBS didn't stop it: {error}")),
    })
}

/// Stop whatever the board is playing, on both sources.
pub async fn stop_in_obs(obs: &Client) -> Result<(), String> {
    let first = stop_source(obs, &source_name()).await;
    let _ = stop_source(obs, &second_source_name()).await;
    first
}

/// Where sounds play (final design): "stream" (into OBS, so viewers hear them), "mic" (into
/// OBS and on through a virtual cable to calls and Discord) or "here" (this PC's speakers).
pub fn sounds_where(settings: &crate::deck::Settings) -> &'static str {
    if settings.sounds_on_laptop {
        "here"
    } else if settings.sounds_into_mic {
        "mic"
    } else {
        "stream"
    }
}

/// A free virtual cable among Windows' sound outputs, as OBS lists them: VB-Audio's CABLE,
/// or VoiceMeeter's input. Its name as listed, or None.
pub fn virtual_cable(outputs: &[String]) -> Option<String> {
    outputs
        .iter()
        .find(|name| {
            let name = name.to_lowercase();
            name.contains("cable input")
                || name.contains("vb-audio")
                || name.contains("voicemeeter input")
        })
        .cloned()
}
