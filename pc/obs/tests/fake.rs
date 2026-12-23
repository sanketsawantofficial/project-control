//! The stand-in OBS behaves like OBS, not like our hopes: Studio Mode and its preview,
//! transitions, the stream and its numbers, sound pads, monitoring, the mic settings
//! window, the vertical canvas (the twin of tests/test_fake_obs.py).

mod common;

use std::time::Duration;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use common::{connected, quiet, refused, scene, Heard};
use deck_obs::{Client, Events, FakeObs, FakeOptions};
use serde_json::{json, Value};

fn states(events: &[(String, Value)]) -> Vec<(String, bool)> {
    events
        .iter()
        .map(|(_, e)| {
            (
                e["outputState"].as_str().unwrap().to_string(),
                e["outputActive"].as_bool().unwrap(),
            )
        })
        .collect()
}

#[test]
fn every_request_and_event_in_the_build_guide_is_known() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let guide = std::fs::read_to_string(format!("{root}/docs/design/build-guide.md")).unwrap();
    let table = guide
        .split("| Request or event | Why |")
        .nth(1)
        .and_then(|rest| rest.split("\n\n").next())
        .expect("the build guide lists the OBS requests");
    let names: Vec<&str> = table
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|name| name.starts_with(|c: char| c.is_ascii_uppercase()))
        .collect();
    assert!(names.len() >= 20);
    let source = std::fs::read_to_string(format!("{root}/pc/obs/src/fake/world.rs")).unwrap();
    for name in names {
        assert!(
            source.contains(&format!("\"{name}\"")),
            "the stand-in OBS doesn't know {name}"
        );
    }
}

#[tokio::test]
async fn the_stream_service_comes_with_its_key_as_obs_sends_it() {
    // OBS hands out the stream key with the service. The app must take it out before
    // anything leaves the PC; the stand-in sends it, so tests can prove that it does.
    let (fake, obs) = connected().await;
    let answer = obs
        .call("GetStreamServiceSettings", Value::Null)
        .await
        .unwrap();
    assert_eq!(answer["streamServiceType"], "rtmp_common");
    assert_eq!(answer["streamServiceSettings"]["service"], "Twitch");
    assert!(answer["streamServiceSettings"]["key"].as_str().is_some());
    fake.set_stream_service(
        "rtmp_custom",
        json!({"server": "rtmp://example.invalid/live", "key": "k"}),
    );
    let custom = obs
        .call("GetStreamServiceSettings", Value::Null)
        .await
        .unwrap();
    assert_eq!(custom["streamServiceType"], "rtmp_custom");
    assert_eq!(
        custom["streamServiceSettings"]["server"],
        "rtmp://example.invalid/live"
    );
}

#[tokio::test]
async fn going_live_says_starting_first_then_live() {
    let (_fake, obs) = connected().await;
    let mut heard = Heard::new(&obs, &["StreamStateChanged"]);
    obs.call("StartStream", Value::Null).await.unwrap();
    assert_eq!(
        states(&heard.settle(&obs).await),
        [
            ("OBS_WEBSOCKET_OUTPUT_STARTING".to_string(), false),
            ("OBS_WEBSOCKET_OUTPUT_STARTED".to_string(), true),
        ]
    );
    assert_eq!(refused(&obs, "StartStream", Value::Null).await, 500); // already live
    obs.call("StopStream", Value::Null).await.unwrap();
    let after: Vec<String> = states(&heard.settle(&obs).await)[2..]
        .iter()
        .map(|(state, _)| state.clone())
        .collect();
    assert_eq!(
        after,
        [
            "OBS_WEBSOCKET_OUTPUT_STOPPING",
            "OBS_WEBSOCKET_OUTPUT_STOPPED"
        ]
    );
    assert_eq!(refused(&obs, "StopStream", Value::Null).await, 501);
}

