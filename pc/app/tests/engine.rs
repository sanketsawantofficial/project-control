//! The PC app's engine, as the app runs it, in a folder of its own: the stand-in OBS
//! instead of OBS, a stand-in phone over the real encrypted link, and the files it
//! keeps on disk. Nothing here needs a window, a real OBS or a phone.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use deck_app::engine::{seen_words, PASSWORD_FILE};
use deck_app::{Engine, ObsChoice, Options, View};
use deck_core::deck::{Action, Key, Page, Profile, Settings};
use deck_core::laptop::FakeLaptop;
use deck_core::store;
use deck_link::server::local_address;
use deck_link::{StandInPhone, Timing};
use deck_obs::{FakeObs, FakeOptions};
use serde_json::{json, Value};

const MIC: &str = "Mic/Aux";

/// A new empty folder: the app's own, with the current app's beside it.
fn folders() -> (PathBuf, PathBuf) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let root = std::env::temp_dir().join(format!(
        "deck-engine-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&root);
    let shared = root.join("project-control");
    let folder = shared.join("pc");
    std::fs::create_dir_all(&shared).unwrap();
    (folder, shared)
}

fn options(folder: &Path, _shared: &Path, obs: ObsChoice) -> Options {
    Options {
        folder: folder.to_path_buf(),
        obs,
        port: Some(0),
        laptop: Arc::new(FakeLaptop::new()),
        pc_name: "Streaming PC".into(),
        timing: Timing::default(),
        retry: Duration::from_millis(50),
        stats_every: Duration::from_millis(60),
        announce: false,
    }
}

fn at(fake: &FakeObs) -> ObsChoice {
    ObsChoice::At {
        url: fake.url(),
        password: None,
    }
}

/// Wait until the view says so (or fail after a few seconds, with what it said).
async fn until(engine: &Engine, what: &str, wanted: impl Fn(&View) -> bool) -> View {
    let mut view = engine.view();
    let waited = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if wanted(&view.borrow_and_update()) {
                return;
            }
            view.changed().await.unwrap();
        }
    })
    .await;
    let now = engine.snapshot();
    assert!(waited.is_ok(), "waited for {what}; the view is {now:#?}");
    now
}

async fn connected(engine: &Engine) -> View {
    until(engine, "OBS", |view| view.obs.connected).await
}

/// A deck with a scene key and the mic's key, and Panic muting the mic.
fn streaming_deck() -> Settings {
    let keys = vec![
        Key::new("Gameplay", Action::new("scene", &[("name", "Gameplay")])),
        Key::new("Mic", Action::new("mute.toggle", &[("source", MIC)])),
    ];
    Settings {
        profiles: vec![
            Profile::new("Streaming", vec![Page::new("Main", keys)]),
            Profile::new("Meetings", vec![Page::new("Calls", Vec::new())]),
        ],
        panic: vec![Action::new("mute", &[("source", MIC)])],
        ..Settings::default()
    }
}

async fn until_phone(phone: &mut StandInPhone, wanted: impl Fn(&Value) -> bool) -> Value {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let message = phone.next().await.expect("the PC keeps talking");
            if wanted(&message) {
                return message;
            }
        }
    })
    .await
    .expect("the phone heard it")
}

// Starting

#[tokio::test]
async fn it_finds_obs_and_shows_what_obs_says() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let view = connected(&engine).await;
    assert_eq!(view.state["scene"], "Starting soon");
    assert_eq!(view.state["mic"], "on");
    assert!(
        view.obs.words.starts_with("Connected to OBS"),
        "{:?}",
        view.obs
    );
    assert!(!view.obs.practice);
    assert_eq!(view.link.pc_name, "Streaming PC");
    assert!(view.link.port > 0 && !view.link.fingerprint.is_empty());
    let problems: Vec<_> = view.check.iter().filter(|c| !c.ok).collect();
    assert!(problems.is_empty(), "{problems:?}");
    engine.stop();
}

#[tokio::test]
async fn the_stand_in_obs_is_practice_and_the_check_says_so() {
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, ObsChoice::StandIn))
        .await
        .unwrap();
    let view = connected(&engine).await;
    assert!(view.obs.practice);
    assert_eq!(
        view.obs.words,
        "Practice: the stand-in OBS, not your real one"
    );
    let practice = view.check.iter().find(|c| c.id == "practice").unwrap();
    assert!(!practice.ok);
    engine.stop();
}

#[tokio::test]
async fn when_obs_closes_it_says_so_and_comes_back_by_itself() {
    let fake = FakeObs::start().await.unwrap();
    let port = fake.port();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    drop(fake); // OBS closes
    let view = until(&engine, "OBS closed", |view| !view.obs.connected).await;
    assert_eq!(view.state["obs"], "closed");
    assert!(view.obs.words.starts_with("OBS"), "{}", view.obs.words);
    assert_eq!(view.check[0].id, "obs");

    // OBS opens again on the same port
    let again = loop {
        let options = FakeOptions::default();
        match FakeObs::with_port(options, port).await {
            Ok(fake) => break fake,
            Err(_) => tokio::time::sleep(Duration::from_millis(20)).await,
        }
    };
    let view = connected(&engine).await;
    assert_eq!(view.state["obs"], "connected");
    again.set_scene("Gameplay");
    until(&engine, "the scene", |view| {
        view.state["scene"] == "Gameplay"
    })
    .await;
    engine.stop();
}

/// The usual first problem on a new PC: OBS is open, but its remote control is off.
/// The app must say that, not "OBS is closed", and connect once it is turned on.
#[tokio::test]
async fn obs_open_with_remote_control_off_is_named_and_found_once_turned_on() {
    let fake = FakeObs::start().await.unwrap();
    let port = fake.port();
    drop(fake); // OBS's remote control is off: nothing answers on its port
    let laptop = Arc::new(FakeLaptop::new());
    laptop.set_open_apps(&["explorer.exe", "OBS64.exe"]);
    let (folder, shared) = folders();
    let mut start = options(
        &folder,
        &shared,
        ObsChoice::At {
            url: format!("ws://127.0.0.1:{port}"),
            password: None,
        },
    );
    start.laptop = laptop.clone();
    let engine = Engine::start(start).await.unwrap();
    let view = until(&engine, "the remote-control tip", |view| {
        view.obs.words == deck_app::engine::OBS_REMOTE_OFF
    })
    .await;
    assert!(!view.obs.connected);

    // With OBS closed too, it says closed
    laptop.set_open_apps(&["explorer.exe"]);
    until(&engine, "OBS closed", |view| {
        view.obs.words.starts_with("OBS is closed")
    })
    .await;

    // The person opens OBS and ticks Enable WebSocket server
    laptop.set_open_apps(&["obs64.exe"]);
    let _obs = loop {
        match FakeObs::with_port(FakeOptions::default(), port).await {
            Ok(fake) => break fake,
            Err(_) => tokio::time::sleep(Duration::from_millis(20)).await,
        }
    };
    connected(&engine).await;
    engine.stop();
}

#[tokio::test]
async fn a_password_obs_asks_for_is_typed_once_and_kept_on_this_pc() {
    let fake = FakeObs::with(FakeOptions {
        password: "hunter2-but-longer".into(),
        ..FakeOptions::default()
    })
    .await
    .unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let view = until(&engine, "a password problem", |view| {
        view.obs.words.contains("password")
    })
    .await;
    assert!(!view.obs.connected);
    engine.set_obs_password("hunter2-but-longer").unwrap();
    connected(&engine).await;
    assert_eq!(
        std::fs::read_to_string(folder.join(PASSWORD_FILE)).unwrap(),
        "hunter2-but-longer\n"
    );
    engine.stop();

    // Next start, it is used straight away
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    engine.stop();
}

#[tokio::test]
async fn a_deck_for_work_only_never_looks_for_obs() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    store::save(
        &folder.join(store::DECK_FILE),
        &Settings {
            use_obs: false,
            ..Settings::default()
        },
    )
    .unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(fake.clients(), 0, "OBS is never knocked on");
    assert!(!engine.snapshot().obs.connected);

    // Turned back on, OBS is found at once
    let mut settings = engine.hub().settings();
    settings.use_obs = true;
    engine.save_settings(settings).unwrap();
    connected(&engine).await;
    engine.stop();
}

// The deck on disk

#[tokio::test]
async fn a_deck_file_from_a_newer_app_is_left_alone() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    std::fs::create_dir_all(&folder).unwrap();
    let newer = r#"{"version": 99, "profiles": []}"#;
    std::fs::write(folder.join(store::DECK_FILE), newer).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    assert!(engine.snapshot().problem.unwrap().contains("newer version"));
    let problem = engine.save_settings(Settings::default()).unwrap_err();
    assert!(problem.contains("newer version"), "{problem}");
    assert_eq!(
        std::fs::read_to_string(folder.join(store::DECK_FILE)).unwrap(),
        newer
    );
    engine.stop();
}

