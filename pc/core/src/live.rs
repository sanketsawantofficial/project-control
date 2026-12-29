//! What is true in OBS right now, and Mic Guard watching the mic.
//!
//! Everything here comes from OBS's own answers and events, never from what we asked
//! for ("never guess"). [`Live::start`] asks OBS for everything once; then the app hands
//! it each OBS event ([`Live::handle`]) and gets back what changed, so the phones are
//! told only when something really did. No task of its own: the tests feed it events
//! one by one, and so does the app.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use deck_obs::{Client, Event, RequestError};
use serde_json::{json, Value};

use crate::deck;
use crate::levels::{fader_percent, volume_db};
use crate::micguard::{highest_peak_db, input_peak_db, MicGuard, TalkDetector, TooLoud};

/// Seconds, from a clock that only goes forward.
pub type Clock = Arc<dyn Fn() -> f64 + Send + Sync>;
/// Seconds since 1970, for "live since".
pub type Wall = Arc<dyn Fn() -> f64 + Send + Sync>;

/// Below this the mic is giving nothing at all.
pub const SILENT_DB: f64 = -60.0;
pub const TALKING_WHILE_MUTED: &str = "You're talking, but your mic is muted";
pub const TOO_LOUD: &str =
    "Your mic is too loud and may crackle. Turn it down on the mic or in Windows.";
/// Once a too-loud warning has gone, the next one waits this long: a warning at every
/// shout would only be in the way.
const LOUD_AGAIN_SECONDS: f64 = 300.0;
/// The Aitum Vertical plugin's name in obs-websocket.
pub const VERTICAL_VENDOR: &str = "aitum-vertical-canvas";

const STARTED: &str = "OBS_WEBSOCKET_OUTPUT_STARTED";
const STOPPED: &str = "OBS_WEBSOCKET_OUTPUT_STOPPED";

/// What a stream output's state means for the phone.
fn stream_word(state: &str) -> Option<&'static str> {
    Some(match state {
        "OBS_WEBSOCKET_OUTPUT_STARTING" => "starting",
        STARTED | "OBS_WEBSOCKET_OUTPUT_RECONNECTED" => "live",
        "OBS_WEBSOCKET_OUTPUT_RECONNECTING" => "reconnecting",
        "OBS_WEBSOCKET_OUTPUT_STOPPING" => "stopping",
        STOPPED => "off",
        _ => return None,
    })
}

/// The vertical canvas, as the Aitum Vertical plugin reports it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vertical {
    pub scenes: Vec<String>,
    pub scene: String,
    pub streaming: bool,
    pub live_since: Option<i64>,
    pub recording: bool,
    /// The plugin's replay buffer.
    pub backtrack: bool,
}

/// One of the phone's Levels sliders: the mic or desktop audio, as OBS confirmed it.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub which: &'static str,
    pub name: String,
    pub muted: bool,
    /// 0 to 100, where OBS's own fader sits.
    pub volume: u8,
}

/// OBS's state, as OBS confirmed it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveState {
    pub scene: String,
    /// The scene that was on air before this one, for Back to the last scene. Empty until
    /// OBS has switched once.
    pub scene_before: String,
    /// Every scene, top to bottom as OBS shows them.
    pub scenes: Vec<String>,
    /// "off", "starting", "live", "reconnecting" or "stopping".
    pub stream: &'static str,
    pub live_since: Option<i64>,
    pub recording: bool,
    /// The recording is on hold (its Pause key's light).
    pub record_paused: bool,
    /// `None`: OBS has no replay buffer set up.
    pub replay: Option<bool>,
    pub mic: Option<String>,
    pub mic_muted: bool,
    /// Desktop Audio, for the phone's Levels.
    pub desktop: Option<String>,
    pub desktop_muted: bool,
    /// The mic's and desktop's volumes, 0 to 100 as OBS's fader.
    pub volumes: BTreeMap<String, u8>,
    /// Of the sounds slider keys follow, the ones OBS says are muted (plan 6.50).
    pub muted_sources: std::collections::BTreeSet<String>,
    /// `None` when OBS hasn't the vertical canvas plugin.
    pub vertical: Option<Vertical>,
    /// The sound board's own source in OBS is playing: OBS said it started, and hasn't
    /// said it ended or stopped. Either of its two sources (Play both).
    pub board_playing: bool,
    /// Each of the board's two sources, first and second, playing as OBS says.
    pub board_sources: [bool; 2],
    /// Studio Mode's preview scene: `None` while Studio Mode is off, `Some("")` while
    /// it's on but OBS hasn't named the preview yet (never guessed).
    pub preview: Option<String>,
    /// The transition OBS uses to put a scene on air, and every one OBS has.
    pub transition: String,
    /// The transition's length in milliseconds, as OBS says; None until it says.
    pub transition_ms: Option<u64>,
    pub transitions: Vec<String>,
}

