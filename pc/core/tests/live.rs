//! Live state and Mic Guard, fed by the stand-in OBS (the twin of tests/test_live.py).

use std::sync::{Arc, Mutex};

use deck_core::deck::MicGuard;
use deck_core::live::{Alert, Changes, Live, TALKING_WHILE_MUTED, TOO_LOUD};
use deck_obs::{Client, Events, FakeObs, FakeOptions};
use serde_json::{json, Value};
use tokio::sync::broadcast;

const MIC: &str = "Mic/Aux";
const LOUD: f64 = 0.3; // about -10 dB
const TOP: f64 = 1.0; // 0 dB: as loud as a mic can be
const QUIET: f64 = 0.001; // -60 dB: a quiet room
const WALL: f64 = 1_800_000_000.0;

/// A stand-in OBS, a client, a clock the test moves, and a Live with every change
/// it reported written down.
struct Watch {
    fake: FakeObs,
    obs: Client,
    events: broadcast::Receiver<deck_obs::Event>,
    now: Arc<Mutex<f64>>,
    live: Live,
    states: usize,
    alerts: Vec<Alert>,
}

async fn watch_with(fake: FakeObs, settings: MicGuard) -> Watch {
    let events = Events::GENERAL
        | Events::SCENES
        | Events::INPUTS
        | Events::OUTPUTS
        | Events::VENDORS
        | Events::UI;
    let obs = Client::connect(&fake.url(), None, events | Events::INPUT_VOLUME_METERS)
        .await
        .unwrap();
    let now = Arc::new(Mutex::new(1000.0));
    let clock_now = now.clone();
    let clock = Arc::new(move || *clock_now.lock().unwrap());
    let receiver = obs.events();
    let live = Live::start(&obs, settings, clock, Arc::new(|| WALL))
        .await
        .unwrap();
    Watch {
        fake,
        obs,
        events: receiver,
        now,
        live,
        states: 0,
        alerts: Vec::new(),
    }
}

async fn watch(settings: MicGuard) -> Watch {
    watch_with(FakeObs::start().await.unwrap(), settings).await
}

impl Watch {
    /// Hand Live every event OBS has sent so far, as the app does.
    async fn settle(&mut self) {
        self.obs.call("GetVersion", Value::Null).await.unwrap();
        while let Ok(event) = self.events.try_recv() {
            let Changes { state, alerts, .. } = self.live.handle(&event);
            self.states += usize::from(state);
            self.alerts.extend(alerts);
        }
    }

    /// The mic at one level for a while, 20 readings a second. The readings go
    /// straight to Live, each at its own moment (the client tests cover the meters'
    /// way over the network).
    async fn feed(&mut self, seconds: f64, level: f64) {
        self.settle().await;
        self.fake.world().levels.insert(MIC.into(), level);
        for _ in 0..(seconds / 0.05) as usize {
            *self.now.lock().unwrap() += 0.05;
            let event = deck_obs::Event {
                kind: "InputVolumeMeters".into(),
                intent: Events::INPUT_VOLUME_METERS.0,
                data: self.fake.meter_reading(),
            };
            let changes = self.live.handle(&event);
            self.states += usize::from(changes.state);
            self.alerts.extend(changes.alerts);
        }
    }

    fn last(&self) -> Value {
        self.live.state().to_json()
    }

    fn raised(&self) -> Vec<&'static str> {
        self.alerts
            .iter()
            .filter_map(|alert| match alert {
                Alert::Raised { kind, .. } => Some(*kind),
                Alert::Cleared { .. } => None,
            })
            .collect()
    }
}

fn settings() -> MicGuard {
    MicGuard::default()
}

// State

#[tokio::test]
async fn the_first_state_is_what_obs_says() {
    let w = watch(settings()).await;
    assert_eq!(
        w.last(),
        json!({
            "obs": "connected",
            "scene": "Starting soon",
            "live": false,
            "stream": "off",
            "liveSince": null,
            "liveAny": false,
            "liveAnySince": null,
            "recording": false,
            "recordPaused": false,
            "replay": true,
            "mic": "on",
            "micName": MIC,
            "levels": [ // the phone's Levels: 100 is 0 dB, the top of OBS's fader
                {"which": "mic", "name": MIC, "muted": false, "volume": 100},
                {"which": "desktop", "name": "Desktop Audio", "muted": false, "volume": 100},
            ],
            "vertical": null, // no vertical canvas plugin in this OBS
            "preview": null,  // Studio Mode is off
            "studio": false,
            "scenes": ["Starting soon", "Gameplay", "Just Chatting", "BRB", "Ending"],
            "transition": "Fade", // OBS's own, and the ones to pick from
            "transitions": ["Fade", "Cut"],
        })
    );
    let scenes = &w.live.state().scenes;
    assert_eq!(
        scenes,
        &[
            "Starting soon",
            "Gameplay",
            "Just Chatting",
            "BRB",
            "Ending"
        ]
    );
}

