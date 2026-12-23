//! What the stand-in OBS remembers, and how it answers each request: as real OBS
//! does, refusals and events included.

use std::collections::HashMap;
use std::time::Duration;

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use tokio::time::Instant;

use super::picture::picture;
use crate::protocol::{status, Events, RPC_VERSION};

/// The scenes a new stand-in OBS has, top to bottom.
pub const DEFAULT_SCENES: [&str; 5] = [
    "Starting soon",
    "Gameplay",
    "Just Chatting",
    "BRB",
    "Ending",
];
/// Its sources: name and kind.
pub const DEFAULT_INPUTS: [(&str, &str); 3] = [
    ("Desktop Audio", "wasapi_output_capture"),
    ("Mic/Aux", "wasapi_input_capture"),
    ("Webcam", "dshow_input"),
];
/// The Aitum Vertical plugin's vendor name.
pub const VERTICAL_VENDOR: &str = "aitum-vertical-canvas";
/// Kinds with no sound: OBS refuses volume requests for them.
const SILENT_KINDS: [&str; 5] = [
    "dshow_input",
    "image_source",
    "color_source_v3",
    "text_gdiplus_v3",
    "browser_source",
];
const DEFAULT_TRANSITIONS: [(&str, &str); 2] =
    [("Fade", "fade_transition"), ("Cut", "cut_transition")];

/// A stable id for a name, shaped like OBS's UUIDs.
pub fn id(name: &str) -> String {
    let hash = Sha256::digest(format!("fake-obs:{name}").as_bytes());
    let hex: String = hash[..16]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// An event waiting to go out to every client that asked for its kind.
#[derive(Clone, Debug)]
pub struct Emit {
    pub kind: &'static str,
    pub data: Value,
    pub intent: Events,
}

fn emit(kind: &'static str, intent: Events, data: Value) -> Emit {
    Emit { kind, data, intent }
}

/// Work OBS finishes a moment later.
#[derive(Clone, Copy, Debug)]
pub enum Later {
    /// The stream service answered: the stream is live.
    GoLive,
}

/// OBS's answer to one request.
pub struct Reply {
    pub code: u64,
    pub comment: Option<String>,
    pub response: Option<Value>,
    pub events: Vec<Emit>,
    pub later: Vec<(Duration, Later)>,
}

impl Reply {
    fn ok(response: Option<Value>) -> Reply {
        Reply {
            code: status::SUCCESS,
            comment: None,
            response,
            events: Vec::new(),
            later: Vec::new(),
        }
    }

    fn data(response: Value) -> Reply {
        Reply::ok(Some(response))
    }

    fn no(code: u64, comment: impl Into<String>) -> Reply {
        Reply {
            code,
            comment: Some(comment.into()),
            response: None,
            events: Vec::new(),
            later: Vec::new(),
        }
    }

    fn missing(field: &str) -> Reply {
        Reply::no(
            status::MISSING_REQUEST_FIELD,
            format!("Your request is missing the `{field}` field."),
        )
    }

    fn not_found(what: &str) -> Reply {
        Reply::no(status::RESOURCE_NOT_FOUND, format!("No {what} was found."))
    }

    fn with(mut self, events: Vec<Emit>) -> Reply {
        self.events.extend(events);
        self
    }
}

/// A source shown in a scene.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub source: String,
    pub id: u64,
    pub enabled: bool,
}

/// Everything the stand-in OBS remembers. Tests may read and change it through
/// `FakeObs::world()`, as a person at the OBS window would, without the events a
/// change in OBS would send (use `FakeObs`'s own methods for those).
pub struct World {
    /// Top to bottom, as the OBS window shows them.
    pub scenes: Vec<String>,
    pub current_scene: String,
    pub preview_scene: String,
    pub studio_mode: bool,
    /// (scene, transition used) for every change of the program scene.
    pub scene_changes: Vec<(String, String)>,
    /// Name and kind, in the order OBS lists them.
    pub inputs: Vec<(String, String)>,
    pub muted: HashMap<String, bool>,
    /// Each input's peak level, 0 to 1, for the meters.
    pub levels: HashMap<String, f64>,
    /// Each input's volume in dB, as OBS's mixer shows it.
    pub volumes: HashMap<String, f64>,
    pub mic: String,
    /// Each scene's sources, in order.
    pub items: HashMap<String, Vec<Item>>,
    /// Name and kind.
    pub transitions: Vec<(String, String)>,
    pub transition: String,
    /// The transition's length in milliseconds, as OBS's Duration box has it.
    pub transition_ms: u64,
    /// How far the running transition is: 1.0 between transitions, as OBS says it.
    pub transition_cursor: f64,
    /// What viewers see. Real OBS (30) can say another scene is on: a switch in the middle
    /// of a fade is ignored in Studio Mode, and after another transition is picked in the
    /// middle of a fade no switch shows any more ([`World::stuck`]).
    pub shown: Option<String>,
    /// The transition's length at the last switch viewers saw, in milliseconds.
    pub shown_ms: u64,
    pub stuck: bool,
    pub streaming: bool,
    pub stream_started: Option<Instant>,
    /// How long "starting" lasts before the stream is live.
    pub go_live: Duration,
    pub going_live: bool,
    pub dropped_frames: u64,
    /// Frames OBS drew too late, and all it drew, since OBS was opened
    pub missed_frames: u64,
    pub drawn_frames: u64,
    /// Free space where OBS records, in MB (GetStats' `availableDiskSpace`).
    pub disk_mb: f64,
    pub bytes_per_second: u64,
    pub recording: bool,
    pub record_paused: bool,
    /// False: a recording at "Same as stream" quality, which OBS says yes to pausing and
    /// then doesn't.
    pub can_pause: bool,
    pub chapters: Vec<String>,
    /// Chapters need recording as Hybrid MP4 (OBS 30.2 and newer).
    pub hybrid_mp4: bool,
    pub replay_buffer: bool,
    pub replays_saved: u32,
    pub virtualcam: bool,
    /// Per source: filter name and on or off, in order.
    pub filters: HashMap<String, Vec<(String, bool)>>,
    /// Settings > Stream. The key is a secret: the app must take it out before
    /// anything leaves the PC.
    pub stream_service: String,
    pub stream_settings: Value,
    pub opened_dialogs: Vec<String>,
    /// Browser sources whose Refresh button was pressed.
    pub refreshed: Vec<String>,
    pub input_settings: HashMap<String, Map<String, Value>>,
    pub monitor_types: HashMap<String, String>,
    /// (input, file, action) for every media action.
    pub media_actions: Vec<(String, String, String)>,
    pub media_states: HashMap<String, String>,
    /// Each media input's length in ms (4 s if not set).
    pub media_lengths: HashMap<String, u64>,
    pub media_started: HashMap<String, Instant>,
    pub screenshots: Vec<String>,
    /// The Aitum Vertical plugin's canvas: empty when the plugin isn't there.
    pub vertical_scenes: Vec<String>,
    pub vertical_scene: String,
    pub vertical_streaming: bool,
    pub vertical_recording: bool,
    pub vertical_backtrack: bool,
    pub vertical_clips: u32,
    /// Requests OBS refuses whatever they ask, with this code and comment: a test's way
    /// to make OBS say no (an OBS without a replay buffer set up, say).
    pub refusals: HashMap<String, (u64, String)>,
    /// Windows' sound outputs, as an audio output capture's device list shows them.
    pub sound_outputs: Vec<String>,
}