impl LiveState {
    /// OBS's own stream is live.
    pub fn live(&self) -> bool {
        self.stream == "live"
    }

    /// Any stream is live (plan 6.68): OBS's own or the vertical canvas's. On air, the
    /// recap, marks, Mic Guard's silent mic and decks that come up while live follow it.
    pub fn live_any(&self) -> bool {
        self.live() || self.vertical.as_ref().is_some_and(|v| v.streaming)
    }

    /// Since when any stream has been live: the first one that started.
    pub fn live_any_since(&self) -> Option<i64> {
        let own = self.live_since.filter(|_| self.live());
        let vertical = self
            .vertical
            .as_ref()
            .filter(|v| v.streaming)
            .and_then(|v| v.live_since);
        match (own, vertical) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// The phone's Levels: the mic and desktop audio, each as OBS confirmed it.
    pub fn levels(&self) -> Vec<Level> {
        let rows = [
            ("mic", &self.mic, self.mic_muted),
            ("desktop", &self.desktop, self.desktop_muted),
        ];
        rows.into_iter()
            .filter_map(|(which, name, muted)| {
                let name = name.as_ref()?;
                let volume = *self.volumes.get(name)?;
                Some(Level {
                    which,
                    name: name.clone(),
                    muted,
                    volume,
                })
            })
            .collect()
    }

    /// The state as the phone gets it.
    pub fn to_json(&self) -> Value {
        let mic = match (&self.mic, self.mic_muted) {
            (None, _) => "none",
            (Some(_), true) => "muted",
            (Some(_), false) => "on",
        };
        let levels: Vec<Value> = self
            .levels()
            .into_iter()
            .map(|level| {
                json!({"which": level.which, "name": level.name, "muted": level.muted, "volume": level.volume})
            })
            .collect();
        let vertical = self.vertical.as_ref().map(|v| {
            json!({
                "scene": v.scene,
                "live": v.streaming,
                "liveSince": if v.streaming { json!(v.live_since) } else { Value::Null },
                "recording": v.recording,
                "backtrack": v.backtrack,
            })
        });
        json!({
            "obs": "connected",
            "scene": self.scene,
            "live": self.live(),
            "stream": self.stream,
            "liveSince": self.live_since,
            // Any stream, OBS's own or the vertical one (plan 6.68); `live` stays OBS's own
            // stream, so older phones keep working
            "liveAny": self.live_any(),
            "liveAnySince": self.live_any_since(),
            "recording": self.recording,
            "recordPaused": self.recording && self.record_paused,
            "replay": self.replay,
            "mic": mic,
            "micName": self.mic.clone().unwrap_or_default(),
            "levels": levels,
            "vertical": vertical,
            // Studio Mode's preview scene, only once OBS has named it (the tally's Ready)
            "preview": self.preview.as_deref().filter(|scene| !scene.is_empty()),
            // Studio Mode (the phone's Preview first) on or off, as OBS says
            "studio": self.preview.is_some(),
            // Every scene, in OBS's order: the Preview page puts one in Preview
            "scenes": self.scenes,
            // OBS's transition to on air, and the ones to pick from
            "transition": self.transition,
            "transitions": self.transitions,
        })
    }
}

/// An alert Mic Guard raised or cleared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Alert {
    Raised { kind: &'static str, text: String },
    Cleared { kind: &'static str },
}

/// What one event changed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Changes {
    /// The state the phones see is different now.
    pub state: bool,
    pub alerts: Vec<Alert>,
    /// The vertical canvas said it saved a clip.
    pub clip_saved: bool,
    /// OBS saved its replay buffer to this file.
    pub replay_saved: Option<String>,
}

/// OBS's kinds of source that are a microphone, on Windows, macOS and Linux.
pub const MIC_KINDS: [&str; 5] = [
    "wasapi_input_capture",
    "asio_input_capture",
    "coreaudio_input_capture",
    "pulse_input_capture",
    "alsa_input_capture",
];
/// OBS's kinds of source that are the computer's own sound.
pub const DESKTOP_KINDS: [&str; 3] = [
    "wasapi_output_capture",
    "coreaudio_output_capture",
    "pulse_output_capture",
];

/// The names of the sources of these kinds, from OBS's GetInputList, in its order.
pub fn inputs_of(listed: &Value, kinds: &[&str]) -> Vec<String> {
    let all = listed["inputs"].as_array().into_iter().flatten();
    all.filter(|input| {
        let kind = input["unversionedInputKind"].as_str();
        kind.is_some_and(|kind| kinds.contains(&kind))
    })
    .filter_map(|input| text(input, "inputName"))
    .collect()
}

/// Confirmed OBS state plus Mic Guard, for one OBS connection.
pub struct Live {
    state: LiveState,
    settings: deck::MicGuard,
    guard: MicGuard,
    /// Alerts showing now: kind and words.
    alerts: BTreeMap<&'static str, String>,
    last_sound: f64,
    /// The mic is a source in the scenes, not one of OBS's audio settings: a scene
    /// without it is quiet on purpose.
    mic_in_scenes: bool,
    /// No silent-mic alert before this time (Mic Guard paused).
    silent_paused_until: f64,
    too_loud: TooLoud,
    /// No too-loud alert before this time (paused, or it warned a moment ago).
    loud_paused_until: f64,
    /// The mic's latest level from OBS's meters, in dB: a number only, nothing kept.
    level: Option<f64>,
    listening: Option<Vec<f64>>,
    clock: Clock,
    wall: Wall,
}

impl Live {
    /// Ask OBS what is on now. Then hand every event to [`Live::handle`].
    pub async fn start(
        obs: &Client,
        settings: deck::MicGuard,
        clock: Clock,
        wall: Wall,
    ) -> Result<Live, RequestError> {
        let window = settings.talk_seconds;
        let detector = TalkDetector::with(settings.threshold_db, window, window / 2.0);
        let mut live = Live {
            state: LiveState {
                stream: "off",
                ..LiveState::default()
            },
            guard: MicGuard::new(detector, false),
            alerts: BTreeMap::new(),
            last_sound: clock(),
            mic_in_scenes: false,
            silent_paused_until: 0.0,
            too_loud: TooLoud::default(),
            loud_paused_until: 0.0,
            level: None,
            listening: None,
            settings,
            clock,
            wall,
        };
        live.sync(obs).await?;
        Ok(live)
    }