#[tokio::test]
async fn the_state_follows_obs_and_changes_only_when_obs_does() {
    let mut w = watch(settings()).await;
    w.fake.set_scene("Gameplay");
    w.fake.set_muted(MIC, true);
    w.fake.set_muted("Desktop Audio", true); // the phone's Levels show it
    w.fake.set_muted("Webcam", true); // not on the phone: no new state
    w.fake.set_output("stream", true);
    w.fake.set_output("record", true);
    w.fake.set_replay_buffer(false);
    w.settle().await;
    assert_eq!(w.states, 6);
    let last = w.last();
    assert_eq!(last["scene"], "Gameplay");
    assert_eq!(last["mic"], "muted");
    assert_eq!(last["live"], true);
    assert_eq!(last["liveSince"], WALL as i64);
    assert_eq!(
        (last["recording"].clone(), last["replay"].clone()),
        (json!(true), json!(false))
    );
    w.fake.set_output("stream", false);
    w.settle().await;
    assert_eq!(w.last()["live"], false);
    assert!(w.last()["liveSince"].is_null());
}

#[tokio::test]
async fn joining_mid_stream_works_out_when_it_started() {
    let fake = FakeObs::start().await.unwrap();
    fake.set_output("stream", true);
    {
        let mut world = fake.world();
        let started = world.stream_started.unwrap();
        world.stream_started = started.checked_sub(std::time::Duration::from_secs(90));
    }
    let w = watch_with(fake, settings()).await;
    let since = w.last()["liveSince"].as_i64().unwrap();
    assert!(
        (WALL as i64 - 91..=WALL as i64 - 89).contains(&since),
        "{since}"
    );
}

#[tokio::test]
async fn renames_are_followed() {
    let mut w = watch(settings()).await;
    w.fake.rename_input(MIC, "Blue Yeti");
    w.fake.emit(
        "SceneNameChanged",
        json!({"oldSceneName": "Starting soon", "sceneName": "Soon"}),
        Events::SCENES,
    );
    w.settle().await;
    assert_eq!(w.last()["micName"], "Blue Yeti");
    assert_eq!(w.last()["scene"], "Soon");
    assert_eq!(w.last()["levels"][0]["name"], "Blue Yeti");
}

#[tokio::test]
async fn studio_modes_preview_is_followed_only_while_it_is_on() {
    let mut w = watch(settings()).await;
    assert_eq!(w.last()["preview"], Value::Null);
    w.fake.set_studio_mode(true);
    w.settle().await;
    assert_eq!(
        w.last()["preview"],
        "Starting soon",
        "OBS puts the program in the preview"
    );
    w.fake.set_preview("BRB");
    w.settle().await;
    assert_eq!(w.last()["preview"], "BRB");
    w.fake.set_studio_mode(false);
    w.settle().await;
    assert_eq!(w.last()["preview"], Value::Null);
}

#[tokio::test]
async fn studio_mode_already_on_is_read_at_the_start() {
    let fake = FakeObs::start().await.unwrap();
    fake.set_studio_mode(true);
    fake.set_preview("BRB");
    let w = watch_with(fake, settings()).await;
    assert_eq!(w.live.state().to_json()["preview"], "BRB");
}

#[tokio::test]
async fn a_named_mic_wins_over_obs_default() {
    let w = watch(MicGuard {
        source: "Desktop Audio".into(),
        ..settings()
    })
    .await;
    assert_eq!(w.last()["micName"], "Desktop Audio");
    assert_eq!(
        w.last()["levels"].as_array().unwrap().len(),
        1,
        "one source, one slider"
    );
}

fn event(kind: &str, data: Value) -> deck_obs::Event {
    deck_obs::Event {
        kind: kind.into(),
        intent: 0,
        data,
    }
}