#[tokio::test]
async fn going_live_can_take_a_moment_and_is_not_live_until_then() {
    let (fake, obs) = connected().await;
    fake.world().go_live = Duration::from_millis(300);
    let mut heard = Heard::new(&obs, &["StreamStateChanged"]);
    obs.call("StartStream", Value::Null).await.unwrap();
    let so_far = states(&heard.settle(&obs).await);
    assert_eq!(
        so_far,
        [("OBS_WEBSOCKET_OUTPUT_STARTING".to_string(), false)]
    );
    assert!(!fake.world().streaming);
    assert_eq!(refused(&obs, "StartStream", Value::Null).await, 500); // still connecting
    let live = obs
        .wait_for_event("StreamStateChanged", Duration::from_secs(2))
        .await
        .unwrap();
    assert_eq!(live["outputActive"], true);
    assert!(fake.world().streaming);
    let status = obs.call("GetStreamStatus", Value::Null).await.unwrap();
    assert_eq!(status["outputActive"], true);
}

#[tokio::test]
async fn stream_status_has_time_on_air_sending_speed_and_dropped_frames() {
    let (fake, obs) = connected().await;
    let idle = obs.call("GetStreamStatus", Value::Null).await.unwrap();
    assert_eq!(idle["outputActive"], false);
    assert_eq!(idle["outputBytes"], 0);
    fake.set_output("stream", true);
    fake.world().dropped_frames = 12;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let status = obs.call("GetStreamStatus", Value::Null).await.unwrap();
    assert_eq!(status["outputActive"], true);
    assert!(status["outputDuration"].as_u64().unwrap() >= 150);
    let timecode = status["outputTimecode"].as_str().unwrap();
    assert_eq!(timecode.len(), "00:00:00.000".len());
    assert!(status["outputBytes"].as_u64().unwrap() > 0);
    assert_eq!(status["outputSkippedFrames"], 12);
    assert!(status["outputTotalFrames"].as_u64().unwrap() >= 12);
    let stats = obs.call("GetStats", Value::Null).await.unwrap();
    assert_eq!(stats["outputSkippedFrames"], 12);
    for field in ["cpuUsage", "activeFps", "availableDiskSpace"] {
        assert!(stats.get(field).is_some(), "GetStats has {field}");
    }
}

#[tokio::test]
async fn studio_mode_turns_on_with_the_program_scene_in_the_preview() {
    let (_fake, obs) = connected().await;
    let mut heard = Heard::new(
        &obs,
        &["StudioModeStateChanged", "CurrentPreviewSceneChanged"],
    );
    assert_eq!(
        refused(&obs, "GetCurrentPreviewScene", Value::Null).await,
        506
    );
    obs.call("SetStudioModeEnabled", json!({"studioModeEnabled": true}))
        .await
        .unwrap();
    let events = heard.settle(&obs).await;
    let kinds: Vec<&str> = events.iter().map(|(kind, _)| kind.as_str()).collect();
    assert_eq!(
        kinds,
        ["StudioModeStateChanged", "CurrentPreviewSceneChanged"]
    );
    assert_eq!(events[0].1, json!({"studioModeEnabled": true}));
    assert_eq!(events[1].1["sceneName"], "Starting soon");
    let preview = obs
        .call("GetCurrentPreviewScene", Value::Null)
        .await
        .unwrap();
    assert_eq!(preview["sceneName"], "Starting soon");
    assert_eq!(preview["currentPreviewSceneName"], "Starting soon");
    let listed = obs.call("GetSceneList", Value::Null).await.unwrap();
    assert_eq!(listed["currentPreviewSceneName"], "Starting soon");
    obs.call("SetStudioModeEnabled", json!({"studioModeEnabled": true}))
        .await
        .unwrap(); // no change, no news
    assert_eq!(heard.settle(&obs).await.len(), 2);
    assert_eq!(refused(&obs, "SetStudioModeEnabled", json!({})).await, 300); // says neither
}