    async fn sync(&mut self, obs: &Client) -> Result<(), RequestError> {
        let scene = obs.call("GetCurrentProgramScene", Value::Null).await?;
        self.state.scene = text(&scene, "currentProgramSceneName")
            .or_else(|| text(&scene, "sceneName"))
            .unwrap_or_default();
        let listed = obs.call("GetSceneList", Value::Null).await?;
        self.state.scenes = scene_names(&listed["scenes"]);
        let stream = obs.call("GetStreamStatus", Value::Null).await?;
        if stream["outputActive"].as_bool() == Some(true) {
            self.state.stream = "live";
            let duration = stream["outputDuration"].as_f64().unwrap_or(0.0) / 1000.0;
            self.state.live_since = Some(((self.wall)() - duration) as i64);
        }
        let record = obs.call("GetRecordStatus", Value::Null).await?;
        self.state.recording = record["outputActive"].as_bool() == Some(true);
        self.state.record_paused = record["outputPaused"].as_bool() == Some(true);
        self.state.replay = match obs.call("GetReplayBufferStatus", Value::Null).await {
            Ok(replay) => Some(replay["outputActive"].as_bool() == Some(true)),
            Err(RequestError::Refused { .. }) => None, // not set up in OBS's settings
            Err(error) => return Err(error),
        };
        let special = obs.call("GetSpecialInputs", Value::Null).await?;
        self.find_mic(obs, &special).await?;
        self.find_desktop(obs, &special).await?;
        for name in [self.state.mic.clone(), self.state.desktop.clone()]
            .into_iter()
            .flatten()
        {
            self.read_volume(obs, &name).await?;
        }
        self.state.vertical = find_vertical(obs, &self.wall).await;
        self.state.preview = match obs.call("GetStudioModeEnabled", Value::Null).await {
            Ok(mode) if mode["studioModeEnabled"].as_bool() == Some(true) => {
                match obs.call("GetCurrentPreviewScene", Value::Null).await {
                    Ok(preview) => Some(
                        text(&preview, "currentPreviewSceneName")
                            .or_else(|| text(&preview, "sceneName"))
                            .unwrap_or_default(),
                    ),
                    Err(_) => Some(String::new()),
                }
            }
            _ => None,
        };
        self.state.transition_ms = obs
            .call("GetCurrentSceneTransition", Value::Null)
            .await
            .ok()
            .and_then(|now| now["transitionDuration"].as_u64());
        // An OBS that can't list transitions leaves the choice out, never guessed
        if let Ok(listed) = obs.call("GetSceneTransitionList", Value::Null).await {
            self.state.transition = text(&listed, "currentSceneTransitionName").unwrap_or_default();
            self.state.transitions = listed["transitions"]
                .as_array()
                .map(|all| {
                    all.iter()
                        .filter_map(|t| text(t, "transitionName"))
                        .collect()
                })
                .unwrap_or_default();
        }
        Ok(())
    }