/// OBS with nothing in its audio settings: the mics are sources in the scenes.
fn scene_mics(names: &[&str]) -> FakeOptions {
    let kind = "wasapi_input_capture";
    let mics = names.iter().map(|name| (name.to_string(), kind.into()));
    FakeOptions {
        inputs: [("Webcam".to_string(), "dshow_input".to_string())]
            .into_iter()
            .chain(mics)
            .collect(),
        mic: String::new(),
        ..FakeOptions::default()
    }
}

#[tokio::test]
async fn a_mic_added_to_the_scenes_is_found() {
    let fake = FakeObs::with(scene_mics(&["Blue Yeti"])).await.unwrap();
    let w = watch_with(fake, settings()).await;
    assert_eq!(w.last()["micName"], "Blue Yeti");
    assert_eq!(w.last()["mic"], "on");
    // It is added while the app runs, or taken out: whoever follows OBS asks again
    let made = json!({"inputName": "New", "unversionedInputKind": "wasapi_input_capture"});
    assert!(w.live.mic_came_or_went(&event("InputCreated", made)));
    let camera = json!({"inputName": "Cam", "unversionedInputKind": "dshow_input"});
    assert!(!w.live.mic_came_or_went(&event("InputCreated", camera)));
    let gone = json!({"inputName": "Blue Yeti"});
    assert!(w.live.mic_came_or_went(&event("InputRemoved", gone)));
    let other = json!({"inputName": "Webcam"});
    assert!(!w.live.mic_came_or_went(&event("InputRemoved", other)));
}

#[tokio::test]
async fn a_scene_without_its_mic_is_not_a_silent_mic() {
    let fake = FakeObs::with(scene_mics(&["Blue Yeti"])).await.unwrap();
    let one_minute = MicGuard {
        silent_minutes: 1.0,
        ..settings()
    };
    let mut w = watch_with(fake, one_minute).await;
    w.fake.set_output("stream", true);
    w.settle().await;
    // OBS leaves a source that is in no scene on air out of its meters
    let nothing = event("InputVolumeMeters", json!({"inputs": []}));
    for _ in 0..3 {
        *w.now.lock().unwrap() += 50.0;
        assert_eq!(w.live.handle(&nothing).alerts, []);
    }
}

#[tokio::test]
async fn a_mic_missing_from_obs_shows_as_none() {
    let w = watch(MicGuard {
        source: "Gone".into(),
        ..settings()
    })
    .await;
    assert_eq!(w.last()["mic"], "none");
}

#[tokio::test]
async fn no_replay_buffer_set_up_shows_as_none() {
    let fake = FakeObs::start().await.unwrap();
    fake.world().refusals.insert(
        "GetReplayBufferStatus".into(),
        (604, "Replay buffer is not available.".into()),
    );
    let w = watch_with(fake, settings()).await;
    assert!(w.last()["replay"].is_null());
}

#[tokio::test]
async fn the_vertical_canvas_is_followed_when_obs_has_it() {
    let fake = FakeObs::with(FakeOptions {
        vertical: vec!["Vertical main".into(), "Vertical chat".into()],
        ..FakeOptions::default()
    })
    .await
    .unwrap();
    let mut w = watch_with(fake, settings()).await;
    assert_eq!(w.last()["vertical"]["scene"], "Vertical main");
    w.fake.vertical_event(
        "switch_scene",
        json!({"old_scene": "Vertical main", "new_scene": "Vertical chat"}),
    );
    w.fake.vertical_event("streaming_started", Value::Null);
    w.settle().await;
    assert_eq!(w.last()["vertical"]["scene"], "Vertical chat");
    assert_eq!(w.last()["vertical"]["live"], true);
    assert_eq!(w.last()["vertical"]["liveSince"], WALL as i64);
}

// Mic Guard

#[tokio::test]
async fn talking_while_muted_alerts_once() {
    let mut w = watch(settings()).await;
    w.fake.set_muted(MIC, true);
    w.settle().await;
    w.feed(1.0, QUIET).await;
    assert!(w.alerts.is_empty());
    w.feed(3.0, LOUD).await;
    assert_eq!(
        w.alerts,
        [Alert::Raised {
            kind: "mic_guard",
            text: TALKING_WHILE_MUTED.into()
        }]
    );
    w.feed(2.0, QUIET).await;
    w.feed(3.0, LOUD).await;
    assert_eq!(w.alerts.len(), 1, "still showing; not raised twice");
}