#[tokio::test]
async fn a_preview_scene_needs_studio_mode() {
    let (fake, obs) = connected().await;
    assert_eq!(
        refused(&obs, "SetCurrentPreviewScene", scene("BRB")).await,
        506
    );
    fake.set_studio_mode(true);
    quiet(&obs).await;
    let mut heard = Heard::new(&obs, &["CurrentPreviewSceneChanged"]);
    obs.call("SetCurrentPreviewScene", scene("BRB"))
        .await
        .unwrap();
    let events = heard.settle(&obs).await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].1["sceneName"], "BRB");
    assert_eq!(fake.world().preview_scene, "BRB");
    assert_eq!(fake.world().current_scene, "Starting soon");
    assert_eq!(
        refused(&obs, "SetCurrentPreviewScene", scene("Nope")).await,
        600
    );
    fake.set_studio_mode(false);
    let listed = obs.call("GetSceneList", Value::Null).await.unwrap();
    assert!(listed["currentPreviewSceneName"].is_null());
}

#[tokio::test]
async fn putting_the_preview_on_air_swaps_the_two_scenes() {
    let (fake, obs) = connected().await;
    fake.set_studio_mode(true);
    fake.set_preview("Gameplay");
    quiet(&obs).await;
    let mut heard = Heard::new(
        &obs,
        &["CurrentProgramSceneChanged", "CurrentPreviewSceneChanged"],
    );
    obs.call("TriggerStudioModeTransition", Value::Null)
        .await
        .unwrap();
    let events: Vec<(String, String)> = heard
        .settle(&obs)
        .await
        .into_iter()
        .map(|(kind, e)| (kind, e["sceneName"].as_str().unwrap().to_string()))
        .collect();
    assert_eq!(
        events,
        [
            (
                "CurrentProgramSceneChanged".to_string(),
                "Gameplay".to_string()
            ),
            (
                "CurrentPreviewSceneChanged".to_string(),
                "Starting soon".to_string()
            ),
        ]
    );
    let last = fake.world().scene_changes.last().cloned().unwrap();
    assert_eq!(last, ("Gameplay".to_string(), "Fade".to_string()));
}

#[tokio::test]
async fn the_transition_changes_and_says_so() {
    let (fake, obs) = connected().await;
    fake.add_transition("Swipe", "swipe_transition");
    let listed = obs
        .call("GetSceneTransitionList", Value::Null)
        .await
        .unwrap();
    let names: Vec<&str> = listed["transitions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["transitionName"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Fade", "Cut", "Swipe"]);
    let mut heard = Heard::new(&obs, &["CurrentSceneTransitionChanged"]);
    obs.call(
        "SetCurrentSceneTransition",
        json!({"transitionName": "Swipe"}),
    )
    .await
    .unwrap();
    let events = heard.settle(&obs).await;
    assert_eq!(events[0].1["transitionName"], "Swipe");
    obs.call("SetCurrentProgramScene", scene("BRB"))
        .await
        .unwrap();
    let last = fake.world().scene_changes.last().cloned().unwrap();
    assert_eq!(last, ("BRB".to_string(), "Swipe".to_string()));
    let code = refused(
        &obs,
        "SetCurrentSceneTransition",
        json!({"transitionName": "Spin"}),
    )
    .await;
    assert_eq!(code, 600);
}