impl World {
    pub fn new(
        scenes: &[String],
        inputs: &[(String, String)],
        mic: &str,
        vertical: &[String],
    ) -> World {
        let names = || inputs.iter().map(|(name, _)| name.clone());
        let mut filters: HashMap<String, Vec<(String, bool)>> =
            names().map(|n| (n, Vec::new())).collect();
        filters.entry(mic.to_string()).or_default().extend([
            ("Noise Suppression".to_string(), true),
            ("Compressor".to_string(), false),
        ]);
        let every_input = || -> Vec<Item> {
            names()
                .enumerate()
                .map(|(index, source)| Item {
                    source,
                    id: index as u64 + 1,
                    enabled: true,
                })
                .collect()
        };
        World {
            scenes: scenes.to_vec(),
            current_scene: scenes.first().cloned().unwrap_or_default(),
            preview_scene: scenes.last().cloned().unwrap_or_default(),
            studio_mode: false,
            scene_changes: Vec::new(),
            inputs: inputs.to_vec(),
            muted: names().map(|n| (n, false)).collect(),
            levels: names().map(|n| (n, 0.0)).collect(),
            volumes: names().map(|n| (n, 0.0)).collect(),
            mic: mic.to_string(),
            items: scenes
                .iter()
                .map(|scene| (scene.clone(), every_input()))
                .collect(),
            transitions: DEFAULT_TRANSITIONS
                .iter()
                .map(|(name, kind)| (name.to_string(), kind.to_string()))
                .collect(),
            transition: DEFAULT_TRANSITIONS[0].0.to_string(),
            transition_ms: 300,
            transition_cursor: 1.0,
            shown: None,
            shown_ms: 0,
            stuck: false,
            streaming: false,
            stream_started: None,
            go_live: Duration::ZERO,
            going_live: false,
            dropped_frames: 0,
            missed_frames: 0,
            drawn_frames: 1000,
            disk_mb: 51200.0,
            bytes_per_second: 750_000,
            recording: false,
            record_paused: false,
            can_pause: true,
            chapters: Vec::new(),
            hybrid_mp4: true,
            replay_buffer: true,
            replays_saved: 0,
            virtualcam: false,
            filters,
            stream_service: "rtmp_common".into(),
            stream_settings: json!({
                "service": "Twitch",
                "server": "auto",
                "key": "live_fake_stream_key_for_tests",
            }),
            opened_dialogs: Vec::new(),
            refreshed: Vec::new(),
            input_settings: HashMap::new(),
            monitor_types: HashMap::new(),
            media_actions: Vec::new(),
            media_states: HashMap::new(),
            media_lengths: HashMap::new(),
            media_started: HashMap::new(),
            screenshots: Vec::new(),
            vertical_scenes: vertical.to_vec(),
            vertical_scene: vertical.first().cloned().unwrap_or_default(),
            vertical_streaming: false,
            vertical_recording: false,
            vertical_backtrack: true,
            vertical_clips: 0,
            refusals: HashMap::new(),
            sound_outputs: vec!["Default".into(), "Speakers (Realtek Audio)".into()],
        }
    }

    /// True if the source shows in the scene.
    pub fn visible(&self, scene: &str, source: &str) -> bool {
        self.items
            .get(scene)
            .and_then(|items| items.iter().find(|item| item.source == source))
            .is_some_and(|item| item.enabled)
    }

    fn has_input(&self, name: &str) -> bool {
        self.inputs.iter().any(|(input, _)| input == name)
    }

    fn kind_of(&self, name: &str) -> &str {
        self.inputs
            .iter()
            .find(|(input, _)| input == name)
            .map(|(_, kind)| kind.as_str())
            .unwrap_or_default()
    }

    // What a person at the OBS window could do. Each gives the events OBS sends.

    pub fn set_scene(&mut self, name: &str) -> Vec<Emit> {
        self.current_scene = name.to_string();
        let ignored = self.studio_mode && self.transition_cursor < 1.0;
        if self.stuck || ignored {
            return Vec::new();
        }
        self.transition_cursor = 1.0;
        self.shown = Some(name.to_string());
        self.shown_ms = self.transition_ms;
        self.scene_changes
            .push((name.to_string(), self.transition.clone()));
        vec![emit(
            "CurrentProgramSceneChanged",
            Events::SCENES,
            json!({"sceneName": name, "sceneUuid": id(name)}),
        )]
    }

    /// Studio Mode on or off. Turning it on puts the program scene in the preview too.
    pub fn set_studio_mode(&mut self, enabled: bool) -> Vec<Emit> {
        if self.studio_mode == enabled {
            return Vec::new();
        }
        self.studio_mode = enabled;
        let mut events = vec![emit(
            "StudioModeStateChanged",
            Events::UI,
            json!({"studioModeEnabled": enabled}),
        )];
        if enabled {
            let program = self.current_scene.clone();
            events.extend(self.set_preview(&program));
        }
        events
    }

    pub fn set_preview(&mut self, name: &str) -> Vec<Emit> {
        self.preview_scene = name.to_string();
        vec![emit(
            "CurrentPreviewSceneChanged",
            Events::SCENES,
            json!({"sceneName": name, "sceneUuid": id(name)}),
        )]
    }

    pub fn set_transition(&mut self, name: &str) -> Vec<Emit> {
        if self.transition_cursor < 1.0 && self.transition != name {
            self.stuck = true;
        }
        self.transition = name.to_string();
        vec![emit(
            "CurrentSceneTransitionChanged",
            Events::TRANSITIONS,
            json!({"transitionName": name, "transitionUuid": id(name)}),
        )]
    }

    pub fn start_media(&mut self, name: &str, now: Instant) -> Vec<Emit> {
        self.media_states
            .insert(name.to_string(), "OBS_MEDIA_STATE_PLAYING".into());
        self.media_started.insert(name.to_string(), now);
        vec![emit(
            "MediaInputPlaybackStarted",
            Events::MEDIA_INPUTS,
            json!({"inputName": name, "inputUuid": id(name)}),
        )]
    }