#[tokio::test]
async fn unmuting_clears_the_alert() {
    let mut w = watch(settings()).await;
    w.fake.set_muted(MIC, true);
    w.feed(3.0, LOUD).await;
    w.fake.set_muted(MIC, false);
    w.settle().await;
    assert_eq!(w.alerts.last(), Some(&Alert::Cleared { kind: "mic_guard" }));
    assert!(w.live.alerts().is_empty());
}

#[tokio::test]
async fn meant_it_stays_quiet_until_the_next_mute() {
    let mut w = watch(settings()).await;
    w.fake.set_muted(MIC, true);
    w.feed(3.0, LOUD).await;
    let cleared = w.live.meant_it();
    assert_eq!(cleared, [Alert::Cleared { kind: "mic_guard" }]);
    w.feed(2.0, QUIET).await;
    w.feed(3.0, LOUD).await;
    assert_eq!(w.raised(), ["mic_guard"], "no new alert while it is meant");
    w.fake.set_muted(MIC, false);
    w.fake.set_muted(MIC, true);
    w.feed(3.0, LOUD).await;
    assert_eq!(w.raised(), ["mic_guard", "mic_guard"]);
}

#[tokio::test]
async fn talking_with_the_mic_on_is_fine() {
    let mut w = watch(settings()).await;
    w.feed(5.0, LOUD).await;
    assert!(w.alerts.is_empty());
}

#[tokio::test]
async fn mic_guard_can_be_switched_off() {
    let mut w = watch(MicGuard {
        on: false,
        ..settings()
    })
    .await;
    w.fake.set_muted(MIC, true);
    w.feed(4.0, LOUD).await;
    assert!(w.alerts.is_empty());
}

#[tokio::test]
async fn a_silent_mic_while_live_gets_a_calm_warning() {
    let mut w = watch(MicGuard {
        silent_minutes: 1.0,
        ..settings()
    })
    .await;
    w.fake.set_output("stream", true);
    w.settle().await;
    w.feed(59.0, 0.0).await;
    assert!(w.alerts.is_empty());
    w.feed(2.0, 0.0).await;
    let Some(Alert::Raised { kind, text }) = w.alerts.last() else {
        panic!("no alert: {:?}", w.alerts);
    };
    assert_eq!(*kind, "silent_mic");
    assert!(text.contains("silent for 1 minute."), "{text}");
    w.feed(0.1, LOUD).await;
    assert_eq!(
        w.alerts.last(),
        Some(&Alert::Cleared { kind: "silent_mic" })
    );
}

#[tokio::test]
async fn quiet_on_purpose_holds_the_silent_mic_warning_for_5_minutes() {
    let mut w = watch(MicGuard {
        silent_minutes: 1.0,
        ..settings()
    })
    .await;
    w.fake.set_output("stream", true);
    w.settle().await;
    w.feed(61.0, 0.0).await;
    assert!(w.live.alerts().contains_key("silent_mic"));
    assert_eq!(
        w.live.quiet_on_purpose(),
        [Alert::Cleared { kind: "silent_mic" }]
    );
    w.feed(299.0, 0.0).await;
    assert!(!w.live.alerts().contains_key("silent_mic"));
    w.feed(2.0, 0.0).await;
    assert!(w.live.alerts().contains_key("silent_mic"), "it asks again");
}

#[tokio::test]
async fn a_silent_mic_off_air_or_muted_is_fine() {
    let mut w = watch(MicGuard {
        silent_minutes: 1.0,
        ..settings()
    })
    .await;
    w.feed(70.0, 0.0).await; // not live
    w.fake.set_output("stream", true);
    w.fake.set_muted(MIC, true);
    w.feed(70.0, 0.0).await; // live, but muted on purpose
    assert!(w.raised().is_empty());
}

// Too loud, while live

