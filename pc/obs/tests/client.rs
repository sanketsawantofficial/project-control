//! The OBS client, tested against the stand-in OBS (the twin of tests/test_obs_client.py).

mod common;

use std::time::Duration;

use common::{connected, quiet, scene, EVERYTHING};
use deck_obs::{protocol, Client, ConnectError, Events, FakeObs, FakeOptions, RequestError};
use serde_json::{json, Value};

async fn with_password(password: &str) -> FakeObs {
    FakeObs::with(FakeOptions {
        password: password.into(),
        ..FakeOptions::default()
    })
    .await
    .unwrap()
}

#[test]
fn the_password_answer_follows_the_documented_steps() {
    // Password, salt and challenge are the examples in the obs-websocket protocol document
    let answer = protocol::auth(
        "supersecretpassword",
        "lM1GncleQOaCu9lT1yeUZhFYnqhsLLP1G5lAGo3ixaI=",
        "+IxH4CnCiqpX1rM9scsNynZzbOe4KhDeYcTNS3PDaeY=",
    );
    assert_eq!(answer, "1Ct943GAT+6YQUUX47Ia/ncufilbe6+oD6lY+5kaCu4=");
}

#[tokio::test]
async fn connects_without_a_password() {
    let (fake, obs) = connected().await;
    assert!(obs.is_connected());
    assert_eq!(obs.obs_version(), "32.0.0");
    assert_eq!(obs.websocket_version(), "5.6.3");
    let version = obs.call("GetVersion", Value::Null).await.unwrap();
    assert_eq!(version["rpcVersion"], 1);
    assert_eq!(fake.clients(), 1);
    obs.close().await;
    assert!(!obs.is_connected());
}

#[tokio::test]
async fn connects_with_the_right_password() {
    let fake = with_password("correct horse").await;
    let obs = Client::connect(&fake.url(), Some("correct horse"), EVERYTHING).await;
    assert!(obs.unwrap().is_connected());
}

#[tokio::test]
async fn a_wrong_password_is_refused() {
    let fake = with_password("correct horse").await;
    let obs = Client::connect(&fake.url(), Some("wrong"), EVERYTHING).await;
    assert_eq!(obs.err(), Some(ConnectError::WrongPassword));
}

#[tokio::test]
async fn a_missing_password_is_explained() {
    let fake = with_password("correct horse").await;
    let refusal = Client::connect(&fake.url(), None, EVERYTHING)
        .await
        .err()
        .unwrap();
    assert_eq!(refusal, ConnectError::NeedsPassword);
    assert!(refusal.to_string().contains("we don't have one"));
}

#[tokio::test]
async fn nothing_listening_is_reported_plainly() {
    let url = {
        let fake = FakeObs::start().await.unwrap();
        fake.url()
    };
    let refusal = Client::connect(&url, None, EVERYTHING).await.err().unwrap();
    assert!(matches!(refusal, ConnectError::NotReachable(_)));
    assert!(refusal.to_string().contains("Is OBS open"));
}