    pub fn end_media(&mut self, name: &str) -> Vec<Emit> {
        self.media_states
            .insert(name.to_string(), "OBS_MEDIA_STATE_ENDED".into());
        vec![emit(
            "MediaInputPlaybackEnded",
            Events::MEDIA_INPUTS,
            json!({"inputName": name, "inputUuid": id(name)}),
        )]
    }

    pub fn add_scene(&mut self, name: &str) -> Vec<Emit> {
        self.scenes.push(name.to_string());
        let items = self
            .inputs
            .iter()
            .enumerate()
            .map(|(index, (source, _))| Item {
                source: source.clone(),
                id: index as u64 + 1,
                enabled: true,
            })
            .collect();
        self.items.insert(name.to_string(), items);
        vec![
            emit(
                "SceneCreated",
                Events::SCENES,
                json!({"sceneName": name, "sceneUuid": id(name), "isGroup": false}),
            ),
            emit(
                "SceneListChanged",
                Events::SCENES,
                json!({"scenes": self.scene_list()}),
            ),
        ]
    }

    pub fn set_muted(&mut self, name: &str, muted: bool) -> Vec<Emit> {
        self.muted.insert(name.to_string(), muted);
        vec![emit(
            "InputMuteStateChanged",
            Events::INPUTS,
            json!({"inputName": name, "inputUuid": id(name), "inputMuted": muted}),
        )]
    }

    pub fn set_item_enabled(&mut self, scene: &str, source: &str, enabled: bool) -> Vec<Emit> {
        let Some(item) = self
            .items
            .get_mut(scene)
            .and_then(|items| items.iter_mut().find(|item| item.source == source))
        else {
            return Vec::new();
        };
        item.enabled = enabled;
        vec![emit(
            "SceneItemEnableStateChanged",
            Events::SCENE_ITEMS,
            json!({
                "sceneName": scene,
                "sceneUuid": id(scene),
                "sceneItemId": item.id,
                "sceneItemEnabled": enabled,
            }),
        )]
    }

    /// Start or stop "stream" or "record", announced as OBS does.
    pub fn set_output(&mut self, output: &str, active: bool, now: Instant) -> Vec<Emit> {
        if output == "stream" {
            self.streaming = active;
            self.stream_started = active.then_some(now);
        } else {
            self.recording = active;
            if !active {
                self.record_paused = false;
            }
        }
        let state = if active {
            "OBS_WEBSOCKET_OUTPUT_STARTED"
        } else {
            "OBS_WEBSOCKET_OUTPUT_STOPPED"
        };
        vec![output_state(output, state, active)]
    }

    pub fn set_replay_buffer(&mut self, active: bool) -> Vec<Emit> {
        self.replay_buffer = active;
        let state = if active {
            "OBS_WEBSOCKET_OUTPUT_STARTED"
        } else {
            "OBS_WEBSOCKET_OUTPUT_STOPPED"
        };
        vec![emit(
            "ReplayBufferStateChanged",
            Events::OUTPUTS,
            json!({"outputActive": active, "outputState": state}),
        )]
    }

    pub fn rename_input(&mut self, old: &str, new: &str) -> Vec<Emit> {
        for (name, _) in &mut self.inputs {
            if name == old {
                *name = new.to_string();
            }
        }
        for map in [&mut self.muted] {
            if let Some(value) = map.remove(old) {
                map.insert(new.to_string(), value);
            }
        }
        for map in [&mut self.levels, &mut self.volumes] {
            if let Some(value) = map.remove(old) {
                map.insert(new.to_string(), value);
            }
        }
        if let Some(filters) = self.filters.remove(old) {
            self.filters.insert(new.to_string(), filters);
        }
        for items in self.items.values_mut() {
            for item in items.iter_mut().filter(|item| item.source == old) {
                item.source = new.to_string();
            }
        }
        if self.mic == old {
            self.mic = new.to_string();
        }
        vec![emit(
            "InputNameChanged",
            Events::INPUTS,
            json!({"inputUuid": id(old), "oldInputName": old, "inputName": new}),
        )]
    }

    /// One level reading for every input, as OBS sends 20 times a second. A muted
    /// input still reports its real level as its last number (the input peak).
    pub fn meters(&self) -> Emit {
        let inputs: Vec<Value> = self
            .inputs
            .iter()
            .map(|(name, _)| {
                let peak = self.levels.get(name).copied().unwrap_or(0.0);
                let volume = if self.muted.get(name).copied().unwrap_or(false) {
                    0.0
                } else {
                    1.0
                };
                let channel = json!([peak * 0.7 * volume, peak * volume, peak]);
                json!({"inputName": name, "inputUuid": id(name), "inputLevelsMul": [channel, channel]})
            })
            .collect();
        emit(
            "InputVolumeMeters",
            Events::INPUT_VOLUME_METERS,
            json!({"inputs": inputs}),
        )
    }

    /// The Aitum Vertical plugin's news, as a VendorEvent.
    pub fn vertical_event(kind: &str, extra: Value) -> Emit {
        let mut body = match extra {
            Value::Object(fields) => fields,
            _ => Map::new(),
        };
        body.insert("width".into(), json!(1080));
        body.insert("height".into(), json!(1920));
        emit(
            "VendorEvent",
            Events::VENDORS,
            json!({"vendorName": VERTICAL_VENDOR, "eventType": kind, "eventData": body}),
        )
    }

    /// Finish work OBS does a moment later.
    pub fn finish(&mut self, work: Later, now: Instant) -> Vec<Emit> {
        match work {
            Later::GoLive => {
                self.going_live = false;
                self.set_output("stream", true, now)
            }
        }
    }

    fn scene_list(&self) -> Vec<Value> {
        let count = self.scenes.len();
        // Like OBS: sceneIndex counts up from the bottom of the list
        self.scenes
            .iter()
            .enumerate()
            .map(|(index, name)| {
                json!({"sceneIndex": count - 1 - index, "sceneName": name, "sceneUuid": id(name)})
            })
            .collect()
    }

    fn scene(&self, data: &Value) -> Option<String> {
        let name = match data.get("sceneName") {
            Some(Value::String(name)) => name.clone(),
            Some(_) => return None,
            None => {
                let uuid = data.get("sceneUuid")?.as_str()?;
                self.scenes.iter().find(|scene| id(scene) == uuid)?.clone()
            }
        };
        self.scenes.contains(&name).then_some(name)
    }

    fn input(&self, data: &Value) -> Option<String> {
        let name = match data.get("inputName") {
            Some(Value::String(name)) => name.clone(),
            Some(_) => return None,
            None => {
                let uuid = data.get("inputUuid")?.as_str()?;
                self.inputs
                    .iter()
                    .find(|(name, _)| id(name) == uuid)?
                    .0
                    .clone()
            }
        };
        self.has_input(&name).then_some(name)
    }