#[tokio::test]
async fn a_mic_that_is_too_loud_while_live_warns_once_then_waits_5_minutes() {
    let mut w = watch(settings()).await;
    w.feed(10.0, TOP).await;
    assert!(w.alerts.is_empty(), "off air it's nobody's problem");
    w.fake.set_output("stream", true);
    w.settle().await;
    w.feed(60.0, LOUD).await;
    assert!(w.alerts.is_empty(), "a normal voice");
    w.feed(3.0, TOP).await;
    w.feed(20.0, LOUD).await;
    assert!(w.alerts.is_empty(), "one shout");
    w.feed(30.0, TOP).await;
    let raised = Alert::Raised {
        kind: "loud_mic",
        text: TOO_LOUD.into(),
    };
    assert_eq!(
        w.alerts,
        std::slice::from_ref(&raised),
        "once, however long it lasts"
    );
    w.feed(16.0, LOUD).await;
    assert_eq!(w.alerts.last(), Some(&Alert::Cleared { kind: "loud_mic" }));
    // Loud again: quiet for 5 minutes, then it says so again
    w.feed(280.0, TOP).await;
    assert_eq!(w.alerts.len(), 2);
    w.feed(25.0, TOP).await;
    assert_eq!(w.alerts.len(), 3);
    assert_eq!(w.alerts.last(), Some(&raised));
}

#[tokio::test]
async fn a_too_loud_warning_goes_when_nobody_hears_the_mic() {
    let mut w = watch(settings()).await;
    w.fake.set_output("stream", true);
    w.settle().await;
    w.feed(10.0, TOP).await;
    assert!(w.live.alerts().contains_key("loud_mic"));
    // Muted: gone, and it says nothing while muted
    w.fake.set_muted(MIC, true);
    w.feed(1.0, TOP).await;
    assert!(!w.live.alerts().contains_key("loud_mic"));
    w.fake.set_muted(MIC, false);
    w.feed(10.0, TOP).await;
    assert!(w.live.alerts().contains_key("loud_mic"));
    // The stream ended
    w.fake.set_output("stream", false);
    w.feed(1.0, TOP).await;
    assert!(w.live.alerts().is_empty());
}

#[tokio::test]
async fn a_too_loud_warning_is_paused_and_switched_off_with_mic_guard() {
    let mut w = watch(settings()).await;
    w.fake.set_output("stream", true);
    w.settle().await;
    w.feed(10.0, TOP).await;
    assert_eq!(
        w.live.pause_guard(600.0),
        [Alert::Cleared { kind: "loud_mic" }]
    );
    w.feed(590.0, TOP).await;
    assert!(w.live.alerts().is_empty(), "paused for 10 minutes");
    w.feed(20.0, TOP).await;
    assert!(w.live.alerts().contains_key("loud_mic"));
    // Turned off in Settings: gone at once, as no reading comes after to clear it
    let off = MicGuard {
        on: false,
        ..settings()
    };
    assert_eq!(w.live.retune(off), [Alert::Cleared { kind: "loud_mic" }]);
    w.feed(60.0, TOP).await;
    assert!(w.live.alerts().is_empty());
    // On again after a long while: silence counts from now
    *w.now.lock().unwrap() += 600.0;
    assert!(w.live.retune(settings()).is_empty());
    w.feed(5.0, 0.0).await;
    assert!(w.live.alerts().is_empty());
}

#[tokio::test]
async fn the_mic_check_hears_levels_only_while_it_listens() {
    let mut w = watch(settings()).await;
    w.feed(0.5, LOUD).await;
    w.live.listen();
    w.feed(1.0, QUIET).await;
    let heard = w.live.heard();
    assert_eq!(heard.len(), 20);
    assert!(heard.iter().all(|level| (*level + 60.0).abs() < 0.01));
    w.feed(0.5, LOUD).await;
    assert!(
        w.live.heard().is_empty(),
        "nothing is kept once the check is done"
    );
}

#[tokio::test]
async fn only_the_vertical_stream_live_counts_as_live() {
    let fake = FakeObs::with(FakeOptions {
        vertical: vec!["Vertical main".into()],
        ..FakeOptions::default()
    })
    .await
    .unwrap();
    let mut w = watch_with(
        fake,
        MicGuard {
            silent_minutes: 1.0,
            ..settings()
        },
    )
    .await;
    w.fake.vertical_event("streaming_started", Value::Null);
    w.settle().await;
    assert_eq!(w.last()["live"], false, "OBS's own stream is still off");
    assert_eq!(w.last()["liveAny"], true);
    assert_eq!(w.last()["liveAnySince"], WALL as i64);
    // Mic Guard's silent mic follows any stream
    w.feed(61.0, 0.0).await;
    assert!(w.live.alerts().contains_key("silent_mic"));
}