#[tokio::test]
async fn a_sound_says_started_then_ended_with_its_place_in_between() {
    let (fake, obs) = connected().await;
    obs.call(
        "CreateInput",
        json!({
            "sceneName": "Starting soon",
            "inputName": "Pad",
            "inputKind": "ffmpeg_source",
            "inputSettings": {"local_file": "C:/sounds/my-own-sound.mp3"},
        }),
    )
    .await
    .unwrap();
    fake.world().media_lengths.insert("Pad".into(), 2500);
    let mut heard = Heard::new(
        &obs,
        &["MediaInputActionTriggered", "MediaInputPlaybackStarted"],
    );
    let restart = "OBS_WEBSOCKET_MEDIA_INPUT_ACTION_RESTART";
    obs.call(
        "TriggerMediaInputAction",
        json!({"inputName": "Pad", "mediaAction": restart}),
    )
    .await
    .unwrap();
    let kinds: Vec<String> = heard
        .settle(&obs)
        .await
        .into_iter()
        .map(|(k, _)| k)
        .collect();
    assert_eq!(
        kinds,
        ["MediaInputActionTriggered", "MediaInputPlaybackStarted"]
    );
    let playing = obs
        .call("GetMediaInputStatus", json!({"inputName": "Pad"}))
        .await
        .unwrap();
    assert_eq!(playing["mediaState"], "OBS_MEDIA_STATE_PLAYING");
    assert_eq!(playing["mediaDuration"], 2500);
    assert!(playing["mediaCursor"].as_u64().unwrap() <= 2500);
    let mut events = obs.events();
    fake.end_media("Pad");
    let ended = events.recv().await.unwrap();
    assert_eq!(ended.kind, "MediaInputPlaybackEnded");
    assert_eq!(ended.data["inputName"], "Pad");
    let done = obs
        .call("GetMediaInputStatus", json!({"inputName": "Pad"}))
        .await
        .unwrap();
    assert_eq!(done["mediaState"], "OBS_MEDIA_STATE_ENDED");
    assert_eq!(done["mediaCursor"], 2500);
    assert_eq!(done["mediaDuration"], 2500);
    let stop = "OBS_WEBSOCKET_MEDIA_INPUT_ACTION_STOP";
    obs.call(
        "TriggerMediaInputAction",
        json!({"inputName": "Pad", "mediaAction": stop}),
    )
    .await
    .unwrap();
    let stopped = obs
        .call("GetMediaInputStatus", json!({"inputName": "Pad"}))
        .await
        .unwrap();
    assert_eq!(stopped["mediaState"], "OBS_MEDIA_STATE_STOPPED");
    assert!(stopped["mediaDuration"].is_null());
    let file = fake.world().media_actions[0].1.clone();
    assert_eq!(file, "C:/sounds/my-own-sound.mp3");
}

#[tokio::test]
async fn monitoring_can_be_read_back_so_test_mode_can_put_it_back() {
    let (_fake, obs) = connected().await;
    let mic = json!({"inputName": "Mic/Aux"});
    let first = obs
        .call("GetInputAudioMonitorType", mic.clone())
        .await
        .unwrap();
    assert_eq!(first["monitorType"], "OBS_MONITORING_TYPE_NONE");
    let only = "OBS_MONITORING_TYPE_MONITOR_ONLY";
    obs.call(
        "SetInputAudioMonitorType",
        json!({"inputName": "Mic/Aux", "monitorType": only}),
    )
    .await
    .unwrap();
    let again = obs.call("GetInputAudioMonitorType", mic).await.unwrap();
    assert_eq!(again["monitorType"], only);
    let nope = json!({"inputName": "Nope"});
    assert_eq!(refused(&obs, "GetInputAudioMonitorType", nope).await, 600);
}

#[tokio::test]
async fn the_mic_settings_window_opens_on_the_pc() {
    let (fake, obs) = connected().await;
    obs.call("OpenInputPropertiesDialog", json!({"inputName": "Mic/Aux"}))
        .await
        .unwrap();
    assert_eq!(fake.world().opened_dialogs, ["Mic/Aux"]);
    let nope = json!({"inputName": "Nope"});
    assert_eq!(refused(&obs, "OpenInputPropertiesDialog", nope).await, 600);
}

#[tokio::test]
async fn hiding_a_source_is_confirmed_by_its_own_event() {
    let (fake, obs) = connected().await;
    let items = obs
        .call("GetSceneItemList", scene("Starting soon"))
        .await
        .unwrap();
    let webcam = items["sceneItems"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["sourceName"] == "Webcam")
        .unwrap()["sceneItemId"]
        .clone();
    let mut heard = Heard::new(&obs, &["SceneItemEnableStateChanged"]);
    let hide =
        json!({"sceneName": "Starting soon", "sceneItemId": webcam, "sceneItemEnabled": false});
    obs.call("SetSceneItemEnabled", hide).await.unwrap();
    let events = heard.settle(&obs).await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].1["sceneItemEnabled"], false);
    assert!(!fake.world().visible("Starting soon", "Webcam"));
}