#[tokio::test]
async fn a_saved_deck_reaches_every_phone_and_the_file() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    let mut phone = pair(&engine).await;
    until_phone(&mut phone, |m| m["type"] == "state").await;

    engine.save_settings(streaming_deck()).unwrap();
    let deck = until_phone(&mut phone, |m| m["type"] == "deck").await;
    assert_eq!(deck["pages"][0]["keys"][0]["label"], "Gameplay");
    let saved = store::load(&folder.join(store::DECK_FILE))
        .unwrap()
        .settings;
    assert_eq!(saved.profiles[0].pages[0].keys[0].label, "Gameplay");
    assert_eq!(engine.snapshot().settings.profiles.len(), 2);
    engine.stop();
}

#[tokio::test]
async fn a_phone_switching_decks_is_saved() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    store::save(&folder.join(store::DECK_FILE), &streaming_deck()).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    let mut phone = pair(&engine).await;
    phone
        .send(&json!({"type": "profile", "id": 1, "name": "Meetings"}))
        .await;
    let ack = until_phone(&mut phone, |m| m["type"] == "ack").await;
    assert_eq!(ack["toast"], "Showing Meetings");
    until(&engine, "the deck in use", |view| view.settings.active == 1).await;
    let saved = store::load(&folder.join(store::DECK_FILE))
        .unwrap()
        .settings;
    assert_eq!(saved.active, 1, "the PC keeps the deck in use");
    engine.stop();
}

// What the window does

#[tokio::test]
async fn panic_from_the_pc_works_with_no_phone_at_all() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    store::save(&folder.join(store::DECK_FILE), &streaming_deck()).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    let ack = engine.request(json!({"type": "panic"})).await;
    assert_eq!(ack["toast"], "Hidden. Tap Undo to bring it back.");
    assert!(fake.world().muted[MIC]);
    let view = until(&engine, "Undo", |view| view.state["canUndo"] == true).await;
    assert_eq!(
        view.toast.unwrap().text,
        "Hidden. Tap Undo to bring it back."
    );
    until(&engine, "the mic muted", |view| {
        view.state["mic"] == "muted"
    })
    .await;

    engine.undo();
    until(&engine, "Undo done", |view| {
        view.toast
            .as_ref()
            .is_some_and(|t| t.text == "Back as it was")
    })
    .await;
    assert!(!fake.world().muted[MIC]);
    engine.stop();
}

#[tokio::test]
async fn the_window_presses_a_key_as_a_phone_would() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    store::save(&folder.join(store::DECK_FILE), &streaming_deck()).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    let key = engine.hub().settings().profiles[0].pages[0].keys[0]
        .id
        .clone();
    engine.press(&key);
    until(&engine, "Gameplay on air", |view| {
        view.state["scene"] == "Gameplay"
    })
    .await;
    assert_eq!(fake.world().current_scene, "Gameplay");
    engine.stop();
}

#[tokio::test]
async fn presses_count_for_favourites_but_try_this_key_and_scenes_never_do() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    store::save(&folder.join(store::DECK_FILE), &streaming_deck()).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    let keys = engine.hub().settings().profiles[0].pages[0].keys.clone();
    let (scene, mic) = (keys[0].id.clone(), keys[1].id.clone());
    let deck = engine.hub().deck_message()["id"].clone();
    let press =
        |key: &str, trying: bool| json!({"type": "press", "deck": deck, "key": key, "try": trying});
    let counted = |engine: &Engine| -> u32 {
        engine
            .snapshot()
            .usage
            .decks
            .values()
            .map(|d| d.total())
            .sum()
    };
    // The count is written off to the side, after the answer: wait for it
    let counts = |wanted: u32| {
        let engine = engine.clone();
        async move {
            until(&engine, "the count", |view| {
                view.usage.decks.values().map(|d| d.total()).sum::<u32>() == wanted
            })
            .await;
        }
    };
    let ack = engine.request(press(&mic, false)).await;
    assert_eq!(ack["ok"], true, "{ack}");
    counts(1).await;
    let ack = engine.request(press(&mic, true)).await;
    assert_eq!(ack["ok"], true, "{ack}");
    let ack = engine.request(press(&scene, false)).await;
    assert_eq!(ack["ok"], true, "{ack}");
    // One more real press: the count goes to 2, so Try and the scene key added nothing
    engine.request(press(&mic, false)).await;
    counts(2).await;
    let file = folder.join(deck_core::usage::FILE);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(
        text.contains(&mic) && !text.contains("Mic"),
        "ids and counts only: {text}"
    );
    // Turned off: nothing more is counted
    engine.change_settings(|s| s.suggestions_off = true);
    engine.request(press(&mic, false)).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(counted(&engine), 2, "nothing counted while turned off");
    engine.forget_counts();
    assert!(!file.exists(), "Forget the counts deletes the file");
    assert_eq!(counted(&engine), 0);
    engine.stop();
}

#[tokio::test]
async fn the_check_and_its_fixes_work_from_the_pc() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    fake.set_muted(MIC, true);
    let view = until(&engine, "the muted mic in the check", |view| {
        view.check.iter().any(|c| c.id == "mic" && !c.ok)
    })
    .await;
    let mic = view.check.iter().find(|c| c.id == "mic").unwrap();
    assert_eq!((mic.fix, mic.fix_words), ("unmute", "Unmute"));
    let ack = engine
        .request(json!({"type": "fix", "what": "unmute"}))
        .await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert_eq!(ack["check"], json!([]), "nothing left in the way");
    until(&engine, "the mic on in the check", |view| {
        view.check.iter().all(|c| c.ok)
    })
    .await;
    engine.stop();
}

#[tokio::test]
async fn turning_mic_guard_off_from_settings_is_saved_and_heard() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    let mut settings = engine.hub().settings();
    settings.mic_guard.on = false;
    engine.save_settings(settings).unwrap();
    let view = until(&engine, "Mic Guard off in the check", |view| {
        view.check.iter().any(|c| c.id == "micguard" && !c.ok)
    })
    .await;
    assert!(!view.settings.mic_guard.on);
    let saved = store::load(&folder.join(store::DECK_FILE))
        .unwrap()
        .settings;
    assert!(!saved.mic_guard.on);
    engine.stop();
}

// Phones

/// Pair a stand-in phone with the QR code's ticket, as the camera would.
async fn pair(engine: &Engine) -> StandInPhone {
    let link = engine.show_pairing();
    let ticket = link
        .split('#')
        .nth(1)
        .unwrap()
        .split('&')
        .find_map(|part| part.strip_prefix("t="))
        .unwrap()
        .to_string();
    let view = engine.snapshot();
    let mut phone =
        StandInPhone::connect(local_address(view.link.port), &view.link.fingerprint, true)
            .await
            .unwrap();
    let paired = phone
        .pair_with_ticket(&ticket, "Asus ZenFone")
        .await
        .unwrap();
    assert_eq!(paired["type"], "paired", "{paired}");
    phone
}

#[tokio::test]
async fn the_qr_code_pairs_a_phone_and_the_next_phone_gets_a_new_ticket() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let link = engine.show_pairing();
    assert!(link.contains("/pair#v=2&h="), "{link}");
    assert!(link.contains("&n=Streaming%20PC"), "{link}");
    assert_eq!(engine.snapshot().pairing.as_deref(), Some(link.as_str()));

    let _phone = pair(&engine).await;
    let view = until(&engine, "the phone in the list", |view| {
        view.phones.iter().any(|p| p.connected)
    })
    .await;
    assert_eq!(view.phones[0].name, "Asus ZenFone");
    assert_eq!(view.toast.unwrap().text, "Paired with Asus ZenFone");
    assert_ne!(view.pairing.unwrap(), link, "the used ticket is replaced");
    assert_eq!(seen_words(view.phones[0].seen, true), "Connected now");

    engine.hide_pairing();
    assert!(engine.snapshot().pairing.is_none());
    engine.stop();
}