    fn next_item_id(&self) -> u64 {
        1 + self
            .items
            .values()
            .flatten()
            .map(|item| item.id)
            .max()
            .unwrap_or(0)
    }

    /// Answer a request, as OBS would.
    pub fn answer(&mut self, request_type: &str, data: &Value, now: Instant) -> Reply {
        if let Some((code, comment)) = self.refusals.get(request_type) {
            return Reply::no(*code, comment.clone());
        }
        match request_type {
            "GetVersion" => Reply::data(json!({
                "obsVersion": "32.0.0",
                "obsWebSocketVersion": "5.6.3",
                "rpcVersion": RPC_VERSION,
                "platform": "fake",
                "platformDescription": "Fake OBS for tests",
            })),
            "GetStats" => Reply::data(json!({
                "cpuUsage": 3.2,
                "memoryUsage": 412.0,
                "availableDiskSpace": self.disk_mb,
                "activeFps": 30.0,
                "averageFrameRenderTime": 2.1,
                "renderSkippedFrames": self.missed_frames,
                "renderTotalFrames": self.drawn_frames,
                "outputSkippedFrames": self.dropped_frames,
                "outputTotalFrames": self.dropped_frames.max(1000),
            })),
            // OBS's Video settings: 1080p at 30 frames a second, for Stats
            "GetVideoSettings" => Reply::data(json!({
                "fpsNumerator": 30,
                "fpsDenominator": 1,
                "baseWidth": 1920,
                "baseHeight": 1080,
                "outputWidth": 1920,
                "outputHeight": 1080,
            })),
            "GetSceneList" => self.get_scene_list(),
            "GetCurrentProgramScene" => Reply::data(json!({
                "sceneName": self.current_scene,
                "sceneUuid": id(&self.current_scene),
                "currentProgramSceneName": self.current_scene,
                "currentProgramSceneUuid": id(&self.current_scene),
            })),
            "SetCurrentProgramScene" => self.set_current_program_scene(data),
            "GetSpecialInputs" => self.get_special_inputs(),
            "GetInputList" => self.get_input_list(data),
            "GetInputPropertiesListPropertyItems" => self.list_items(data),
            "GetInputVolume" => self.get_input_volume(data),
            "SetInputVolume" => self.set_input_volume(data),
            "GetInputMute" => match self.input(data) {
                Some(name) => Reply::data(json!({"inputMuted": self.muted[&name]})),
                None => Reply::not_found("source"),
            },
            "SetInputMute" => self.set_input_mute(data),
            "ToggleInputMute" => match self.input(data) {
                Some(name) => {
                    let muted = !self.muted[&name];
                    let events = self.set_muted(&name, muted);
                    Reply::data(json!({"inputMuted": muted})).with(events)
                }
                None => Reply::not_found("source"),
            },
            "GetSourceFilterList" => self.get_source_filter_list(data),
            "GetSourceFilter" => match self.filter(data) {
                Some((source, index)) => {
                    Reply::data(json!({"filterEnabled": self.filters[&source][index].1}))
                }
                None => Reply::not_found("filter"),
            },
            "SetSourceFilterEnabled" => match self.filter(data) {
                Some((source, index)) => {
                    let enabled = data["filterEnabled"].as_bool().unwrap_or(false);
                    if let Some(filters) = self.filters.get_mut(&source) {
                        filters[index].1 = enabled;
                    }
                    Reply::ok(None)
                }
                None => Reply::not_found("filter"),
            },
            "GetStudioModeEnabled" => Reply::data(json!({"studioModeEnabled": self.studio_mode})),
            "SetStudioModeEnabled" => {
                match data.get("studioModeEnabled").and_then(Value::as_bool) {
                    Some(enabled) => Reply::ok(None).with(self.set_studio_mode(enabled)),
                    None => Reply::missing("studioModeEnabled"),
                }
            }
            "GetCurrentPreviewScene" => self.get_current_preview_scene(),
            "SetCurrentPreviewScene" => {
                if !self.studio_mode {
                    return studio_mode_off();
                }
                match self.scene(data) {
                    Some(scene) => Reply::ok(None).with(self.set_preview(&scene)),
                    None => Reply::not_found("scene"),
                }
            }
            "TriggerStudioModeTransition" => {
                if !self.studio_mode {
                    return studio_mode_off();
                }
                let program = self.current_scene.clone();
                let preview = self.preview_scene.clone();
                let mut events = self.set_scene(&preview);
                // OBS swaps the two after the transition (its default)
                events.extend(self.set_preview(&program));
                Reply::ok(None).with(events)
            }
            "GetSceneTransitionList" => self.get_scene_transition_list(),
            "GetCurrentSceneTransition" => {
                // As real OBS: the Cut, and a stinger, have a length of their own
                let fixed = self.transitions.iter().any(|(name, kind)| {
                    *name == self.transition
                        && matches!(kind.as_str(), "cut_transition" | "obs_stinger_transition")
                });
                Reply::data(json!({
                    "transitionName": self.transition,
                    "transitionUuid": id(&self.transition),
                    "transitionDuration": (!fixed).then_some(self.transition_ms),
                    "transitionFixed": fixed,
                    "transitionConfigurable": false,
                }))
            }
            "GetCurrentSceneTransitionCursor" => {
                Reply::data(json!({"transitionCursor": self.transition_cursor}))
            }
            "SetCurrentSceneTransitionDuration" => match data["transitionDuration"].as_u64() {
                Some(ms) if (50..=20000).contains(&ms) => {
                    self.transition_ms = ms;
                    Reply::ok(None).with(vec![emit(
                        "CurrentSceneTransitionDurationChanged",
                        Events::TRANSITIONS,
                        json!({"transitionDuration": ms}),
                    )])
                }
                _ => Reply::not_found("transitionDuration"),
            },
            "SetCurrentSceneTransition" => {
                let name = data["transitionName"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                if self
                    .transitions
                    .iter()
                    .any(|(transition, _)| *transition == name)
                {
                    Reply::ok(None).with(self.set_transition(&name))
                } else {
                    Reply::not_found("transition")
                }
            }
            "GetSceneItemList" => self.get_scene_item_list(data),
            "GetSceneItemId" => self.get_scene_item_id(data),
            "GetSceneItemEnabled" => match self.item(data) {
                Some((scene, source)) => {
                    Reply::data(json!({"sceneItemEnabled": self.visible(&scene, &source)}))
                }
                None => Reply::not_found("scene item"),
            },
            "SetSceneItemEnabled" => self.set_scene_item_enabled(data),
            "CreateSceneItem" => self.create_scene_item(data),
            "GetStreamServiceSettings" => Reply::data(json!({
                "streamServiceType": self.stream_service,
                "streamServiceSettings": self.stream_settings,
            })),
            "GetStreamStatus" => self.get_stream_status(now),
            "StartStream" => self.start_stream(now),
            "StopStream" => {
                if !self.streaming {
                    return Reply::no(
                        status::OUTPUT_NOT_RUNNING,
                        "The stream output is not running.",
                    );
                }
                let mut events = vec![output_state(
                    "stream",
                    "OBS_WEBSOCKET_OUTPUT_STOPPING",
                    true,
                )];
                events.extend(self.set_output("stream", false, now));
                Reply::ok(None).with(events)
            }
            "GetRecordStatus" => Reply::data(json!({
                "outputActive": self.recording,
                "outputPaused": self.record_paused,
            })),
            "StartRecord" => {
                if self.recording {
                    return Reply::no(
                        status::OUTPUT_RUNNING,
                        "The record output is already running.",
                    );
                }
                Reply::ok(None).with(self.set_output("record", true, now))
            }
            "StopRecord" => {
                if !self.recording {
                    return Reply::no(
                        status::OUTPUT_NOT_RUNNING,
                        "The record output is not running.",
                    );
                }
                let events = self.set_output("record", false, now);
                Reply::data(json!({"outputPath": "C:/Videos/fake.mkv"})).with(events)
            }
            "ToggleRecordPause" => {
                // OBS itself says yes with nothing recording, or when it can't pause
                if !self.recording || !self.can_pause {
                    return Reply::ok(None);
                }
                self.record_paused = !self.record_paused;
                let state = if self.record_paused {
                    "OBS_WEBSOCKET_OUTPUT_PAUSED"
                } else {
                    "OBS_WEBSOCKET_OUTPUT_RESUMED"
                };
                Reply::ok(None).with(vec![output_state("record", state, true)])
            }
            "CreateRecordChapter" => {
                if !self.recording {
                    return Reply::no(
                        status::OUTPUT_NOT_RUNNING,
                        "The record output is not running.",
                    );
                }
                if !self.hybrid_mp4 {
                    return Reply::no(
                        status::INVALID_RESOURCE_STATE,
                        "The output does not support chapters.",
                    );
                }
                let name = match data["chapterName"].as_str() {
                    Some(name) if !name.is_empty() => name.to_string(),
                    _ => format!("Chapter {}", self.chapters.len() + 1),
                };
                self.chapters.push(name);
                Reply::ok(None)
            }
            "GetReplayBufferStatus" => Reply::data(json!({"outputActive": self.replay_buffer})),
            "StartReplayBuffer" => {
                if self.replay_buffer {
                    return Reply::no(
                        status::OUTPUT_RUNNING,
                        "The replay buffer output is already running.",
                    );
                }
                Reply::ok(None).with(self.set_replay_buffer(true))
            }
            "StopReplayBuffer" => {
                if !self.replay_buffer {
                    return Reply::no(
                        status::OUTPUT_NOT_RUNNING,
                        "The replay buffer output is not running.",
                    );
                }
                Reply::ok(None).with(self.set_replay_buffer(false))
            }
            "SaveReplayBuffer" => {
                if !self.replay_buffer {
                    return Reply::no(
                        status::OUTPUT_NOT_RUNNING,
                        "The replay buffer output is not running.",
                    );
                }
                self.replays_saved += 1;
                let path = format!("C:/Videos/Replay {}.mkv", self.replays_saved);
                Reply::ok(None).with(vec![emit(
                    "ReplayBufferSaved",
                    Events::OUTPUTS,
                    json!({"savedReplayPath": path}),
                )])
            }
            "ToggleVirtualCam" => {
                self.virtualcam = !self.virtualcam;
                let state = if self.virtualcam {
                    "OBS_WEBSOCKET_OUTPUT_STARTED"
                } else {
                    "OBS_WEBSOCKET_OUTPUT_STOPPED"
                };
                Reply::data(json!({"outputActive": self.virtualcam})).with(vec![emit(
                    "VirtualcamStateChanged",
                    Events::OUTPUTS,
                    json!({"outputActive": self.virtualcam, "outputState": state}),
                )])
            }
            "CallVendorRequest" => self.call_vendor_request(data),
            "CreateInput" => self.create_input(data),
            "GetSourceScreenshot" => {
                let name = data["sourceName"].as_str().unwrap_or_default().to_string();
                if !self.scenes.contains(&name) && !self.has_input(&name) {
                    return Reply::not_found("source");
                }
                self.screenshots.push(name.clone());
                let image = match data["imageFormat"].as_str() {
                    Some("ppm") => format!(
                        "data:image/x-portable-pixmap;base64,{}",
                        super::picture::picture_ppm(&name)
                    ),
                    _ => format!("data:image/png;base64,{}", picture(&name)),
                };
                Reply::data(json!({"imageData": image}))
            }
            // Real OBS writes the picture itself; the stand-in only remembers it was asked
            "SaveSourceScreenshot" => {
                let name = data["sourceName"].as_str().unwrap_or_default().to_string();
                if !self.scenes.contains(&name) && !self.has_input(&name) {
                    return Reply::not_found("source");
                }
                self.screenshots.push(name);
                Reply::ok(None)
            }
            "PressInputPropertiesButton" => match self.input(data) {
                Some(name)
                    if self.kind_of(&name) == "browser_source"
                        && data["propertyName"] == "refreshnocache" =>
                {
                    self.refreshed.push(name);
                    Reply::ok(None)
                }
                Some(_) => Reply::no(
                    status::RESOURCE_NOT_FOUND,
                    "Unable to find a property by that name.",
                ),
                None => Reply::not_found("source"),
            },
            "GetInputSettings" => match self.input(data) {
                Some(name) => {
                    let settings = self.input_settings.get(&name).cloned().unwrap_or_default();
                    Reply::data(json!({
                        "inputSettings": settings,
                        "inputKind": self.kind_of(&name),
                    }))
                }
                None => Reply::not_found("source"),
            },
            "SetInputSettings" => match self.input(data) {
                Some(name) => {
                    let given = data["inputSettings"]
                        .as_object()
                        .cloned()
                        .unwrap_or_default();
                    let settings = self.input_settings.entry(name).or_default();
                    if data["overlay"].as_bool().unwrap_or(true) {
                        settings.extend(given);
                    } else {
                        *settings = given;
                    }
                    Reply::ok(None)
                }
                None => Reply::not_found("source"),
            },
            "SetInputAudioMonitorType" => match self.input(data) {
                Some(name) => {
                    let kind = data["monitorType"].as_str().unwrap_or_default().to_string();
                    self.monitor_types.insert(name, kind);
                    Reply::ok(None)
                }
                None => Reply::not_found("source"),
            },
            "GetInputAudioMonitorType" => match self.input(data) {
                Some(name) => {
                    let kind = self
                        .monitor_types
                        .get(&name)
                        .cloned()
                        .unwrap_or_else(|| "OBS_MONITORING_TYPE_NONE".into());
                    Reply::data(json!({"monitorType": kind}))
                }
                None => Reply::not_found("source"),
            },
            "OpenInputPropertiesDialog" => match self.input(data) {
                Some(name) => {
                    self.opened_dialogs.push(name);
                    Reply::ok(None)
                }
                None => Reply::not_found("source"),
            },
            "TriggerMediaInputAction" => self.trigger_media_input_action(data, now),
            "GetMediaInputStatus" => self.get_media_input_status(data, now),
            "SetMediaInputCursor" => self.set_media_input_cursor(data, now),
            _ => Reply::no(status::UNKNOWN_REQUEST_TYPE, "Unknown request type."),
        }
    }

    fn get_scene_list(&self) -> Reply {
        let mut scenes = self.scene_list();
        scenes.reverse(); // OBS lists the bottom scene first
        let (preview, preview_uuid) = if self.studio_mode {
            (json!(self.preview_scene), json!(id(&self.preview_scene)))
        } else {
            (Value::Null, Value::Null)
        };
        Reply::data(json!({
            "currentProgramSceneName": self.current_scene,
            "currentProgramSceneUuid": id(&self.current_scene),
            "currentPreviewSceneName": preview,
            "currentPreviewSceneUuid": preview_uuid,
            "scenes": scenes,
        }))
    }

    fn set_current_program_scene(&mut self, data: &Value) -> Reply {
        let name = match data.get("sceneName") {
            Some(Value::String(name)) => name.clone(),
            Some(other) => other.to_string(),
            None => match data.get("sceneUuid").and_then(Value::as_str) {
                Some(uuid) => self
                    .scenes
                    .iter()
                    .find(|scene| id(scene) == uuid)
                    .cloned()
                    .unwrap_or_default(),
                None => return Reply::missing("sceneName"),
            },
        };
        if !self.scenes.contains(&name) {
            return Reply::no(
                status::RESOURCE_NOT_FOUND,
                format!("No source was found by the name of `{name}`."),
            );
        }
        if name == self.current_scene {
            return Reply::ok(None);
        }
        Reply::ok(None).with(self.set_scene(&name))
    }

    fn get_special_inputs(&self) -> Reply {
        let mut special = json!({
            "desktop1": null, "desktop2": null, "mic1": null, "mic2": null, "mic3": null, "mic4": null,
        });
        if self.has_input("Desktop Audio") {
            special["desktop1"] = json!("Desktop Audio");
        }
        if self.has_input(&self.mic) {
            special["mic1"] = json!(self.mic);
        }
        Reply::data(special)
    }

    /// An input's list property: only a sound capture's device list is faked.
    fn list_items(&self, data: &Value) -> Reply {
        if self.input(data).is_none() {
            return Reply::not_found("source");
        }
        if data["propertyName"] != "device_id" {
            return Reply::data(json!({"propertyItems": []}));
        }
        let items: Vec<Value> = self
            .sound_outputs
            .iter()
            .map(|name| json!({"itemName": name, "itemValue": id(name), "itemEnabled": true}))
            .collect();
        Reply::data(json!({"propertyItems": items}))
    }

    fn get_input_list(&self, data: &Value) -> Reply {
        let wanted = data["inputKind"].as_str();
        let inputs: Vec<Value> = self
            .inputs
            .iter()
            .filter(|(_, kind)| wanted.is_none_or(|wanted| wanted == kind))
            .map(|(name, kind)| {
                json!({
                    "inputName": name,
                    "inputUuid": id(name),
                    "inputKind": kind,
                    "unversionedInputKind": kind,
                })
            })
            .collect();
        Reply::data(json!({"inputs": inputs}))
    }

    fn get_input_volume(&self, data: &Value) -> Reply {
        let Some(name) = self.input(data) else {
            return Reply::not_found("source");
        };
        if SILENT_KINDS.contains(&self.kind_of(&name)) {
            return Reply::no(
                status::INVALID_RESOURCE_STATE,
                "The input does not support audio.",
            );
        }
        let db = self.volumes[&name];
        Reply::data(json!({"inputVolumeDb": db, "inputVolumeMul": 10f64.powf(db / 20.0)}))
    }

    fn set_input_volume(&mut self, data: &Value) -> Reply {
        let Some(name) = self.input(data) else {
            return Reply::not_found("source");
        };
        let db = if let Some(mul) = data.get("inputVolumeMul") {
            let Some(mul) = mul.as_f64() else {
                return Reply::no(
                    status::INVALID_REQUEST_FIELD_TYPE,
                    "inputVolumeMul must be a number.",
                );
            };
            if mul <= 0.0 {
                -100.0
            } else {
                20.0 * mul.log10()
            }
        } else if let Some(db) = data.get("inputVolumeDb") {
            let Some(db) = db.as_f64() else {
                return Reply::no(
                    status::INVALID_REQUEST_FIELD_TYPE,
                    "inputVolumeDb must be a number.",
                );
            };
            db
        } else {
            self.volumes[&name]
        };
        let db = db.clamp(-100.0, 26.0); // OBS's own limits
        self.volumes.insert(name.clone(), db);
        Reply::ok(None).with(vec![emit(
            "InputVolumeChanged",
            Events::INPUTS,
            json!({
                "inputName": name,
                "inputUuid": id(&name),
                "inputVolumeMul": 10f64.powf(db / 20.0),
                "inputVolumeDb": db,
            }),
        )])
    }

    fn set_input_mute(&mut self, data: &Value) -> Reply {
        let Some(name) = self.input(data) else {
            return Reply::not_found("source");
        };
        let Some(muted) = data.get("inputMuted") else {
            return Reply::missing("inputMuted");
        };
        let muted = muted.as_bool().unwrap_or(false);
        if self.muted[&name] == muted {
            return Reply::ok(None);
        }
        Reply::ok(None).with(self.set_muted(&name, muted))
    }

    fn filter(&self, data: &Value) -> Option<(String, usize)> {
        let source = data["sourceName"].as_str()?;
        let name = data["filterName"].as_str()?;
        let index = self
            .filters
            .get(source)?
            .iter()
            .position(|(filter, _)| filter == name)?;
        Some((source.to_string(), index))
    }

    fn get_source_filter_list(&self, data: &Value) -> Reply {
        let Some(filters) = data["sourceName"]
            .as_str()
            .and_then(|source| self.filters.get(source))
        else {
            return Reply::not_found("source");
        };
        let listed: Vec<Value> = filters
            .iter()
            .enumerate()
            .map(|(index, (name, enabled))| {
                json!({"filterName": name, "filterEnabled": enabled, "filterIndex": index, "filterKind": "fake"})
            })
            .collect();
        Reply::data(json!({"filters": listed}))
    }

    fn get_current_preview_scene(&self) -> Reply {
        if !self.studio_mode {
            return studio_mode_off();
        }
        let scene = &self.preview_scene;
        Reply::data(json!({
            "sceneName": scene,
            "sceneUuid": id(scene),
            "currentPreviewSceneName": scene,
            "currentPreviewSceneUuid": id(scene),
        }))
    }

    fn get_scene_transition_list(&self) -> Reply {
        let transitions: Vec<Value> = self
            .transitions
            .iter()
            .map(|(name, kind)| json!({"transitionName": name, "transitionUuid": id(name), "transitionKind": kind}))
            .collect();
        let kind = self
            .transitions
            .iter()
            .find(|(name, _)| *name == self.transition)
            .map(|(_, kind)| kind.clone())
            .unwrap_or_default();
        Reply::data(json!({
            "currentSceneTransitionName": self.transition,
            "currentSceneTransitionUuid": id(&self.transition),
            "currentSceneTransitionKind": kind,
            "transitions": transitions,
        }))
    }

    fn item(&self, data: &Value) -> Option<(String, String)> {
        let scene = self.scene(data)?;
        let number = data["sceneItemId"].as_u64()?;
        let source = self.items[&scene]
            .iter()
            .find(|item| item.id == number)?
            .source
            .clone();
        Some((scene, source))
    }

    fn get_scene_item_list(&self, data: &Value) -> Reply {
        let Some(scene) = self.scene(data) else {
            return Reply::not_found("scene");
        };
        let items: Vec<Value> = self.items[&scene]
            .iter()
            .enumerate()
            .map(|(index, item)| {
                json!({
                    "sceneItemId": item.id,
                    "sourceName": item.source,
                    "sourceUuid": id(&item.source),
                    "sceneItemEnabled": item.enabled,
                    "sceneItemIndex": index,
                })
            })
            .collect();
        Reply::data(json!({"sceneItems": items}))
    }

    fn get_scene_item_id(&self, data: &Value) -> Reply {
        let found = self.scene(data).and_then(|scene| {
            let source = data["sourceName"].as_str()?;
            self.items[&scene]
                .iter()
                .find(|item| item.source == source)
                .map(|item| item.id)
        });
        match found {
            Some(number) => Reply::data(json!({"sceneItemId": number})),
            None => Reply::not_found("scene item"),
        }
    }

    fn set_scene_item_enabled(&mut self, data: &Value) -> Reply {
        let Some((scene, source)) = self.item(data) else {
            return Reply::not_found("scene item");
        };
        let Some(enabled) = data.get("sceneItemEnabled") else {
            return Reply::missing("sceneItemEnabled");
        };
        let enabled = enabled.as_bool().unwrap_or(false);
        if self.visible(&scene, &source) == enabled {
            return Reply::ok(None);
        }
        Reply::ok(None).with(self.set_item_enabled(&scene, &source, enabled))
    }

    fn create_scene_item(&mut self, data: &Value) -> Reply {
        let scene = self.scene(data);
        let source = data["sourceName"].as_str().unwrap_or_default().to_string();
        let Some(scene) = scene.filter(|_| self.has_input(&source)) else {
            return Reply::not_found("source");
        };
        let number = self.next_item_id();
        let enabled = data["sceneItemEnabled"].as_bool().unwrap_or(true);
        let items = self.items.entry(scene).or_default();
        match items.iter_mut().find(|item| item.source == source) {
            Some(item) => {
                item.id = number;
                item.enabled = enabled;
            }
            None => items.push(Item {
                source,
                id: number,
                enabled,
            }),
        }
        Reply::data(json!({"sceneItemId": number}))
    }

    fn get_stream_status(&self, now: Instant) -> Reply {
        let duration = self
            .stream_started
            .map(|started| now.duration_since(started).as_millis() as u64)
            .unwrap_or(0);
        let (hours, rest) = (duration / 3_600_000, duration % 3_600_000);
        let (minutes, rest) = (rest / 60_000, rest % 60_000);
        let (seconds, millis) = (rest / 1000, rest % 1000);
        let frames = self.dropped_frames.max(duration * 30 / 1000); // 30 frames a second
        Reply::data(json!({
            "outputActive": self.streaming,
            "outputReconnecting": false,
            "outputTimecode": format!("{hours:02}:{minutes:02}:{seconds:02}.{millis:03}"),
            "outputDuration": duration,
            "outputCongestion": 0.0,
            "outputBytes": duration * self.bytes_per_second / 1000,
            "outputSkippedFrames": if self.streaming { self.dropped_frames } else { 0 },
            "outputTotalFrames": if self.streaming { frames } else { 0 },
        }))
    }

    fn start_stream(&mut self, now: Instant) -> Reply {
        if self.streaming || self.going_live {
            return Reply::no(
                status::OUTPUT_RUNNING,
                "The stream output is already running.",
            );
        }
        // Like OBS: "starting" at once, live once the service answers
        self.going_live = true;
        let starting = output_state("stream", "OBS_WEBSOCKET_OUTPUT_STARTING", false);
        let mut reply = Reply::ok(None).with(vec![starting]);
        if self.go_live.is_zero() {
            reply.events.extend(self.finish(Later::GoLive, now));
        } else {
            reply.later.push((self.go_live, Later::GoLive));
        }
        reply
    }

    fn create_input(&mut self, data: &Value) -> Reply {
        let Some(scene) = self.scene(data) else {
            return Reply::not_found("scene");
        };
        let name = data["inputName"].as_str().unwrap_or_default().to_string();
        if name.is_empty() || self.has_input(&name) {
            return Reply::no(
                status::RESOURCE_ALREADY_EXISTS,
                "A source by that name already exists.",
            );
        }
        let kind = data["inputKind"].as_str().unwrap_or_default().to_string();
        self.inputs.push((name.clone(), kind));
        self.muted.insert(name.clone(), false);
        self.levels.insert(name.clone(), 0.0);
        self.volumes.insert(name.clone(), 0.0);
        self.filters.insert(name.clone(), Vec::new());
        let settings = data["inputSettings"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        self.input_settings.insert(name.clone(), settings);
        let number = self.next_item_id();
        let enabled = data["sceneItemEnabled"].as_bool().unwrap_or(true);
        self.items.entry(scene).or_default().push(Item {
            source: name.clone(),
            id: number,
            enabled,
        });
        Reply::data(json!({"inputUuid": id(&name), "sceneItemId": number}))
    }

    fn trigger_media_input_action(&mut self, data: &Value, now: Instant) -> Reply {
        let Some(name) = self.input(data) else {
            return Reply::not_found("source");
        };
        let file = self
            .input_settings
            .get(&name)
            .and_then(|settings| settings.get("local_file"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let action = data["mediaAction"].as_str().unwrap_or_default().to_string();
        self.media_actions
            .push((name.clone(), file, action.clone()));
        let mut events = vec![emit(
            "MediaInputActionTriggered",
            Events::MEDIA_INPUTS,
            json!({"inputName": name, "inputUuid": id(&name), "mediaAction": action}),
        )];
        if action.ends_with("RESTART") || action.ends_with("PLAY") {
            events.extend(self.start_media(&name, now));
        } else if action.ends_with("STOP") {
            self.media_states
                .insert(name, "OBS_MEDIA_STATE_STOPPED".into());
        }
        Reply::ok(None).with(events)
    }

    /// Jump within a playing media source: recorded as a `CURSOR <ms>` media action.
    fn set_media_input_cursor(&mut self, data: &Value, now: Instant) -> Reply {
        let Some(name) = self.input(data) else {
            return Reply::not_found("source");
        };
        let Some(cursor) = data["mediaCursor"].as_u64() else {
            return Reply::missing("mediaCursor");
        };
        let file = self
            .input_settings
            .get(&name)
            .and_then(|settings| settings.get("local_file"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        self.media_actions
            .push((name.clone(), file, format!("CURSOR {cursor}")));
        let started = now
            .checked_sub(std::time::Duration::from_millis(cursor))
            .unwrap_or(now);
        self.media_started.insert(name, started);
        Reply::ok(None)
    }

    fn get_media_input_status(&self, data: &Value, now: Instant) -> Reply {
        let Some(name) = self.input(data) else {
            return Reply::not_found("source");
        };
        let state = self
            .media_states
            .get(&name)
            .cloned()
            .unwrap_or_else(|| "OBS_MEDIA_STATE_NONE".into());
        let (mut duration, mut cursor) = (Value::Null, Value::Null);
        if state == "OBS_MEDIA_STATE_PLAYING" || state == "OBS_MEDIA_STATE_ENDED" {
            let length = self.media_lengths.get(&name).copied().unwrap_or(4000);
            let started = self.media_started.get(&name).copied().unwrap_or(now);
            let played = now.duration_since(started).as_millis() as u64;
            duration = json!(length);
            cursor = json!(if state == "OBS_MEDIA_STATE_ENDED" {
                length
            } else {
                length.min(played)
            });
        }
        Reply::data(json!({"mediaState": state, "mediaDuration": duration, "mediaCursor": cursor}))
    }

    // The Aitum Vertical plugin (vendor "aitum-vertical-canvas"), as its source
    // answers: every answer carries "success"; its news comes as VendorEvent.

    fn call_vendor_request(&mut self, data: &Value) -> Reply {
        if data["vendorName"].as_str() != Some(VERTICAL_VENDOR) || self.vertical_scenes.is_empty() {
            return Reply::no(
                status::RESOURCE_NOT_FOUND,
                "No vendor was found by that name.",
            );
        }
        let kind = data["requestType"].as_str().unwrap_or_default().to_string();
        let asked = &data["requestData"];
        let mut events = Vec::new();
        let answer = match kind.as_str() {
            "version" => json!({"version": "1.6.8", "success": true}),
            "get_scenes" => {
                let scenes: Vec<Value> = self
                    .vertical_scenes
                    .iter()
                    .map(|name| json!({"name": name}))
                    .collect();
                json!({"scenes": scenes, "success": true})
            }
            "current_scene" => json!({"scene": self.vertical_scene, "success": true}),
            "switch_scene" => {
                let name = asked["scene"].as_str().unwrap_or_default().to_string();
                if name.is_empty() {
                    json!({"error": "'scene' not set", "success": false})
                } else {
                    // An unknown scene changes nothing, and the plugin still says success
                    if self.vertical_scenes.contains(&name) && name != self.vertical_scene {
                        let old = std::mem::replace(&mut self.vertical_scene, name.clone());
                        events.push(World::vertical_event(
                            "switch_scene",
                            json!({"old_scene": old, "new_scene": name}),
                        ));
                    }
                    json!({"success": true})
                }
            }
            "status" => json!({
                "streaming": self.vertical_streaming,
                "recording": self.vertical_recording,
                "backtrack": self.vertical_backtrack,
                "virtual_camera": false,
                "success": true,
            }),
            "start_streaming" => {
                if !self.vertical_streaming {
                    self.vertical_streaming = true;
                    events.push(World::vertical_event("streaming_starting", Value::Null));
                    events.push(World::vertical_event("streaming_started", Value::Null));
                }
                json!({"success": true})
            }
            "stop_streaming" => {
                if self.vertical_streaming {
                    self.vertical_streaming = false;
                    events.push(World::vertical_event("streaming_stopping", Value::Null));
                    events.push(World::vertical_event(
                        "streaming_stopped",
                        json!({"code": 0, "last_error": ""}),
                    ));
                }
                json!({"success": true})
            }
            "toggle_recording" => {
                self.vertical_recording = !self.vertical_recording;
                events.push(if self.vertical_recording {
                    World::vertical_event("recording_started", Value::Null)
                } else {
                    World::vertical_event("recording_stopped", json!({"code": 0, "last_error": ""}))
                });
                json!({"success": true})
            }
            "save_backtrack" => {
                if self.vertical_backtrack {
                    events.push(World::vertical_event("backtrack_saving", Value::Null));
                    self.vertical_clips += 1;
                    events.push(World::vertical_event("backtrack_saved", Value::Null));
                }
                json!({"success": true})
            }
            _ => {
                return Reply::no(
                    status::RESOURCE_NOT_FOUND,
                    "No request was found by that name.",
                )
            }
        };
        Reply::data(
            json!({"vendorName": VERTICAL_VENDOR, "requestType": kind, "responseData": answer}),
        )
        .with(events)
    }
}

fn studio_mode_off() -> Reply {
    Reply::no(status::STUDIO_MODE_NOT_ACTIVE, "Studio mode is not active.")
}

fn output_state(output: &str, state: &str, active: bool) -> Emit {
    let kind = if output == "stream" {
        "StreamStateChanged"
    } else {
        "RecordStateChanged"
    };
    emit(
        kind,
        Events::OUTPUTS,
        json!({"outputActive": active, "outputState": state}),
    )
}