#[tokio::test]
async fn a_volume_stays_within_obs_limits_and_says_so() {
    let (fake, obs) = connected().await;
    let mut heard = Heard::new(&obs, &["InputVolumeChanged"]);
    let loud = json!({"inputName": "Mic/Aux", "inputVolumeDb": 40.0});
    obs.call("SetInputVolume", loud).await.unwrap();
    let silent = json!({"inputName": "Mic/Aux", "inputVolumeMul": 0.0});
    obs.call("SetInputVolume", silent).await.unwrap();
    let levels: Vec<f64> = heard
        .settle(&obs)
        .await
        .iter()
        .map(|(_, e)| e["inputVolumeDb"].as_f64().unwrap())
        .collect();
    assert_eq!(levels, [26.0, -100.0]);
    assert_eq!(fake.world().volumes["Mic/Aux"], -100.0);
    let webcam = json!({"inputName": "Webcam"});
    assert_eq!(refused(&obs, "GetInputVolume", webcam).await, 604); // no sound to set
    let wrong = json!({"inputName": "Mic/Aux", "inputVolumeDb": "loud"});
    assert_eq!(refused(&obs, "SetInputVolume", wrong).await, 400);
}

#[tokio::test]
async fn a_filter_turns_on_and_off() {
    let (_fake, obs) = connected().await;
    let listed = obs
        .call("GetSourceFilterList", json!({"sourceName": "Mic/Aux"}))
        .await
        .unwrap();
    assert_eq!(listed["filters"][0]["filterName"], "Noise Suppression");
    let compressor = json!({"sourceName": "Mic/Aux", "filterName": "Compressor"});
    let before = obs
        .call("GetSourceFilter", compressor.clone())
        .await
        .unwrap();
    assert_eq!(before["filterEnabled"], false);
    let on = json!({"sourceName": "Mic/Aux", "filterName": "Compressor", "filterEnabled": true});
    obs.call("SetSourceFilterEnabled", on).await.unwrap();
    let after = obs.call("GetSourceFilter", compressor).await.unwrap();
    assert_eq!(after["filterEnabled"], true);
    let nope = json!({"sourceName": "Mic/Aux", "filterName": "Nope"});
    assert_eq!(refused(&obs, "GetSourceFilter", nope).await, 600);
}

#[tokio::test]
async fn the_virtual_camera_says_what_obs_did() {
    let (fake, obs) = connected().await;
    let mut heard = Heard::new(&obs, &["VirtualcamStateChanged"]);
    let on = obs.call("ToggleVirtualCam", Value::Null).await.unwrap();
    assert_eq!(on["outputActive"], true);
    assert!(fake.world().virtualcam);
    let events = heard.settle(&obs).await;
    assert_eq!(events[0].1["outputActive"], true);
}

#[tokio::test]
async fn pausing_and_marking_need_a_recording() {
    let (fake, obs) = connected().await;
    // OBS says yes to a pause with nothing recording, and nothing pauses (real OBS 32)
    obs.call("ToggleRecordPause", Value::Null).await.unwrap();
    assert!(!fake.world().record_paused);
    assert_eq!(refused(&obs, "CreateRecordChapter", Value::Null).await, 501);
    obs.call("StartRecord", Value::Null).await.unwrap();
    let mut heard = Heard::new(&obs, &["RecordStateChanged"]);
    obs.call("ToggleRecordPause", Value::Null).await.unwrap();
    let paused = heard.settle(&obs).await;
    assert_eq!(paused[0].1["outputState"], "OBS_WEBSOCKET_OUTPUT_PAUSED");
    obs.call("CreateRecordChapter", json!({"chapterName": "Boss fight"}))
        .await
        .unwrap();
    obs.call("CreateRecordChapter", Value::Null).await.unwrap();
    assert_eq!(fake.world().chapters, ["Boss fight", "Chapter 2"]);
    fake.world().hybrid_mp4 = false;
    assert_eq!(refused(&obs, "CreateRecordChapter", Value::Null).await, 604);
    let stopped = obs.call("StopRecord", Value::Null).await.unwrap();
    assert!(stopped["outputPath"].as_str().is_some());
    assert!(!fake.world().record_paused);
}

