//! The sound board: the person's own sounds, played on stream from a phone, as the current
//! app does it (`project_control/core/sounds.py`), in the same file format, so the current
//! app's sounds can come over. The files stay on this PC: nothing is bundled, nothing is
//! uploaded, and a phone only ever sees a sound's id and name.
//!
//! Playing goes into OBS: one media source named after the app, put in the scene on air
//! the first time a sound plays there, heard by viewers and in the streamer's headphones.
//! Each sound's volume times the master is set on every play.

use std::path::{Path, PathBuf};

use deck_obs::Client;
use serde_json::{json, Value};

use crate::store::write_whole_file;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sound {
    pub id: String,
    pub name: String,
    /// The file's name inside the sounds folder.
    pub file: String,
    /// Percent, 0 to 100.
    pub volume: i64,
}

impl Sound {
    /// What a phone sees: never a file or a path.
    pub fn info(&self) -> Value {
        json!({"id": self.id, "name": self.name})
    }
}

/// A name as shown: one line, spaces tidied, at most 30 letters.
pub fn clean_name(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_NAME)
        .collect()
}

/// A volume in percent, 0 to 100, on a step of 5.
pub fn clean_volume(value: f64) -> Option<i64> {
    if !value.is_finite() {
        return None;
    }
    let stepped = (value / STEP as f64).round() as i64 * STEP;
    Some(stepped.clamp(0, 100))
}

pub struct Library {
    folder: PathBuf,
    pub sounds: Vec<Sound>,
    /// Every sound's volume is scaled by this, in percent.
    pub master: i64,
}

impl Library {
    /// The library in `folder` (sounds.json and the files beside it). A missing or
    /// broken list is an empty board; a sound whose file is gone is left out.
    pub fn open(folder: &Path) -> Library {
        let mut library = Library {
            folder: folder.to_path_buf(),
            sounds: Vec::new(),
            master: 100,
        };
        let Ok(text) = std::fs::read_to_string(folder.join("sounds.json")) else {
            return library;
        };
        let Ok(data) = serde_json::from_str::<Value>(&text) else {
            return library;
        };
        library.master = data["master"]
            .as_f64()
            .and_then(clean_volume)
            .unwrap_or(100);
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

    fn save(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.folder)?;
        let sounds: Vec<Value> = self
            .sounds
            .iter()
            .map(|s| json!({"id": s.id, "name": s.name, "file": s.file, "volume": s.volume}))
            .collect();
        let body = json!({"version": 1, "master": self.master, "sounds": sounds});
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
            return Err("Sounds can be MP3, WAV, OGG, M4A or FLAC files".into());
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
            n if n.is_empty() => clean_name(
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

    pub fn set_master(&mut self, volume: f64) -> Result<(), String> {
        self.master = clean_volume(volume).ok_or("That isn't a volume")?;
        self.save().map_err(|e| e.to_string())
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

    /// How loud OBS plays it: its volume times the master, 0 to 1.
    pub fn loudness(&self, sound: &Sound) -> f64 {
        (sound.volume as f64 / 100.0) * (self.master as f64 / 100.0)
    }

    /// What phones see: the sounds' ids and names, in order.
    pub fn info(&self) -> Value {
        json!(self.sounds.iter().map(Sound::info).collect::<Vec<_>>())
    }
}

/// Bring the current app's board over once: its list and its files are copied into
/// `to`, never moved or changed. Nothing happens if `to` already has a board. Gives how
/// many sounds came over.
pub fn bring_over(from: &Path, to: &Path) -> usize {
    if to.join("sounds.json").exists() {
        return 0;
    }
    let current = Library::open(from);
    if current.sounds.is_empty() {
        return 0;
    }
    if std::fs::create_dir_all(to).is_err() {
        return 0;
    }
    let mut copied = Library {
        folder: to.to_path_buf(),
        sounds: Vec::new(),
        master: current.master,
    };
    for sound in &current.sounds {
        if std::fs::copy(current.path(sound), to.join(&sound.file)).is_ok() {
            copied.sounds.push(sound.clone());
        }
    }
    if copied.save().is_err() {
        return 0;
    }
    copied.sounds.len()
}

/// Play `path` into OBS at `loudness` (0 to 1), in the scene on air. With `only_me`
/// (Test mode) it goes to the streamer's headphones only, never to the stream.
pub async fn play_in_obs(
    obs: &Client,
    path: &Path,
    loudness: f64,
    only_me: bool,
) -> Result<(), String> {
    let fail = |e: deck_obs::RequestError| format!("OBS didn't play it: {e}");
    let source = source_name();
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
        .is_some_and(|all| all.iter().any(|i| i["inputName"] == source.as_str()));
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
    Ok(())
}

/// Stop whatever the board is playing.
pub async fn stop_in_obs(obs: &Client) -> Result<(), String> {
    obs.call(
        "TriggerMediaInputAction",
        json!({"inputName": source_name(), "mediaAction": STOP}),
    )
    .await
    .map(|_| ())
    .map_err(|e| format!("OBS didn't stop it: {e}"))
}