    async fn find_mic(&mut self, obs: &Client, special: &Value) -> Result<(), RequestError> {
        let slots = ["mic1", "mic2", "mic3", "mic4"];
        let name = if !self.settings.source.is_empty() {
            self.settings.source.clone()
        } else if let Some(name) = slots.iter().find_map(|slot| text(special, slot)) {
            name
        } else {
            // Many people add their mic to their scenes instead of OBS's audio settings
            self.mic_in_scenes = true;
            self.in_scenes(obs, &MIC_KINDS).await?.unwrap_or_default()
        };
        if name.is_empty() {
            return Ok(());
        }
        match obs.call("GetInputMute", json!({"inputName": name})).await {
            Ok(answer) => {
                self.state.mic_muted = answer["inputMuted"].as_bool() == Some(true);
                self.state.mic = Some(name);
                self.guard.muted = self.state.mic_muted;
                Ok(())
            }
            Err(RequestError::Refused { .. }) => Ok(()), // named in settings, but not in OBS
            Err(error) => Err(error),
        }
    }

    /// The first source of these kinds that OBS has: one in the scene on air comes first.
    async fn in_scenes(
        &self,
        obs: &Client,
        kinds: &[&str],
    ) -> Result<Option<String>, RequestError> {
        let listed = match obs.call("GetInputList", json!({})).await {
            Err(RequestError::Refused { .. }) => return Ok(None),
            answer => answer?,
        };
        let names = inputs_of(&listed, kinds);
        if names.len() < 2 {
            return Ok(names.into_iter().next());
        }
        let here = match obs
            .call("GetSceneItemList", json!({"sceneName": self.state.scene}))
            .await
        {
            Err(RequestError::Refused { .. }) => Value::Null,
            answer => answer?,
        };
        let on_air = |name: &String| {
            let items = here["sceneItems"].as_array();
            items.is_some_and(|all| all.iter().any(|item| item["sourceName"] == name.as_str()))
        };
        let first = names.iter().position(on_air).unwrap_or(0);
        Ok(names.into_iter().nth(first))
    }

    /// A mic or the PC's sound was added to OBS or taken out of it: ask OBS again.
    pub fn mic_came_or_went(&self, event: &Event) -> bool {
        let name = text(&event.data, "inputName");
        match event.kind.as_str() {
            "InputCreated" => text(&event.data, "unversionedInputKind").is_some_and(|kind| {
                MIC_KINDS.contains(&kind.as_str()) || DESKTOP_KINDS.contains(&kind.as_str())
            }),
            "InputRemoved" => {
                name.is_some() && (name == self.state.mic || name == self.state.desktop)
            }
            _ => false,
        }
    }