#[tokio::test]
async fn a_saved_replay_is_announced() {
    let (fake, obs) = connected().await;
    let mut heard = Heard::new(&obs, &["ReplayBufferSaved"]);
    obs.call("SaveReplayBuffer", Value::Null).await.unwrap();
    assert_eq!(heard.settle(&obs).await.len(), 1);
    assert_eq!(fake.world().replays_saved, 1);
    fake.set_replay_buffer(false);
    assert_eq!(refused(&obs, "SaveReplayBuffer", Value::Null).await, 501);
    let status = obs
        .call("GetReplayBufferStatus", Value::Null)
        .await
        .unwrap();
    assert_eq!(status["outputActive"], false);
}

#[tokio::test]
async fn a_scene_picture_is_a_png_of_its_own() {
    let (fake, obs) = connected().await;
    let shot = obs
        .call(
            "GetSourceScreenshot",
            json!({"sourceName": "Gameplay", "imageFormat": "png"}),
        )
        .await
        .unwrap();
    let data = shot["imageData"].as_str().unwrap();
    let png = STANDARD
        .decode(data.strip_prefix("data:image/png;base64,").unwrap())
        .unwrap();
    assert!(png.starts_with(b"\x89PNG"));
    assert_eq!(fake.world().screenshots, ["Gameplay"]);
    let nope = json!({"sourceName": "Nope"});
    assert_eq!(refused(&obs, "GetSourceScreenshot", nope).await, 600);
}

#[tokio::test]
async fn a_renamed_source_keeps_its_place_and_says_so() {
    let (fake, obs) = connected().await;
    let mut heard = Heard::new(&obs, &["InputNameChanged"]);
    fake.rename_input("Mic/Aux", "Microphone");
    let events = heard.settle(&obs).await;
    assert_eq!(events[0].1["oldInputName"], "Mic/Aux");
    assert_eq!(events[0].1["inputName"], "Microphone");
    let special = obs.call("GetSpecialInputs", Value::Null).await.unwrap();
    assert_eq!(special["mic1"], "Microphone");
    assert!(fake.world().visible("Gameplay", "Microphone"));
}

#[tokio::test]
async fn the_vertical_canvas_answers_as_the_aitum_plugin_does() {
    let fake = FakeObs::with(FakeOptions {
        vertical: vec!["Vertical main".into(), "Vertical chat".into()],
        ..FakeOptions::default()
    })
    .await
    .unwrap();
    let obs = Client::connect(&fake.url(), None, Events::ALL)
        .await
        .unwrap();
    let vendor = |request: &str, data: Value| json!({"vendorName": "aitum-vertical-canvas", "requestType": request, "requestData": data});
    let scenes = obs
        .call("CallVendorRequest", vendor("get_scenes", json!({})))
        .await
        .unwrap();
    assert_eq!(scenes["responseData"]["scenes"][1]["name"], "Vertical chat");
    let mut heard = Heard::new(&obs, &["VendorEvent"]);
    let switch = vendor("switch_scene", json!({"scene": "Vertical chat"}));
    let answer = obs.call("CallVendorRequest", switch).await.unwrap();
    assert_eq!(answer["responseData"]["success"], true);
    let events = heard.settle(&obs).await;
    assert_eq!(events[0].1["eventType"], "switch_scene");
    assert_eq!(events[0].1["eventData"]["new_scene"], "Vertical chat");
    assert_eq!(events[0].1["eventData"]["height"], 1920);
    let unknown = vendor("switch_scene", json!({"scene": "Nope"}));
    let answer = obs.call("CallVendorRequest", unknown).await.unwrap();
    assert_eq!(answer["responseData"]["success"], true); // as the plugin answers
    assert_eq!(fake.world().vertical_scene, "Vertical chat");
    let none = json!({"vendorName": "someone-else", "requestType": "status"});
    assert_eq!(refused(&obs, "CallVendorRequest", none).await, 600);
}

#[tokio::test]
async fn without_the_plugin_there_is_no_vertical_canvas() {
    let (_fake, obs) = connected().await;
    let status = json!({"vendorName": "aitum-vertical-canvas", "requestType": "status"});
    assert_eq!(refused(&obs, "CallVendorRequest", status).await, 600);
}
