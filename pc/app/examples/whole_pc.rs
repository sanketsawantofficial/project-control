//! The PC app without its window, for the phone app's own test of both apps together
//! (phone/shared, WholeAppTest.kt): the real engine, link and OBS client, with a small deck.
//! It prints one line of JSON (the QR code's link, and which OBS it is on) once OBS is
//! connected, and stops when its standard input closes.
//!
//! REAL_OBS_URL (scripts/real-obs.sh) puts it on real OBS; without it, on the stand-in.
//!
//!     cargo run -q -p deck-app --example whole_pc

use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use deck_app::engine::{ObsChoice, Options};
use deck_app::Engine;
use deck_core::deck::{Action, Key, Page, Profile, Settings};
use deck_core::laptop::FakeLaptop;
use deck_core::store;
use deck_obs::{Client, Events, FakeObs};
use serde_json::json;

/// The two scenes the test moves between; the second is Panic's safe scene.
const SCENES: [&str; 2] = ["Gameplay", "BRB"];

#[tokio::main]
async fn main() {
    let real = std::env::var("REAL_OBS_URL")
        .ok()
        .filter(|url| !url.is_empty());
    // The stand-in stays open as long as this does
    let mut stand_in = None;
    let url = match &real {
        Some(url) => {
            let obs = Client::connect(url, None, Events::ALL)
                .await
                .expect("real OBS answers");
            for scene in SCENES {
                // Refused when it is there from an earlier run
                let _ = obs.call("CreateScene", json!({"sceneName": scene})).await;
            }
            url.clone()
        }
        None => {
            let fake = FakeObs::start().await.expect("the stand-in OBS");
            let url = fake.url();
            stand_in = Some(fake);
            url
        }
    };

    let folder = std::env::temp_dir().join(format!("deck-whole-{}", std::process::id()));
    let deck = Settings {
        profiles: vec![Profile::new(
            "Streaming",
            vec![Page::new(
                "Main",
                SCENES
                    .iter()
                    .map(|scene| Key::new(scene, Action::new("scene", &[("name", scene)])))
                    .collect(),
            )],
        )],
        panic: vec![Action::new("scene", &[("name", SCENES[1])])],
        ..Settings::default()
    };
    std::fs::create_dir_all(&folder).expect("a folder of its own");
    store::save(&folder.join(store::DECK_FILE), &deck).expect("the deck is saved");
    let engine = Engine::start(Options {
        folder: folder.clone(),
        obs: ObsChoice::At {
            url,
            password: None,
        },
        port: Some(0),
        laptop: Arc::new(FakeLaptop::new()),
        pc_name: "Whole PC".into(),
        timing: Default::default(),
        retry: Duration::from_millis(200),
        stats_every: Duration::from_secs(1),
        announce: false,
    })
    .await
    .expect("the app starts");
    let mut view = engine.view();
    view.wait_for(|view| view.obs.connected)
        .await
        .expect("OBS connects");
    println!(
        "{}",
        json!({"link": engine.show_pairing(), "realObs": real.is_some()})
    );

    // Stop when the test closes our input
    tokio::task::spawn_blocking(|| std::io::stdin().read_to_end(&mut Vec::new()))
        .await
        .ok();
    engine.stop();
    drop(stand_in);
    let _ = std::fs::remove_dir_all(folder);
}
