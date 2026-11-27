//! The whole path, end to end on this computer: a stand-in phone, over real TLS, through
//! the link and the hub, to the stand-in OBS, and back with only what OBS confirmed.

use std::sync::Arc;
use std::time::Duration;

use deck_core::deck::{Action, Key, Page, Profile, Settings};
use deck_core::hub::Hub;
use deck_core::laptop::FakeLaptop;
use deck_core::live::Live;
use deck_core::runner::Runner;
use deck_link::server::local_address;
use deck_link::{glue, Identity, Link, Phones, StandInPhone, Timing};
use deck_obs::{Client, Events, FakeObs};
use serde_json::{json, Value};

async fn until(phone: &mut StandInPhone, wanted: impl Fn(&Value) -> bool) -> Value {
    loop {
        let message = phone.next().await.expect("the PC keeps talking");
        if wanted(&message) {
            return message;
        }
    }
}

#[tokio::test]
async fn a_phone_pairs_presses_a_key_and_sees_obs_confirm_it() {
    // OBS, the deck, the hub
    let fake = FakeObs::start().await.unwrap();
    let obs = Arc::new(
        Client::connect(&fake.url(), None, Events::ALL)
            .await
            .unwrap(),
    );
    let mut obs_events = obs.events();
    let keys = vec![
        Key::new("Gameplay", Action::new("scene", &[("name", "Gameplay")])),
        Key::new("Mic", Action::new("mute.toggle", &[("source", "Mic/Aux")])),
    ];
    let settings = Settings {
        profiles: vec![Profile::new("Streaming", vec![Page::new("Main", keys)])],
        panic: vec![Action::new("mute", &[("source", "Mic/Aux")])],
        ..Settings::default()
    };
    let runner = Arc::new(Runner::new(Some(obs.clone()), Arc::new(FakeLaptop::new())));
    let (hub, out) = Hub::new(settings.clone(), runner);
    let live = Live::start(
        &obs,
        settings.mic_guard.clone(),
        Arc::new(|| 0.0),
        Arc::new(|| 0.0),
    )
    .await
    .unwrap();
    hub.attach(live);
    let feeding = hub.clone();
    tokio::spawn(async move {
        while let Ok(event) = obs_events.recv().await {
            feeding.obs_event(&event);
        }
    });

    // The link, and the glue between it and the hub
    let (link, events) = Link::start(
        Identity::in_memory().unwrap(),
        Phones::in_memory(),
        "PC",
        Some(0),
        Timing::default(),
    )
    .await
    .unwrap();
    let link = Arc::new(link);
    let (others, mut news) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(glue::run(link.clone(), events, hub.clone(), out, others));

    // The phone pairs with the QR code's ticket
    let mut phone = StandInPhone::connect(local_address(link.port()), link.fingerprint(), true)
        .await
        .unwrap();
    let paired = phone
        .pair_with_ticket(&link.new_ticket(), "Asus ZenFone")
        .await
        .unwrap();
    assert_eq!(paired["type"], "paired");
    assert!(matches!(
        news.recv().await,
        Some(deck_link::LinkEvent::Paired { .. })
    ));
    let deck = until(&mut phone, |m| m["type"] == "deck").await;
    let state = until(&mut phone, |m| m["type"] == "state").await;
    assert_eq!(state["scene"], "Starting soon");
    assert!(
        !deck
            .to_string()
            .contains("mute.toggle\",\"source\":\"Mic/Aux\",\"do\""),
        "no actions on the phone"
    );

    // A press, timed from tap to answer
    let key = deck["pages"][0]["keys"][0]["id"].as_str().unwrap();
    let started = std::time::Instant::now();
    phone
        .send(&json!({"type": "press", "id": 1, "deck": deck["id"], "key": key}))
        .await;
    // The answer and OBS's confirmation, in whichever order they come
    let (mut ack, mut confirmed) = (None, false);
    while ack.is_none() || !confirmed {
        let message = phone.next().await.expect("the PC keeps talking");
        if message["type"] == "ack" {
            ack = Some((message, started.elapsed()));
        } else if message["type"] == "state" && message["scene"] == "Gameplay" {
            confirmed = true; // the phone shows it once OBS confirmed it
        }
    }
    let (ack, took) = ack.unwrap();
    assert_eq!(
        (ack["id"].clone(), ack["ok"].clone()),
        (json!(1), json!(true))
    );
    assert_eq!(fake.world().current_scene, "Gameplay");
    // CLAUDE.md: tap to OBS action under 150 ms for half of taps. Here it is all on one
    // computer, so this checks our own share of it; the owner measures the real one.
    assert!(took < Duration::from_millis(150), "{took:?}");

    // Panic from the phone, and Undo
    phone.send(&json!({"type": "panic", "id": 2})).await;
    assert_eq!(
        until(&mut phone, |m| m["type"] == "ack").await["toast"],
        "Hidden. Tap Undo to bring it back."
    );
    assert!(fake.world().muted["Mic/Aux"]);
    phone.send(&json!({"type": "undo", "id": 3})).await;
    assert_eq!(
        until(&mut phone, |m| m["type"] == "ack").await["toast"],
        "Back as it was"
    );
    assert!(!fake.world().muted["Mic/Aux"]);
}
