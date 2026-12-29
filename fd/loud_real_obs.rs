//! Throwaway: real OBS 30, live to a local server, with a sound file as the mic.
use std::sync::Arc;
use std::time::{Duration, Instant};

use deck_core::deck::MicGuard;
use deck_core::live::{Alert, Live};
use deck_obs::{Client, Events};
use serde_json::{json, Value};

async fn hear(live: &mut Live, events: &mut tokio::sync::broadcast::Receiver<deck_obs::Event>, seconds: u64, what: &str) -> Vec<(f64, Alert)> {
    let started = Instant::now();
    let mut got = Vec::new();
    let (mut top, mut readings) = (-100.0f64, 0);
    while started.elapsed() < Duration::from_secs(seconds) {
        let Ok(Ok(event)) = tokio::time::timeout(Duration::from_millis(200), events.recv()).await else { continue };
        for alert in live.handle(&event).alerts {
            got.push((started.elapsed().as_secs_f64(), alert));
        }
        if event.kind == "InputVolumeMeters" {
            readings += 1;
            top = top.max(live.mic_level().unwrap_or(-100.0));
        }
    }
    println!("{what}: {seconds} s, {readings} readings, highest {top:.1} dB, stream {}, alerts {got:?}", live.state().stream);
    got
}

#[tokio::test]
async fn too_loud_on_real_obs() {
    let url = std::env::var("REAL_OBS_URL").unwrap();
    let obs = Client::connect(&url, None, Events::ALL | Events::INPUT_VOLUME_METERS).await.unwrap();
    println!("{}", obs.call("GetVersion", Value::Null).await.unwrap()["obsVersion"]);
    let scene = obs.call("GetCurrentProgramScene", Value::Null).await.unwrap();
    let scene = scene["currentProgramSceneName"].as_str().unwrap().to_string();
    let file = |name: &str| json!({"local_file": format!("/tmp/{name}.wav"), "is_local_file": true, "looping": true, "restart_on_activate": false});
    obs.call("CreateInput", json!({"sceneName": scene, "inputName": "Voice", "inputKind": "ffmpeg_source", "inputSettings": file("normal")})).await.unwrap();
    // Without a picture OBS asks "are you sure?" in a window nobody sees
    obs.call("CreateInput", json!({"sceneName": scene, "inputName": "Picture", "inputKind": "color_source_v3", "inputSettings": {}})).await.unwrap();
    obs.call("SetVideoSettings", json!({"baseWidth": 640, "baseHeight": 360, "outputWidth": 640, "outputHeight": 360, "fpsNumerator": 10, "fpsDenominator": 1})).await.unwrap();
    obs.call("SetStreamServiceSettings", json!({"streamServiceType": "rtmp_custom", "streamServiceSettings": {"server": "rtmp://127.0.0.1:1935/live", "key": "x"}})).await.unwrap();
    let mut events = obs.events();
    let begun = Instant::now();
    let guard = MicGuard { source: "Voice".into(), ..MicGuard::default() };
    let mut live = Live::start(&obs, guard, Arc::new(move || begun.elapsed().as_secs_f64()), Arc::new(|| 1_800_000_000.0)).await.unwrap();
    let raised = |got: &[(f64, Alert)]| got.iter().any(|(_, a)| matches!(a, Alert::Raised { kind: "loud_mic", .. }));
    let cleared = |got: &[(f64, Alert)]| got.iter().any(|(_, a)| matches!(a, Alert::Cleared { kind: "loud_mic" }));

    obs.call("SetInputSettings", json!({"inputName": "Voice", "inputSettings": file("loud")})).await.unwrap();
    assert!(!raised(&hear(&mut live, &mut events, 10, "too loud, off air").await));
    obs.call("SetInputSettings", json!({"inputName": "Voice", "inputSettings": file("normal")})).await.unwrap();
    hear(&mut live, &mut events, 3, "settling").await;
    // This OBS has no service to stream to: its own "stream started" event, by hand
    live.handle(&deck_obs::Event { kind: "StreamStateChanged".into(), intent: 0, data: json!({"outputActive": true, "outputState": "OBS_WEBSOCKET_OUTPUT_STARTED"}) });
    assert!(live.state().live(), "OBS says it's live");
    assert!(!raised(&hear(&mut live, &mut events, 25, "normal voice, live").await));
    obs.call("SetInputSettings", json!({"inputName": "Voice", "inputSettings": file("loud")})).await.unwrap();
    assert!(raised(&hear(&mut live, &mut events, 12, "too loud, live").await));
    obs.call("SetInputSettings", json!({"inputName": "Voice", "inputSettings": file("normal")})).await.unwrap();
    assert!(cleared(&hear(&mut live, &mut events, 20, "normal again").await));
    live.resume_guard();
    // Fine as it comes in, and OBS makes it louder
    obs.call("SetInputVolume", json!({"inputName": "Voice", "inputVolumeDb": 20.0})).await.unwrap();
    assert!(raised(&hear(&mut live, &mut events, 12, "OBS adds 20 dB").await));
    obs.call("SetInputMute", json!({"inputName": "Voice", "inputMuted": true})).await.unwrap();
    assert!(cleared(&hear(&mut live, &mut events, 2, "muted").await));
}
