//! The stand-in OBS against real OBS (plan 8.15): each request the app sends goes to both,
//! set up alike, and every answer the stand-in gives must be one real OBS could give: the
//! same refusal code, and every field the stand-in sends present in real OBS's answer with
//! the same kind of value. So the stand-in can't share the client's wrong ideas.
//!
//! Runs only when REAL_OBS_URL names a real OBS 30 with its WebSocket server on and no
//! password (GitHub's "Real OBS" job starts one on a virtual screen); otherwise it passes
//! with a note, so the normal checks stay offline.

use deck_obs::fake::DEFAULT_SCENES;
use deck_obs::{Client, Events, FakeObs, FakeOptions, RequestError};
use serde_json::{json, Value};

/// Linux's own kinds for the stand-in's three sources: two with sound, one without.
const INPUTS: [(&str, &str); 3] = [
    ("Desktop Audio", "pulse_output_capture"),
    ("Mic/Aux", "pulse_input_capture"),
    ("Webcam", "color_source_v3"),
];

/// What a request came back with, in a form both OBSes can be compared by.
#[derive(Debug)]
enum Answer {
    Done(Value),
    Refused(u64),
}

async fn ask(obs: &Client, request: &str, data: &Value) -> Answer {
    match obs.call(request, data.clone()).await {
        Ok(value) => Answer::Done(value),
        Err(RequestError::Refused { code, .. }) => Answer::Refused(code),
        Err(other) => panic!("{request}: {other:?}"),
    }
}

/// The kind of a JSON value, for comparing shapes.
fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "nothing",
        Value::Bool(_) => "true or false",
        Value::Number(_) => "a number",
        Value::String(_) => "words",
        Value::Array(_) => "a list",
        Value::Object(_) => "a set of fields",
    }
}

/// Fields the stand-in sends as OBS 31 and 32 do, which OBS 30 doesn't: the ids, and the
/// short scene names. The app uses each only when it is there, and falls back to names.
fn newer_than_obs_30(name: &str) -> bool {
    name.ends_with("Uuid") || name == "sceneName"
}

/// Where the stand-in's answer has a field real OBS's lacks, or one of another kind. Real
/// OBS sending nothing where the stand-in sends a value is fine: it does that when, say,
/// no mic is set up, and the app copes.
fn differences(fake: &Value, real: &Value, at: &str, found: &mut Vec<String>) {
    if kind(fake) != kind(real) && !fake.is_null() && !real.is_null() {
        found.push(format!(
            "{at}: the stand-in sends {}, real OBS {}",
            kind(fake),
            kind(real)
        ));
        return;
    }
    match (fake, real) {
        (Value::Object(fake), Value::Object(real)) => {
            for (name, value) in fake {
                match real.get(name) {
                    Some(other) => differences(value, other, &format!("{at}.{name}"), found),
                    None if newer_than_obs_30(name) => {}
                    None => found.push(format!("{at}.{name}: real OBS doesn't send it")),
                }
            }
        }
        (Value::Array(fake), Value::Array(real)) => {
            if let (Some(first), Some(other)) = (fake.first(), real.first()) {
                differences(first, other, &format!("{at}[0]"), found);
            }
        }
        _ => {}
    }
}

/// Real OBS made to look like the stand-in: its five scenes, each holding the three
/// sources, and the mic's two filters.
async fn set_up_like_the_stand_in(obs: &Client) {
    let before = obs.call("GetSceneList", Value::Null).await.unwrap();
    // Bottom first, as OBS lists them; created top first so they end up in this order
    for scene in DEFAULT_SCENES {
        let _ = obs.call("CreateScene", json!({ "sceneName": scene })).await;
    }
    let first = DEFAULT_SCENES[0];
    obs.call("SetCurrentProgramScene", json!({ "sceneName": first }))
        .await
        .unwrap();
    for old in before["scenes"].as_array().into_iter().flatten() {
        let name = old["sceneName"].as_str().unwrap_or_default();
        if !DEFAULT_SCENES.contains(&name) {
            let _ = obs.call("RemoveScene", json!({ "sceneName": name })).await;
        }
    }
    for (name, kind) in INPUTS {
        let _ = obs
            .call(
                "CreateInput",
                json!({ "sceneName": first, "inputName": name, "inputKind": kind }),
            )
            .await;
        for scene in &DEFAULT_SCENES[1..] {
            let _ = obs
                .call(
                    "CreateSceneItem",
                    json!({ "sceneName": scene, "sourceName": name }),
                )
                .await;
        }
    }
    // Real OBS keeps what an earlier run changed: back to how the stand-in starts
    for (name, _) in INPUTS {
        let _ = obs
            .call(
                "SetInputMute",
                json!({ "inputName": name, "inputMuted": false }),
            )
            .await;
        let _ = obs
            .call(
                "SetInputVolume",
                json!({ "inputName": name, "inputVolumeDb": 0.0 }),
            )
            .await;
    }
    let _ = obs
        .call(
            "SetStudioModeEnabled",
            json!({ "studioModeEnabled": false }),
        )
        .await;
    for (filter, filter_kind, enabled) in [
        ("Noise Suppression", "noise_suppress_filter_v2", true),
        ("Compressor", "compressor_filter", false),
    ] {
        let _ = obs
            .call(
                "CreateSourceFilter",
                json!({ "sourceName": "Mic/Aux", "filterName": filter, "filterKind": filter_kind }),
            )
            .await;
        obs.call(
            "SetSourceFilterEnabled",
            json!({ "sourceName": "Mic/Aux", "filterName": filter, "filterEnabled": enabled }),
        )
        .await
        .unwrap();
    }
}