#[tokio::test]
async fn a_web_browser_gets_the_deck_page_and_pairs_with_the_same_ticket() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let laptop = Arc::new(FakeLaptop::new());
    let mut opts = options(&folder, &shared, at(&fake));
    opts.laptop = laptop.clone();
    let engine = Engine::start(opts).await.unwrap();
    let view = engine.snapshot();
    let here = local_address(view.link.port);
    // The page is there from the start, with the app's own icons
    let page = deck_link::phone::fetch_page(here, &view.link.fingerprint, "/")
        .await
        .unwrap();
    assert!(page.starts_with("HTTP/1.1 200"), "{page}");
    assert!(
        page.contains(deck_app::icons::icon("mic")),
        "drawn with the app's icons"
    );
    // Add a phone shows the browser's address too, with the same ticket as the QR code
    let link = engine.show_pairing();
    let ticket = link.split("t=").nth(1).unwrap().split('&').next().unwrap();
    let view = engine.snapshot();
    match (&view.browser_pairing, view.link.addresses.first()) {
        (Some(browser), Some(address)) => {
            assert!(
                browser.starts_with(&format!(
                    "https://{address}:{}/#t={ticket}&f=",
                    view.link.port
                )),
                "{browser}"
            );
            engine.copy_browser_link();
            assert!(laptop
                .calls()
                .contains(&("copy_text".into(), browser.clone())));
        }
        (None, None) => {} // no home network here: nothing for a browser to open
        other => panic!("the browser's address follows the PC's: {other:?}"),
    }
    // The browser pairs with that ticket; the QR code then gets a new one
    let mut browser = StandInPhone::connect(here, &view.link.fingerprint, false)
        .await
        .unwrap();
    let paired = browser
        .pair_with_ticket(ticket, "Browser on iPad")
        .await
        .unwrap();
    assert_eq!(paired["type"], "paired", "{paired}");
    let view = until(&engine, "the browser in the list", |view| {
        view.phones.iter().any(|p| p.connected)
    })
    .await;
    assert_eq!(view.phones[0].name, "Browser on iPad");
    engine.hide_pairing();
    assert!(engine.snapshot().browser_pairing.is_none());
    engine.stop();
}

#[tokio::test]
async fn pairing_by_matching_numbers_waits_for_yes_on_the_pc() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let view = engine.snapshot();
    let mut phone =
        StandInPhone::connect(local_address(view.link.port), &view.link.fingerprint, false)
            .await
            .unwrap();
    let shown = phone.pair_with_numbers("Old tablet").await.unwrap();
    let asking = until(&engine, "the question", |view| view.asking.is_some())
        .await
        .asking
        .unwrap();
    assert_eq!(asking.name, "Old tablet");
    assert_eq!(asking.code, shown, "both screens show the same number");
    assert!(engine.answer_pairing(true));
    let paired = phone.next().await.unwrap();
    assert_eq!(paired["type"], "paired", "{paired}");
    until(&engine, "the question gone", |view| view.asking.is_none()).await;
    until(&engine, "the tablet in the list", |view| {
        view.phones.iter().any(|p| p.name == "Old tablet")
    })
    .await;
    engine.stop();
}

#[tokio::test]
async fn phones_and_the_pcs_identity_are_kept_across_restarts() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let fingerprint = engine.snapshot().link.fingerprint;
    let mut phone = pair(&engine).await;
    let welcome = until_phone(&mut phone, |m| m["type"] == "state").await;
    assert_eq!(welcome["type"], "state");
    let id = engine.snapshot().phones[0].id.clone();
    engine.stop();

    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let view = engine.snapshot();
    assert_eq!(
        view.link.fingerprint, fingerprint,
        "the phone trusts the same PC"
    );
    assert_eq!(view.phones.len(), 1);
    assert_eq!(view.phones[0].id, id);
    assert!(!view.phones[0].connected);
    engine.stop();
}

#[tokio::test]
async fn a_phone_is_renamed_and_forgotten_from_the_pc() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let mut phone = pair(&engine).await;
    let id = until(&engine, "the phone", |view| !view.phones.is_empty())
        .await
        .phones[0]
        .id
        .clone();
    assert_eq!(
        engine.rename_phone(&id, "Desk phone").unwrap(),
        "Desk phone"
    );
    assert_eq!(engine.snapshot().phones[0].name, "Desk phone");
    let you = until_phone(&mut phone, |m| {
        m["type"] == "you" && m["name"] == "Desk phone"
    })
    .await;
    assert_eq!(you["name"], "Desk phone", "the phone hears its new name");
    assert!(engine.forget_phone(&id));
    assert!(engine.snapshot().phones.is_empty());
    let refused = until_phone(&mut phone, |m| m["type"] == "refused").await;
    assert_eq!(refused["kind"], "unknown_phone");
    engine.stop();
}

#[tokio::test]
async fn a_phone_renames_and_unpairs_itself() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let mut phone = pair(&engine).await;
    let you = until_phone(&mut phone, |m| m["type"] == "you").await;
    assert!(
        you["name"].is_string(),
        "on sign-in the phone hears its name: {you}"
    );
    until_phone(&mut phone, |m| m["type"] == "state").await;
    // Identify: the phone hears its own name, to show it big
    let id = engine.snapshot().phones[0].id.clone();
    engine.identify_phone(&id).unwrap();
    let shown = until_phone(&mut phone, |m| m["type"] == "identify").await;
    assert_eq!(shown["name"], you["name"]);
    assert!(engine.identify_phone("nobody").is_err());
    phone
        .send(&json!({"type": "rename_me", "id": "7", "name": "  Desk phone "}))
        .await;
    let ack = until_phone(&mut phone, |m| m["type"] == "ack" && m["id"] == "7").await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert_eq!(ack["toast"], "This phone is now called Desk phone");
    assert_eq!(
        ack["name"], "Desk phone",
        "the phone shows the name the PC kept"
    );
    until(&engine, "the new name", |view| {
        view.phones.iter().any(|p| p.name == "Desk phone")
    })
    .await;
    phone.send(&json!({"type": "forget_me", "id": "8"})).await;
    let ack = until_phone(&mut phone, |m| m["type"] == "ack" && m["id"] == "8").await;
    assert_eq!(ack["ok"], true);
    let refused = until_phone(&mut phone, |m| m["type"] == "refused").await;
    assert_eq!(refused["kind"], "unknown_phone");
    until(&engine, "no phones", |view| view.phones.is_empty()).await;
    engine.stop();
}

#[tokio::test]
async fn a_phone_says_how_it_is_and_how_fast_it_answers() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let mut phone = pair(&engine).await;
    until_phone(&mut phone, |m| m["type"] == "state").await;
    phone
        .send(
            &json!({"type": "health", "battery": 18, "charging": false, "network": "wifi",
                      "android": "14", "app": "0.57.0", "effects": "Auto", "light": true}),
        )
        .await;
    let view = until(&engine, "the phone's news", |view| {
        view.phones.iter().any(|p| p.health.is_some())
    })
    .await;
    let health = view.phones[0].health.clone().unwrap();
    assert_eq!(
        (health.battery, health.network.as_str()),
        (Some(18), "wifi")
    );
    // The PC asks it to answer at once, and times it
    let ping = until_phone(&mut phone, |m| m["type"] == "ping").await;
    phone.send(&json!({"type": "pong", "t": ping["t"]})).await;
    until(&engine, "how fast it answers", |view| {
        view.phones[0]
            .health
            .as_ref()
            .is_some_and(|h| h.answers_ms.is_some())
    })
    .await;
    // Effects from the PC: the phone hears the choice
    let id = view.phones[0].id.clone();
    engine.set_phone_effects(&id, "Light").unwrap();
    let told = until_phone(&mut phone, |m| m["type"] == "effects").await;
    assert_eq!(told["effects"], "Light");
    assert!(engine.set_phone_effects(&id, "Sparkles").is_err());
    engine.stop();
}

#[tokio::test]
async fn a_phone_sees_obs_close_and_open_through_the_engine() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    let mut phone = pair(&engine).await;
    let state = until_phone(&mut phone, |m| m["type"] == "state").await;
    assert_eq!(state["obs"], "connected");
    fake.drop_clients();
    let state = until_phone(&mut phone, |m| m["type"] == "state" && m["obs"] == "closed").await;
    assert!(state["text"].as_str().unwrap().starts_with("OBS"));
    let state = until_phone(&mut phone, |m| {
        m["type"] == "state" && m["obs"] == "connected"
    })
    .await;
    assert_eq!(state["scene"], "Starting soon");
    engine.stop();
}

// What happened, and OBS's figures