    /// Desktop Audio, as OBS's settings name it, or a scene's own: the second slider on
    /// the phone.
    async fn find_desktop(&mut self, obs: &Client, special: &Value) -> Result<(), RequestError> {
        let slots = ["desktop1", "desktop2"];
        let name = match slots.iter().find_map(|slot| text(special, slot)) {
            Some(name) => Some(name),
            None => self.in_scenes(obs, &DESKTOP_KINDS).await?,
        };
        let Some(name) = name.filter(|name| Some(name) != self.state.mic.as_ref()) else {
            return Ok(());
        };
        match obs.call("GetInputMute", json!({"inputName": name})).await {
            Ok(answer) => {
                self.state.desktop_muted = answer["inputMuted"].as_bool() == Some(true);
                self.state.desktop = Some(name);
                Ok(())
            }
            Err(RequestError::Refused { .. }) => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// A source's volume as OBS answered GetInputVolume, for a slider key (plan 6.50).
    pub fn note_volume(&mut self, name: &str, answer: &Value, muted: bool) {
        self.state
            .volumes
            .insert(name.to_string(), fader_percent(volume_db(answer)));
        if muted {
            self.state.muted_sources.insert(name.to_string());
        } else {
            self.state.muted_sources.remove(name);
        }
    }

    async fn read_volume(&mut self, obs: &Client, name: &str) -> Result<(), RequestError> {
        match obs.call("GetInputVolume", json!({"inputName": name})).await {
            Ok(answer) => {
                self.state
                    .volumes
                    .insert(name.to_string(), fader_percent(volume_db(&answer)));
                Ok(())
            }
            Err(RequestError::Refused { .. }) => Ok(()), // a source with no sound has no slider
            Err(error) => Err(error),
        }
    }

    /// OBS's state as confirmed so far.
    pub fn state(&self) -> &LiveState {
        &self.state
    }

    /// Mic Guard's alerts showing now: kind and words.
    pub fn alerts(&self) -> &BTreeMap<&'static str, String> {
        &self.alerts
    }

    /// How long the mic has given no sound at all (for the check before going live).
    pub fn seconds_since_sound(&self) -> f64 {
        ((self.clock)() - self.last_sound).max(0.0)
    }

    /// The streamer says the mute is on purpose.
    /// Mic Guard says nothing for `seconds` (every warning of it), then
    /// turns back on by itself. Its alerts go now.
    pub fn pause_guard(&mut self, seconds: f64) -> Vec<Alert> {
        let now = (self.clock)();
        self.guard.pause_until(now + seconds);
        self.silent_paused_until = now + seconds;
        let mut gone: Vec<Alert> = self.clear("mic_guard").into_iter().collect();
        gone.extend(self.clear("silent_mic"));
        self.loud_paused_until = now + seconds;
        self.too_loud.reset();
        gone.extend(self.clear("loud_mic"));
        gone
    }

    /// "I'm quiet on purpose": no silent-mic alert for 5 minutes. Talking while muted
    /// still warns.
    pub fn quiet_on_purpose(&mut self) -> Vec<Alert> {
        self.silent_paused_until = (self.clock)() + 300.0;
        self.clear("silent_mic").into_iter().collect()
    }

    /// Mic Guard back on now; a silent mic counts from now.
    pub fn resume_guard(&mut self) {
        self.guard.resume();
        self.silent_paused_until = 0.0;
        self.last_sound = (self.clock)();
        self.loud_paused_until = 0.0;
        self.too_loud.reset();
    }

    pub fn meant_it(&mut self) -> Vec<Alert> {
        self.guard.meant_it();
        self.clear("mic_guard").into_iter().collect()
    }

    /// New Mic Guard settings, without reconnecting. Turned off, its warnings go: OBS's
    /// meters stop then, so nothing later would clear them.
    pub fn retune(&mut self, settings: deck::MicGuard) -> Vec<Alert> {
        self.guard.detector.threshold_db = settings.threshold_db;
        if settings.on && !self.settings.on {
            self.last_sound = (self.clock)(); // nothing was heard while it was off
        }
        self.settings = settings;
        if self.settings.on {
            return Vec::new();
        }
        self.guard.reset();
        self.too_loud.reset();
        ["mic_guard", "silent_mic", "loud_mic"]
            .into_iter()
            .filter_map(|kind| self.clear(kind))
            .collect()
    }

    /// The mic's latest level in dB, while OBS sends its meters (for "Try it").
    pub fn mic_level(&self) -> Option<f64> {
        self.level
    }

    /// Start writing down the mic's levels, for the mic check. Nothing else is kept.
    pub fn listen(&mut self) {
        self.listening = Some(Vec::new());
    }

    /// The levels written down since [`Live::listen`], and stop.
    pub fn heard(&mut self) -> Vec<f64> {
        self.listening.take().unwrap_or_default()
    }

    /// Take one OBS event. Says what changed.
    pub fn handle(&mut self, event: &Event) -> Changes {
        let before = self.state.clone();
        let mut changes = Changes::default();
        let data = &event.data;
        match event.kind.as_str() {
            "CurrentProgramSceneChanged" => {
                if let Some(scene) = text(data, "sceneName") {
                    if scene != self.state.scene {
                        self.state.scene_before = std::mem::replace(&mut self.state.scene, scene);
                    }
                }
            }
            "MediaInputPlaybackStarted"
            | "MediaInputPlaybackEnded"
            | "MediaInputActionTriggered"
                if text(data, "inputName")
                    .is_some_and(|name| crate::sounds::board_sources().contains(&name)) =>
            {
                let name = text(data, "inputName").unwrap_or_default();
                let which = usize::from(name == crate::sounds::second_source_name());
                match event.kind.as_str() {
                    "MediaInputPlaybackStarted" => self.state.board_sources[which] = true,
                    "MediaInputPlaybackEnded" => self.state.board_sources[which] = false,
                    _ if data["mediaAction"]
                        .as_str()
                        .is_some_and(|a| a.ends_with("STOP")) =>
                    {
                        self.state.board_sources[which] = false
                    }
                    _ => {}
                }
                self.state.board_playing = self.state.board_sources.iter().any(|on| *on);
            }
            "StudioModeStateChanged" => {
                self.state.preview = match data["studioModeEnabled"].as_bool() {
                    Some(true) => Some(self.state.preview.take().unwrap_or_default()),
                    _ => None,
                };
            }
            "CurrentSceneTransitionChanged" => {
                if let Some(name) = text(data, "transitionName") {
                    self.state.transition = name;
                }
            }
            "CurrentSceneTransitionDurationChanged" => {
                if let Some(ms) = data["transitionDuration"].as_u64() {
                    self.state.transition_ms = Some(ms);
                }
            }
            "CurrentPreviewSceneChanged" => {
                if let (Some(preview), Some(scene)) =
                    (self.state.preview.as_mut(), text(data, "sceneName"))
                {
                    *preview = scene;
                }
            }
            "SceneNameChanged" => {
                let (old, new) = (
                    text(data, "oldSceneName"),
                    text(data, "sceneName").unwrap_or_default(),
                );
                for name in &mut self.state.scenes {
                    if Some(&*name) == old.as_ref() {
                        *name = new.clone();
                    }
                }
                if old.as_ref() == Some(&self.state.scene) && !new.is_empty() {
                    self.state.scene = new.clone();
                }
                if let Some(preview) = self.state.preview.as_mut() {
                    if old.as_ref() == Some(&*preview) && !new.is_empty() {
                        *preview = new;
                    }
                }
            }
            "SceneListChanged" => {
                let mut listed: Vec<&Value> = data["scenes"]
                    .as_array()
                    .map(|s| s.iter().collect())
                    .unwrap_or_default();
                listed.sort_by_key(|scene| scene["sceneIndex"].as_i64().unwrap_or(0));
                self.state.scenes = listed
                    .into_iter()
                    .rev()
                    .filter_map(|scene| text(scene, "sceneName"))
                    .collect();
            }
            "StreamStateChanged" => {
                let state = data["outputState"].as_str().unwrap_or_default();
                if let Some(word) = stream_word(state) {
                    self.state.stream = word;
                }
                if state == STARTED && self.state.live_since.is_none() {
                    self.state.live_since = Some((self.wall)() as i64);
                    self.last_sound = (self.clock)();
                } else if state == STOPPED {
                    self.state.live_since = None;
                    changes.alerts.extend(self.clear("silent_mic"));
                }
            }
            "RecordStateChanged" => match data["outputState"].as_str() {
                Some(STARTED) => {
                    self.state.recording = true;
                    self.state.record_paused = false;
                }
                Some(STOPPED) => {
                    self.state.recording = false;
                    self.state.record_paused = false;
                }
                Some("OBS_WEBSOCKET_OUTPUT_PAUSED") => self.state.record_paused = true,
                Some("OBS_WEBSOCKET_OUTPUT_RESUMED") => self.state.record_paused = false,
                _ => {}
            },
            "ReplayBufferStateChanged" => {
                self.state.replay = Some(data["outputActive"].as_bool() == Some(true));
            }
            "InputMuteStateChanged" => {
                let name = text(data, "inputName");
                let muted = data["inputMuted"].as_bool() == Some(true);
                if let Some(name) = name
                    .as_ref()
                    .filter(|n| self.state.volumes.contains_key(*n))
                {
                    if muted {
                        self.state.muted_sources.insert(name.clone());
                    } else {
                        self.state.muted_sources.remove(name);
                    }
                }
                if name.is_some() && name == self.state.desktop {
                    self.state.desktop_muted = muted;
                } else if name.is_some() && name == self.state.mic {
                    self.state.mic_muted = muted;
                    self.guard.set_muted(muted);
                    self.last_sound = (self.clock)();
                    let gone = if muted { "silent_mic" } else { "mic_guard" };
                    changes.alerts.extend(self.clear(gone));
                }
            }
            "InputVolumeChanged" => {
                if let Some(name) = text(data, "inputName") {
                    // The mic, desktop audio, and the sources slider keys follow
                    if Some(&name) == self.state.mic.as_ref()
                        || Some(&name) == self.state.desktop.as_ref()
                        || self.state.volumes.contains_key(&name)
                    {
                        self.state
                            .volumes
                            .insert(name, fader_percent(volume_db(data)));
                    }
                }
            }
            "InputNameChanged" => {
                if let (Some(old), Some(new)) =
                    (text(data, "oldInputName"), text(data, "inputName"))
                {
                    if !new.is_empty() {
                        if let Some(volume) = self.state.volumes.remove(&old) {
                            self.state.volumes.insert(new.clone(), volume);
                        }
                        if Some(&old) == self.state.mic.as_ref() {
                            self.state.mic = Some(new);
                        } else if Some(&old) == self.state.desktop.as_ref() {
                            self.state.desktop = Some(new);
                        }
                    }
                }
            }
            "InputVolumeMeters" => changes.alerts.extend(self.meters(data)),
            "VendorEvent" => changes.clip_saved = self.vertical_event(data),
            "ReplayBufferSaved" => {
                changes.replay_saved = Some(
                    data["savedReplayPath"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                );
            }
            _ => {}
        }
        changes.state = self.state != before;
        changes
    }

    fn meters(&mut self, data: &Value) -> Vec<Alert> {
        let Some(mic) = self.state.mic.clone() else {
            return Vec::new();
        };
        let meter = data["inputs"].as_array().and_then(|inputs| {
            inputs
                .iter()
                .find(|input| input["inputName"].as_str() == Some(&mic))
        });
        // OBS sends no meter for an input that is giving nothing
        let level = meter.and_then(input_peak_db).unwrap_or(-100.0);
        let peak = meter.and_then(highest_peak_db).unwrap_or(-100.0);
        self.level = Some(level);
        if let Some(listening) = &mut self.listening {
            listening.push(level);
        }
        if !self.settings.on {
            return Vec::new();
        }
        let now = (self.clock)();
        let mut alerts = Vec::new();
        if self.mic_in_scenes && meter.is_none() {
            self.last_sound = now; // the scene on air has no mic: nothing to warn about
        }
        if self.guard.feed(now, level).is_some() {
            alerts.extend(self.raise("mic_guard", TALKING_WHILE_MUTED.to_string()));
        }
        if level > SILENT_DB {
            self.last_sound = now;
            alerts.extend(self.clear("silent_mic"));
        } else if self.state.live_any()
            && !self.state.mic_muted
            && now >= self.silent_paused_until
            && now - self.last_sound >= self.settings.silent_minutes * 60.0
        {
            let minutes = self.settings.silent_minutes;
            let unit = if minutes == 1.0 { "minute" } else { "minutes" };
            let text =
                format!("Your mic has been silent for {minutes} {unit}. Is it plugged in and on?");
            alerts.extend(self.raise("silent_mic", text));
        }
        // Too loud counts only while viewers hear it: live, and not muted
        if !self.state.live_any() || self.state.mic_muted {
            self.too_loud.reset();
            alerts.extend(self.clear("loud_mic"));
        } else if self.too_loud.feed(now, peak) {
            if now >= self.loud_paused_until {
                alerts.extend(self.raise("loud_mic", TOO_LOUD.to_string()));
            }
        } else if let Some(gone) = self.clear("loud_mic") {
            self.loud_paused_until = now + LOUD_AGAIN_SECONDS;
            alerts.push(gone);
        }
        alerts
    }

    /// The plugin's news. True when it says a clip was saved.
    fn vertical_event(&mut self, data: &Value) -> bool {
        if data["vendorName"].as_str() != Some(VERTICAL_VENDOR) {
            return false;
        }
        let wall = (self.wall)() as i64;
        let Some(vertical) = &mut self.state.vertical else {
            return false;
        };
        let body = &data["eventData"];
        match data["eventType"].as_str().unwrap_or_default() {
            "switch_scene" => {
                if let Some(scene) = text(body, "new_scene").filter(|s| !s.is_empty()) {
                    vertical.scene = scene;
                }
            }
            "streaming_started" => {
                vertical.streaming = true;
                vertical.live_since = Some(wall);
            }
            "streaming_stopped" => {
                vertical.streaming = false;
                vertical.live_since = None;
            }
            "recording_started" => vertical.recording = true,
            "recording_stopped" => vertical.recording = false,
            "backtrack_started" => vertical.backtrack = true,
            "backtrack_stopped" => vertical.backtrack = false,
            "backtrack_saved" => return true,
            _ => {} // "starting", "stopping" and others: wait for what actually happened
        }
        false
    }

    fn raise(&mut self, kind: &'static str, text: String) -> Option<Alert> {
        if self.alerts.contains_key(kind) {
            return None;
        }
        self.alerts.insert(kind, text.clone());
        Some(Alert::Raised { kind, text })
    }

    fn clear(&mut self, kind: &'static str) -> Option<Alert> {
        self.alerts.remove(kind).map(|_| Alert::Cleared { kind })
    }
}

/// Ask the vertical canvas plugin something. Gives what it answered.
pub async fn vendor(
    obs: &Client,
    request: &str,
    data: Value,
    timeout: Duration,
) -> Result<Value, RequestError> {
    let ask = json!({"vendorName": VERTICAL_VENDOR, "requestType": request, "requestData": data});
    let answer = obs.call_within("CallVendorRequest", ask, timeout).await?;
    Ok(answer["responseData"].clone())
}

/// The vertical canvas, if OBS has the plugin.
async fn find_vertical(obs: &Client, wall: &Wall) -> Option<Vertical> {
    let quick = Duration::from_secs(2);
    let version = vendor(obs, "version", json!({}), quick).await.ok()?;
    if version["success"].as_bool() != Some(true) {
        return None;
    }
    let listed = vendor(obs, "get_scenes", json!({}), quick).await.ok()?;
    let scenes = listed["scenes"]
        .as_array()
        .map(|scenes| {
            scenes
                .iter()
                .filter_map(|scene| text(scene, "name"))
                .collect()
        })
        .unwrap_or_default();
    let current = vendor(obs, "current_scene", json!({}), quick).await.ok()?;
    let status = vendor(obs, "status", json!({}), quick).await.ok()?;
    let mut vertical = Vertical {
        scenes,
        scene: text(&current, "scene").unwrap_or_default(),
        ..Vertical::default()
    };
    if status["success"].as_bool() == Some(true) {
        vertical.streaming = status["streaming"].as_bool() == Some(true);
        vertical.recording = status["recording"].as_bool() == Some(true);
        vertical.backtrack = status["backtrack"].as_bool() == Some(true);
        if vertical.streaming {
            vertical.live_since = Some(wall() as i64); // the plugin doesn't say since when
        }
    }
    Some(vertical)
}

fn text(data: &Value, field: &str) -> Option<String> {
    data[field].as_str().map(str::to_string)
}

/// OBS lists scenes bottom first; people read them top to bottom.
pub(crate) fn scene_names(scenes: &Value) -> Vec<String> {
    let mut names: Vec<String> = scenes
        .as_array()
        .map(|scenes| {
            scenes
                .iter()
                .filter_map(|scene| text(scene, "sceneName"))
                .collect()
        })
        .unwrap_or_default();
    names.reverse();
    names
}