/// The requests the app sends, in an order that leaves both OBSes alike after each.
fn requests() -> Vec<(&'static str, Value)> {
    vec![
        ("GetVersion", Value::Null),
        ("GetSceneList", Value::Null),
        ("GetCurrentProgramScene", Value::Null),
        ("SetCurrentProgramScene", json!({ "sceneName": "Gameplay" })),
        ("GetCurrentProgramScene", Value::Null),
        (
            "SetCurrentProgramScene",
            json!({ "sceneName": "No such scene" }),
        ),
        ("GetInputList", Value::Null),
        ("GetSpecialInputs", Value::Null),
        ("GetInputMute", json!({ "inputName": "Mic/Aux" })),
        (
            "SetInputMute",
            json!({ "inputName": "Mic/Aux", "inputMuted": true }),
        ),
        ("GetInputMute", json!({ "inputName": "Mic/Aux" })),
        ("ToggleInputMute", json!({ "inputName": "Mic/Aux" })),
        ("GetInputMute", json!({ "inputName": "Nobody" })),
        ("GetInputVolume", json!({ "inputName": "Desktop Audio" })),
        (
            "SetInputVolume",
            json!({ "inputName": "Desktop Audio", "inputVolumeDb": -6.0 }),
        ),
        ("GetInputVolume", json!({ "inputName": "Desktop Audio" })),
        ("GetInputVolume", json!({ "inputName": "Webcam" })),
        (
            "GetInputAudioMonitorType",
            json!({ "inputName": "Mic/Aux" }),
        ),
        ("GetSceneItemList", json!({ "sceneName": "Gameplay" })),
        (
            "GetSceneItemId",
            json!({ "sceneName": "Gameplay", "sourceName": "Webcam" }),
        ),
        (
            "GetSceneItemId",
            json!({ "sceneName": "Gameplay", "sourceName": "Nobody" }),
        ),
        ("GetSourceFilterList", json!({ "sourceName": "Mic/Aux" })),
        ("GetInputSettings", json!({ "inputName": "Nobody" })),
        (
            "PressInputPropertiesButton",
            json!({ "inputName": "Mic/Aux", "propertyName": "refreshnocache" }),
        ),
        (
            "GetSourceFilter",
            json!({ "sourceName": "Mic/Aux", "filterName": "Compressor" }),
        ),
        ("GetSceneTransitionList", Value::Null),
        ("GetStudioModeEnabled", Value::Null),
        ("SetStudioModeEnabled", json!({ "studioModeEnabled": true })),
        ("GetCurrentPreviewScene", Value::Null),
        ("SetCurrentPreviewScene", json!({ "sceneName": "BRB" })),
        ("GetCurrentPreviewScene", Value::Null),
        (
            "SetStudioModeEnabled",
            json!({ "studioModeEnabled": false }),
        ),
        ("GetCurrentPreviewScene", Value::Null),
        ("GetStreamStatus", Value::Null),
        ("GetRecordStatus", Value::Null),
        ("GetReplayBufferStatus", Value::Null),
        ("GetStats", Value::Null),
    ]
}