#[tokio::test]
async fn what_happened_is_kept_newest_first() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    store::save(&folder.join(store::DECK_FILE), &streaming_deck()).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    let _phone = pair(&engine).await;
    until(&engine, "the pairing logged", |view| {
        view.log
            .iter()
            .any(|entry| entry.what == "Paired: Asus ZenFone")
    })
    .await;
    engine.request(json!({"type": "panic"})).await;
    until(&engine, "Panic logged", |view| {
        view.log
            .first()
            .is_some_and(|entry| entry.what == "Panic hid the stream")
    })
    .await;
    engine.request(json!({"type": "undo"})).await;
    let view = until(&engine, "Undo logged", |view| {
        view.log
            .first()
            .is_some_and(|entry| entry.what == "Put back as it was")
    })
    .await;
    let lines: Vec<&str> = view.log.iter().map(|entry| entry.what.as_str()).collect();
    assert!(lines.ends_with(&["Connected to OBS 32.0.0"]), "{lines:?}");
    fake.set_output("stream", true);
    until(&engine, "the stream logged", |view| {
        view.log
            .first()
            .is_some_and(|entry| entry.what == "Stream started")
    })
    .await;
    fake.set_output("stream", false);
    let view = until(&engine, "its end logged", |view| {
        view.log
            .first()
            .is_some_and(|entry| entry.what == "Stream ended")
    })
    .await;
    assert!(view.log[0].who.starts_with("After "), "{:?}", view.log[0]);
    engine.stop();
}

#[tokio::test]
async fn live_figures_come_from_obs_and_only_while_live() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    let asked = || {
        fake.requests()
            .iter()
            .filter(|(name, _)| name == "GetStreamStatus")
            .count()
    };
    let before = asked(); // the first look at OBS asks once, to know if it's live
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        engine.snapshot().stream.is_none(),
        "nothing is read off air"
    );
    assert_eq!(asked(), before, "OBS isn't asked again while off air");
    fake.set_output("stream", true);
    let view = until(&engine, "the figures", |view| view.stream.is_some()).await;
    let stream = view.stream.unwrap();
    assert!(stream.kbps > 1000, "{stream:?}");
    assert_eq!(stream.dropped_percent, 0.0);
    // The figures alone leave the revision as it was: the window redraws only them
    let revision = view.revision;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let later = engine.snapshot();
    assert_eq!(later.revision, revision, "figures only, no full redraw");
    // Stats: OBS's own figures, and the speed for the chart, while live
    let view = until(&engine, "OBS's figures", |view| {
        view.obs_stats.is_some() && view.speeds.len() >= 2
    })
    .await;
    let obs = view.obs_stats.unwrap();
    assert_eq!(obs.fps, 30.0);
    assert_eq!(obs.fps_set, 30.0, "read from OBS's Video settings");
    // Counted from the stream's start: the 1,000 frames OBS drew before it aren't in it
    assert_eq!((obs.missed, obs.drawn), (0, 0));
    fake.set_output("stream", false);
    until(&engine, "the figures gone", |view| {
        view.stream.is_none() && view.speeds.is_empty() && view.obs_stats.is_none()
    })
    .await;
    // Off air, OBS's figures are read only while the Stats page is open
    engine.watch_stats(true);
    until(&engine, "OBS's figures off air", |view| {
        view.obs_stats.is_some()
    })
    .await;
    engine.watch_stats(false);
    until(&engine, "OBS's figures gone", |view| {
        view.obs_stats.is_none()
    })
    .await;
    engine.stop();
}

// Settings

#[tokio::test]
async fn the_mic_level_shows_only_while_settings_watches_it() {
    let fake = FakeObs::start().await.unwrap();
    fake.world().levels.insert(MIC.into(), 0.25);
    fake.start_meters(Duration::from_millis(20));
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    assert!(engine.snapshot().mic_level.is_none());
    engine.watch_level(true);
    let view = until(&engine, "a level", |view| view.mic_level.is_some()).await;
    let db = view.mic_level.unwrap();
    assert!(
        (-13.0..=-11.0).contains(&db),
        "0.25 is about -12 dB, got {db}"
    );
    engine.watch_level(false);
    until(&engine, "no level", |view| view.mic_level.is_none()).await;
    fake.stop_meters();
    engine.stop();
}

#[tokio::test]
async fn starting_over_brings_a_fresh_deck_and_forgets_every_phone() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    store::save(&folder.join(store::DECK_FILE), &streaming_deck()).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let mut phone = pair(&engine).await;
    until(&engine, "the phone", |view| !view.phones.is_empty()).await;
    engine.start_over().unwrap();
    let view = engine.snapshot();
    assert!(view.phones.is_empty());
    assert!(!view.settings.welcomed, "the first-run questions come back");
    assert_eq!(view.settings.profiles.len(), 1);
    assert!(
        view.settings.profiles[0].pages[0].keys.is_empty(),
        "a fresh deck"
    );
    assert_eq!(view.log.len(), 1);
    let saved = store::load(&folder.join(store::DECK_FILE))
        .unwrap()
        .settings;
    assert!(saved.profiles[0].pages[0].keys.is_empty());
    assert!(!saved.welcomed);
    let refused = until_phone(&mut phone, |m| m["type"] == "refused").await;
    assert_eq!(refused["kind"], "unknown_phone");
    engine.stop();
}

// Shortcuts

#[tokio::test]
async fn ctrl_alt_p_runs_panic_and_other_keys_never_reach_the_app() {
    use deck_app::shortcuts::{self, FakeShortcuts, PANIC};
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    store::save(&folder.join(store::DECK_FILE), &streaming_deck()).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    let keys = FakeShortcuts::default();
    shortcuts::connect(&engine, &keys);
    assert!(!keys.press("Ctrl+Alt+Q"), "only the app's own keys");
    assert!(keys.press(PANIC));
    until(&engine, "the mic muted", |view| {
        view.state["mic"] == "muted"
    })
    .await;
    assert!(fake.world().muted[MIC]);
    engine.stop();
}

#[tokio::test]
async fn a_keys_shortcut_runs_it_from_any_app_and_follows_the_deck_in_use() {
    use deck_app::shortcuts::{FakeShortcuts, KeyShortcuts, PANIC};
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let mut deck = streaming_deck();
    deck.profiles[0].pages[0].keys[0].shortcut = "Ctrl+Alt+1".into();
    // The app's own shortcut is never given to a key
    deck.profiles[0].pages[0].keys[1].shortcut = PANIC.into();
    store::save(&folder.join(store::DECK_FILE), &deck).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    let keys = std::sync::Arc::new(FakeShortcuts::default());
    let mut following = KeyShortcuts::new(keys.clone());
    assert_eq!(following.follow(&engine.settings(), &engine), None);
    assert!(keys.press("Ctrl+Alt+1"));
    until(&engine, "Gameplay on air", |view| {
        view.state["scene"] == "Gameplay"
    })
    .await;
    assert!(
        !keys.press(PANIC),
        "Panic's keys stay Panic's, never a key's"
    );
    // Another deck in use: its keys' shortcuts only, the first deck's given back
    engine.change_settings(|settings| settings.active = 1);
    following.follow(&engine.settings(), &engine);
    assert!(!keys.press("Ctrl+Alt+1"));
    // One another app holds is named, and the others still work
    let taken = std::sync::Arc::new(FakeShortcuts::with_taken(&["Ctrl+Alt+2"]));
    let mut busy = KeyShortcuts::new(taken.clone());
    engine.change_settings(|settings| {
        settings.active = 0;
        settings.profiles[0].pages[0].keys[1].shortcut = "Ctrl+Alt+2".into();
    });
    let said = busy.follow(&engine.settings(), &engine).unwrap();
    assert!(said.contains("Ctrl+Alt+2 (Mic)"), "{said}");
    assert!(taken.press("Ctrl+Alt+1"));
    engine.stop();
}

#[tokio::test]
async fn ctrl_alt_u_undoes_panic_from_any_app() {
    use deck_app::shortcuts::{self, FakeShortcuts, PANIC, UNDO};
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    store::save(&folder.join(store::DECK_FILE), &streaming_deck()).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    let keys = FakeShortcuts::default();
    shortcuts::connect(&engine, &keys);
    assert!(keys.press(PANIC));
    until(&engine, "the mic muted", |view| {
        view.state["mic"] == "muted"
    })
    .await;
    assert!(keys.press(UNDO));
    until(&engine, "the mic back on", |view| view.state["mic"] == "on").await;
    assert!(!fake.world().muted[MIC]);
    engine.stop();
}

#[tokio::test]
async fn one_taken_shortcut_leaves_the_other_working() {
    use deck_app::shortcuts::{self, FakeShortcuts, PANIC, UNDO};
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let keys = FakeShortcuts::with_taken(&[UNDO]);
    shortcuts::connect(&engine, &keys);
    let toast = engine.snapshot().toast.unwrap();
    assert!(
        toast
            .text
            .starts_with("Ctrl+Alt+U is used by another app, so it won't run Undo"),
        "{}",
        toast.text
    );
    assert!(!keys.press(UNDO));
    assert!(keys.press(PANIC), "Panic still listens");
    engine.stop();
}