#[tokio::test]
async fn scenes_come_back_bottom_first_as_obs_lists_them() {
    let (_fake, obs) = connected().await;
    let listed = obs.call("GetSceneList", Value::Null).await.unwrap();
    let mut names: Vec<&str> = listed["scenes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|scene| scene["sceneName"].as_str().unwrap())
        .collect();
    names.reverse();
    assert_eq!(
        names,
        [
            "Starting soon",
            "Gameplay",
            "Just Chatting",
            "BRB",
            "Ending"
        ]
    );
    assert_eq!(listed["currentProgramSceneName"], "Starting soon");
}

#[tokio::test]
async fn switching_scene_is_confirmed_by_an_event() {
    let (fake, obs) = connected().await;
    let mut events = obs.events();
    obs.call("SetCurrentProgramScene", scene("Gameplay"))
        .await
        .unwrap();
    let event = events.recv().await.unwrap();
    assert_eq!(event.kind, "CurrentProgramSceneChanged");
    assert_eq!(event.data["sceneName"], "Gameplay");
    assert_eq!(fake.world().current_scene, "Gameplay");
}

#[tokio::test]
async fn a_refused_request_says_why() {
    let (_fake, obs) = connected().await;
    let refusal = obs
        .call("SetCurrentProgramScene", scene("No such scene"))
        .await
        .unwrap_err();
    assert_eq!(refusal.code(), Some(600));
    assert!(refusal.to_string().contains("No such scene"));
}

#[tokio::test]
async fn an_unknown_request_is_refused() {
    let (_fake, obs) = connected().await;
    let refusal = obs.call("MakeCoffee", Value::Null).await.unwrap_err();
    assert_eq!(refusal.code(), Some(204));
}

#[tokio::test]
async fn no_events_unless_asked_for() {
    let fake = FakeObs::start().await.unwrap();
    let obs = Client::connect(&fake.url(), None, Events::NONE)
        .await
        .unwrap();
    let waiting = obs.wait_for_event("CurrentProgramSceneChanged", Duration::from_millis(200));
    fake.set_scene("BRB");
    assert_eq!(waiting.await, None);
}

#[tokio::test]
async fn meters_arrive_only_when_asked_for_by_name() {
    let fake = FakeObs::start().await.unwrap();
    fake.world().levels.insert("Mic/Aux".into(), 0.1);
    let quiet_one = Client::connect(&fake.url(), None, EVERYTHING)
        .await
        .unwrap();
    let listening = Client::connect(&fake.url(), None, Events::INPUT_VOLUME_METERS)
        .await
        .unwrap();
    let (mut nothing, mut meters) = (quiet_one.events(), listening.events());
    fake.send_meters();
    let reading = meters.recv().await.unwrap();
    let names: Vec<&str> = reading.data["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|input| input["inputName"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"Mic/Aux"));
    quiet(&quiet_one).await;
    assert!(nothing.try_recv().is_err());
}

#[tokio::test]
async fn a_muted_input_still_reports_its_real_level() {
    let fake = FakeObs::start().await.unwrap();
    fake.world().levels.insert("Mic/Aux".into(), 0.25);
    fake.set_muted("Mic/Aux", true);
    let obs = Client::connect(&fake.url(), None, Events::INPUT_VOLUME_METERS)
        .await
        .unwrap();
    let mut events = obs.events();
    fake.send_meters();
    let reading = events.recv().await.unwrap();
    let mic = reading.data["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|input| input["inputName"] == "Mic/Aux")
        .unwrap()
        .clone();
    assert_eq!(mic["inputLevelsMul"][0], json!([0.0, 0.0, 0.25]));
}

#[tokio::test]
async fn a_batch_runs_in_order_and_reports_each_step() {
    let (fake, obs) = connected().await;
    let results = obs
        .batch(
            &[
                (
                    "SetInputMute",
                    json!({"inputName": "Mic/Aux", "inputMuted": true}),
                ),
                ("SetCurrentProgramScene", scene("No such scene")),
                ("SetCurrentProgramScene", scene("BRB")),
            ],
            false,
        )
        .await
        .unwrap();
    let outcomes: Vec<bool> = results
        .iter()
        .map(|result| result["requestStatus"]["result"].as_bool().unwrap())
        .collect();
    assert_eq!(outcomes, [true, false, true]);
    assert!(fake.world().muted["Mic/Aux"]);
    assert_eq!(fake.world().current_scene, "BRB");
}

#[tokio::test]
async fn a_batch_can_stop_at_the_first_failure() {
    let (fake, obs) = connected().await;
    let results = obs
        .batch(
            &[
                ("SetCurrentProgramScene", scene("No such scene")),
                ("SetCurrentProgramScene", scene("BRB")),
            ],
            true,
        )
        .await
        .unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(fake.world().current_scene, "Starting soon");
}

#[tokio::test]
async fn a_waiting_request_fails_when_obs_goes_away() {
    let fake = FakeObs::with(FakeOptions {
        delay: Duration::from_millis(500),
        ..FakeOptions::default()
    })
    .await
    .unwrap();
    let obs = Client::connect(&fake.url(), None, EVERYTHING)
        .await
        .unwrap();
    let (answer, _) = tokio::join!(obs.call("GetVersion", Value::Null), async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        fake.drop_clients();
    });
    assert!(matches!(answer, Err(RequestError::Closed(_))));
    let closed = obs.closed().await;
    assert_eq!(closed.code, Some(1001));
    assert!(!obs.is_connected());
    let later = obs.call("GetVersion", Value::Null).await;
    assert!(matches!(later, Err(RequestError::Closed(_))));
}

#[tokio::test]
async fn a_slow_answer_times_out_without_breaking_the_connection() {
    let fake = FakeObs::with(FakeOptions {
        delay: Duration::from_millis(300),
        ..FakeOptions::default()
    })
    .await
    .unwrap();
    let obs = Client::connect(&fake.url(), None, EVERYTHING)
        .await
        .unwrap();
    let hurried = obs
        .call_within("GetVersion", Value::Null, Duration::from_millis(50))
        .await;
    assert_eq!(hurried, Err(RequestError::TimedOut));
    let patient = obs
        .call_within("GetVersion", Value::Null, Duration::from_secs(2))
        .await
        .unwrap();
    assert_eq!(patient["rpcVersion"], 1);
}

#[tokio::test]
async fn other_events_can_be_asked_for_later() {
    let fake = FakeObs::start().await.unwrap();
    let obs = Client::connect(&fake.url(), None, Events::NONE)
        .await
        .unwrap();
    obs.reidentify(Events::SCENES).await.unwrap();
    quiet(&obs).await;
    let mut events = obs.events();
    fake.set_scene("BRB");
    assert_eq!(events.recv().await.unwrap().data["sceneName"], "BRB");
}

#[tokio::test]
async fn dropping_the_client_closes_its_connection() {
    let (fake, obs) = connected().await;
    assert_eq!(fake.clients(), 1);
    drop(obs);
    for _ in 0..50 {
        if fake.clients() == 0 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("the stand-in still has the dropped client");
}

#[tokio::test]
async fn every_request_is_written_down_for_the_tests() {
    let (fake, obs) = connected().await;
    fake.clear_requests();
    obs.call(
        "SetInputMute",
        json!({"inputName": "Mic/Aux", "inputMuted": true}),
    )
    .await
    .unwrap();
    let requests = fake.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].0, "SetInputMute");
    assert_eq!(requests[0].1["inputMuted"], true);
}