/// The values that must match too, beyond the shape: what the app reads to show things.
fn same_values(request: &str, fake: &Value, real: &Value) -> Vec<String> {
    let fields: &[&str] = match request {
        "GetCurrentProgramScene" => &["currentProgramSceneName", "sceneName"],
        "GetCurrentPreviewScene" => &["currentPreviewSceneName"],
        "GetInputMute" | "ToggleInputMute" => &["inputMuted"],
        "GetInputVolume" => &["inputVolumeDb"],
        "GetStudioModeEnabled" => &["studioModeEnabled"],
        "GetStreamStatus" => &["outputActive"],
        "GetRecordStatus" => &["outputActive", "outputPaused"],
        "GetSceneItemId" => &["sceneItemId"],
        "GetSourceFilter" => &["filterEnabled", "filterIndex"],
        _ => &[],
    };
    let mut found: Vec<String> = fields
        .iter()
        .filter(|field| fake.get(**field).is_some() && real.get(**field).is_some())
        .filter(|field| {
            let (a, b) = (&fake[**field], &real[**field]);
            // Volumes in dB as floats: close enough is the same
            match (a.as_f64(), b.as_f64()) {
                (Some(a), Some(b)) => (a - b).abs() > 0.01,
                _ => a != b,
            }
        })
        .map(|field| {
            format!(
                "{field}: the stand-in says {}, real OBS {}",
                fake[*field], real[*field]
            )
        })
        .collect();
    if request == "GetSceneList" {
        let names = |v: &Value| -> Vec<Value> {
            v["scenes"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|s| s["sceneName"].clone())
                .collect()
        };
        if names(fake) != names(real) {
            found.push(format!(
                "scenes: the stand-in lists {:?}, real OBS {:?}",
                names(fake),
                names(real)
            ));
        }
    }
    found
}

#[tokio::test]
async fn the_stand_in_answers_as_real_obs_does() {
    let Ok(url) = std::env::var("REAL_OBS_URL") else {
        eprintln!("No real OBS here (REAL_OBS_URL isn't set): nothing to compare");
        return;
    };
    let real = Client::connect(&url, None, Events::NONE)
        .await
        .expect("real OBS answers at REAL_OBS_URL");
    set_up_like_the_stand_in(&real).await;
    // The stand-in keeps its scenes top first, as OBS's list shows them; GetSceneList
    // gives them bottom first
    let listed = real.call("GetSceneList", Value::Null).await.unwrap();
    let mut scenes: Vec<String> = listed["scenes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| s["sceneName"].as_str().unwrap_or_default().to_string())
        .collect();
    scenes.reverse();
    let fake_obs = FakeObs::with(FakeOptions {
        scenes,
        inputs: INPUTS
            .iter()
            .map(|(n, k)| (n.to_string(), k.to_string()))
            .collect(),
        ..FakeOptions::default()
    })
    .await
    .unwrap();
    let current = real
        .call("GetCurrentProgramScene", Value::Null)
        .await
        .unwrap();
    fake_obs.set_scene(
        current["currentProgramSceneName"]
            .as_str()
            .unwrap_or_default(),
    );
    // OBS without a replay buffer set up refuses to say how it is: the stand-in's way to
    // say so in the app's tests (core/tests/live.rs), checked here against the real code
    fake_obs.world().refusals.insert(
        "GetReplayBufferStatus".into(),
        (604, "Replay buffer is not available.".into()),
    );
    let fake = Client::connect(&fake_obs.url(), None, Events::NONE)
        .await
        .unwrap();

    let mut problems = Vec::new();
    for (request, data) in requests() {
        let said = format!("{request} {data}");
        let (a, b) = (
            ask(&fake, request, &data).await,
            ask(&real, request, &data).await,
        );
        // Real OBS makes some changes on its own window's turn, a moment later
        if request.starts_with("Set") || request.starts_with("Toggle") {
            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        }
        if std::env::var("REAL_OBS_SHOW").is_ok() {
            eprintln!("{said}\n  stand-in: {a:?}\n  real:     {b:?}");
        }
        match (a, b) {
            (Answer::Done(a), Answer::Done(b)) => {
                let mut found = Vec::new();
                differences(&a, &b, "", &mut found);
                found.extend(same_values(request, &a, &b));
                problems.extend(found.into_iter().map(|f| format!("{said}: {f}")));
            }
            (Answer::Refused(a), Answer::Refused(b)) if a == b => {}
            (a, b) => problems.push(format!("{said}: the stand-in {a:?}, real OBS {b:?}")),
        }
    }
    eprintln!(
        "Compared {} requests with OBS {}",
        requests().len(),
        real.obs_version()
    );
    // "Connected to OBS 30.0.2" on the Home page: the number has to come through
    if real.obs_version().is_empty() {
        problems.push("the client found no OBS version".into());
    }
    assert!(
        problems.is_empty(),
        "The stand-in answers differently from real OBS:\n{}",
        problems.join("\n")
    );
}