#[tokio::test]
async fn a_shortcut_another_app_holds_is_named_once() {
    use deck_app::shortcuts::{self, FakeShortcuts, PANIC};
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let keys = FakeShortcuts::with_taken(&[PANIC]);
    shortcuts::connect(&engine, &keys);
    let toast = engine.snapshot().toast.unwrap();
    assert!(!toast.ok);
    assert!(
        toast.text.starts_with("Ctrl+Alt+P is used by another app"),
        "{}",
        toast.text
    );
    assert!(!keys.press(PANIC));
    engine.stop();
}

// The sound board

#[tokio::test]
async fn the_pcs_sounds_page_adds_changes_and_removes_sounds() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let file = shared.join("Air horn.mp3");
    std::fs::write(&file, b"RIFF\0\0\0\0WAVEfmt data1").unwrap();
    assert_eq!(engine.add_sound(&file, "").unwrap(), "Air horn");
    let view = engine.snapshot();
    let sound = view.sounds[0].clone();
    let id = sound.id;
    assert_eq!(
        (sound.name.as_str(), sound.volume, view.sounds_master),
        ("Air horn", 100, 100)
    );
    engine.change_sound_volume(&id, -5);
    engine.change_sounds_master(-10);
    let view = engine.snapshot();
    assert_eq!((view.sounds[0].volume, view.sounds_master), (95, 90));
    // Group, off the phones, trimmed, Play both, a list
    engine.set_sound_group(&id, "Memes");
    engine.set_sound_hidden(&id, true);
    engine.change_sound_start(&id, 1_500);
    engine.change_sound_length(&id, -2);
    engine.set_sounds_both(true);
    engine.set_sounds_pads(false);
    engine.set_sound_fade(&id, true);
    engine.set_sounds_duck(true);
    let view = engine.snapshot();
    let sound = &view.sounds[0];
    assert_eq!(sound.group, "Memes");
    assert!(sound.hidden);
    assert_eq!(
        (sound.start_ms, sound.plays_for_ms()),
        (1_500, Some(30_000))
    );
    assert!(view.sounds_both && !view.sounds_pads);
    assert!(sound.fade && view.sounds_duck);
    engine.change_sound_length(&id, 5);
    assert_eq!(
        engine.snapshot().sounds[0].plays_for_ms(),
        None,
        "back to the whole sound"
    );
    assert!(
        folder.join("sounds").join("sounds.json").exists(),
        "kept in the app's folder"
    );
    engine.remove_sound(&id);
    assert!(engine.snapshot().sounds.is_empty());
    assert!(engine.add_sound(&shared.join("missing.mp3"), "").is_err());

    // Two picked at once are both added; a broken one and one already there say so
    // (beta.10's hand test: a broken file was "Added", and only the first of two came)
    let made = |name: &str, data: &[u8]| {
        let path = shared.join(name);
        std::fs::write(&path, data).unwrap();
        path
    };
    let before = engine.snapshot().sounds.len();
    let one = made("Drum.wav", b"RIFF\0\0\0\0WAVEfmt data2");
    let two = made("Clap.wav", b"RIFF\0\0\0\0WAVEfmt data3");
    deck_app::ui::add_files(&engine, &[one.clone(), two], "");
    assert_eq!(engine.snapshot().sounds.len(), before + 2);
    assert_eq!(engine.snapshot().toast.unwrap().text, "Added 2 sounds");
    let broken = made("Broken.mp3", b"<html>not found</html>");
    let said = engine.add_sound(&broken, "").unwrap_err();
    assert!(
        said.starts_with("Broken.mp3 has no sound") && said.contains("MP3 or WAV"),
        "{said}"
    );
    assert!(engine
        .add_sound(&one, "")
        .unwrap_err()
        .contains("on your board already, as Drum"));
    engine.stop();
}

#[tokio::test]
async fn decks_go_to_a_file_and_come_back_and_a_backup_restores_them() {
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, ObsChoice::StandIn))
        .await
        .unwrap();
    engine.save_settings(streaming_deck()).unwrap();

    // Every deck to a file, then the file read back: same names get a number
    let file = folder.join("All decks.json");
    engine.export_decks(true, &file, "").unwrap();
    // Locked with a password (plan 6.75): refused without it or with a wrong one
    let locked = folder.join("Locked decks.json");
    engine
        .export_decks(true, &locked, "a long password")
        .unwrap();
    assert!(engine.read_deck_file(&locked, "").is_err());
    assert!(engine.read_deck_file(&locked, "not the password").is_err());
    assert_eq!(
        engine
            .read_deck_file(&locked, "a long password")
            .unwrap()
            .decks
            .len(),
        2
    );
    let incoming = engine.read_deck_file(&file, "").unwrap();
    assert_eq!(incoming.decks.len(), 2);
    assert!(
        incoming.summary[0].starts_with("Streaming 2"),
        "{:?}",
        incoming.summary
    );
    engine.add_decks(incoming, false).unwrap();
    let names: Vec<String> = engine
        .hub()
        .settings()
        .profiles
        .iter()
        .map(|deck| deck.name.clone())
        .collect();
    assert_eq!(
        names,
        ["Streaming", "Meetings", "Streaming 2", "Meetings 2"]
    );

    // A kept backup, a change, then Restore: the change goes, and is itself backed up
    engine.back_up_now().unwrap();
    let kept = engine.backups().into_iter().find(|b| !b.auto).unwrap();
    engine.save_settings(streaming_deck()).unwrap();
    assert_eq!(engine.hub().settings().profiles.len(), 2);
    engine.restore(&kept.path).unwrap();
    assert_eq!(engine.hub().settings().profiles.len(), 4);
    assert!(engine.backups().iter().filter(|b| !b.auto).count() >= 2);
    engine.stop();
}

// After the stream

#[tokio::test]
async fn a_scene_left_out_of_the_chapters_is_kept_in_the_streams_file() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    fake.set_output("stream", true);
    let view = until(&engine, "a scene", |view| {
        view.recaps.first().is_some_and(|r| !r.scenes.is_empty())
    })
    .await;
    let started = view.recaps[0].started;
    let scene = view.recaps[0].scenes[0].name.clone();
    // While live, the running stream's record changes
    assert_eq!(
        engine.leave_out_scene(started, false, 0, true).unwrap(),
        scene
    );
    until(&engine, "left out", |view| {
        view.recaps[0].left_out_scenes == [0]
    })
    .await;
    fake.set_output("stream", false);
    until(&engine, "the end", |view| view.recaps[0].ended.is_some()).await;
    // Ended: put back by the app itself, and kept in its file
    engine.leave_out_scene(started, false, 0, false).unwrap();
    let kept = deck_core::recap::load_all(&folder.join(deck_core::recap::FOLDER));
    assert!(kept[0].left_out_scenes.is_empty());
    assert!(engine.leave_out_scene(started, false, 99, true).is_err());
    engine.stop();
}

#[tokio::test]
async fn a_stream_is_kept_on_this_pc_with_its_marks_and_chapters_copy() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    std::fs::create_dir_all(&folder).unwrap();
    let mut deck = streaming_deck();
    deck.profiles[0].pages[0]
        .keys
        .push(Key::new("Mark", Action::new("chapter.add", &[])));
    store::save(&folder.join(store::DECK_FILE), &deck).unwrap();
    let laptop = Arc::new(FakeLaptop::new());
    let mut opts = options(&folder, &shared, at(&fake));
    opts.laptop = laptop.clone();
    let engine = Engine::start(opts).await.unwrap();
    connected(&engine).await;

    fake.set_output("stream", true);
    let view = until(&engine, "a recap", |view| !view.recaps.is_empty()).await;
    let started = view.recaps[0].started;
    let mark = view.settings.profiles[0].pages[0].keys[2].id.clone();
    engine.press(&mark);
    until(&engine, "the mark", |view| {
        view.recaps.first().is_some_and(|r| r.marks.len() == 1)
    })
    .await;
    engine.rename_mark(started, 0, "Boss fight").unwrap();
    until(&engine, "the new name", |view| {
        view.recaps[0].marks[0].name == "Boss fight"
    })
    .await;

    fake.set_output("stream", false);
    let view = until(&engine, "the end", |view| view.recaps[0].ended.is_some()).await;
    assert_eq!(view.recaps[0].marks[0].name, "Boss fight");
    // Ended: renamed by the app itself, kept in its file
    engine.rename_mark(started, 0, "Final boss").unwrap();
    let kept = deck_core::recap::load_all(&folder.join(deck_core::recap::FOLDER));
    assert_eq!(kept[0].marks[0].name, "Final boss");

    engine.copy_chapters(started, false);
    let copied: Vec<_> = laptop
        .calls()
        .into_iter()
        .filter(|(call, _)| call == "copy_text")
        .collect();
    assert_eq!(copied.len(), 1);
    assert!(copied[0].1.starts_with("00:00 "), "{}", copied[0].1);
    engine.stop();

    // Started again: the stream is still there
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    assert_eq!(engine.snapshot().recaps[0].marks[0].name, "Final boss");
    engine.stop();
}

#[tokio::test]
async fn a_routine_runs_its_steps_and_recent_runs_say_how_it_went() {
    use deck_core::routines::{Routine, When};
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    std::fs::create_dir_all(&folder).unwrap();
    let mut deck = streaming_deck();
    deck.routines = vec![
        Routine {
            id: "r1".into(),
            name: "Into the game".into(),
            on: true,
            when: When::KeyOnly,
            steps: vec![
                Action::new("mute", &[("source", MIC)]),
                Action::new("scene", &[("name", "Gameplay")]),
            ],
            waits_while_live: false,
        },
        Routine {
            id: "r2".into(),
            name: "Broken".into(),
            on: true,
            when: When::KeyOnly,
            steps: vec![
                Action::new("mute", &[("source", MIC)]),
                Action::new("scene", &[("name", "No such scene")]),
            ],
            waits_while_live: false,
        },
        Routine {
            id: "r3".into(),
            name: "On live".into(),
            on: true,
            when: When::GoLive,
            steps: vec![Action::new("unmute", &[("source", MIC)])],
            waits_while_live: false,
        },
    ];
    store::save(&folder.join(store::DECK_FILE), &deck).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;

    engine.run_routine("r1", deck_app::engine::routines_words::TRIED);
    let view = until(&engine, "the first run", |view| !view.runs.is_empty()).await;
    assert!(view.runs[0].ok, "{:?}", view.runs[0]);
    assert_eq!(view.runs[0].name, "Into the game");
    assert_eq!(fake.world().current_scene, "Gameplay");

    engine.run_routine("r2", deck_app::engine::routines_words::TRIED);
    let view = until(&engine, "the second run", |view| view.runs.len() == 2).await;
    assert!(!view.runs[0].ok);
    assert!(
        view.runs[0].text.starts_with("Step 2 of 2"),
        "{}",
        view.runs[0].text
    );

    // Going live runs the routine that waits for it, by itself. The watcher's first look,
    // a second after the start, only records: being live already would run nothing.
    tokio::time::sleep(Duration::from_millis(1500)).await;
    fake.set_muted(MIC, true);
    fake.set_output("stream", true);
    let view = until(&engine, "the live run", |view| view.runs.len() == 3).await;
    assert_eq!(view.runs[0].why, "You went live");
    assert!(view.runs[0].ok, "{:?}", view.runs[0]);
    engine.stop();
}

#[tokio::test]
async fn ctrl_alt_k_shows_and_hides_the_mini_deck_and_it_is_saved() {
    use deck_app::shortcuts::{self, FakeShortcuts, MINI};
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let keys = FakeShortcuts::default();
    shortcuts::connect(&engine, &keys);
    assert!(!engine.snapshot().settings.mini_deck);
    assert!(keys.press(MINI));
    assert!(engine.snapshot().settings.mini_deck);
    let saved = std::fs::read_to_string(folder.join(store::DECK_FILE)).unwrap();
    assert!(saved.contains("\"miniDeck\": true") || saved.contains("\"miniDeck\":true"));
    assert!(keys.press(MINI));
    assert!(!engine.snapshot().settings.mini_deck);
    engine.stop();
}

#[tokio::test]
async fn show_opens_a_saved_clips_folder() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    std::fs::create_dir_all(&folder).unwrap();
    let mut deck = streaming_deck();
    deck.profiles[0].pages[0]
        .keys
        .push(Key::new("Clip it", Action::new("replay.save", &[])));
    store::save(&folder.join(store::DECK_FILE), &deck).unwrap();
    let laptop = Arc::new(FakeLaptop::new());
    let mut opts = options(&folder, &shared, at(&fake));
    opts.laptop = laptop.clone();
    let engine = Engine::start(opts).await.unwrap();
    connected(&engine).await;
    fake.set_replay_buffer(true);
    fake.set_output("stream", true);
    let view = until(&engine, "a recap", |view| !view.recaps.is_empty()).await;
    let started = view.recaps[0].started;
    let clip = view.settings.profiles[0].pages[0]
        .keys
        .last()
        .unwrap()
        .id
        .clone();
    engine.press(&clip);
    until(&engine, "the clip", |view| {
        view.recaps.first().is_some_and(|r| r.clips.len() == 1)
    })
    .await;
    engine.show_clip(started, 0);
    let shown: Vec<_> = laptop
        .calls()
        .into_iter()
        .filter(|(call, _)| call == "show_file")
        .collect();
    assert_eq!(
        shown,
        [(
            "show_file".to_string(),
            "C:/Videos/Replay 1.mkv".to_string()
        )]
    );
    engine.show_clip(started, 5);
    assert_eq!(
        engine.snapshot().toast.unwrap().text,
        "That clip isn't kept any more"
    );
    engine.stop();
}

#[tokio::test]
async fn pair_asks_the_hue_bridge_and_keeps_its_answer_on_this_pc() {
    let bridge = deck_apps::fake::FakeHue::start().await;
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    engine.pair_hue();
    until(&engine, "asked for the bridge's address", |view| {
        view.toast
            .as_ref()
            .is_some_and(|t| t.text.contains("Type where the Hue Bridge is"))
    })
    .await;
    let place = format!("127.0.0.1:{}", bridge.at.port);
    engine.change_settings(|settings| {
        settings.connections.insert("hue".into(), place.clone());
    });
    // The round button not pressed: the bridge's own reason, and nothing kept
    engine.pair_hue();
    until(&engine, "press the button first", |view| {
        !view.pairing_hue
            && view
                .toast
                .as_ref()
                .is_some_and(|t| t.text.contains("round button"))
    })
    .await;
    assert!(!engine.settings().connections.contains_key("hue.token"));
    *bridge.button.lock().unwrap() = true;
    engine.pair_hue();
    until(&engine, "paired", |view| {
        view.settings
            .connections
            .get("hue.token")
            .map(String::as_str)
            == Some(deck_apps::fake::FakeHue::USER)
    })
    .await;
    engine.stop();
}

fn is_off(engine: &Engine, module: &str) -> bool {
    !deck_core::modules::is_on(&engine.hub().settings(), module)
}

#[tokio::test]
async fn first_run_picks_a_starting_deck_and_says_how_the_first_tap_went() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let view = connected(&engine).await;
    assert!(!view.settings.welcomed);
    let found = deck_app::templates::Found {
        scenes: vec!["Gameplay".into(), "Starting soon".into()],
        mic: Some(MIC.into()),
        ..Default::default()
    };
    // The empty deck becomes the starting deck
    assert_eq!(
        engine.pick_starting_deck("streaming", &found).unwrap(),
        "Streaming"
    );
    let settings = engine.hub().settings();
    assert_eq!(settings.profiles.len(), 1);
    assert_eq!(settings.profile().pages[0].keys[0].label, "Gameplay");
    // Another one comes in next to it; picking the first again keeps its keys
    engine.pick_starting_deck("meetings", &found).unwrap();
    assert_eq!(engine.hub().settings().profile().name, "Meetings");
    engine.pick_starting_deck("streaming", &found).unwrap();
    let settings = engine.hub().settings();
    assert_eq!((settings.profiles.len(), settings.active), (2, 0));
    assert!(engine.pick_starting_deck("sparkles", &found).is_err());
    // Everyday picked alone: its screenshot and File Explorer keys still work
    engine.change_settings(|settings| deck_core::deck::toggle_use(settings, "everyday"));
    assert!(is_off(&engine, "work"));
    engine.pick_starting_deck("everyday", &found).unwrap();
    assert!(
        !is_off(&engine, "work"),
        "the Everyday deck's keys need Work"
    );
    assert!(is_off(&engine, "streaming"));
    // Then Streaming's deck: Streaming and OBS come back on for its keys
    engine.pick_starting_deck("streaming", &found).unwrap();
    assert!(!is_off(&engine, "streaming") && engine.hub().settings().use_obs);
    // A tap on the phone: the PC says it worked, only once OBS did it
    let mut phone = pair(&engine).await;
    let deck = until_phone(&mut phone, |m| m["type"] == "deck").await;
    let key = settings.profile().pages[0].keys[0].id.clone();
    phone
        .send(&json!({"type": "press", "deck": deck["id"], "key": key, "id": "1"}))
        .await;
    let ack = until_phone(&mut phone, |m| m["type"] == "ack").await;
    assert_eq!(ack["pressed"], "Gameplay");
    let view = until(&engine, "the first tap", |view| view.first_tap.is_some()).await;
    let tap = view.first_tap.clone().unwrap();
    assert_eq!((tap.key.as_str(), tap.ok), ("Gameplay", true));
    assert_eq!(fake.world().current_scene, "Gameplay");
    assert_eq!(deck_app::words::first_tap_words(&view).0, "It worked");
    engine.stop();
}

#[tokio::test]
async fn the_update_check_asks_only_when_turned_on_and_says_only_a_newer_version() {
    let (folder, shared) = folders();
    let laptop = Arc::new(FakeLaptop::new());
    laptop.set_web(Some(r#"{"version":"999.0.0"}"#));
    let mut opts = options(&folder, &shared, ObsChoice::StandIn);
    opts.laptop = laptop.clone();
    let engine = Engine::start(opts).await.unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    // Off by default: nothing asked of the website
    assert!(!laptop.calls().iter().any(|(call, _)| call == "fetch"));
    assert_eq!(engine.snapshot().update, None);

    engine.change_settings(|s| s.check_updates = true);
    let view = until(&engine, "the newer version", |view| view.update.is_some()).await;
    assert_eq!(view.update.as_deref(), Some("999.0.0"));
    let asked: Vec<_> = laptop
        .calls()
        .into_iter()
        .filter(|(call, _)| call == "fetch")
        .collect();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].1.ends_with("/version.json"), "{}", asked[0].1);

    // Turned off: the note goes
    engine.change_settings(|s| s.check_updates = false);
    until(&engine, "no note", |view| view.update.is_none()).await;
    engine.stop();
}

#[tokio::test]
async fn start_with_windows_follows_what_windows_says() {
    let (folder, shared) = folders();
    let laptop = Arc::new(FakeLaptop::new());
    let mut opts = options(&folder, &shared, ObsChoice::StandIn);
    opts.laptop = laptop.clone();
    let engine = Engine::start(opts).await.unwrap();
    assert!(!engine.snapshot().starts_with_windows);
    engine.set_start_with_windows(true);
    until(&engine, "on", |view| view.starts_with_windows).await;
    assert!(laptop
        .calls()
        .contains(&("start_with_windows".into(), "on".into())));
    engine.set_start_with_windows(false);
    until(&engine, "off", |view| !view.starts_with_windows).await;
    engine.stop();
}

/// The window's thread isn't one of the engine's: beta.10 closed on these seven presses.
#[tokio::test]
async fn presses_from_the_windows_own_thread_never_close_the_app() {
    let (folder, shared) = folders();
    let laptop = Arc::new(FakeLaptop::new());
    let mut opts = options(&folder, &shared, ObsChoice::StandIn);
    opts.laptop = laptop.clone();
    let engine = Engine::start(opts).await.unwrap();
    let window = engine.clone();
    std::thread::spawn(move || {
        window.open_guide("https://example.com/guide".into());
        window.open_windows_notifications();
        window.open_download();
        window.set_start_with_windows(true);
        window.set_sounds_where("mic");
        window.check_cable();
        window.show_pairing();
    })
    .join()
    .expect("a press outside the engine's threads closed the app");
    until(&engine, "starts with Windows", |view| {
        view.starts_with_windows
    })
    .await;
    let mut opened = Vec::new();
    for _ in 0..50 {
        opened = laptop
            .calls()
            .into_iter()
            .filter(|(call, _)| call.starts_with("open") || call == "website")
            .collect();
        if opened.len() >= 3 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(opened.len() >= 3, "{opened:?}");
    engine.stop();
}

#[tokio::test]
async fn what_happened_is_kept_for_the_days_picked_and_gone_when_until_i_quit() {
    let (folder, shared) = folders();
    let engine = Engine::start(options(&folder, &shared, ObsChoice::StandIn))
        .await
        .unwrap();
    until(&engine, "a line", |view| !view.log.is_empty()).await;
    engine.stop();
    assert!(folder.join(deck_app::engine::LOG_FILE).exists());

    // Started again: last time's lines are there
    let engine = Engine::start(options(&folder, &shared, ObsChoice::StandIn))
        .await
        .unwrap();
    let kept = engine.snapshot().log.len();
    assert!(kept >= 1);

    engine.set_log_days(0).unwrap();
    assert!(!folder.join(deck_app::engine::LOG_FILE).exists());
    assert!(engine.set_log_days(3).is_err());
    engine.stop();
    let restarted = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let engine = Engine::start(options(&folder, &shared, ObsChoice::StandIn))
        .await
        .unwrap();
    assert_eq!(engine.snapshot().settings.log_days, 0);
    // Only lines from this start, none from before
    assert!(engine
        .snapshot()
        .log
        .iter()
        .all(|line| line.at >= restarted));
    engine.stop();
}

#[tokio::test]
async fn scene_pictures_are_taken_only_when_turned_on_and_a_scene_goes_on_air() {
    let (folder, shared) = folders();
    let fake = FakeObs::start().await.unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        fake.world().screenshots.is_empty(),
        "off: OBS is asked for none"
    );

    engine.change_settings(|s| s.scene_pictures = true);
    let view = until(&engine, "a picture", |view| !view.scene_pictures.is_empty()).await;
    let scene = view.state["scene"].as_str().unwrap().to_string();
    let picture = &view.scene_pictures[&scene];
    assert!(
        picture.width > 0 && picture.rgb.len() == (picture.width * picture.height * 3) as usize
    );
    let asked = fake.world().screenshots.len();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(
        fake.world().screenshots.len(),
        asked,
        "one picture per scene change"
    );

    engine.change_settings(|s| s.scene_pictures = false);
    until(&engine, "no pictures", |view| {
        view.scene_pictures.is_empty()
    })
    .await;
    engine.stop();
}

// The command palette's snippets: copied with today's fill-ins, never typed into our window

#[tokio::test]
async fn a_snippet_from_the_palette_is_copied_with_its_fill_ins() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    std::fs::create_dir_all(&folder).unwrap();
    let mut deck = streaming_deck();
    deck.profiles[0].pages[0].keys.push(Key::new(
        "Sign-off",
        Action::new("text", &[("text", "Bye, see you {day}")]),
    ));
    store::save(&folder.join(store::DECK_FILE), &deck).unwrap();
    let laptop = Arc::new(FakeLaptop::new());
    let mut opts = options(&folder, &shared, at(&fake));
    opts.laptop = laptop.clone();
    let engine = Engine::start(opts).await.unwrap();
    let view = connected(&engine).await;
    let key = view.settings.profiles[0].pages[0]
        .keys
        .last()
        .unwrap()
        .id
        .clone();
    engine.copy_snippet(&key);
    let calls = laptop.calls();
    let copied: Vec<_> = calls
        .iter()
        .filter(|(call, _)| call == "copy_text")
        .collect();
    assert_eq!(copied.len(), 1);
    assert!(copied[0].1.starts_with("Bye, see you "), "{}", copied[0].1);
    assert!(!copied[0].1.contains("{day}"), "filled in");
    assert!(
        !calls.iter().any(|(call, _)| call == "type_text"),
        "never typed"
    );
    engine.copy_snippet("gone");
    assert_eq!(
        laptop
            .calls()
            .iter()
            .filter(|(call, _)| call == "copy_text")
            .count(),
        1
    );
    engine.stop();
}

#[tokio::test]
async fn make_it_a_key_adds_it_to_the_deck_in_use_and_next_time_is_kept() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    std::fs::create_dir_all(&folder).unwrap();
    store::save(&folder.join(store::DECK_FILE), &streaming_deck()).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    let view = connected(&engine).await;
    let before = view.settings.profile().every_key().len();
    engine.make_key(&deck_core::recap::Suggestion {
        label: "Chatting".into(),
        action: "scene",
        fields: vec![("name".into(), "Chatting".into())],
        why: "You put Chatting on air 2 times".into(),
    });
    engine.set_next_time("  Charge the phone first  ");
    let view = engine.snapshot();
    let keys = view.settings.profile().every_key();
    assert_eq!(keys.len(), before + 1);
    let made = keys.last().unwrap();
    assert_eq!(made.label, "Chatting");
    assert_eq!(made.steps()[0].field("name"), Some("Chatting"));
    assert_eq!(view.settings.next_time, "Charge the phone first");
    engine.stop();
    // Saved: still there after a restart
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    assert_eq!(
        engine.snapshot().settings.next_time,
        "Charge the phone first"
    );
    engine.stop();
}

// Windows hiding the PC from phones (plan 6.47)

#[tokio::test]
async fn the_qr_code_says_when_windows_hides_this_pc_on_a_public_network() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    let laptop = Arc::new(FakeLaptop::new());
    laptop.set_public_network(Some(true));
    let mut opts = options(&folder, &shared, at(&fake));
    opts.laptop = laptop.clone();
    let engine = Engine::start(opts).await.unwrap();
    engine.show_pairing();
    until(&engine, "the public network", |view| {
        view.link.public_network
    })
    .await;
    // On a home network whatever computer runs this: with none, that is the warning
    let mut view = engine.snapshot();
    view.link.addresses = vec!["192.168.1.20".into()];
    let words = deck_app::words::pair_warning(&view);
    assert!(words.contains("Private network"), "{words}");
    // Made private: the next QR code no longer warns
    laptop.set_public_network(Some(false));
    engine.hide_pairing();
    engine.show_pairing();
    until(&engine, "a private network", |view| {
        !view.link.public_network
    })
    .await;
    let mut view = engine.snapshot();
    view.link.addresses = vec!["192.168.1.20".into()];
    let words = deck_app::words::pair_warning(&view);
    assert_eq!(words, "");
    engine.stop();
}

#[test]
fn app_logs_hide_phone_names() {
    use deck_app::view::LogEntry;
    let log = vec![
        LogEntry {
            at: 2,
            what: "Riya's phone dropped".into(),
            who: "Riya's phone".into(),
            tone: "warn",
        },
        LogEntry {
            at: 1,
            what: "Connected".into(),
            who: "Riya's phone".into(),
            tone: "ok",
        },
    ];
    let text = deck_app::engine::logs_text(&log);
    assert!(!text.contains("Riya"), "{text}");
    assert!(text.contains("Phone 1 dropped"), "{text}");
    assert!(
        text.find("Connected").unwrap() < text.find("dropped").unwrap(),
        "oldest first"
    );
}

/// Plan 6.96: the ready-made routines, walked end to end against the stand-in OBS: going
/// live starts recording; ending the stream stops it and saves the replay
#[tokio::test]
async fn the_starter_routines_record_the_stream_and_save_the_replay() {
    use deck_app::routine_editor::starter;
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    std::fs::create_dir_all(&folder).unwrap();
    let mut deck = streaming_deck();
    // Record, stop recording, and save the replay
    deck.routines = [0, 1, 3]
        .into_iter()
        .filter_map(|index| starter(index, &[]))
        .collect();
    store::save(&folder.join(store::DECK_FILE), &deck).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    fake.set_replay_buffer(true);
    // The watcher's first look only records
    tokio::time::sleep(Duration::from_millis(1500)).await;

    fake.set_output("stream", true);
    let view = until(&engine, "the go-live run", |view| view.runs.len() == 1).await;
    assert!(view.runs[0].ok, "{:?}", view.runs[0]);
    assert!(fake.world().recording, "going live started recording");

    fake.set_output("stream", false);
    let view = until(&engine, "the two stream-end runs", |view| {
        view.runs.len() == 3
    })
    .await;
    assert!(view.runs.iter().all(|run| run.ok), "{:?}", view.runs);
    assert!(
        !fake.world().recording,
        "ending the stream stopped recording"
    );
    assert_eq!(fake.world().replays_saved, 1, "and saved the replay");
    engine.stop();
}

/// Plan 8.14: off, the report keeps nothing; on, a phone's tap times, Panic's time, a
/// reconnect and Mic Guard's dismissals all land in it, on this PC only.
#[tokio::test]
async fn the_test_report_keeps_nothing_until_turned_on() {
    let fake = FakeObs::start().await.unwrap();
    let (folder, shared) = folders();
    store::save(&folder.join(store::DECK_FILE), &streaming_deck()).unwrap();
    let engine = Engine::start(options(&folder, &shared, at(&fake)))
        .await
        .unwrap();
    connected(&engine).await;
    let mut phone = pair(&engine).await;
    until_phone(&mut phone, |m| m["type"] == "state").await;

    // Off: a tap time and a Panic leave no trace
    phone.send(&json!({"type": "health", "tapMs": 90})).await;
    engine.request(json!({"type": "panic"})).await;
    engine.request(json!({"type": "undo"})).await;
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    assert_eq!(*engine.view().borrow().report, Default::default());

    engine.change_settings(|s| s.test_report = true);
    for ms in [120, 80, 95] {
        phone.send(&json!({"type": "health", "tapMs": ms})).await;
    }
    engine.request(json!({"type": "panic"})).await;
    engine.meant_it();
    let view = until(&engine, "three taps, a Panic and a dismissal", |view| {
        view.report.taps.len() == 3 && view.report.panics.len() == 1 && view.report.dismissed == 1
    })
    .await;
    assert_eq!(view.report.taps, [120, 80, 95]);
    let text = engine.report_text();
    assert!(
        text.contains("| Tap to OBS, the middle tap (ms) | 95 |"),
        "{text}"
    );
    assert!(text.contains("| Taps timed | 3 |"), "{text}");

    engine.clear_report();
    assert_eq!(*engine.view().borrow().report, Default::default());
    engine.stop();
}

/// Beta.10's hand test: after the first setup Panic hid nothing, phones had no Panic, and
/// the Streaming deck's Scenes page stayed empty, though OBS had scenes.
#[tokio::test]
async fn the_first_setup_leaves_panic_and_the_scenes_page_ready() {
    let (folder, shared) = folders();
    let fake = FakeObs::start().await.unwrap();
    let mut settings = deck_core::deck::Settings {
        use_obs: false,
        ..Default::default()
    };
    deck_core::store::save(&folder.join(deck_core::store::DECK_FILE), &settings).unwrap();
    let engine = Engine::start(options(
        &folder,
        &shared,
        ObsChoice::At {
            url: fake.url(),
            password: None,
        },
    ))
    .await
    .unwrap();
    // The deck is made before OBS is there: "OBS later"
    engine
        .pick_starting_deck("streaming", &deck_app::templates::Found::default())
        .unwrap();
    let view = until(&engine, "the scene keys", |view| {
        let first = &view.settings.profile().pages[0];
        first.name == "Scenes" && !first.keys.is_empty() && !view.names.scenes.is_empty()
    })
    .await;
    let labels: Vec<&str> = view.settings.profile().pages[0]
        .keys
        .iter()
        .map(|key| key.label.as_str())
        .collect();
    assert_eq!(labels, view.names.scenes);
    assert!(view.settings.panic.iter().any(|step| step.id == "mute"));
    assert!(view.log.iter().any(|line| line.what == "Panic is set up"));

    // Only once: steps taken out by hand stay out when OBS comes back
    settings = (*view.settings).clone();
    settings.panic.clear();
    engine.save_settings(settings.clone()).unwrap();
    engine.change_settings(|s| s.use_obs = false);
    until(&engine, "OBS off", |view| !view.obs.connected).await;
    engine.change_settings(|s| s.use_obs = true);
    let view = until(&engine, "OBS on", |view| view.obs.connected).await;
    assert!(view.settings.panic.is_empty());
    engine.stop();
}

/// A phone switches decks just as something is saved on the PC: both count, in the file and
/// on screen. The phone's word was written as it was spoken, over what the PC had just saved.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_phone_and_the_pc_saving_at_once_both_count() {
    let (folder, shared) = folders();
    std::fs::create_dir_all(&folder).unwrap();
    store::save(&folder.join("deck.json"), &streaming_deck()).unwrap();
    let engine = Engine::start(options(&folder, &shared, ObsChoice::StandIn))
        .await
        .unwrap();
    connected(&engine).await;
    for turn in 0..60 {
        let deck = ["Meetings", "Streaming"][turn % 2];
        let size = [110, 90][turn % 2];
        let switch = json!({"type": "profile", "name": deck, "id": turn});
        engine.hub().handle("phone-1", &switch).await;
        engine.change_settings(|s| s.text_size = size);
        let both =
            |settings: &Settings| settings.text_size == size && settings.profile().name == deck;
        until(&engine, "both changes", |view| both(&view.settings)).await;
        tokio::time::sleep(Duration::from_millis(15)).await; // the phone's word, if it's late
        let saved = store::load(&folder.join("deck.json")).unwrap().settings;
        assert!(both(&saved), "in the file, turn {turn}");
        assert!(both(&engine.snapshot().settings), "on screen, turn {turn}");
    }
    engine.stop();
}
