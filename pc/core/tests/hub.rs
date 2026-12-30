//! The hub, fed phone messages and OBS events, against the stand-in OBS (the twin of
//! the press, Panic, Undo, level and deck parts of tests/test_hub.py).

use std::sync::Arc;
use std::time::Duration;

use deck_core::deck::{Action, Body, Key, Page, PhoneJob, Profile, Settings};
use deck_core::hub::{Hub, Outgoing};
use deck_core::laptop::FakeLaptop;
use deck_core::live::Live;
use deck_core::runner::Runner;
use deck_obs::{Client, Events, FakeObs};
use serde_json::{json, Value};
use tokio::sync::{broadcast, mpsc};

const MIC: &str = "Mic/Aux";
const PHONE: &str = "phone-1";

struct Rig {
    laptop: Arc<FakeLaptop>,
    fake: FakeObs,
    obs: Arc<Client>,
    events: broadcast::Receiver<deck_obs::Event>,
    hub: Hub,
    out: mpsc::UnboundedReceiver<Outgoing>,
    next_id: u64,
}

fn key(label: &str, action: Action) -> Key {
    Key::new(label, action)
}

fn settings() -> Settings {
    let scenes = Page::new(
        "Main",
        vec![
            key("Gameplay", Action::new("scene", &[("name", "Gameplay")])),
            key("Mic", Action::new("mute.toggle", &[("source", MIC)])),
            // Kept off the phone and the watch's own list, yet picked for the watch: the
            // phone is told both, and its watch and deck decide
            {
                let mut hello = key("Hello", Action::new("hotkey", &[("keys", "ctrl+h")]));
                hello.set_shown_on("phone", false);
                hello.set_shown_on("watch", false);
                hello.on_watch = true;
                hello
            },
            Key {
                turns: vec![key("Cam", Action::new("show", &[("source", "Webcam")]))],
                ..key("Cam", Action::new("hide", &[("source", "Webcam")]))
            },
            Key {
                body: Body::Steps(vec![
                    Action::new("scene", &[("name", "Starting soon")]),
                    Action::new("wait", &[("seconds", "0.1")]),
                    Action::new("stream.start", &[]),
                ]),
                ..key("Go live", Action::new("stream.start", &[]))
            },
            Key {
                body: Body::Folder(vec![Page::new(
                    "More",
                    vec![key("Rec", Action::new("record.toggle", &[]))],
                )]),
                ..key("More", Action::new("record.toggle", &[]))
            },
            Key {
                long_press: Some(Box::new(key(
                    "Break",
                    Action::new("scene", &[("name", "BRB")]),
                ))),
                double_tap: Some(Box::new(key("Rec", Action::new("record.toggle", &[])))),
                shift: Some(Box::new(key(
                    "Game",
                    Action::new("scene", &[("name", "Gameplay")]),
                ))),
                turns: vec![key("Back", Action::new("scene", &[("name", "Gameplay")]))],
                ..key("Chat", Action::new("scene", &[("name", "Just Chatting")]))
            },
        ],
    );
    Settings {
        profiles: vec![
            Profile::new("Streaming", vec![scenes]),
            Profile::new("Meetings", vec![Page::new("Calls", Vec::new())]),
        ],
        panic: vec![
            Action::new("mute", &[("source", MIC)]),
            Action::new("scene", &[("name", "BRB"), ("transition", "cut")]),
        ],
        ..Settings::default()
    }
}

async fn rig() -> Rig {
    rig_on(
        FakeObs::start().await.unwrap(),
        Arc::new(std::sync::atomic::AtomicU64::new(1_800_000_000)),
    )
    .await
}

/// A rig on this stand-in OBS, with a wall clock the test moves.
async fn rig_on(fake: FakeObs, wall: Arc<std::sync::atomic::AtomicU64>) -> Rig {
    let obs = Arc::new(
        Client::connect(&fake.url(), None, Events::ALL)
            .await
            .unwrap(),
    );
    let events = obs.events();
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Arc::new(Runner::new(Some(obs.clone()), laptop.clone()));
    let settings = settings();
    let (hub, out) = Hub::new(settings.clone(), runner);
    let live = Live::start(
        &obs,
        settings.mic_guard.clone(),
        Arc::new(|| 0.0),
        Arc::new(move || wall.load(std::sync::atomic::Ordering::SeqCst) as f64),
    )
    .await
    .unwrap();
    hub.attach(live);
    let mut rig = Rig {
        laptop,
        fake,
        obs,
        events,
        hub,
        out,
        next_id: 0,
    };
    rig.drain();
    rig
}

impl Rig {
    fn drain(&mut self) -> Vec<Outgoing> {
        let mut all = Vec::new();
        while let Ok(message) = self.out.try_recv() {
            all.push(message);
        }
        all
    }

    /// Hand the hub every OBS event so far, as the app does.
    async fn settle(&mut self) {
        self.obs.call("GetVersion", Value::Null).await.unwrap();
        while let Ok(event) = self.events.try_recv() {
            self.hub.obs_event(&event);
        }
    }

    /// Send a message as the phone; give the ack, and everything else that went out.
    async fn ask(&mut self, mut message: Value) -> (Value, Vec<Outgoing>) {
        self.next_id += 1;
        message["id"] = json!(self.next_id);
        self.hub.handle(PHONE, &message).await;
        self.settle().await;
        let sent = self.drain();
        let ack = sent
            .iter()
            .find_map(|m| match m {
                Outgoing::To(_, v) if v["type"] == "ack" && v["id"] == self.next_id => {
                    Some(v.clone())
                }
                _ => None,
            })
            .expect("every message gets its ack");
        (ack, sent)
    }

    /// Feed the hub OBS's events as they come, as the app does, for answers that wait
    /// for OBS's own word (the check's fixes).
    fn feed_live(&self) {
        let (hub, mut events) = (self.hub.clone(), self.obs.events());
        tokio::spawn(async move {
            while let Ok(event) = events.recv().await {
                hub.obs_event(&event);
            }
        });
    }

    fn deck_id(&self) -> String {
        self.hub.deck_message()["id"].as_str().unwrap().to_string()
    }

    fn key_id(&self, label: &str) -> String {
        let deck = self.hub.deck_message();
        deck["pages"][0]["keys"]
            .as_array()
            .unwrap()
            .iter()
            .find(|k| k["label"] == label)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string()
    }

    async fn press(&mut self, label: &str) -> (Value, Vec<Outgoing>) {
        let message = json!({"type": "press", "deck": self.deck_id(), "key": self.key_id(label)});
        self.ask(message).await
    }

    async fn press_slot(&mut self, label: &str, slot: &str) -> (Value, Vec<Outgoing>) {
        let message = json!({"type": "press", "deck": self.deck_id(), "key": self.key_id(label), "slot": slot});
        self.ask(message).await
    }
}

fn broadcasts(sent: &[Outgoing], kind: &str) -> Vec<Value> {
    sent.iter()
        .filter_map(|m| match m {
            Outgoing::All(v) if v["type"] == kind => Some(v.clone()),
            _ => None,
        })
        .collect()
}

// The deck the phone sees

#[tokio::test]
async fn the_phone_sees_labels_and_kinds_never_what_a_key_runs() {
    let r = rig().await;
    let deck = r.hub.deck_message();
    let text = deck.to_string();
    assert!(!text.contains("ctrl+h"), "a key's shortcut stays on the PC");
    let keys = deck["pages"][0]["keys"].as_array().unwrap();
    assert_eq!(keys[0]["kind"], "scene");
    assert_eq!(
        keys[0]["scene"], "Gameplay",
        "a scene key's light follows its scene"
    );
    assert_eq!(keys[1]["source"], MIC);
    assert_eq!(keys[2]["hideOn"], json!(["phone", "watch"]));
    assert_eq!(keys[2]["onWatch"], true);
    assert!(
        keys[0].get("hideOn").is_none() && keys[0].get("onWatch").is_none(),
        "a key shown everywhere says nothing about it"
    );
    assert_eq!(keys[3]["second"]["label"], "Cam");
    assert_eq!(keys[4]["kind"], "steps");
    assert_eq!(keys[4]["steps"], 3);
    assert_eq!(keys[5]["kind"], "group");
    assert_eq!(deck["profiles"], json!(["Streaming", "Meetings"]));
    assert_eq!(deck["panic"], true);
}

#[tokio::test]
async fn a_new_phone_gets_the_deck_and_the_state() {
    let mut r = rig().await;
    r.hub.welcome(PHONE);
    let sent = r.drain();
    let kinds: Vec<&str> = sent
        .iter()
        .map(|m| match m {
            Outgoing::To(phone, v) => {
                assert_eq!(phone, PHONE);
                v["type"].as_str().unwrap()
            }
            Outgoing::All(_)
            | Outgoing::Settings(_)
            | Outgoing::Recap(_)
            | Outgoing::Pressed(..)
            | Outgoing::PanicTook(_)
            | Outgoing::Chat(..)
            | Outgoing::Giveaway(_)
            | Outgoing::Meters(_)
            | Outgoing::PickMode(_) => {
                panic!("a welcome is for one phone")
            }
        })
        .collect();
    assert_eq!(
        kinds,
        ["deck", "state"],
        "no board opened: no sounds message"
    );
}

#[tokio::test]
async fn a_phone_with_a_job_hears_it_when_it_signs_in_and_when_it_changes() {
    let mut r = rig().await;
    let to_phone = |sent: &[Outgoing], who: &str| -> Vec<Value> {
        sent.iter()
            .filter_map(|m| match m {
                Outgoing::To(phone, v) if phone == who && v["type"] == "job" => Some(v.clone()),
                _ => None,
            })
            .collect()
    };
    let mut settings = r.hub.settings();
    settings
        .phone_jobs
        .insert(PHONE.into(), PhoneJob::Tally("Gameplay".into()));
    r.hub.change_settings(settings.clone());
    let sent = r.drain();
    assert_eq!(
        to_phone(&sent, PHONE),
        [json!({"type": "job", "job": "tally", "scene": "Gameplay"})]
    );

    r.hub.welcome(PHONE);
    let sent = r.drain();
    assert_eq!(to_phone(&sent, PHONE).len(), 1, "on signing in too");
    r.hub.welcome("phone-2");
    assert!(
        to_phone(&r.drain(), "phone-2").is_empty(),
        "a phone with no job keeps what it chose itself"
    );

    // Another change leaves this phone alone; taking its job away sends it back to its keys
    settings.panic_ask_first = true;
    r.hub.change_settings(settings.clone());
    assert!(to_phone(&r.drain(), PHONE).is_empty());
    settings.phone_jobs.clear();
    r.hub.change_settings(settings);
    assert_eq!(
        to_phone(&r.drain(), PHONE),
        [json!({"type": "job", "job": "deck"})]
    );
    assert!(
        r.hub.deck_message().get("phoneJobs").is_none(),
        "no phone learns another's job"
    );
}

#[tokio::test]
async fn a_phone_that_was_away_goes_back_to_its_keys_when_it_signs_in() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings
        .phone_jobs
        .insert(PHONE.into(), PhoneJob::Tally("Gameplay".into()));
    r.hub.change_settings(settings.clone());
    settings.phone_jobs.insert(PHONE.into(), PhoneJob::Deck);
    r.hub.change_settings(settings);
    r.drain(); // the phone was away: none of that reached it
    r.hub.welcome(PHONE);
    let jobs: Vec<Value> = r
        .drain()
        .into_iter()
        .filter_map(|m| match m {
            Outgoing::To(_, v) if v["type"] == "job" => Some(v),
            _ => None,
        })
        .collect();
    assert_eq!(jobs, [json!({"type": "job", "job": "deck"})]);
}

// Presses

#[tokio::test]
async fn a_press_runs_its_key_and_the_state_follows_obs() {
    let mut r = rig().await;
    let (ack, sent) = r.press("Gameplay").await;
    assert_eq!(
        (ack["ok"].clone(), ack["toast"].clone()),
        (json!(true), json!("Switched to Gameplay"))
    );
    assert_eq!(r.fake.world().current_scene, "Gameplay");
    let states = broadcasts(&sent, "state");
    assert_eq!(
        states.last().unwrap()["scene"],
        "Gameplay",
        "only once OBS said so"
    );
}

#[tokio::test]
async fn a_press_on_an_old_deck_is_refused() {
    let mut r = rig().await;
    let message = json!({"type": "press", "deck": "old", "key": r.key_id("Gameplay")});
    let (ack, _) = r.ask(message).await;
    assert_eq!(ack["toast"], "The deck changed. Try again.");
    assert_eq!(r.fake.world().current_scene, "Starting soon");
}

#[tokio::test]
async fn a_key_that_isnt_there_or_is_a_folder_says_so() {
    let mut r = rig().await;
    let missing = json!({"type": "press", "deck": r.deck_id(), "key": "gone"});
    assert_eq!(
        r.ask(missing).await.0["toast"],
        "That key isn't on the deck any more."
    );
    assert_eq!(
        r.press("More").await.0["toast"],
        "That's a folder: it opens on the phone."
    );
}

#[tokio::test]
async fn a_key_inside_a_folder_runs() {
    let mut r = rig().await;
    let deck = r.hub.deck_message();
    let inside = deck["pages"][0]["keys"][5]["pages"][0]["keys"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let message = json!({"type": "press", "deck": r.deck_id(), "key": inside});
    assert_eq!(r.ask(message).await.0["toast"], "Recording");
}

#[tokio::test]
async fn a_two_way_key_takes_turns() {
    let mut r = rig().await;
    assert_eq!(r.press("Cam").await.0["toast"], "Webcam hidden");
    assert_eq!(r.hub.state_message()["second"], json!([r.key_id("Cam")]));
    assert_eq!(r.press("Cam").await.0["toast"], "Webcam showing");
    assert_eq!(r.hub.state_message()["second"], json!([]));
}

#[tokio::test]
async fn a_key_takes_turns_between_three_jobs_and_says_which_is_next() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    let cam = settings.profiles[0].pages[0]
        .keys
        .iter_mut()
        .find(|key| key.label == "Cam")
        .unwrap();
    cam.turns
        .push(key("Gaming", Action::new("scene", &[("name", "Gameplay")])));
    r.hub.change_settings(settings);
    let id = r.key_id("Cam");
    // The phone is told each way's name, in order
    let deck = r.hub.deck_message();
    let info = deck["pages"][0]["keys"]
        .as_array()
        .unwrap()
        .iter()
        .find(|key| key["id"] == json!(id))
        .unwrap()
        .clone();
    let names: Vec<&str> = info["ways"]
        .as_array()
        .unwrap()
        .iter()
        .map(|way| way["label"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Cam", "Cam", "Gaming"]);
    assert_eq!(r.press("Cam").await.0["toast"], "Webcam hidden");
    assert_eq!(r.hub.state_message()["turns"][&id], 1);
    assert_eq!(r.press("Cam").await.0["toast"], "Webcam showing");
    assert_eq!(r.hub.state_message()["turns"][&id], 2);
    assert_eq!(r.hub.state_message()["second"], json!([id]));
    r.press("Cam").await;
    assert_eq!(r.fake.world().current_scene, "Gameplay");
    // Round to the first again
    assert_eq!(r.hub.state_message()["turns"], json!({}));
    // A long press runs its own job and leaves the turn as it is
    assert_eq!(r.press("Cam").await.0["toast"], "Webcam hidden");
    r.press_slot("Cam", "long_press").await;
    assert_eq!(r.hub.state_message()["turns"][&id], 1);
}

#[tokio::test]
async fn a_long_press_and_two_taps_run_their_own_jobs() {
    let mut r = rig().await;
    let deck = r.hub.deck_message();
    let chat = deck["pages"][0]["keys"]
        .as_array()
        .unwrap()
        .iter()
        .find(|k| k["label"] == "Chat")
        .unwrap()
        .clone();
    assert_eq!(chat["slots"]["long_press"]["label"], "Break");
    assert_eq!(chat["slots"]["double_tap"]["label"], "Rec");
    let mut names: Vec<&String> = chat["slots"]["double_tap"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["icon", "label"],
        "only its name and icon reach the phone"
    );

    r.press_slot("Chat", "long_press").await;
    assert_eq!(r.fake.world().current_scene, "BRB");
    assert_eq!(
        r.hub.state_message()["second"],
        json!([]),
        "only a tap turns a two-way key"
    );
    r.press_slot("Chat", "double_tap").await;
    assert!(r.fake.world().recording);
    r.press("Chat").await;
    assert_eq!(r.fake.world().current_scene, "Just Chatting");
    assert_eq!(r.hub.state_message()["second"], json!([r.key_id("Chat")]));

    let (ack, _) = r.press_slot("Gameplay", "double_tap").await;
    assert_eq!(ack["ok"], false, "never the tap's job instead");
    assert_eq!(r.fake.world().current_scene, "Just Chatting");
    let (ack, _) = r.press_slot("Chat", "shift").await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert_eq!(r.fake.world().current_scene, "Gameplay");
    assert_eq!(
        r.hub.state_message()["second"],
        json!([r.key_id("Chat")]),
        "Shift leaves a two-way key as it was"
    );
    let (ack, _) = r.press_slot("Gameplay", "shift").await;
    assert_eq!(ack["ok"], false, "nothing on Shift runs nothing");
    let (ack, _) = r.press_slot("Chat", "sideways").await;
    assert_eq!(ack["ok"], false);
}

#[tokio::test]
async fn a_key_with_steps_says_each_step_then_its_answer() {
    let mut r = rig().await;
    let (ack, sent) = r.press("Go live").await;
    assert_eq!(ack["toast"], "Go live: done");
    let steps: Vec<(u64, u64)> = sent
        .iter()
        .filter_map(|m| match m {
            Outgoing::To(_, v) if v["type"] == "progress" => {
                Some((v["step"].as_u64()?, v["of"].as_u64()?))
            }
            _ => None,
        })
        .collect();
    assert_eq!(steps, [(1, 3), (2, 3), (3, 3)]);
    assert!(r.fake.world().streaming);
}

// Panic and Undo

#[tokio::test]
async fn panic_and_undo_from_the_phone() {
    let mut r = rig().await;
    r.fake.set_scene("Gameplay");
    r.settle().await;
    let (ack, sent) = r.ask(json!({"type": "panic"})).await;
    assert_eq!(ack["toast"], "Hidden. Tap Undo to bring it back.");
    assert!(r.fake.world().muted[MIC]);
    // Timed for the test report, once OBS confirmed it all (plan 8.14)
    let timed: Vec<u32> = sent
        .iter()
        .filter_map(|m| match m {
            Outgoing::PanicTook(ms) => Some(*ms),
            _ => None,
        })
        .collect();
    assert_eq!(timed.len(), 1, "one Panic, one time");
    assert!(timed[0] < 5_000, "{timed:?}");
    assert_eq!(broadcasts(&sent, "state").last().unwrap()["canUndo"], true);
    let (ack, _) = r.ask(json!({"type": "undo"})).await;
    assert_eq!(ack["toast"], "Back as it was");
    assert_eq!(r.fake.world().current_scene, "Gameplay");
    assert_eq!(r.hub.state_message()["canUndo"], false);
}

#[tokio::test]
async fn panic_lists_each_step_and_brings_back_one() {
    let mut r = rig().await;
    r.fake.set_scene("Gameplay");
    r.settle().await;
    let (ack, _) = r.ask(json!({"type": "panic"})).await;
    let items = ack["items"].as_array().expect("Panic's sheet");
    assert!(
        !items.is_empty() && items.iter().all(|line| line["ok"] == true),
        "{ack}"
    );
    let mic_line = items
        .iter()
        .find(|line| line["words"] == json!(format!("Muted {MIC}")))
        .expect("the mic's line");
    let (ack, sent) = r
        .ask(json!({"type": "bring_back", "item": mic_line["item"]}))
        .await;
    assert_eq!(ack["toast"], json!(format!("Back: {MIC}")));
    assert!(!r.fake.world().muted[MIC]);
    assert_eq!(broadcasts(&sent, "state").last().unwrap()["canUndo"], true);
    assert_eq!(r.fake.world().current_scene, "BRB");
}

#[tokio::test]
async fn ask_first_reaches_the_phone_with_the_deck() {
    let mut r = rig().await;
    assert_eq!(r.hub.deck_message()["panicAskFirst"], false);
    let mut settings = r.hub.settings();
    settings.panic_ask_first = true;
    r.hub.change_settings(settings);
    r.drain();
    assert_eq!(r.hub.deck_message()["panicAskFirst"], true);
}

#[tokio::test]
async fn panic_cuts_into_a_key_running_its_steps() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    if let Body::Steps(steps) = &mut settings.profiles[0].pages[0].keys[4].body {
        steps[1] = Action::new("wait", &[("seconds", "5")]);
    }
    r.hub.change_settings(settings);
    r.drain();
    let press =
        json!({"id": "go", "type": "press", "deck": r.deck_id(), "key": r.key_id("Go live")});
    let hub = r.hub.clone();
    let running = tokio::spawn(async move { hub.handle(PHONE, &press).await });
    tokio::time::sleep(Duration::from_millis(50)).await;
    let (ack, mut sent) = r.ask(json!({"type": "panic"})).await;
    assert!(ack["ok"].as_bool().unwrap());
    running.await.unwrap();
    sent.extend(r.drain());
    let stopped = sent.iter().any(
        |m| matches!(m, Outgoing::To(_, v) if v["toast"] == "Stopped by Panic at step 2 of 3"),
    );
    assert!(stopped, "{sent:?}");
    assert!(!r.fake.world().streaming);
}

// Levels, decks, Mic Guard

#[tokio::test]
async fn levels_move_the_mic_and_desktop_and_nothing_else() {
    let mut r = rig().await;
    let (ack, sent) = r
        .ask(json!({"type": "level", "which": "desktop", "volume": 50}))
        .await;
    assert_eq!(
        (ack["ok"].clone(), ack["toast"].clone()),
        (json!(true), json!(""))
    );
    assert_eq!(
        (r.fake.world().volumes["Desktop Audio"] * 10.0).round() / 10.0,
        -18.7
    );
    let state = broadcasts(&sent, "state").pop().unwrap();
    assert_eq!(
        state["levels"][1]["volume"], 50,
        "the slider moves when OBS confirms"
    );
    assert!(r
        .ask(json!({"type": "level", "which": "mic", "mute": true}))
        .await
        .0["ok"]
        .as_bool()
        .unwrap());
    assert!(r.fake.world().muted[MIC]);
    for bad in [
        json!({"type": "level", "which": "Webcam", "volume": 50}),
        json!({"type": "level", "which": "desktop", "volume": 101}),
        json!({"type": "level", "which": "desktop", "volume": "50"}),
        json!({"type": "level", "which": "desktop", "volume": true}),
        json!({"type": "level", "which": "desktop"}),
    ] {
        r.fake.clear_requests();
        let (ack, _) = r.ask(bad.clone()).await;
        assert_eq!(ack["ok"], false, "{bad}");
        assert!(
            !r.fake
                .requests()
                .iter()
                .any(|(name, _)| name.starts_with("SetInput")),
            "{bad}"
        );
    }
}

#[tokio::test]
async fn switching_decks_sends_the_new_deck_to_every_phone() {
    let mut r = rig().await;
    let before = r.deck_id();
    let (ack, sent) = r.ask(json!({"type": "profile", "name": "Meetings"})).await;
    assert_eq!(ack["toast"], "Showing Meetings");
    let deck = broadcasts(&sent, "deck").pop().unwrap();
    assert_eq!(deck["profile"], "Meetings");
    assert_ne!(deck["id"], before);
    assert_eq!(
        r.ask(json!({"type": "profile", "name": "Nope"})).await.0["ok"],
        false
    );
}

#[tokio::test]
async fn mic_guard_meant_it_clears_the_alert_for_every_phone() {
    let mut r = rig().await;
    let (ack, _) = r
        .ask(json!({"type": "mic_guard", "answer": "meant_it"}))
        .await;
    assert_eq!(ack["ok"], true);
    let (ack, _) = r.ask(json!({"type": "mic_guard", "answer": "maybe"})).await;
    assert_eq!(ack["ok"], false);
}

#[tokio::test]
async fn with_obs_closed_every_obs_answer_says_so() {
    let mut r = rig().await;
    r.hub.detach("OBS is closed");
    r.drain();
    assert_eq!(r.hub.state_message()["obs"], "closed");
    assert_eq!(
        r.ask(json!({"type": "level", "which": "mic", "volume": 40}))
            .await
            .0["toast"],
        "OBS is closed"
    );
}

#[tokio::test]
async fn an_unknown_message_is_answered_plainly() {
    let mut r = rig().await;
    let (ack, _) = r.ask(json!({"type": "make_coffee"})).await;
    assert_eq!(ack["toast"], "The PC app doesn't know that yet. Update it.");
}

// The check before going live (the twins of tests/test_precheck.py)

fn problem_ids(checks: &[deck_core::precheck::Check]) -> Vec<&'static str> {
    checks.iter().filter(|c| !c.ok).map(|c| c.id).collect()
}

/// The rig's deck, plus a key that starts the stream and one that saves a clip.
fn with_go_live_and_clip(r: &Rig, mic_guard: bool) -> Settings {
    let mut settings = r.hub.settings();
    settings.profiles[0].pages[0].keys.extend([
        key("Start", Action::new("stream.start", &[])),
        key("Clip", Action::new("replay.save", &[])),
    ]);
    settings.mic_guard.on = mic_guard;
    settings
}

#[tokio::test]
async fn all_good_means_nothing_held_back() {
    let r = rig().await;
    let checks = r.hub.check(false);
    assert_eq!(problem_ids(&checks), Vec::<&str>::new());
    let words: Vec<&str> = checks.iter().map(|c| c.words.as_str()).collect();
    assert!(words.contains(&"Your mic is on.") && words.contains(&"Mic Guard is on."));
}

#[tokio::test]
async fn the_note_from_last_time_shows_in_the_check_and_holds_nothing_back() {
    let r = rig().await;
    let mut settings = r.hub.settings();
    settings.next_time = "Charge the phone first".into();
    r.hub.change_settings(settings.clone());
    let checks = r.hub.check(false);
    assert_eq!(problem_ids(&checks), Vec::<&str>::new());
    let note = checks.iter().find(|c| c.id == "note").expect("the note");
    assert_eq!(
        note.words,
        "Your note from last time: Charge the phone first"
    );
    // Kept in the deck file
    let data = settings.to_json();
    assert_eq!(data["nextTime"], "Charge the phone first");
    let again = deck_core::deck::parse(&data).unwrap().settings;
    assert_eq!(again.next_time, "Charge the phone first");
}

#[tokio::test]
async fn low_recording_space_is_named_before_mic_guard() {
    let mut r = rig().await;
    r.hub.change_settings(with_go_live_and_clip(&r, true));
    r.settle().await;
    // Not known yet: no line
    assert!(!r.hub.check(false).iter().any(|c| c.id == "disk"));
    r.hub.set_disk_free(Some(51200.0));
    let checks = r.hub.check(false);
    let disk = checks.iter().find(|c| c.id == "disk").unwrap();
    assert!(disk.ok);
    assert_eq!(disk.words, "50 GB free for recordings and clips.");
    r.hub.set_disk_free(Some(1024.0));
    let checks = r.hub.check(false);
    assert_eq!(problem_ids(&checks), ["disk"]);
    assert_eq!(
        checks[checks.len() - 2].words,
        "Only 1.0 GB free where OBS records. A recording or clip may stop."
    );
    assert_eq!(checks.last().unwrap().id, "micguard");
}

#[tokio::test]
async fn each_problem_is_named_with_its_fix() {
    let mut r = rig().await;
    r.hub.change_settings(with_go_live_and_clip(&r, false));
    r.hub.set_practice(true);
    r.fake.set_muted(MIC, true);
    r.fake.set_replay_buffer(false);
    r.fake.set_scene("BRB"); // Panic's break scene
    r.settle().await;
    let checks = r.hub.check(false);
    assert_eq!(
        problem_ids(&checks),
        ["practice", "mic", "scene", "replay", "micguard"]
    );
    let found = |id: &str| checks.iter().find(|c| c.id == id).unwrap().clone();
    assert_eq!(
        (found("mic").fix, found("mic").fix_words),
        ("unmute", "Unmute")
    );
    assert_eq!(found("replay").fix, "replay");
    assert_eq!(found("micguard").fix, "micguard");
    assert_eq!(found("scene").words, "Your break scene, BRB, is on air.");
    assert_eq!(
        found("scene").fix,
        "",
        "only the person can choose the scene"
    );
    assert_eq!(
        found("mic").to_json(),
        json!({"id": "mic", "ok": false, "words": "Your mic is muted.", "fix": "unmute", "fixWords": "Unmute"})
    );
}

#[tokio::test]
async fn a_key_that_starts_the_stream_asks_the_check_first() {
    let mut r = rig().await;
    r.hub.change_settings(with_go_live_and_clip(&r, true));
    r.fake.set_muted(MIC, true);
    r.settle().await;
    let (ack, _) = r.press("Start").await;
    assert_eq!(ack["ok"], false);
    assert_eq!(ack["toast"], "Not live yet: Your mic is muted.");
    assert_eq!(ack["check"][0]["fix"], "unmute");
    assert!(!r.fake.world().streaming && !r.fake.world().going_live);

    // Going live anyway is the person's call
    let (ack, _) = r.ask(json!({"type": "go_live"})).await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert!(r.fake.world().going_live || r.fake.world().streaming);
}

#[tokio::test]
async fn fix_the_safe_ones_puts_them_all_right_and_leaves_the_rest() {
    let mut r = rig().await;
    r.hub.change_settings(with_go_live_and_clip(&r, false));
    r.hub.set_practice(true); // not a safe fix: only the person can choose
    r.fake.set_muted(MIC, true);
    r.fake.set_replay_buffer(false);
    r.settle().await;
    r.feed_live();

    let (ack, _) = r.ask(json!({"type": "fix", "what": "safe"})).await;
    assert_eq!(
        (ack["ok"].clone(), ack["toast"].clone()),
        (json!(true), json!("Fixed 3 of 3")),
        "{ack}"
    );
    assert!(!r.fake.world().muted[MIC] && r.fake.world().replay_buffer);
    assert!(r.hub.settings().mic_guard.on);
    let left: Vec<&str> = ack["check"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(left, ["practice"]);
    let passed = ack["passed"].as_array().unwrap();
    assert!(passed.contains(&json!("Your mic is on.")), "{ack}");
    assert!(passed.contains(&json!("Mic Guard is on.")), "{ack}");

    // Nothing safe left to fix
    let (ack, _) = r.ask(json!({"type": "fix", "what": "safe"})).await;
    assert_eq!(ack["ok"], false);
    assert_eq!(ack["check"][0]["id"], "practice");
}

#[tokio::test]
async fn a_fix_puts_one_problem_right_and_says_what_is_left() {
    let mut r = rig().await;
    r.hub.change_settings(with_go_live_and_clip(&r, true));
    r.hub.set_practice(true);
    r.fake.set_muted(MIC, true);
    r.fake.set_replay_buffer(false);
    r.settle().await;
    r.feed_live();

    let (ack, _) = r.ask(json!({"type": "fix", "what": "unmute"})).await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert!(!r.fake.world().muted[MIC]);
    let left: Vec<&str> = ack["check"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(left, ["practice", "replay"]);

    let (ack, _) = r.ask(json!({"type": "fix", "what": "replay"})).await;
    assert_eq!(ack["toast"], "Replay buffer on");
    assert!(r.fake.world().replay_buffer);
    assert_eq!(ack["check"], json!([r.hub.check(false)[0].to_json()]));

    let (ack, _) = r.ask(json!({"type": "fix", "what": "scene"})).await;
    assert_eq!(
        (ack["ok"].clone(), ack["toast"].clone()),
        (json!(false), json!("That can't be fixed from here"))
    );
}

#[tokio::test]
async fn turning_mic_guard_on_from_the_check_is_saved() {
    let mut r = rig().await;
    r.hub.change_settings(with_go_live_and_clip(&r, false));
    r.drain();
    let (ack, sent) = r.ask(json!({"type": "fix", "what": "micguard"})).await;
    assert_eq!(ack["toast"], "Mic Guard is on");
    assert!(r.hub.settings().mic_guard.on);
    let saved: Vec<&Settings> = sent
        .iter()
        .filter_map(|m| match m {
            Outgoing::Settings(settings) => Some(settings.as_ref()),
            _ => None,
        })
        .collect();
    assert_eq!(saved.len(), 1, "the app is asked to save it, once");
    assert!(saved[0].mic_guard.on);
}

#[tokio::test]
async fn switching_decks_is_saved_too() {
    let mut r = rig().await;
    let (_, sent) = r.ask(json!({"type": "profile", "name": "Meetings"})).await;
    let saved = sent.iter().find_map(|m| match m {
        Outgoing::Settings(settings) => Some(settings.active),
        _ => None,
    });
    assert_eq!(saved, Some(1), "the PC keeps the deck in use");
}

#[tokio::test]
async fn the_bars_mic_mutes_and_unmutes_the_mic_mic_guard_watches() {
    let mut r = rig().await;
    let (ack, _) = r.ask(json!({"type": "mic"})).await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert!(r.fake.world().muted[MIC]);
    r.ask(json!({"type": "mic"})).await;
    assert!(!r.fake.world().muted[MIC]);
}

#[tokio::test]
async fn a_tile_saves_a_clip_and_names_nothing_else() {
    let mut r = rig().await; // the stand-in OBS's replay buffer is on
    let (ack, _) = r.ask(json!({"type": "quick", "what": "clip"})).await;
    assert_eq!(ack["ok"], true, "{ack}");
    for what in ["stream.stop", "app.open", "replay.save", ""] {
        let (ack, _) = r.ask(json!({"type": "quick", "what": what})).await;
        assert_eq!(ack["ok"], false, "{what}: only the tiles' own names work");
        assert_eq!(ack["toast"], "That isn't something a tile can do");
    }
}

#[tokio::test]
async fn a_tile_mutes_the_mic_everywhere_with_obs_closed() {
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Arc::new(Runner::new(None, laptop.clone()));
    let (hub, mut out) = Hub::new(settings(), runner);
    hub.handle(
        PHONE,
        &json!({"type": "quick", "what": "mute_everywhere", "id": 1}),
    )
    .await;
    let ack = messages(&mut out)
        .into_iter()
        .find(|m| m["type"] == "ack")
        .unwrap();
    assert_eq!(ack["ok"], true, "{ack}");
    assert!(
        laptop.calls().iter().any(|(call, _)| call.contains("mic")),
        "{:?}",
        laptop.calls()
    );
}

#[tokio::test]
async fn with_obs_closed_the_check_says_so() {
    let mut r = rig().await;
    r.hub.detach("OBS is closed");
    let checks = r.hub.check(false);
    assert_eq!(checks.len(), 1);
    assert_eq!((checks[0].id, checks[0].ok), ("obs", false));
    assert_eq!(r.hub.obs_problem(), "OBS is closed");
    let (ack, _) = r.ask(json!({"type": "go_live"})).await;
    assert_eq!(ack["toast"], "OBS is closed");
    assert_eq!(
        r.ask(json!({"type": "mic"})).await.0["toast"],
        "OBS is closed"
    );
}

#[tokio::test]
async fn while_live_the_check_holds_nothing_back() {
    let mut r = rig().await;
    r.fake.set_muted(MIC, true);
    r.fake.set_output("stream", true);
    r.settle().await;
    let checks = r.hub.check(false);
    assert_eq!(checks.len(), 1);
    assert_eq!((checks[0].id, checks[0].ok), ("live", true));
}

// The sound board

#[tokio::test]
async fn a_phone_sees_the_board_and_plays_a_sound_into_obs() {
    let mut r = rig().await;
    let dir = std::env::temp_dir().join(format!("deck-hub-sounds-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut library = deck_core::sounds::Library::open(&dir);
    let horn = library.add("Horn", "horn.mp3", b"ID3").unwrap();
    r.hub.set_sounds(library);
    let board = broadcasts(&r.drain(), "sounds");
    assert_eq!(
        board.last().unwrap()["sounds"],
        json!([{"id": horn.id, "name": "Horn", "group": ""}])
    );

    r.hub.welcome(PHONE);
    let kinds: Vec<String> = r
        .drain()
        .iter()
        .filter_map(|m| match m {
            Outgoing::To(_, v) => v["type"].as_str().map(str::to_string),
            _ => None,
        })
        .collect();
    assert_eq!(kinds, ["deck", "state", "sounds"]);

    let (ack, _) = r.ask(json!({"type": "sound", "sound": horn.id})).await;
    assert_eq!(
        (ack["ok"].clone(), ack["toast"].clone()),
        (json!(true), json!("Playing Horn"))
    );
    let played = r.fake.world().media_actions.last().cloned().unwrap();
    assert!(played.1.ends_with(&horn.file), "{played:?}");
    // Now playing, once OBS says the board's source started; gone once it ended
    r.settle().await;
    assert_eq!(
        r.hub.state_message()["nowPlaying"],
        json!({"id": horn.id, "name": "Horn"})
    );
    r.fake.end_media(&deck_core::sounds::source_name());
    r.settle().await;
    assert_eq!(r.hub.state_message()["nowPlaying"], Value::Null);
    // And once it's stopped (played again after the double-tap wait)
    tokio::time::sleep(std::time::Duration::from_millis(
        deck_core::sounds::SHORT_WAIT_MS + 50,
    ))
    .await;
    r.ask(json!({"type": "sound", "sound": horn.id})).await;
    r.settle().await;
    assert!(r.hub.state_message()["nowPlaying"].is_object());
    r.ask(json!({"type": "sound_stop"})).await;
    r.settle().await;
    assert_eq!(r.hub.state_message()["nowPlaying"], Value::Null);
    // A second tap on the playing sound stops it (plan 5.17)
    tokio::time::sleep(std::time::Duration::from_millis(
        deck_core::sounds::SHORT_WAIT_MS + 50,
    ))
    .await;
    r.ask(json!({"type": "sound", "sound": horn.id})).await;
    r.settle().await;
    assert!(r.hub.state_message()["nowPlaying"].is_object());
    tokio::time::sleep(std::time::Duration::from_millis(
        deck_core::sounds::SHORT_WAIT_MS + 50,
    ))
    .await;
    let (stop, _) = r.ask(json!({"type": "sound", "sound": horn.id})).await;
    assert_eq!(stop["toast"], json!("Stopped Horn"));
    r.settle().await;
    assert_eq!(r.hub.state_message()["nowPlaying"], Value::Null);
    let (gone, _) = r.ask(json!({"type": "sound", "sound": "nope"})).await;
    assert_eq!(gone["ok"], json!(false));
    // Its file deleted by hand (or the board copied to another PC without it): the phone
    // is told, and OBS isn't asked to play nothing
    std::fs::remove_file(dir.join(&horn.file)).unwrap();
    let before = r.fake.world().media_actions.len();
    tokio::time::sleep(std::time::Duration::from_millis(
        deck_core::sounds::SHORT_WAIT_MS + 50,
    ))
    .await;
    let (missing, _) = r.ask(json!({"type": "sound", "sound": horn.id})).await;
    assert_eq!(
        (missing["ok"].clone(), missing["toast"].clone()),
        (
            json!(false),
            json!("Horn's file isn't on this PC any more: add it again on the Sounds page")
        )
    );
    assert_eq!(r.fake.world().media_actions.len(), before);
}

#[tokio::test]
async fn a_double_tap_plays_once_and_play_both_uses_the_second_source() {
    let mut r = rig().await;
    let dir = std::env::temp_dir().join(format!("deck-hub-both-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut library = deck_core::sounds::Library::open(&dir);
    let horn = library.add("Horn", "horn.mp3", b"ID3").unwrap();
    let clap = library.add("Clap", "clap.mp3", b"ID3").unwrap();
    library.set_both(true).unwrap();
    r.hub.set_sounds(library);
    r.drain();
    let restarts = |r: &Rig| -> Vec<(String, String)> {
        r.fake
            .world()
            .media_actions
            .iter()
            .filter(|(_, _, a)| a.ends_with("RESTART"))
            .map(|(name, file, _)| (name.clone(), file.clone()))
            .collect()
    };
    r.ask(json!({"type": "sound", "sound": horn.id})).await;
    let (again, _) = r.ask(json!({"type": "sound", "sound": horn.id})).await;
    assert_eq!(again["ok"], json!(true));
    assert_eq!(restarts(&r).len(), 1, "a double tap plays once");
    r.settle().await;
    r.ask(json!({"type": "sound", "sound": clap.id})).await;
    let played = restarts(&r);
    assert_eq!(played.len(), 2);
    assert_eq!(played[1].0, deck_core::sounds::second_source_name());
    assert!(played[1].1.ends_with(&clap.file));
}

#[tokio::test]
async fn a_fading_sound_comes_up_and_music_goes_quieter_while_it_plays() {
    let mut r = rig().await;
    let dir = std::env::temp_dir().join(format!("deck-hub-fade-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut library = deck_core::sounds::Library::open(&dir);
    let horn = library.add("Horn", "horn.mp3", b"ID3").unwrap();
    library.set_fade(&horn.id, true).unwrap();
    library.set_duck(true).unwrap();
    r.hub.set_sounds(library);
    r.settle().await;
    let board = deck_core::sounds::source_name();
    let mul = |r: &Rig, name: &str| {
        r.fake
            .world()
            .volumes
            .get(name)
            .map(|db| 10f64.powf(db / 20.0))
            .unwrap_or(1.0)
    };
    let desktop_before = mul(&r, "Desktop Audio");
    r.ask(json!({"type": "sound", "sound": horn.id})).await;
    assert!(mul(&r, &board) < 0.05, "a fading sound starts silent");
    let quieter = mul(&r, "Desktop Audio");
    assert!(
        (quieter - desktop_before * deck_core::sounds::DUCK_TO).abs() < 0.01,
        "the music goes quieter: {quieter}"
    );
    tokio::time::sleep(std::time::Duration::from_millis(
        deck_core::sounds::FADE_MS + 200,
    ))
    .await;
    assert!(
        (mul(&r, &board) - 1.0).abs() < 0.01,
        "and comes up to its volume"
    );
    r.fake.end_media(&board);
    r.settle().await;
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert!(
        (mul(&r, "Desktop Audio") - desktop_before).abs() < 0.01,
        "the music comes back once the board is quiet"
    );
}

#[tokio::test]
async fn a_finished_sound_leaves_no_file_for_obs_to_play_when_it_next_opens() {
    let mut r = rig().await;
    let dir = std::env::temp_dir().join(format!("deck-hub-forget-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut library = deck_core::sounds::Library::open(&dir);
    let horn = library.add("Horn", "horn.mp3", b"ID3").unwrap();
    r.hub.set_sounds(library);
    r.settle().await;
    let board = deck_core::sounds::source_name();
    let file = |r: &Rig| {
        r.fake
            .world()
            .input_settings
            .get(&board)
            .and_then(|s| s.get("local_file"))
            .cloned()
    };
    r.ask(json!({"type": "sound", "sound": horn.id})).await;
    assert!(
        file(&r).is_some_and(|f| f.as_str().is_some_and(|f| f.ends_with(&horn.file))),
        "the sound plays from its file"
    );
    r.fake.end_media(&board);
    r.settle().await;
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert_eq!(
        file(&r),
        Some(json!("")),
        "and once it ends, the source forgets it"
    );
}

/// Everything the hub sent, as JSON, wherever it went.
fn messages(out: &mut mpsc::UnboundedReceiver<Outgoing>) -> Vec<Value> {
    let mut all = Vec::new();
    while let Ok(message) = out.try_recv() {
        match message {
            Outgoing::All(value) | Outgoing::To(_, value) => all.push(value),
            Outgoing::Settings(_)
            | Outgoing::Recap(_)
            | Outgoing::Pressed(..)
            | Outgoing::PanicTook(_)
            | Outgoing::Chat(..)
            | Outgoing::Giveaway(_)
            | Outgoing::Meters(_)
            | Outgoing::PickMode(_) => {}
        }
    }
    all
}

fn alerts(sent: &[Value]) -> Vec<String> {
    sent.iter()
        .filter(|m| m["kind"] == "mic_guard")
        .map(|m| m["type"].as_str().unwrap_or("").to_string())
        .collect()
}

#[tokio::test]
async fn with_obs_closed_windows_mute_and_meter_drive_mic_guard() {
    let runner = Arc::new(Runner::new(None, Arc::new(FakeLaptop::new())));
    let mut settings = settings();
    settings.mic_guard.on = true;
    let (hub, mut out) = Hub::new(settings, runner);
    assert!(hub.wants_windows_mic());
    let loud = 0.5; // about -6 dB, well over the line
    let mut now = 0.0;

    // Talking with the mic on in Windows: nothing to say
    for _ in 0..30 {
        hub.windows_mic(now, Some((loud, false)));
        now += 0.1;
    }
    assert!(alerts(&messages(&mut out)).is_empty());
    assert!(
        hub.mic_level().unwrap() > -10.0,
        "the Settings bar shows Windows' level"
    );

    // Muted in Windows, then talking: one alert for every phone
    for _ in 0..30 {
        hub.windows_mic(now, Some((loud, true)));
        now += 0.1;
    }
    assert_eq!(alerts(&messages(&mut out)), ["alert"]);

    // A phone that signs in now sees it too
    hub.welcome(PHONE);
    assert_eq!(alerts(&messages(&mut out)), ["alert"]);

    // "I meant it" clears it and keeps it quiet while still muted
    hub.handle(
        PHONE,
        &json!({"type": "mic_guard", "answer": "meant_it", "id": 1}),
    )
    .await;
    assert_eq!(alerts(&messages(&mut out)), ["alert_clear"]);
    for _ in 0..30 {
        hub.windows_mic(now, Some((loud, true)));
        now += 0.1;
    }
    assert!(alerts(&messages(&mut out)).is_empty());

    // Unmute, mute again and talk: it warns again; unmuting clears it
    hub.windows_mic(now, Some((0.0, false)));
    for _ in 0..30 {
        hub.windows_mic(now, Some((loud, true)));
        now += 0.1;
    }
    hub.windows_mic(now, Some((loud, false)));
    assert_eq!(alerts(&messages(&mut out)), ["alert", "alert_clear"]);

    // No microphone: nothing, and no level
    hub.windows_mic(now, None);
    assert_eq!(hub.mic_level(), None);
}

#[tokio::test]
async fn opening_obs_hands_mic_guard_back_to_obs() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.mic_guard.on = true;
    r.hub.change_settings(settings);
    r.drain();
    // OBS is open: Windows' mic is not read, and readings change nothing
    assert!(!r.hub.wants_windows_mic());
    for step in 0..30 {
        r.hub.windows_mic(f64::from(step) * 0.1, Some((0.5, true)));
    }
    assert!(alerts(&messages(&mut r.out)).is_empty());
}

#[tokio::test]
async fn unmute_from_the_warning_is_done_only_once_obs_says_so() {
    let mut r = rig().await;
    r.feed_live();
    r.ask(json!({"type": "mic"})).await; // muted in OBS
    assert!(r.fake.world().muted[MIC]);
    let (ack, _) = r
        .ask(json!({"type": "mic_guard", "answer": "unmute"}))
        .await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert_eq!(ack["toast"], "Unmuted");
    assert!(!r.fake.world().muted[MIC]);
}

#[tokio::test]
async fn pause_keeps_mic_guard_quiet_names_it_in_the_check_and_resume_ends_it() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.mic_guard.on = true;
    r.hub.change_settings(settings);
    r.drain();
    let (ack, sent) = r.ask(json!({"type": "mic_guard", "answer": "pause"})).await;
    assert_eq!(ack["ok"], true);
    let state = broadcasts(&sent, "state");
    let until = state.last().unwrap()["guardPausedUntil"].as_u64().unwrap();
    let now = state.last().unwrap()["now"].as_u64().unwrap();
    assert!((599..=600).contains(&(until - now)), "{until} {now}");
    assert!(r.hub.guard_paused_left().is_some());
    let check = r.hub.check(false);
    let guard = check.iter().find(|c| c.id == "micguard").unwrap();
    assert!(!guard.ok);
    assert_eq!(guard.words, "Mic Guard is paused for 10 more minutes.");
    assert_eq!(guard.fix, "micguard");

    // The check's fix turns it back on
    let (ack, sent) = r.ask(json!({"type": "fix", "what": "micguard"})).await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert!(r.hub.guard_paused_left().is_none());
    assert!(broadcasts(&sent, "state")
        .last()
        .unwrap()
        .get("guardPausedUntil")
        .is_none());

    // Pause, then Resume from the phone
    r.ask(json!({"type": "mic_guard", "answer": "pause"})).await;
    let (ack, _) = r
        .ask(json!({"type": "mic_guard", "answer": "resume"}))
        .await;
    assert_eq!(ack["toast"], "Mic Guard is on");
    assert!(r.hub.guard_paused_left().is_none());
}

#[tokio::test]
async fn with_obs_closed_pause_keeps_windows_mic_guard_quiet() {
    let runner = Arc::new(Runner::new(None, Arc::new(FakeLaptop::new())));
    let mut settings = settings();
    settings.mic_guard.on = true;
    let (hub, mut out) = Hub::new(settings, runner);
    hub.handle(
        PHONE,
        &json!({"type": "mic_guard", "answer": "pause", "id": 1}),
    )
    .await;
    messages(&mut out);
    let mut now = 0.0;
    for _ in 0..30 {
        hub.windows_mic(now, Some((0.5, true)));
        now += 0.1;
    }
    assert!(alerts(&messages(&mut out)).is_empty(), "paused: no warning");
    hub.handle(
        PHONE,
        &json!({"type": "mic_guard", "answer": "resume", "id": 2}),
    )
    .await;
    hub.windows_mic(now, Some((0.0, false)));
    for _ in 0..30 {
        hub.windows_mic(now, Some((0.5, true)));
        now += 0.1;
    }
    assert_eq!(alerts(&messages(&mut out)), ["alert"], "back on: it warns");
}

// The Preview page (module 45)

#[tokio::test]
async fn the_picture_is_whats_on_air_and_goes_only_to_the_phone_that_asked() {
    let mut r = rig().await;
    let (ack, sent) = r.ask(json!({"type": "picture", "which": "program"})).await;
    assert_eq!(ack["ok"], true);
    assert_eq!(ack["scene"], r.hub.state_message()["scene"]);
    assert!(ack["image"].as_str().unwrap().starts_with("data:image/"));
    assert!(sent
        .iter()
        .all(|m| matches!(m, Outgoing::To(phone, _) if phone == PHONE)));
    // Preview's picture needs Preview first
    let (ack, _) = r.ask(json!({"type": "picture", "which": "preview"})).await;
    assert_eq!(ack["toast"], "Preview first is off");
}

#[tokio::test]
async fn preview_first_puts_a_scene_in_preview_then_on_air() {
    let mut r = rig().await;
    r.feed_live();
    let (ack, _) = r
        .ask(json!({"type": "preview_scene", "scene": "BRB"}))
        .await;
    assert_eq!(ack["toast"], "Turn on Preview first");
    let (ack, _) = r.ask(json!({"type": "preview_first", "on": true})).await;
    assert_eq!(ack["toast"], "Preview first on");
    tokio::time::sleep(Duration::from_millis(50)).await;
    let (ack, _) = r
        .ask(json!({"type": "preview_scene", "scene": "Nope"}))
        .await;
    assert_eq!(ack["toast"], "That scene isn't in OBS any more");
    let (ack, _) = r
        .ask(json!({"type": "preview_scene", "scene": "BRB"}))
        .await;
    assert_eq!(ack["toast"], "BRB in Preview");
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(r.hub.state_message()["preview"], "BRB");
    let (ack, _) = r.ask(json!({"type": "picture", "which": "preview"})).await;
    assert_eq!(ack["scene"], "BRB");
    let (ack, _) = r.ask(json!({"type": "on_air"})).await;
    assert_eq!(ack["ok"], true);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(r.hub.state_message()["scene"], "BRB");
    let (ack, _) = r.ask(json!({"type": "preview_first", "on": false})).await;
    assert_eq!(ack["toast"], "Preview first off");
}

#[tokio::test]
async fn with_obs_closed_there_is_no_picture() {
    let mut r = rig().await;
    r.hub.detach("OBS is closed");
    r.drain();
    let (ack, _) = r.ask(json!({"type": "picture"})).await;
    assert_eq!(ack["toast"], "OBS is closed");
}

// Keys with live numbers (module 60)

#[tokio::test]
async fn numbers_come_only_from_obs_and_only_while_live() {
    let mut r = rig().await;
    let (ack, _) = r.ask(json!({"type": "numbers"})).await;
    assert_eq!(ack["numbers"], json!({})); // off: the phone shows dashes
    r.fake.set_output("stream", true);
    r.fake.world().dropped_frames = 12;
    r.fake.world().stream_started = Some(tokio::time::Instant::now() - Duration::from_secs(10));
    r.settle().await; // the stream starting is news for every phone; numbers aren't
    r.drain();
    let (ack, sent) = r.ask(json!({"type": "numbers"})).await;
    assert!(sent
        .iter()
        .all(|m| matches!(m, Outgoing::To(phone, _) if phone == PHONE)));
    let numbers = &ack["numbers"];
    assert!(numbers["liveFor"].as_u64().unwrap() >= 10);
    assert_eq!(numbers["dropped"], 12);
    assert!(numbers.get("kbps").is_none()); // one look can't tell a speed
    r.fake.world().stream_started = Some(tokio::time::Instant::now() - Duration::from_secs(13));
    let (ack, _) = r.ask(json!({"type": "numbers"})).await;
    let kbps = ack["numbers"]["kbps"].as_u64().unwrap();
    assert!(
        (5990..=6000).contains(&kbps),
        "750 kB a second is 6000 kbps, got {kbps}"
    );
}

#[tokio::test]
async fn a_number_key_says_its_number_when_pressed() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.profiles[0].pages[0]
        .keys
        .push(key("Live for", Action::new("number.live", &[])));
    r.hub.change_settings(settings);
    r.drain();
    assert_eq!(r.press("Live for").await.0["toast"], "Not live");
    r.fake.set_output("stream", true);
    r.fake.world().stream_started = Some(tokio::time::Instant::now() - Duration::from_secs(3725));
    assert_eq!(r.press("Live for").await.0["toast"], "Live for 1:02:05");
}

/// The PC's own load needs no OBS and no stream, and is read only for a deck that shows it.
#[tokio::test]
async fn how_busy_the_pc_is_comes_with_obs_closed_too() {
    use deck_core::laptop::PcLoad;
    let mut r = rig().await;
    r.laptop.set_load(Some(PcLoad {
        processor: Some(36.6),
        graphics: None,
        memory: Some(61.2),
    }));
    let (ack, _) = r.ask(json!({"type": "numbers"})).await;
    assert_eq!(ack["numbers"], json!({}), "no key shows it: not read");
    let mut settings = r.hub.settings();
    for (label, id) in [
        ("Processor", "number.pc.processor"),
        ("Graphics", "number.pc.graphics"),
    ] {
        settings.profiles[0].pages[0]
            .keys
            .push(key(label, Action::new(id, &[])));
    }
    r.hub.change_settings(settings);
    r.drain();
    let (ack, _) = r.ask(json!({"type": "numbers"})).await;
    let said = json!({"pcProcessor": 37, "pcMemory": 61});
    assert_eq!(
        ack["numbers"], said,
        "what Windows doesn't say stays out: dashes"
    );
    assert_eq!(
        r.press("Processor").await.0["toast"],
        "The processor is 37% busy"
    );
    assert_eq!(
        r.press("Graphics").await.0["toast"],
        "The graphics card: Windows hasn't said yet"
    );
    r.hub.detach("OBS is closed");
    let (ack, _) = r.ask(json!({"type": "numbers"})).await;
    assert_eq!(ack["ok"], json!(true));
    assert_eq!(ack["numbers"], said);
}

// The show plan's Next (module 52)

#[tokio::test]
async fn the_plans_next_puts_a_scene_obs_has_on_air() {
    let mut r = rig().await;
    r.feed_live();
    let (ack, _) = r.ask(json!({"type": "scene", "scene": "Nope"})).await;
    assert_eq!(ack["toast"], "That scene isn't in OBS any more");
    let (ack, _) = r.ask(json!({"type": "scene", "scene": "BRB"})).await;
    assert_eq!(ack["ok"], true);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(r.hub.state_message()["scene"], "BRB");
}

// Sounds' Test mode (module 44)

#[tokio::test]
async fn test_mode_is_said_in_the_state_and_starts_off() {
    let mut r = rig().await;
    assert_eq!(r.hub.state_message()["soundTest"], false);
    let (ack, _) = r.ask(json!({"type": "sound_test", "on": true})).await;
    assert_eq!(ack["toast"], "Test mode on: only you hear sounds");
    assert_eq!(r.hub.state_message()["soundTest"], true);
    let (ack, _) = r.ask(json!({"type": "sound_test", "on": false})).await;
    assert_eq!(ack["toast"], "Test mode off: viewers hear sounds");
    assert_eq!(r.hub.state_message()["soundTest"], false);
}

#[tokio::test]
async fn listening_on_the_pc_plays_only_to_the_streamer() {
    let r = rig().await;
    let dir = std::env::temp_dir().join(format!("deck-hub-listen-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut library = deck_core::sounds::Library::open(&dir);
    let horn = library.add("Horn", "horn.mp3", b"ID3").unwrap();
    r.hub.set_sounds(library);
    let outcome = r.hub.listen_to_sound(&horn.id).await;
    assert_eq!(outcome.text, "Playing Horn: only you hear it");
    assert_eq!(
        r.hub.state_message()["soundTest"],
        false,
        "test mode stays as it was"
    );
}

// Preview's transition (module 45)

#[tokio::test]
async fn a_phone_picks_a_transition_obs_has() {
    let mut r = rig().await;
    r.feed_live();
    assert_eq!(r.hub.state_message()["transition"], "Fade");
    let (ack, _) = r.ask(json!({"type": "transition", "name": "Swirl"})).await;
    assert_eq!(ack["toast"], "That transition isn't in OBS any more");
    let (ack, _) = r.ask(json!({"type": "transition", "name": "Cut"})).await;
    assert_eq!(ack["toast"], "Transition: Cut");
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(
        r.hub.state_message()["transition"],
        "Cut",
        "shown once OBS says so"
    );
}

// A silent mic's warning opens OBS's mic settings (module 47)

#[tokio::test]
async fn a_silent_mic_opens_its_settings_in_obs() {
    let mut r = rig().await;
    r.feed_live();
    let (ack, _) = r
        .ask(json!({"type": "mic_guard", "answer": "mic_settings"}))
        .await;
    assert_eq!(
        ack["toast"],
        "The mic's settings are open in OBS, on your PC"
    );
}

// After the stream (module 70)

fn recaps(sent: &[Outgoing]) -> Vec<deck_core::recap::Recap> {
    sent.iter()
        .filter_map(|m| match m {
            Outgoing::Recap(recap) => Some(recap.as_ref().clone()),
            _ => None,
        })
        .collect()
}

async fn with_mark_and_clip_keys(r: &mut Rig) {
    let mut settings = r.hub.settings();
    let keys = &mut settings.profiles[0].pages[0].keys;
    keys.push(key("Mark", Action::new("chapter.add", &[])));
    keys.push(key("Clip", Action::new("replay.save", &[])));
    r.hub.change_settings(settings);
    r.drain();
}

#[tokio::test]
async fn a_stream_keeps_its_marks_clips_and_catches_for_after_the_stream() {
    let mut r = rig().await;
    with_mark_and_clip_keys(&mut r).await;
    // Off air, a mark is OBS's business only: nothing is kept
    let (ack, sent) = r.press("Mark").await;
    assert_eq!(ack["ok"], false);
    assert!(recaps(&sent).is_empty());

    r.obs.call("StartStream", Value::Null).await.unwrap();
    r.settle().await;
    let started = recaps(&r.drain());
    assert_eq!(started.len(), 1, "OBS said it's live: a recap starts");
    assert_eq!(started[0].started, 1_800_000_000);

    // Streaming without recording: OBS can't add a chapter, but the mark is kept
    let (ack, sent) = r.press("Mark").await;
    assert_eq!(
        (ack["ok"].clone(), ack["toast"].clone()),
        (json!(true), json!("Moment marked for Chapters"))
    );
    let recap = recaps(&sent).pop().unwrap();
    assert_eq!(recap.marks[0].name, "Mark 1");
    assert_eq!(recap.marks[0].from, "Mark key");

    // A clip counts once OBS says it saved the file
    let (ack, sent) = r.press("Clip").await;
    assert_eq!(ack["ok"], true);
    let recap = recaps(&sent).pop().unwrap();
    assert_eq!(recap.clips.len(), 1);
    assert_eq!(recap.clips[0].name, "Replay 1");

    assert!(r.hub.rename_mark(recap.started, 0, "First match"));
    assert!(!r.hub.rename_mark(recap.started, 5, "Nothing there"));
    let renamed = recaps(&r.drain()).pop().unwrap();
    assert_eq!(renamed.marks[0].name, "First match");

    r.obs.call("StopStream", Value::Null).await.unwrap();
    r.settle().await;
    let ended = recaps(&r.drain()).pop().unwrap();
    assert!(ended.ended.is_some(), "OBS said it stopped: the recap ends");
    assert_eq!(ended.marks[0].name, "First match");
    assert!(
        !r.hub.rename_mark(ended.started, 0, "Late"),
        "an ended stream is the app's to change, not the hub's"
    );
}

#[tokio::test]
async fn obs_closing_mid_stream_doesnt_end_the_recap() {
    let mut r = rig().await;
    r.obs.call("StartStream", Value::Null).await.unwrap();
    r.settle().await;
    r.drain();
    r.hub.detach("OBS closed");
    assert!(recaps(&r.drain()).is_empty());
}

#[tokio::test]
async fn obs_processor_use_and_clips_saved_are_numbers_too() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    for (label, id) in [("CPU", "number.cpu"), ("Clips", "number.clips")] {
        settings.profiles[0].pages[0]
            .keys
            .push(key(label, Action::new(id, &[])));
    }
    r.hub.change_settings(settings);
    r.drain();
    assert_eq!(r.press("Clips").await.0["toast"], "Not live");
    let (ack, _) = r.ask(json!({"type": "numbers"})).await;
    assert!(ack["numbers"].get("cpu").is_none(), "off: dashes");
    r.fake.world().missed_frames = 3887; // OBS was slow to open, hours before
    r.fake.set_output("stream", true);
    r.fake.world().stream_started = Some(tokio::time::Instant::now() - Duration::from_secs(5));
    r.settle().await;
    r.drain();
    let (ack, _) = r.ask(json!({"type": "numbers"})).await;
    assert_eq!(ack["numbers"]["cpu"], 3, "OBS's own 3.2%, rounded");
    // The phone's Stats: OBS's frames a second, and frames drawn late of all drawn, both
    // since the stream began, not since OBS was opened
    assert_eq!(ack["numbers"]["fps"], 30);
    assert_eq!(ack["numbers"]["missed"], 0);
    r.fake.world().missed_frames += 9;
    r.fake.world().drawn_frames += 1800;
    let (ack, _) = r.ask(json!({"type": "numbers"})).await;
    assert_eq!(ack["numbers"]["missed"], 9);
    assert_eq!(ack["numbers"]["drawn"], 1800);
    assert_eq!(ack["numbers"]["clips"], 0);
    assert_eq!(
        r.press("CPU").await.0["toast"],
        "OBS uses 3% of the processor"
    );
    assert_eq!(
        r.press("Clips").await.0["toast"],
        "0 clips saved this stream"
    );
}

#[tokio::test]
async fn a_routine_key_runs_the_routine_by_its_name() {
    use deck_core::routines::{Routine, When};
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.routines = vec![Routine {
        id: "r1".into(),
        name: "Start recording".into(),
        on: true,
        when: When::KeyOnly,
        steps: vec![Action::new("record.start", &[])],
        waits_while_live: false,
    }];
    for (label, name) in [("Go", "Start recording"), ("Gone", "Old one")] {
        settings.profiles[0].pages[0]
            .keys
            .push(key(label, Action::new("routine.run", &[("name", name)])));
    }
    r.hub.change_settings(settings);
    r.drain();
    let (ack, _) = r.press("Go").await;
    assert_eq!(ack["ok"], true, "{ack}");
    r.settle().await;
    assert!(r.fake.world().recording, "the routine's step ran");
    let (ack, _) = r.press("Gone").await;
    assert_eq!(ack["toast"], "That routine isn't there any more.");
}

#[tokio::test]
async fn push_to_talk_is_on_only_while_held_and_a_lost_phone_mutes_it() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.profiles[0].pages[0].keys.push(key(
        "Talk",
        Action::new("mic.push_to_talk", &[("source", MIC)]),
    ));
    r.hub.change_settings(settings);
    r.drain();
    let world_muted = |r: &Rig| r.fake.world().muted[MIC];
    r.fake.world().muted.insert(MIC.into(), true);
    // A plain tap never turns the mic on
    let (ack, _) = r.press("Talk").await;
    assert_eq!(ack["ok"], false);
    assert!(world_muted(&r));
    // Held: on; let go: muted
    let talk = |ptt: &str, r: &Rig| json!({"type": "press", "deck": r.deck_id(), "key": r.key_id("Talk"), "ptt": ptt});
    let (ack, _) = r.ask(talk("down", &r)).await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert!(!world_muted(&r));
    let (ack, _) = r.ask(talk("up", &r)).await;
    assert_eq!(ack["ok"], true);
    assert!(world_muted(&r));
    // Held when the phone's link drops: muted all the same
    r.ask(talk("down", &r)).await;
    assert!(!world_muted(&r));
    r.hub.phone_gone(PHONE);
    for _ in 0..50 {
        if world_muted(&r) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert!(world_muted(&r));
}

#[tokio::test]
async fn the_desk_sign_follows_a_key_or_a_focus_block_and_is_saved() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.profiles[0].pages[0].keys.push(key(
        "Meeting",
        Action::new("sign.set", &[("sign", "In a meeting")]),
    ));
    r.hub.change_settings(settings.clone());
    r.drain();
    // No desk sign phone yet: the key says so
    let (ack, _) = r.press("Meeting").await;
    assert_eq!(ack["ok"], false);
    settings
        .phone_jobs
        .insert("other".into(), PhoneJob::Sign("Free".into()));
    r.hub.change_settings(settings);
    r.drain();
    let (ack, sent) = r.press("Meeting").await;
    assert_eq!(ack["ok"], true, "{ack}");
    let saved = sent.iter().any(|m| {
        matches!(m, Outgoing::Settings(s) if s.phone_jobs["other"] == PhoneJob::Sign("In a meeting".into()))
    });
    assert!(saved, "the new sign is saved");
    assert!(sent.iter().any(|m| matches!(m,
        Outgoing::To(phone, v) if phone == "other" && v["sign"] == "In a meeting")));
    // A phone's focus timer: only the four signs
    let (ack, _) = r.ask(json!({"type": "desk_sign", "sign": "Focus"})).await;
    assert_eq!(ack["ok"], true);
    assert_eq!(
        r.hub.settings().phone_jobs["other"],
        PhoneJob::Sign("Focus".into())
    );
    let (ack, _) = r
        .ask(json!({"type": "desk_sign", "sign": "<b>hi</b>"}))
        .await;
    assert_eq!(ack["ok"], false);
}

#[tokio::test]
async fn in_a_call_mic_guard_names_it_and_the_phone_hears_your_voice_level() {
    let runner = Arc::new(Runner::new(None, Arc::new(FakeLaptop::new())));
    let mut settings = settings();
    settings.mic_guard.on = true;
    let (hub, mut out) = Hub::new(settings, runner);
    assert_eq!(
        deck_core::hub::call_app(&["chrome.exe".into(), "Zoom.exe".into()]),
        Some("Zoom".into())
    );
    assert_eq!(deck_core::hub::call_app(&["chrome.exe".into()]), None);
    // No alert: no voice level goes out
    hub.voice_tick();
    assert!(messages(&mut out).is_empty());
    hub.set_call(Some("Teams".into()));
    let mut now = 0.0;
    for _ in 0..30 {
        hub.windows_mic(now, Some((0.5, true)));
        now += 0.1;
    }
    let sent = messages(&mut out);
    let alert = sent.iter().find(|m| m["type"] == "alert").unwrap();
    assert_eq!(alert["text"], deck_core::hub::TALKING_IN_CALL);
    assert_eq!(alert["app"], "Teams");
    hub.voice_tick();
    let voice = messages(&mut out);
    assert_eq!(voice[0]["type"], "voice");
    assert!(voice[0]["db"].as_f64().unwrap() > -10.0);
}

#[test]
fn panic_asked_first_does_only_the_part_picked_and_never_a_new_step() {
    use deck_core::hub::panic_only;
    let steps = vec![
        Action::new("hide", &[("scene", "Gameplay"), ("source", "Camera")]),
        Action::new("mute", &[("source", "Mic/Aux")]),
        Action::new("scene", &[("scene", "BRB")]),
        Action::new("mute", &[("source", "Desktop Audio")]),
    ];
    let ids = |only, mic| {
        panic_only(&steps, only, mic).map(|s| {
            s.iter()
                .map(|a| {
                    a.field("source")
                        .or(a.field("scene"))
                        .unwrap_or("")
                        .to_string()
                })
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(ids(None, None).unwrap().len(), 4);
    assert_eq!(ids(Some("mic"), Some("Mic/Aux")).unwrap(), ["Mic/Aux"]);
    assert_eq!(ids(Some("camera"), None).unwrap(), ["Camera"]);
    assert_eq!(ids(Some("scene"), None).unwrap(), ["BRB"]);
    assert_eq!(
        ids(Some("sound"), None).unwrap(),
        ["Mic/Aux", "Desktop Audio"]
    );
    assert!(
        ids(Some("mic"), None).is_err(),
        "no mic known: nothing guessed"
    );
    assert!(ids(Some("delete"), None).is_err());
    assert_eq!(
        deck_core::hub::quick_action("end_stream"),
        Some("stream.stop")
    );
    assert_eq!(deck_core::hub::quick_action("mark"), Some("chapter.add"));
}

#[tokio::test]
async fn phones_take_the_pcs_accent_and_contrast_unless_turned_off() {
    let mut r = rig().await;
    let deck = r.hub.deck_message();
    assert_eq!(deck["look"]["accent"], "#F7931E", "Orange to start with");
    assert_eq!(deck["look"]["contrast"], "normal");
    let mut settings = r.hub.settings();
    settings.accent = "custom".into();
    settings.accent_hue = 200;
    settings.contrast = "high".into();
    r.hub.change_settings(settings.clone());
    let sent = r.drain();
    let decks: Vec<&Value> = sent
        .iter()
        .filter_map(|m| match m {
            Outgoing::All(v) if v["type"] == "deck" => Some(v),
            _ => None,
        })
        .collect();
    assert!(!decks.is_empty(), "phones hear the new look at once");
    let look = &decks[0]["look"];
    let accent =
        u32::from_str_radix(look["accent"].as_str().unwrap().trim_start_matches('#'), 16).unwrap();
    assert!(
        deck_core::looks::contrast(0xFFFFFF, accent) >= 4.5,
        "after the guard"
    );
    assert_eq!(look["contrast"], "high");
    assert_eq!(look["keyStyle"], "soft", "phones draw keys the PC's way");
    assert_eq!(
        look["surfaces"]["bg"], "#000000",
        "the default, Midnight, turns the phone black"
    );
    // A dark look takes its surfaces to the phone; Mono takes its outlined keys too
    settings.look = "mono".into();
    r.hub.change_settings(settings.clone());
    let look = &r.hub.deck_message()["look"];
    assert_eq!(look["surfaces"]["text2"], "#E4E4E7");
    assert_eq!(look["keyStyle"], "outline", "Mono's keys are outlines");
    assert_eq!(look["id"], "mono");
    // A light one goes by its id: the phone has its own Daylight and Studio
    settings.look = "studio".into();
    r.hub.change_settings(settings.clone());
    assert!(r.hub.deck_message()["look"].get("surfaces").is_none());
    assert_eq!(r.hub.deck_message()["look"]["id"], "studio");
    settings.look = "daylight".into();
    r.hub.change_settings(settings.clone());
    assert!(r.hub.deck_message()["look"].get("surfaces").is_none());
    // Festive touches (plan 4.34): the PC's switch goes with the look
    assert_eq!(r.hub.deck_message()["look"]["festive"], true);
    settings.festive = false;
    r.hub.change_settings(settings.clone());
    assert_eq!(r.hub.deck_message()["look"]["festive"], false);
    settings.look_on_phones = false;
    r.hub.change_settings(settings);
    assert!(r.hub.deck_message()["look"].is_null());
}

#[tokio::test]
async fn phones_get_each_key_picture_once_and_never_by_path() {
    let folder =
        std::env::temp_dir().join(format!("deck-hub-pictures-{}", deck_core::deck::new_id()));
    let icon = deck_core::pictures::add_pixels(&folder, 2, 2, [9, 9, 9, 255].repeat(4)).unwrap();
    let id = icon.trim_start_matches("picture:").to_string();
    let mut settings = settings();
    settings.profiles[0].pages[0].keys[0].icon = icon.clone();
    let runner = Arc::new(Runner::new(None, Arc::new(FakeLaptop::new())));
    let (hub, mut out) = Hub::new(settings.clone(), runner);
    hub.set_pictures(folder.clone());
    let pictures = |sent: &[Value]| -> Vec<String> {
        sent.iter()
            .filter(|m| m["type"] == "key_picture")
            .map(|m| m["id"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(pictures(&messages(&mut out)), std::slice::from_ref(&id));
    // A phone that connects gets it; a deck change doesn't send it again
    hub.welcome("phone-1");
    let sent = messages(&mut out);
    assert_eq!(pictures(&sent), std::slice::from_ref(&id));
    let png = sent.iter().find(|m| m["type"] == "key_picture").unwrap()["png"].clone();
    assert!(png.as_str().unwrap().len() > 20);
    let still = sent.iter().find(|m| m["type"] == "key_picture").unwrap();
    assert!(still["frames"].is_null(), "a still picture doesn't move");
    hub.change_settings(settings.clone());
    assert!(pictures(&messages(&mut out)).is_empty());
    // A GIF goes with how it plays (plan 9.16)
    let mut gif = Vec::new();
    {
        let mut encoder = image::codecs::gif::GifEncoder::new(&mut gif);
        for shade in [10u8, 200] {
            let frame = image::RgbaImage::from_pixel(8, 8, image::Rgba([shade, shade, shade, 255]));
            let delay = image::Delay::from_numer_denom_ms(250, 1);
            encoder
                .encode_frame(image::Frame::from_parts(frame, 0, 0, delay))
                .unwrap();
        }
    }
    let moving = deck_core::pictures::add_gif(&folder, &gif).unwrap();
    settings.profiles[0].pages[0].keys[2].icon = moving.clone();
    hub.change_settings(settings.clone());
    let sent = messages(&mut out);
    let message = sent.iter().find(|m| m["type"] == "key_picture").unwrap();
    assert_eq!(message["id"], moving.trim_start_matches("picture:"));
    assert_eq!(
        (message["frames"].as_u64(), message["ms"].as_u64()),
        (Some(2), Some(250))
    );
    // A key naming something that isn't a picture id sends nothing
    settings.profiles[0].pages[0].keys[1].icon = "picture:../../secret".into();
    hub.change_settings(settings);
    assert!(pictures(&messages(&mut out)).is_empty());
    std::fs::remove_dir_all(folder).unwrap();
}

#[tokio::test]
async fn the_show_plan_runs_on_the_pc_and_its_key_says_the_part() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.profiles[0].pages[0]
        .keys
        .push(key("Next part", Action::new("plan.next", &[])));
    r.hub.change_settings(settings);
    r.drain();
    let next = r.key_id("Next part");
    // No plan yet: the key says so, and a press says how to make one
    assert_eq!(
        r.hub.state_message()["keyWords"][&next]["text"],
        "No plan yet"
    );
    let (ack, _) = r.press("Next part").await;
    assert_eq!(ack["ok"], false);
    // A phone sends its plan: kept in the deck, and the deck carries it
    let parts = json!([
        {"name": "Intro", "minutes": 5, "scene": "Starting soon"},
        {"name": "Games", "minutes": 60, "scene": "Gameplay"}
    ]);
    let (ack, _) = r.ask(json!({"type": "plan", "parts": parts})).await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert_eq!(r.hub.settings().plan.len(), 2);
    assert_eq!(r.hub.deck_message()["plan"][1]["name"], "Games");
    assert_eq!(
        r.hub.state_message()["keyWords"][&next]["text"],
        "Start: Intro"
    );
    // The key starts the plan with the first part's scene on air
    let (ack, _) = r.press("Next part").await;
    assert_eq!(ack["toast"], "Now: Intro", "{ack}");
    assert_eq!(r.fake.world().current_scene, "Starting soon");
    let state = r.hub.state_message();
    assert_eq!(state["planRun"]["index"], 0);
    assert_eq!(state["keyWords"][&next]["text"], "5:00 · Intro");
    assert_eq!(state["keyWords"][&next]["tone"], "on");
    // Next from a phone, then past the last part: the plan is done
    let (ack, _) = r.ask(json!({"type": "plan_next"})).await;
    assert_eq!(ack["toast"], "Now: Games");
    assert_eq!(r.fake.world().current_scene, "Gameplay");
    let (ack, _) = r.ask(json!({"type": "plan_next"})).await;
    assert_eq!(ack["toast"], "The show plan is done");
    assert!(r.hub.state_message().get("planRun").is_none());
    // Start again, then stop
    r.ask(json!({"type": "plan_start"})).await;
    assert_eq!(r.hub.state_message()["planRun"]["index"], 0);
    r.ask(json!({"type": "plan_stop"})).await;
    assert!(r.hub.state_message().get("planRun").is_none());
}

#[tokio::test]
async fn a_break_key_puts_brb_on_air_counts_down_and_comes_back() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.profiles[0].pages[0].keys.push(key(
        "Break",
        Action::new("break.timer", &[("minutes", "5")]),
    ));
    r.hub.change_settings(settings);
    r.drain();
    let brb = r.key_id("Break");
    r.press("Gameplay").await;
    assert_eq!(r.fake.world().current_scene, "Gameplay");
    r.settle().await;
    // The break scene, found by its name, goes on air; the key counts down
    let (ack, _) = r.press("Break").await;
    assert_eq!(ack["toast"], "Break: 5 min", "{ack}");
    assert_eq!(r.fake.world().current_scene, "BRB");
    let state = r.hub.state_message();
    assert_eq!(state["breakFrom"], "Gameplay");
    assert_eq!(state["keyWords"][&brb]["text"], "Break 5:00");
    // Pressed again: back to the scene that was on air
    r.settle().await;
    let (ack, _) = r.press("Break").await;
    assert_eq!(ack["toast"], "Back to Gameplay", "{ack}");
    assert_eq!(r.fake.world().current_scene, "Gameplay");
    assert!(r.hub.state_message().get("keyWords").is_none());
    // The phone's Back ends a break too; without one it says so
    let (ack, _) = r.ask(json!({"type": "break"})).await;
    assert_eq!(ack["ok"], false);
}

#[tokio::test]
async fn a_routine_key_tells_the_phone_each_step() {
    use deck_core::routines::{Routine, When};
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.routines = vec![Routine {
        id: "r1".into(),
        name: "Two things".into(),
        on: true,
        when: When::KeyOnly,
        steps: vec![
            Action::new("record.start", &[]),
            Action::new("record.stop", &[]),
        ],
        waits_while_live: false,
    }];
    settings.profiles[0].pages[0].keys.push(key(
        "Both",
        Action::new("routine.run", &[("name", "Two things")]),
    ));
    r.hub.change_settings(settings);
    r.drain();
    let (ack, sent) = r.press("Both").await;
    assert_eq!(ack["ok"], true, "{ack}");
    let steps: Vec<(u64, u64)> = sent
        .iter()
        .filter_map(|m| match m {
            Outgoing::To(_, v) if v["type"] == "progress" => {
                Some((v["step"].as_u64()?, v["of"].as_u64()?))
            }
            _ => None,
        })
        .collect();
    assert_eq!(steps, [(1, 2), (2, 2)]);
}

#[tokio::test]
async fn mark_from_chat_needs_a_stream() {
    let mut r = rig().await;
    let (ack, _) = r.ask(json!({"type": "mark"})).await;
    assert_eq!(ack["ok"], false);
    assert_eq!(ack["toast"], "Not live: a mark needs a stream");
}

// Favourites: a press is counted only after the phone has its answer

#[tokio::test]
async fn a_press_is_counted_after_its_answer_and_scenes_never() {
    let mut r = rig().await;
    let (ack, sent) = r.press("Mic").await;
    assert_eq!(ack["ok"], true, "{ack}");
    let answered = sent
        .iter()
        .position(|m| matches!(m, Outgoing::To(_, v) if v["type"] == "ack"))
        .unwrap();
    let counted = sent
        .iter()
        .position(|m| matches!(m, Outgoing::Pressed(..)))
        .expect("the press is counted");
    assert!(answered < counted, "the answer goes first");
    let (_, sent) = r.press("Gameplay").await;
    assert!(
        !sent.iter().any(|m| matches!(m, Outgoing::Pressed(..))),
        "scene keys never count"
    );
    let message =
        json!({"type": "press", "deck": r.deck_id(), "key": r.key_id("Mic"), "try": true});
    let (_, sent) = r.ask(message).await;
    assert!(
        !sent.iter().any(|m| matches!(m, Outgoing::Pressed(..))),
        "Try this key never counts"
    );
}

/// Beta.10's hand test: Save a clip, Go live, End stream and Mark were pictures alone.
#[tokio::test]
async fn every_key_goes_to_the_phone_with_its_name_shown() {
    use deck_core::actions::action_type;
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.profiles[0].pages[0].keys = [
        "replay.save",
        "stream.start",
        "stream.stop",
        "chapter.add",
        "record.toggle",
    ]
    .iter()
    .map(|id| key(action_type(id).unwrap().label, Action::new(id, &[])))
    .collect();
    r.hub.change_settings(settings);
    r.drain();
    let deck = r.hub.deck_message();
    for key in deck["pages"][0]["keys"].as_array().unwrap() {
        assert_ne!(key["iconOnly"], true, "{key}");
        assert!(!key["label"].as_str().unwrap().is_empty());
    }
}

#[tokio::test]
async fn an_app_key_with_its_programs_icon_shows_the_logo_alone() {
    // Plan 7.2: the app's own logo is the key; the name stays for screen readers
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    let app = |icon: &str| {
        let mut k = key(
            "Spotify",
            Action::new("app", &[("path", "C:\\Spotify.exe")]),
        );
        k.icon = icon.into();
        k
    };
    settings.profiles[0].pages[0].keys = vec![app("picture:0123456789abcdef"), app("")];
    r.hub.change_settings(settings);
    r.drain();
    let deck = r.hub.deck_message();
    let keys = deck["pages"][0]["keys"].as_array().unwrap();
    assert_eq!(
        keys[0]["iconOnly"], true,
        "the program's own icon shows alone"
    );
    assert_eq!(
        keys[0]["label"], "Spotify",
        "the name still goes to the phone"
    );
    assert_ne!(
        keys[1]["iconOnly"], true,
        "the plain app icon keeps its name"
    );
}

#[tokio::test]
async fn counter_stopwatch_and_countdown_keys_count_on_the_key() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    let keys = &mut settings.profiles[0].pages[0].keys;
    keys.push(key("Deaths", Action::new("counter", &[])));
    keys.push(key("Run", Action::new("stopwatch", &[])));
    keys.push(key("Tea", Action::new("countdown", &[("minutes", "3")])));
    r.hub.change_settings(settings);
    r.drain();
    let (deaths, run, tea) = (r.key_id("Deaths"), r.key_id("Run"), r.key_id("Tea"));
    let words = |r: &Rig, id: &str| {
        let state = r.hub.state_message();
        (
            state["keyWords"][id]["text"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            state["keyWords"][id]["tone"]
                .as_str()
                .unwrap_or("")
                .to_string(),
        )
    };
    assert_eq!(words(&r, &deaths).0, "0");
    assert_eq!(words(&r, &tea), ("3:00".into(), "neutral".into()));
    // A counter adds one a tap; a long press sets it back to 0
    r.press("Deaths").await;
    let (ack, _) = r.press("Deaths").await;
    assert_eq!(ack["toast"], "Count: 2", "{ack}");
    assert_eq!(words(&r, &deaths).0, "2");
    let (ack, _) = r.press_slot("Deaths", "long_press").await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert_eq!(words(&r, &deaths).0, "0");
    // Phones learn that a long press resets
    let deck = r.hub.deck_message().to_string();
    assert!(deck.contains("\"Reset\""));
    // A stopwatch runs, then pauses
    r.press("Run").await;
    assert_eq!(words(&r, &run), ("0:00".into(), "on".into()));
    r.press("Run").await;
    assert_eq!(words(&r, &run).1, "neutral");
    // A countdown runs from its minutes, and a second tap stops it
    r.press("Tea").await;
    assert_eq!(words(&r, &tea), ("3:00".into(), "on".into()));
    r.press("Tea").await;
    assert_eq!(words(&r, &tea), ("3:00".into(), "neutral".into()));
}

#[tokio::test]
async fn a_deleted_stopwatch_stops_counting() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.profiles[0].pages[0]
        .keys
        .push(key("Run", Action::new("stopwatch", &[])));
    r.hub.change_settings(settings.clone());
    r.drain();
    r.press("Run").await;
    let run = r.key_id("Run");
    assert_eq!(r.hub.state_message()["keyWords"][&run]["tone"], "on");
    settings.profiles[0].pages[0].keys.pop();
    r.hub.change_settings(settings);
    assert!(r.hub.state_message()["keyWords"].get(&run).is_none());
}

#[tokio::test]
async fn the_persons_own_picture_goes_to_phones_like_a_key_picture() {
    let folder =
        std::env::temp_dir().join(format!("deck-hub-me-picture-{}", deck_core::deck::new_id()));
    let icon = deck_core::pictures::add_pixels(&folder, 2, 2, [200, 9, 9, 255].repeat(4)).unwrap();
    let id = icon.trim_start_matches("picture:").to_string();
    let mut settings = settings();
    settings.me_name = "Riya".into();
    settings.me_picture = icon.clone();
    let runner = Arc::new(Runner::new(None, Arc::new(FakeLaptop::new())));
    let (hub, mut out) = Hub::new(settings, runner);
    hub.set_pictures(folder.clone());
    let sent = messages(&mut out);
    assert!(sent
        .iter()
        .any(|m| m["type"] == "key_picture" && m["id"] == id.as_str()));
    let me = &hub.deck_message()["me"];
    assert_eq!(me["name"], "Riya");
    assert_eq!(me["picture"], icon.as_str());
    std::fs::remove_dir_all(folder).unwrap();
}

#[tokio::test]
async fn a_module_switched_off_marks_its_keys_hides_its_tabs_and_refuses_the_tap() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.modules_off = vec!["streaming".into(), "sounds".into()];
    r.hub.change_settings(settings);
    let deck = r.hub.deck_message();
    assert_eq!(deck["modulesOff"], json!(["streaming", "sounds"]));
    let keys = deck["pages"][0]["keys"].as_array().unwrap();
    let gameplay = keys.iter().find(|k| k["label"] == "Gameplay").unwrap();
    assert_eq!(gameplay["moduleOff"], "Streaming");
    let hello = keys.iter().find(|k| k["label"] == "Hello").unwrap();
    assert!(hello.get("moduleOff").is_none(), "Everyday is still on");
    assert!(deck["tabs"]["hide"]
        .as_array()
        .unwrap()
        .contains(&json!("sounds")));
    let (ack, _) = r.press("Gameplay").await;
    assert_eq!(
        ack["toast"],
        "Streaming is off: turn it on in Settings › Modules on your PC."
    );
    assert_eq!(r.fake.world().current_scene, "Starting soon");
}

#[tokio::test]
async fn a_page_switched_off_stops_what_it_runs_and_its_keys_say_so() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.plan = deck_core::plan::read(Some(
        &json!([{"name": "Intro", "minutes": 5}, {"name": "Main", "minutes": 60}]),
    ));
    settings.chat_overlay = "always".into();
    settings.profiles[0].pages[0]
        .keys
        .push(key("Next part", Action::new("plan.next", &[])));
    r.hub.change_settings(settings.clone());
    assert_eq!(r.hub.deck_message()["chatOnPc"], true);
    assert_eq!(r.hub.plan_next().await.text, "Now: Intro");
    assert!(r.hub.state_message().get("planRun").is_some());

    settings.hidden_modules = vec!["plan".into(), "overlay".into()];
    r.hub.change_settings(settings.clone());
    assert!(
        r.hub.state_message().get("planRun").is_none(),
        "the part timer stops"
    );
    let deck = r.hub.deck_message();
    assert_eq!(deck["chatOnPc"], false, "the overlay closes");
    let keys = deck["pages"][0]["keys"].as_array().unwrap();
    let next = keys.iter().find(|k| k["label"] == "Next part").unwrap();
    assert_eq!(next["moduleOff"], "Show plan");
    assert_eq!(
        next["offSays"], "Show plan is off",
        "the phone says what is off"
    );
    assert_eq!(deck["switchesOff"], json!(["plan", "overlay"]));
    let (ack, _) = r.press("Next part").await;
    assert_eq!(
        ack["toast"],
        "Show plan is off: turn it on in Settings › Modules on your PC."
    );
    assert_eq!(
        r.hub.plan_next().await.text,
        "Show plan is off: turn it on in Settings › Modules"
    );

    // Chat off: no channels go to the phone, so it stops reading chat; Chat on your screen,
    // inside it, is off too
    settings.chat_twitch = "somechannel".into();
    settings.hidden_modules = vec!["chat".into()];
    r.hub.change_settings(settings.clone());
    let deck = r.hub.deck_message();
    assert_eq!(deck["chat"], json!({}));
    assert_eq!(deck["switchesOff"], json!(["chat", "overlay", "giveaway"]));
    assert!(deck["tabs"]["hide"]
        .as_array()
        .unwrap()
        .contains(&json!("chat")));

    // Streaming off says so once, as a module, not each of its switches
    settings.hidden_modules.clear();
    settings.modules_off = vec!["streaming".into()];
    r.hub.change_settings(settings.clone());
    let deck = r.hub.deck_message();
    assert_eq!(deck["switchesOff"], json!([]));
    assert_eq!(deck["modulesOff"], json!(["streaming"]));
    settings.modules_off.clear();
    r.hub.change_settings(settings.clone());
    assert_eq!(r.hub.deck_message()["chat"]["twitch"], "somechannel");

    // Chapters off: a new stream keeps no record, and nothing kept is touched
    settings.hidden_modules = vec!["chapters".into()];
    r.hub.change_settings(settings);
    r.drain();
    r.obs.call("StartStream", Value::Null).await.unwrap();
    r.settle().await;
    assert!(recaps(&r.drain()).is_empty(), "no record for this stream");
}

#[tokio::test]
async fn a_now_playing_key_shows_the_song_and_plays_or_pauses() {
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Arc::new(Runner::new(None, laptop.clone()));
    let mut with_key = settings();
    assert!(!{
        let (hub, _) = Hub::new(with_key.clone(), runner.clone());
        hub.wants_song()
    });
    with_key.profiles[0].pages[0]
        .keys
        .push(key("Song", Action::new("media.now", &[])));
    let (hub, mut out) = Hub::new(with_key, runner);
    assert!(hub.wants_song(), "the PC reads the song only for this key");
    let deck = hub.deck_message();
    let id = deck["pages"][0]["keys"]
        .as_array()
        .unwrap()
        .iter()
        .find(|k| k["label"] == "Song")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        hub.state_message()["keyWords"][&id]["text"],
        "Nothing playing"
    );
    hub.set_song(Some(("Lofi beats".into(), "Riya".into())));
    let said = &hub.state_message()["keyWords"][&id];
    assert_eq!(said["text"], "Lofi beats · Riya");
    assert_eq!(said["tone"], "on");
    // A change is sent to everyone; the same song again sends nothing
    assert!(messages(&mut out).iter().any(|m| m["type"] == "state"));
    hub.set_song(Some(("Lofi beats".into(), "Riya".into())));
    assert!(!messages(&mut out).iter().any(|m| m["type"] == "state"));
    // A press plays or pauses
    let deck_id = deck["id"].as_str().unwrap_or_default().to_string();
    hub.handle(
        PHONE,
        &json!({"type": "press", "deck": deck_id, "key": id, "id": 1}),
    )
    .await;
    let ack = messages(&mut out)
        .into_iter()
        .find(|m| m["type"] == "ack")
        .unwrap();
    assert_eq!(ack["ok"], true, "{ack}");
    assert!(laptop
        .calls()
        .contains(&("media".into(), "play_pause".into())));
}

#[tokio::test]
async fn a_slider_key_shows_and_sets_only_its_own_sounds_volume() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.profiles[0].pages[0].keys.push(key(
        "Music",
        Action::new("volume.slider", &[("source", "Desktop Audio")]),
    ));
    r.hub.change_settings(settings);
    r.settle().await;
    r.drain();
    let music = r.key_id("Music");
    assert_eq!(r.hub.state_message()["keyWords"][&music]["text"], "100%");
    // The phone's slider sets that sound; OBS's own event moves the key
    let (ack, _) = r
        .ask(json!({"type": "level", "key": music, "volume": 40}))
        .await;
    assert_eq!(ack["ok"], true, "{ack}");
    let said = &r.hub.state_message()["keyWords"][&music];
    assert_eq!(said["level"], 40, "{said}");
    assert_eq!(said["text"], "40%");
    // Another key's id names no sound: a phone can never pick one
    let other = r.key_id("Gameplay");
    let (ack, _) = r
        .ask(json!({"type": "level", "key": other, "volume": 10}))
        .await;
    assert_eq!(ack["ok"], false);
    // A press mutes or unmutes it
    let (ack, _) = r.press("Music").await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert!(r.fake.world().muted["Desktop Audio"]);
    let said = &r.hub.state_message()["keyWords"][&music];
    assert_eq!(said["text"], "Muted", "{said}");
    assert_eq!(said["muted"], true);
    // A sound OBS hasn't got: a dash, and no level to drag (final design)
    let mut settings = r.hub.settings();
    settings.profiles[0].pages[0].keys.push(key(
        "Gone",
        Action::new("volume.slider", &[("source", "Old Mic")]),
    ));
    r.hub.change_settings(settings);
    let gone = r.key_id("Gone");
    let said = &r.hub.state_message()["keyWords"][&gone];
    assert_eq!(said["text"], "—", "{said}");
    assert!(said["level"].is_null());
}

#[tokio::test]
async fn set_words_keys_put_your_own_words_on_keys_with_that_name() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    let keys = &mut settings.profiles[0].pages[0].keys;
    keys.push(key(
        "Guest",
        Action::new("words.show", &[("name", "Guest")]),
    ));
    keys.push(key(
        "Riya on",
        Action::new("words.set", &[("name", "guest"), ("text", " Guest: Riya ")]),
    ));
    keys.push(key(
        "Nobody",
        Action::new("words.set", &[("name", "Guest")]),
    ));
    r.hub.change_settings(settings);
    r.drain();
    let guest = r.key_id("Guest");
    let said = |r: &Rig| r.hub.state_message()["keyWords"][&guest].clone();
    assert_eq!(said(&r)["text"], "Not set yet");
    // A Set words key fills every key of that name (any case), and says so
    let (ack, sent) = r.press("Riya on").await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert_eq!(said(&r)["text"], "Guest: Riya");
    assert_eq!(said(&r)["tone"], "on");
    assert!(!broadcasts(&sent, "state").is_empty(), "everyone hears it");
    // The same words again send nothing new; empty words clear them
    let (_, sent) = r.press("Riya on").await;
    assert!(broadcasts(&sent, "state").is_empty());
    r.press("Nobody").await;
    assert_eq!(said(&r)["text"], "Not set yet");
}

#[tokio::test]
async fn a_value_key_counts_on_its_words_key_and_a_later_step_checks_it() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    let keys = &mut settings.profiles[0].pages[0].keys;
    keys.push(key(
        "Round",
        Action::new("words.show", &[("name", "Round")]),
    ));
    keys.push(key(
        "Next round",
        Action::new("value.add", &[("name", "round")]),
    ));
    let mut last = key("Last round", Action::new("words.set", &[("name", "Note")]));
    last.body = Body::Steps(vec![
        Action::new(
            "value.if",
            &[("name", "Round"), ("compare", "is more than"), ("to", "2")],
        ),
        Action::new("words.set", &[("name", "Round"), ("text", "Final")]),
    ]);
    keys.push(last);
    r.hub.change_settings(settings);
    r.drain();
    let round = r.key_id("Round");
    let said = |r: &Rig| r.hub.state_message()["keyWords"][&round]["text"].clone();
    // Round 1, 2: the check stops the other key and changes nothing
    let (ack, sent) = r.press("Next round").await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert_eq!(said(&r), "1");
    assert!(
        !broadcasts(&sent, "state").is_empty(),
        "every phone hears it"
    );
    r.press("Next round").await;
    let (ack, sent) = r.press("Last round").await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert_eq!(
        ack["toast"],
        "Last round: stopped at step 1, Round is 2, not more than 2"
    );
    assert!(broadcasts(&sent, "state").is_empty(), "nothing changed");
    assert_eq!(said(&r), "2");
    // Round 3: now it goes on
    r.press("Next round").await;
    r.press("Last round").await;
    assert_eq!(said(&r), "Final");
}

#[tokio::test]
async fn the_hub_sends_linked_pins_as_whole_keys_and_a_pages_own_bar() {
    use deck_core::deck::Pin;
    let r = rig().await;
    let mut settings = r.hub.settings();
    let profile = &mut settings.profiles[settings.active];
    let first = profile.pages[0].keys[0].clone();
    profile.bar = vec![Pin::Link(first.id.clone()), Pin::Link("gone".into())];
    r.hub.change_settings(settings.clone());
    let deck = r.hub.deck_message();
    let bar = deck["bar"].as_array().unwrap();
    assert_eq!(bar.len(), 1, "a link to a key that's gone stays off");
    assert_eq!(bar[0]["id"], json!(first.id));
    assert_eq!(bar[0]["label"], json!(first.label));
    assert!(deck["pages"][0].get("bar").is_none());

    // Its own on each page: a page with pins of its own carries them
    let profile = &mut settings.profiles[settings.active];
    profile.bar_per_page = true;
    profile.pages[0].bar = Some(Vec::new());
    r.hub.change_settings(settings);
    let deck = r.hub.deck_message();
    assert_eq!(deck["pages"][0]["bar"], json!([]));
    assert_eq!(deck["bar"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn the_last_stream_ending_ends_the_recap() {
    use std::sync::atomic::{AtomicU64, Ordering};
    let fake = FakeObs::with(deck_obs::FakeOptions {
        vertical: vec!["Vertical main".into()],
        ..deck_obs::FakeOptions::default()
    })
    .await
    .unwrap();
    let wall = Arc::new(AtomicU64::new(1_800_000_000));
    let mut r = rig_on(fake, wall.clone()).await;
    // The vertical stream first: the recap starts with it
    r.fake.vertical_event("streaming_started", Value::Null);
    r.settle().await;
    let started = recaps(&r.drain());
    assert_eq!(started.last().unwrap().started, 1_800_000_000);
    // OBS's own stream a minute later, then the vertical one stops: the same show goes on
    wall.store(1_800_000_060, Ordering::SeqCst);
    r.obs.call("StartStream", Value::Null).await.unwrap();
    r.settle().await;
    r.fake.vertical_event("streaming_stopped", Value::Null);
    r.settle().await;
    let sent = recaps(&r.drain());
    assert!(
        sent.iter()
            .all(|recap| recap.started == 1_800_000_000 && recap.ended.is_none()),
        "one recap, still running: {sent:?}"
    );
    assert!(r.hub.streaming());
    // The last stream ends: so does the recap
    r.obs.call("StopStream", Value::Null).await.unwrap();
    r.settle().await;
    let ended = recaps(&r.drain());
    let last = ended.last().expect("the recap ends");
    assert_eq!(last.started, 1_800_000_000);
    assert!(last.ended.is_some());
}

/// The vertical stream alone (owner, 17 Dec): its scenes make the show's chapters, OBS's
/// own program scene doesn't (that stream isn't live), and the phone gets a time on air.
#[tokio::test]
async fn a_vertical_stream_alone_has_its_own_chapters_and_time_on_air() {
    use std::sync::atomic::AtomicU64;
    let fake = FakeObs::with(deck_obs::FakeOptions {
        vertical: vec!["V: Talk".into(), "V: Game".into()],
        ..deck_obs::FakeOptions::default()
    })
    .await
    .unwrap();
    let wall = Arc::new(AtomicU64::new(1_800_000_000));
    let mut r = rig_on(fake, wall).await;
    r.fake.vertical_event("streaming_started", Value::Null);
    r.settle().await;
    r.fake.vertical_event(
        "switch_scene",
        json!({"old_scene": "V: Talk", "new_scene": "V: Game"}),
    );
    r.obs
        .call(
            "SetCurrentProgramScene",
            json!({"sceneName": "Just Chatting"}),
        )
        .await
        .unwrap();
    r.settle().await;
    let last = recaps(&r.drain()).pop().expect("the show started");
    assert!(
        last.scenes.is_empty(),
        "OBS's own stream isn't live: {last:?}"
    );
    assert!(!last.had_main());
    assert!(last.had_vertical());
    assert_eq!(last.vertical.last().unwrap().name, "V: Game");

    let (ack, _) = r.ask(json!({"type": "numbers"})).await;
    assert!(ack["numbers"]["liveFor"].is_u64(), "{ack}");
    assert_eq!(ack["numbers"]["vertical"], true);
    assert!(ack["numbers"].get("kbps").is_none());

    // Its Backtrack clip counts in the show's clips
    r.fake.vertical_event("backtrack_saved", Value::Null);
    r.settle().await;
    let last = recaps(&r.drain()).pop().unwrap();
    assert_eq!(last.clips[0].name, "Vertical clip 1");

    r.fake.vertical_event("streaming_stopped", Value::Null);
    r.settle().await;
    let ended = recaps(&r.drain()).pop().unwrap();
    assert!(ended.ended.is_some());
    assert!(ended.vertical_ended.is_some());
}

/// OBS going away mid-show and coming back still live keeps the same show, its scenes
/// and marks (the vertical plugin gives a new start time after a reconnect).
#[tokio::test]
async fn obs_reconnecting_mid_stream_keeps_the_same_show() {
    use std::sync::atomic::AtomicU64;
    let fake = FakeObs::with(deck_obs::FakeOptions {
        vertical: vec!["V: Talk".into(), "V: Game".into()],
        ..deck_obs::FakeOptions::default()
    })
    .await
    .unwrap();
    let wall = Arc::new(AtomicU64::new(1_800_000_000));
    let mut r = rig_on(fake, wall.clone()).await;
    r.fake.world().vertical_streaming = true;
    r.fake.vertical_event("streaming_started", Value::Null);
    r.settle().await;
    let first = recaps(&r.drain()).pop().unwrap();
    r.hub.detach("OBS closed");
    assert!(recaps(&r.drain()).is_empty(), "OBS closing ends nothing");
    // Back, a minute later by the plugin's clock, the vertical stream still live
    wall.store(1_800_000_060, std::sync::atomic::Ordering::SeqCst);
    let live = Live::start(
        &r.obs,
        settings().mic_guard.clone(),
        Arc::new(|| 0.0),
        Arc::new(move || wall.load(std::sync::atomic::Ordering::SeqCst) as f64),
    )
    .await
    .unwrap();
    r.hub.attach(live);
    let sent = recaps(&r.drain());
    assert!(
        sent.iter()
            .all(|recap| recap.started == first.started && recap.ended.is_none()),
        "the same show goes on: {sent:?}"
    );
}

/// The app quit while live and started again: the show it kept goes on if OBS is still
/// live with it; otherwise it ends at its last moment, not "live now" for ever.
#[tokio::test]
async fn a_show_kept_open_when_the_app_quit_goes_on_or_ends() {
    let r = rig().await;
    let mut r = r;
    r.fake.set_output("stream", true);
    r.fake.world().stream_started = Some(tokio::time::Instant::now() - Duration::from_secs(600));
    r.settle().await;
    let open = recaps(&r.drain()).pop().expect("live");
    let mut kept = open.clone();
    kept.mark(open.started + 30, "Mark key");

    // A fresh hub (the app started again) told about the kept show
    let mut again = rig().await;
    again.fake.set_output("stream", true);
    again.hub.resume_recap(kept.clone());
    again.fake.world().stream_started =
        Some(tokio::time::Instant::now() - Duration::from_secs(600));
    again.settle().await;
    again
        .obs
        .call(
            "SetCurrentProgramScene",
            json!({"sceneName": "Just Chatting"}),
        )
        .await
        .unwrap();
    again.settle().await;
    let sent = recaps(&again.drain());
    let last = sent.last().expect("the show is followed");
    assert_eq!(last.scenes.last().unwrap().name, "Just Chatting");
    assert_eq!(last.started, kept.started);
    assert_eq!(last.marks.len(), 1, "its mark wasn't lost: {sent:?}");

    // OBS isn't live with it any more: it ends at its last moment
    // (a stream that went live a day later)
    let mut later = rig_on(
        FakeObs::start().await.unwrap(),
        Arc::new(std::sync::atomic::AtomicU64::new(1_800_086_400)),
    )
    .await;
    later.hub.resume_recap(kept.clone());
    later.fake.set_output("stream", true);
    later.fake.world().stream_started = Some(tokio::time::Instant::now());
    later.settle().await;
    let sent = recaps(&later.drain());
    let closed = sent
        .iter()
        .find(|recap| recap.started == kept.started)
        .unwrap_or_else(|| panic!("the old show is ended: {sent:?} kept {}", kept.started));
    assert_eq!(closed.ended, Some(kept.last_seen()));
}

#[test]
fn our_own_tones_are_short_wav_files() {
    use deck_core::tones::{wav, Tone};
    for tone in [Tone::Panic, Tone::Press] {
        let file = wav(tone);
        assert_eq!(&file[..4], b"RIFF");
        assert_eq!(&file[8..16], b"WAVEfmt ");
        assert!(file.len() < 20_000, "short: {} bytes", file.len());
    }
    assert!(wav(Tone::Panic).len() > wav(Tone::Press).len());
}

/// PC slider keys (plan 9.13): Windows' own volume and one program's, with OBS closed.
/// The key shows what Windows read back; the phone's slider sets it; a press mutes.
#[tokio::test]
async fn pc_slider_keys_show_and_set_windows_and_a_programs_volume() {
    let laptop = Arc::new(FakeLaptop::new());
    laptop.set_windows_level(Some(60));
    laptop.set_app_level("spotify.exe", 30);
    let runner = Arc::new(Runner::new(None, laptop.clone()));
    let mut settings = settings();
    let keys = &mut settings.profiles[0].pages[0].keys;
    keys.push(key("PC", Action::new("pc.volume.slider", &[])));
    keys.push(key(
        "Music",
        Action::new("app.volume.slider", &[("program", "Spotify.exe")]),
    ));
    keys.push(key(
        "Game",
        Action::new("app.volume.slider", &[("program", "game.exe")]),
    ));
    let (hub, mut out) = Hub::new(settings, runner);
    let id = |label: &str| {
        hub.settings().profiles[0].pages[0]
            .keys
            .iter()
            .find(|k| k.label == label)
            .unwrap()
            .id
            .clone()
    };
    let (pc, music, game) = (id("PC"), id("Music"), id("Game"));
    assert_eq!(
        hub.wants_pc_volumes(),
        vec!["".to_string(), "game.exe".into(), "spotify.exe".into()]
    );
    hub.read_pc_volumes().await;
    let words = |hub: &Hub| hub.state_message()["keyWords"].clone();
    assert_eq!(words(&hub)[&pc]["level"], 60);
    assert_eq!(words(&hub)[&music]["text"], "30%");
    // A program playing nothing says so, and has no slider
    assert_eq!(words(&hub)[&game]["text"], "Not playing");
    assert!(words(&hub)[&game]["level"].is_null());
    // The phone's slider sets Windows' volume, with OBS closed
    let ask = |message: Value| {
        let hub = hub.clone();
        async move { hub.handle(PHONE, &message).await }
    };
    ask(json!({"type": "level", "key": pc, "volume": 25, "id": 1})).await;
    ask(json!({"type": "level", "key": music, "mute": true, "id": 2})).await;
    ask(json!({"type": "level", "key": game, "volume": 50, "id": 3})).await;
    let acks: Vec<Value> = messages(&mut out)
        .into_iter()
        .filter(|m| m["type"] == "ack")
        .collect();
    assert_eq!(acks[0]["ok"], true, "{acks:?}");
    assert_eq!(acks[1]["ok"], true, "{acks:?}");
    assert_eq!(acks[2]["ok"], false, "{acks:?}");
    assert_eq!(acks[2]["toast"], "game.exe isn't playing sound");
    assert_eq!(words(&hub)[&pc]["text"], "25%");
    assert_eq!(words(&hub)[&music]["text"], "Muted");
    // Asking to mute what is muted changes nothing
    ask(json!({"type": "level", "key": music, "mute": true, "id": 4})).await;
    assert_eq!(words(&hub)[&music]["muted"], true);
    assert!(laptop
        .calls()
        .contains(&("windows_volume".into(), "set:25".into())));
    // A press of the PC's own key mutes Windows
    let deck = hub.deck_message()["id"].as_str().unwrap().to_string();
    ask(json!({"type": "press", "deck": deck, "key": pc, "id": 5})).await;
    let ack = messages(&mut out)
        .into_iter()
        .find(|m| m["type"] == "ack")
        .unwrap();
    assert_eq!(ack["ok"], true, "{ack}");
    assert!(laptop
        .calls()
        .contains(&("windows_volume".into(), "mute".into())));
}

// The stream's health (owner's pick, 16 Dec)

#[tokio::test]
async fn the_stream_s_health_warns_every_phone_a_new_one_too_and_clears_off_air() {
    use deck_core::health::{Sample, DROPPED};
    let mut r = rig().await;
    let (mut bytes, mut total, mut skipped) = (0u64, 0u64, 0u64);
    for look in 0..15 {
        bytes += 1_500_000;
        total += 60;
        if look >= 10 {
            skipped += 5; // 5 of every 60 frames
        }
        r.hub.stream_status(Sample {
            at: look as f64 * 2.0,
            bytes,
            skipped,
            total,
            reconnecting: false,
        });
    }
    let sent = r.drain();
    let alerts = broadcasts(&sent, "alert");
    assert_eq!(alerts.len(), 1, "one warning, once: {alerts:?}");
    assert_eq!(alerts[0]["kind"], DROPPED);
    assert!(alerts[0]["text"]
        .as_str()
        .unwrap()
        .starts_with("Dropping frames"));
    // A phone that signs in now hears it too
    r.hub.welcome("phone-2");
    let welcome = r.drain();
    assert!(welcome.iter().any(|m| matches!(m,
        Outgoing::To(phone, v) if phone == "phone-2" && v["type"] == "alert" && v["kind"] == DROPPED)));
    // Off air: it goes
    r.hub.stream_ended();
    let cleared = broadcasts(&r.drain(), "alert_clear");
    assert_eq!(cleared.len(), 1);
    assert_eq!(cleared[0]["kind"], DROPPED);
    r.hub.stream_ended();
    assert!(broadcasts(&r.drain(), "alert_clear").is_empty());
}

#[tokio::test]
async fn a_loud_mic_warns_every_phone_goes_in_the_recap_and_leaves_with_obs() {
    let mut r = rig().await;
    // The rig's clock stands still, so this hub gets one the test moves
    let clock = Arc::new(std::sync::Mutex::new(1000.0));
    let moved = clock.clone();
    let live = Live::start(
        &r.obs,
        r.hub.settings().mic_guard.clone(),
        Arc::new(move || *moved.lock().unwrap()),
        Arc::new(|| 1_800_000_000.0),
    )
    .await
    .unwrap();
    r.hub.attach(live);
    r.fake.set_output("stream", true);
    r.settle().await;
    r.drain();
    let too_loud = |hub: &Hub| {
        for _ in 0..200 {
            *clock.lock().unwrap() += 0.05;
            hub.obs_event(&deck_obs::Event {
                kind: "InputVolumeMeters".into(),
                intent: 0,
                data: json!({"inputs": [{"inputName": MIC, "inputLevelsMul": [[1.0, 1.0, 1.0]]}]}),
            });
        }
    };
    too_loud(&r.hub);
    let sent = r.drain();
    let raised = broadcasts(&sent, "alert");
    assert_eq!(raised.len(), 1);
    assert_eq!(raised[0]["kind"], "loud_mic");
    assert!(sent.iter().any(|m| matches!(m, Outgoing::Recap(recap)
        if recap.catches.iter().any(|c| c.name == "The mic was too loud"))));
    // OBS closes: the warning doesn't stay on the phones
    r.hub.detach("OBS is closed");
    let cleared = broadcasts(&r.drain(), "alert_clear");
    assert_eq!(cleared.len(), 1);
    assert_eq!(cleared[0]["kind"], "loud_mic");
}

#[tokio::test]
async fn the_mic_test_listens_only_while_it_runs_and_says_how_the_mic_sounded() {
    use deck_core::precheck::mic_test_result;
    // The words, from what OBS's meters said
    assert!(!mic_test_result(&[]).0);
    assert!(!mic_test_result(&[-100.0, -70.0]).0);
    assert_eq!(
        mic_test_result(&[-60.0, -20.0, -100.0]),
        (true, "Your mic works and you sound good.")
    );
    assert!(mic_test_result(&[-50.0]).1.contains("quiet"));
    assert!(mic_test_result(&[-0.5]).1.contains("hit the top"));
    // It listens only while it runs, and the app reads OBS's meters only then
    let mut r = rig().await;
    let meters = |peak: f64| deck_obs::Event {
        kind: "InputVolumeMeters".into(),
        intent: 0,
        data: json!({"inputs": [{"inputName": MIC, "inputLevelsMul": [[peak, peak, peak]]}]}),
    };
    r.hub.obs_event(&meters(0.5));
    r.hub.start_mic_test().unwrap();
    assert!(matches!(r.drain().as_slice(), [Outgoing::Meters(true)]));
    assert_eq!(
        r.hub.start_mic_test().unwrap_err().text,
        "Already testing your mic"
    );
    r.hub.obs_event(&meters(0.000_1)); // -80 dB
    r.hub.obs_event(&meters(0.1)); // -20 dB: speech
    let done = r.hub.finish_mic_test();
    assert!(done.ok);
    assert_eq!(done.text, "Your mic works and you sound good.");
    assert!(matches!(r.drain().as_slice(), [Outgoing::Meters(false)]));
    // Silence fails it
    r.hub.start_mic_test().unwrap();
    r.hub.obs_event(&meters(0.0));
    let done = r.hub.finish_mic_test();
    assert!(!done.ok);
    assert!(done.text.starts_with("I didn't hear anything"));
    // A muted mic, and OBS closed, can't be tested
    r.fake.set_muted(MIC, true);
    r.settle().await;
    assert_eq!(
        r.hub.start_mic_test().unwrap_err().text,
        "Your mic is muted. Unmute it first."
    );
    r.hub.detach("OBS is closed");
    assert_eq!(r.hub.start_mic_test().unwrap_err().text, "OBS is closed");
}

#[tokio::test]
async fn a_giveaway_from_keys_takes_chat_entries_draws_and_ends() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.chat_twitch = "mychannel".into();
    for (label, id) in [
        ("Start", "giveaway.start"),
        ("Draw", "giveaway.draw"),
        ("End", "giveaway.end"),
    ] {
        settings.profiles[0].pages[0]
            .keys
            .push(key(label, Action::new(id, &[])));
    }
    r.hub.change_settings(settings.clone());
    assert_eq!(r.hub.deck_message()["chatOnPc"], false);

    let (ack, sent) = r.press("Start").await;
    assert_eq!(ack["toast"], "Giveaway open: type !join in chat to enter");
    assert!(
        sent.iter().any(|m| matches!(m, Outgoing::Giveaway(_))),
        "the app keeps it"
    );
    assert_eq!(
        r.hub.deck_message()["chatOnPc"],
        true,
        "phones pass chat on"
    );
    let (ack, _) = r.press("Draw").await;
    assert_eq!(ack["toast"], "No one has entered yet");

    let chat = |lines: Value| json!({"type": "chat", "lines": lines});
    r.hub
        .handle(
            "phone",
            &chat(json!([
                {"name": "Ana", "text": "!JOIN", "platform": "twitch"},
                {"name": "Nightbot", "text": "!join", "platform": "twitch"},
                {"name": "mychannel", "text": "!join", "platform": "twitch"},
                {"name": "Ben", "text": "hi", "platform": "twitch"},
            ])),
        )
        .await;
    let state = r.hub.state_message();
    assert_eq!(
        state["giveaway"]["count"], 1,
        "bots and your own channel never enter"
    );
    assert!(
        state["giveaway"].get("entries").is_none(),
        "phones get no names"
    );

    // A phone can draw (Chat's held Draw), and only draw
    r.hub
        .handle("phone", &json!({"type": "giveaway", "what": "end"}))
        .await;
    assert!(r.hub.giveaway().unwrap().open(), "ending stays on the PC");
    r.hub
        .handle("phone", &json!({"type": "giveaway", "what": "draw"}))
        .await;
    assert_eq!(r.hub.state_message()["giveaway"]["winner"]["name"], "Ana");
    assert_eq!(r.hub.state_message()["giveaway"]["canDraw"], false);
    let (ack, _) = r.press("Draw").await;
    assert_eq!(ack["toast"], "Everyone who entered has been drawn");

    let (ack, _) = r.press("End").await;
    assert_eq!(ack["toast"], "Giveaway ended with 1 entry");
    assert_eq!(
        r.hub.deck_message()["chatOnPc"],
        false,
        "chat isn't passed on any more"
    );
    r.hub
        .handle(
            "phone",
            &chat(json!([{"name": "Cy", "text": "!join", "platform": "twitch"}])),
        )
        .await;
    assert_eq!(
        r.hub.giveaway().unwrap().entries.len(),
        1,
        "no entries after End"
    );

    // Giveaway switched off while one is open: it ends, its keys say so, phones lose it
    r.press("Start").await;
    settings.hidden_modules = vec!["giveaway".into()];
    r.hub.change_settings(settings.clone());
    assert!(!r.hub.giveaway().unwrap().open());
    assert!(r.hub.state_message().get("giveaway").is_none());
    let deck = r.hub.deck_message();
    let start = deck["pages"][0]["keys"]
        .as_array()
        .unwrap()
        .iter()
        .find(|k| k["label"] == "Start")
        .unwrap()
        .clone();
    assert_eq!(start["offSays"], "Giveaway is off");
    assert_eq!(deck["switchesOff"], json!(["giveaway"]));
}

#[tokio::test]
async fn the_wheel_spins_one_at_a_time_and_last_one_left_knocks_out() {
    let r = rig().await;
    let mut settings = r.hub.settings();
    settings.chat_twitch = "mychannel".into();
    settings.giveaway_mode = "last".into();
    r.hub.change_settings(settings);
    assert!(r.hub.start_giveaway().ok);
    let chat = |lines: Value| json!({"type": "chat", "lines": lines});
    r.hub
        .handle(
            "phone",
            &chat(json!([
                {"name": "Ana", "text": "!join", "platform": "twitch"},
                {"name": "Ben", "text": "!join", "platform": "twitch"},
                {"name": "Cy", "text": "!join", "platform": "twitch"},
            ])),
        )
        .await;
    let first = r.hub.draw_winner();
    assert!(first.ok);
    assert!(
        first.text.ends_with("is out. 2 names left"),
        "{}",
        first.text
    );
    assert!(
        !r.hub.giveaway().unwrap().open(),
        "a knock-out closes entries"
    );
    let again = r.hub.draw_winner();
    assert_eq!(again.text, "The wheel is still spinning");
    assert!(!r.hub.can_spin());
}

#[tokio::test]
async fn phones_hear_the_mode_and_stay_on_picks_the_one_before() {
    // Modes (final design): the state names the mode and why it came on; the banner's
    // Stay on sends the mode before back for the app to pick by hand
    let mut r = rig().await;
    assert!(
        r.hub.state_message().get("mode").is_none(),
        "no mode said before the first change"
    );
    r.hub.set_mode(
        "Meetings",
        "Teams came to the front",
        "Streaming",
        "streaming",
    );
    let state = r.hub.state_message();
    assert_eq!(state["mode"]["name"], "Meetings");
    assert_eq!(state["mode"]["why"], "Teams came to the front");
    assert_eq!(state["mode"]["before"], "Streaming");
    assert_eq!(state["mode"]["beforeId"], "streaming");
    assert_eq!(state["mode"]["serial"], 1);
    r.drain();
    let (ack, sent) = r.ask(json!({"type": "mode", "pick": "streaming"})).await;
    assert_eq!(ack["ok"], true);
    assert!(
        sent.iter()
            .any(|m| matches!(m, Outgoing::PickMode(Some(id)) if id == "streaming")),
        "Stay on went to the app"
    );
    let (_, sent) = r.ask(json!({"type": "mode", "pick": ""})).await;
    assert!(sent.iter().any(|m| matches!(m, Outgoing::PickMode(None))));
}

#[tokio::test]
async fn phones_hear_a_newer_version_and_its_three_changes() {
    // The phone's What's new (final design): the PC's update check found a newer version;
    // phones get its number and three changes, words only, and nothing once it's gone
    let r = rig().await;
    assert!(r.hub.state_message().get("update").is_none());
    let changes = deck_core::hub::update_changes(&json!([
        "Modes change your phones' deck.",
        42,
        "  ",
        "Arrange Home.",
        "Look and feel.",
        "A fourth one."
    ]));
    assert_eq!(
        changes,
        [
            "Modes change your phones' deck.",
            "Arrange Home.",
            "Look and feel."
        ]
    );
    r.hub
        .set_update(Some(("1.0.0-beta.8".into(), changes.clone())));
    let state = r.hub.state_message();
    assert_eq!(state["update"]["version"], "1.0.0-beta.8");
    assert_eq!(state["update"]["changes"][2], "Look and feel.");
    r.hub.set_update(None);
    assert!(r.hub.state_message().get("update").is_none());
}

#[tokio::test]
async fn a_timer_key_starts_for_a_length_picked_from_its_list() {
    // The timer key (final design): a phone lists 5 to 120 minutes, and Start runs the
    // countdown for the one picked; stopping it puts the key's own minutes back
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.profiles[0].pages[0]
        .keys
        .push(key("Tea", Action::new("countdown", &[("minutes", "3")])));
    settings.profiles[0].pages[0]
        .keys
        .push(key("Deaths", Action::new("counter", &[])));
    r.hub.change_settings(settings);
    r.drain();
    let tea = r.key_id("Tea");
    let text = |r: &Rig| {
        r.hub.state_message()["keyWords"][&tea]["text"]
            .as_str()
            .unwrap_or("")
            .to_string()
    };
    let (ack, _) = r
        .ask(json!({"type": "timer", "key": tea, "minutes": 30}))
        .await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert_eq!(text(&r), "30:00");
    assert_eq!(r.hub.state_message()["keyWords"][&tea]["tone"], "on");
    // Only listed lengths, only a timer key
    let (ack, _) = r
        .ask(json!({"type": "timer", "key": tea, "minutes": 7}))
        .await;
    assert_eq!(ack["ok"], false);
    let deaths = r.key_id("Deaths");
    let (ack, _) = r
        .ask(json!({"type": "timer", "key": deaths, "minutes": 5}))
        .await;
    assert_eq!(ack["ok"], false);
    // A tap stops it, and the key's own 3 minutes come back
    r.press("Tea").await;
    assert_eq!(text(&r), "3:00");
}

#[tokio::test]
async fn into_my_mic_finds_a_virtual_cable_among_obs_sound_outputs() {
    // Sounds › Into my mic (final design): the PC asks OBS which sound outputs Windows has
    // and looks for a free virtual cable among them; no cable, nothing found
    let r = rig().await;
    let outputs = r.hub.sound_outputs().await.expect("OBS lists its outputs");
    assert_eq!(deck_core::sounds::virtual_cable(&outputs), None);
    r.fake
        .world()
        .sound_outputs
        .push("CABLE Input (VB-Audio Virtual Cable)".into());
    let outputs = r.hub.sound_outputs().await.unwrap();
    assert_eq!(
        deck_core::sounds::virtual_cable(&outputs).as_deref(),
        Some("CABLE Input (VB-Audio Virtual Cable)")
    );
    let mut settings = r.hub.settings();
    assert_eq!(deck_core::sounds::sounds_where(&settings), "stream");
    settings.sounds_into_mic = true;
    assert_eq!(deck_core::sounds::sounds_where(&settings), "mic");
    settings.sounds_on_laptop = true;
    assert_eq!(deck_core::sounds::sounds_where(&settings), "here");
}

#[tokio::test]
async fn the_tablet_sees_the_call_and_switches_its_mic_and_camera() {
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Arc::new(Runner::new(None, laptop.clone()));
    let (hub, mut out) = Hub::new(settings(), runner);
    // No call: Mic and camera says so, and nothing is pressed
    hub.handle(PHONE, &json!({"type": "call_both", "id": 1}))
        .await;
    let ack = messages(&mut out)
        .into_iter()
        .find(|m| m["type"] == "ack")
        .unwrap();
    assert_eq!(ack["ok"], false);
    assert!(laptop.calls().iter().all(|(call, _)| call != "hotkey"));

    // Zoom opens: the phones hear it, with when it opened
    hub.set_call(Some("Zoom".into()));
    let state = messages(&mut out)
        .into_iter()
        .find(|m| m["type"] == "state")
        .expect("the state goes out on a change");
    assert_eq!(state["call"]["app"], "Zoom");
    assert!(state["call"]["since"].as_u64().unwrap() > 0);
    hub.set_call(Some("Zoom".into()));
    assert!(messages(&mut out).is_empty(), "no change, nothing sent");

    // Mic and camera: Zoom's own mute, then its camera
    hub.handle(PHONE, &json!({"type": "call_both", "id": 2}))
        .await;
    let ack = messages(&mut out)
        .into_iter()
        .find(|m| m["type"] == "ack")
        .unwrap();
    assert_eq!(ack["ok"], true, "{ack}");
    let keys: Vec<String> = laptop
        .calls()
        .into_iter()
        .filter(|(call, _)| call == "hotkey")
        .map(|(_, keys)| keys)
        .collect();
    assert_eq!(keys, ["alt+a", "alt+v"]);

    // The call ends: the state says so
    hub.set_call(None);
    let state = messages(&mut out)
        .into_iter()
        .find(|m| m["type"] == "state")
        .unwrap();
    assert!(state.get("call").is_none());
}

#[tokio::test]
async fn the_tablet_hears_the_next_call_and_nothing_else_of_the_calendar() {
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Arc::new(Runner::new(None, laptop.clone()));
    let mut with_link = settings();
    with_link.calendar_link = "https://calendar.example/private-abc/basic.ics".into();
    let (hub, mut out) = Hub::new(with_link, runner);
    let _ = messages(&mut out);
    hub.set_next_call(Some(("Design review".into(), 1_800_000_000)));
    let state = messages(&mut out)
        .into_iter()
        .find(|m| m["type"] == "state")
        .expect("the state goes out on a change");
    assert_eq!(state["nextCall"]["title"], "Design review");
    assert_eq!(state["nextCall"]["at"], 1_800_000_000);
    assert!(
        !state.to_string().contains("private-abc"),
        "the calendar's link never goes to a phone"
    );
    hub.set_next_call(Some(("Design review".into(), 1_800_000_000)));
    assert!(messages(&mut out).is_empty(), "no change, nothing sent");
    hub.set_next_call(None);
    let state = messages(&mut out)
        .into_iter()
        .find(|m| m["type"] == "state")
        .unwrap();
    assert!(state.get("nextCall").is_none());
    let everything: String = messages(&mut out).iter().map(|m| m.to_string()).collect();
    assert!(!everything.contains("private-abc"));
}

#[tokio::test]
async fn the_talk_timer_moves_the_slides_and_nothing_else() {
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Arc::new(Runner::new(None, laptop.clone()));
    let (hub, mut out) = Hub::new(settings(), runner);
    for (id, which) in [(1, "next"), (2, "previous"), (3, "black")] {
        hub.handle(PHONE, &json!({"type": "present", "which": which, "id": id}))
            .await;
        let ack = messages(&mut out)
            .into_iter()
            .find(|m| m["type"] == "ack")
            .unwrap();
        assert_eq!(ack["ok"], true, "{which}: {ack}");
    }
    let keys: Vec<String> = laptop
        .calls()
        .into_iter()
        .filter(|(call, _)| call == "hotkey")
        .map(|(_, keys)| keys)
        .collect();
    assert_eq!(keys.len(), 3);
    assert_eq!(keys[0], "right");
    // Anything else is refused, and nothing is pressed
    hub.handle(PHONE, &json!({"type": "present", "which": "end", "id": 4}))
        .await;
    let ack = messages(&mut out)
        .into_iter()
        .find(|m| m["type"] == "ack")
        .unwrap();
    assert_eq!(ack["ok"], false);
    assert_eq!(
        laptop
            .calls()
            .iter()
            .filter(|(call, _)| call == "hotkey")
            .count(),
        3
    );
}

#[tokio::test]
async fn a_light_bar_shows_and_sets_the_lamp_as_it_says() {
    let bridge = deck_apps::fake::FakeHue::start().await;
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Arc::new(Runner::new(None, laptop.clone()));
    let mut lit = settings();
    let lamp = Key::new("Desk lamp", Action::new("hue.level", &[("room", "Desk")]));
    let lamp_id = lamp.id.clone();
    lit.profiles[0].pages[0].keys.push(lamp);
    lit.connections
        .insert("hue".into(), format!("127.0.0.1:{}", bridge.at.port));
    lit.connections
        .insert("hue.token".into(), deck_apps::fake::FakeHue::USER.into());
    let (hub, mut out) = Hub::new(lit, runner.clone());
    assert!(hub.has_light_bars());
    // Nothing read yet: the bar says so, with no level to drag
    let state = hub.state_message();
    assert_eq!(state["keyWords"][&lamp_id]["text"], "No answer");
    assert!(state["keyWords"][&lamp_id].get("level").is_none());
    // Read: Desk at 39%, on
    hub.set_lights(runner.lights().await);
    let state = messages(&mut out)
        .into_iter()
        .rfind(|m| m["type"] == "state")
        .unwrap();
    assert_eq!(state["keyWords"][&lamp_id]["level"], 39);
    assert_eq!(state["keyWords"][&lamp_id]["muted"], false);
    // A drag to 80 from the phone: the bridge sets it and the bar shows what it read back
    hub.handle(
        PHONE,
        &json!({"type": "level", "key": lamp_id, "volume": 80, "id": 7}),
    )
    .await;
    let all = messages(&mut out);
    let ack = all.iter().find(|m| m["type"] == "ack").unwrap();
    assert_eq!(ack["ok"], true, "{ack}");
    let state = all.iter().rfind(|m| m["type"] == "state").unwrap();
    assert_eq!(state["keyWords"][&lamp_id]["level"], 80);
    // Its button: off
    hub.handle(
        PHONE,
        &json!({"type": "level", "key": lamp_id, "mute": true, "id": 8}),
    )
    .await;
    let state = messages(&mut out)
        .into_iter()
        .rfind(|m| m["type"] == "state")
        .unwrap();
    assert_eq!(state["keyWords"][&lamp_id]["text"], "Off");
    assert_eq!(state["keyWords"][&lamp_id]["muted"], true);
    assert!(!bridge.rooms.lock().unwrap()[0].1);
}

#[tokio::test]
async fn the_transition_bar_shows_and_sets_how_long_the_transition_lasts() {
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.profiles[0].pages[0]
        .keys
        .push(key("Fade", Action::new("transition.slider", &[])));
    r.hub.change_settings(settings);
    r.settle().await;
    r.drain();
    let fade = r.key_id("Fade");
    let said = |r: &Rig| r.hub.state_message()["keyWords"][&fade].clone();
    // OBS's own length, read when the PC connects: 300 ms sits 12 steps up
    assert_eq!(said(&r)["text"], "300 ms", "{}", said(&r));
    assert_eq!(said(&r)["level"], 12);
    // Dragged to the top: OBS sets 2.05 s, and its own event moves the key
    let (ack, _) = r
        .ask(json!({"type": "level", "key": fade, "volume": 100}))
        .await;
    assert_eq!(ack["ok"], true, "{ack}");
    r.settle().await;
    assert_eq!(r.fake.world().transition_ms, 2050);
    assert_eq!(said(&r)["text"], "2.1 s", "{}", said(&r));
    assert_eq!(said(&r)["level"], 100);
    // The bottom is OBS's shortest, never 0; mute means nothing for a length
    r.ask(json!({"type": "level", "key": fade, "volume": 0}))
        .await;
    r.settle().await;
    assert_eq!(r.fake.world().transition_ms, 50);
    let (ack, _) = r
        .ask(json!({"type": "level", "key": fade, "mute": true}))
        .await;
    assert_eq!(ack["ok"], true);
    assert_eq!(r.fake.world().transition_ms, 50);
    // A press on the PC says the length
    let (ack, _) = r.press("Fade").await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert_eq!(ack["toast"], "Transition: 50 ms");
}

#[test]
fn a_transition_length_reads_in_ms_then_seconds() {
    use deck_core::hub::{transition_level, transition_ms, transition_words};
    assert_eq!(transition_words(300), "300 ms");
    assert_eq!(transition_words(1000), "1 s");
    assert_eq!(transition_words(1250), "1.3 s");
    assert_eq!(transition_level(transition_ms(37)), 37);
    assert_eq!(transition_level(20000), 100);
    assert_eq!(transition_level(10), 0);
}

#[tokio::test]
async fn a_light_bar_without_a_light_set_up_says_so() {
    // Final design's Everyday deck: "No light found: the Lamp bar becomes Set up a light"
    let runner = Arc::new(Runner::new(None, Arc::new(FakeLaptop::new())));
    let mut plain = settings();
    let lamp = Key::new("Lamp", Action::new("elgato.level", &[]));
    let lamp_id = lamp.id.clone();
    plain.profiles[0].pages[0].keys.push(lamp);
    let (hub, _out) = Hub::new(plain, runner);
    assert_eq!(
        hub.state_message()["keyWords"][&lamp_id]["text"],
        "Set up a light"
    );
}

#[tokio::test]
async fn an_apps_keys_say_open_it_while_it_is_closed() {
    // Final design, the Meetings, Editing and Gaming decks: "Open Teams" on a dimmed key
    let runner = Arc::new(Runner::new(None, Arc::new(FakeLaptop::new())));
    let mut plain = settings();
    let keys = &mut plain.profiles[0].pages[0].keys;
    let teams = Key::new("Mute", Action::new("teams.mute", &[]));
    let meet = Key::new("Meet mute", Action::new("meet.mute", &[]));
    let discord = Key::new("Deafen", Action::new("discord.deafen", &[]));
    let (teams_id, meet_id, discord_id) = (teams.id.clone(), meet.id.clone(), discord.id.clone());
    keys.extend([teams, meet, discord]);
    let (hub, mut out) = Hub::new(plain, runner);
    let said = |hub: &Hub, id: &str| hub.state_message()["keyWords"][id].clone();
    // Not read yet: nothing dimmed on a guess
    assert!(said(&hub, &teams_id).is_null());
    hub.set_running(&["explorer.exe".into(), "chrome.exe".into()]);
    assert_eq!(
        said(&hub, &teams_id),
        json!({"text": "Open Teams", "tone": "off"})
    );
    assert_eq!(said(&hub, &discord_id)["text"], "Open Discord");
    // Meet runs in a browser tab: the browser running doesn't say the tab is open
    assert!(said(&hub, &meet_id).is_null());
    let states = |out: &mut mpsc::UnboundedReceiver<Outgoing>| {
        messages(out)
            .into_iter()
            .filter(|m| m["type"] == "state")
            .count()
    };
    assert!(states(&mut out) > 0, "the phones hear it");
    hub.set_running(&[
        "explorer.exe".into(),
        "chrome.exe".into(),
        "Teams.exe".into(),
    ]);
    assert!(said(&hub, &teams_id).is_null());
    // The same programs again send nothing new
    states(&mut out);
    hub.set_running(&[
        "explorer.exe".into(),
        "Teams.exe".into(),
        "chrome.exe".into(),
    ]);
    assert_eq!(states(&mut out), 0);
}

#[tokio::test]
async fn an_up_and_down_bar_shows_a_dash_and_steps_with_its_shortcuts() {
    // Final design: "a value the app can't report shows a dash and works as − and +"
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Arc::new(Runner::new(None, laptop.clone()));
    let mut plain = settings();
    let zoom = Key::new(
        "Zoom",
        Action::new("keys.steps", &[("down", "ctrl+minus"), ("up", "ctrl+plus")]),
    );
    let zoom_id = zoom.id.clone();
    plain.profiles[0].pages[0].keys.push(zoom);
    let (hub, mut out) = Hub::new(plain, runner);
    let said = hub.state_message()["keyWords"][&zoom_id].clone();
    assert_eq!(said["text"], "—");
    assert_eq!(said["level"], 50, "it rests in the middle");
    let pressed = || -> Vec<String> {
        laptop
            .calls()
            .into_iter()
            .filter(|(call, _)| call == "hotkey")
            .map(|(_, keys)| keys)
            .collect()
    };
    // A drag up past two steps presses up twice; a bit more that isn't a step presses nothing
    hub.handle(
        PHONE,
        &json!({"type": "level", "id": 1, "key": zoom_id, "volume": 61}),
    )
    .await;
    assert_eq!(pressed(), ["ctrl+plus", "ctrl+plus"]);
    hub.handle(
        PHONE,
        &json!({"type": "level", "id": 2, "key": zoom_id, "volume": 63}),
    )
    .await;
    assert_eq!(pressed().len(), 2);
    // Back down below the middle: three steps down from where it got to (60)
    hub.handle(
        PHONE,
        &json!({"type": "level", "id": 3, "key": zoom_id, "volume": 45}),
    )
    .await;
    assert_eq!(
        pressed(),
        [
            "ctrl+plus",
            "ctrl+plus",
            "ctrl+minus",
            "ctrl+minus",
            "ctrl+minus"
        ]
    );
    // The phone's + : one step up, whatever the place
    hub.handle(
        PHONE,
        &json!({"type": "level", "id": 4, "key": zoom_id, "step": 1}),
    )
    .await;
    assert_eq!(pressed().last().map(String::as_str), Some("ctrl+plus"));
    assert_eq!(pressed().len(), 6);
    let acks: Vec<_> = messages(&mut out)
        .into_iter()
        .filter(|m| m["type"] == "ack")
        .collect();
    assert!(acks.iter().all(|ack| ack["ok"] == true), "{acks:?}");
}

#[test]
fn steps_keep_the_part_of_a_step_not_reached() {
    use deck_core::hub::steps_between;
    assert_eq!(steps_between(50, 54), (0, 50));
    assert_eq!(steps_between(50, 55), (1, 55));
    assert_eq!(steps_between(50, 100), (10, 100));
    assert_eq!(steps_between(50, 0), (-10, 0));
}

#[tokio::test]
async fn a_game_volume_bar_follows_the_program_in_front() {
    // Final design, Gaming deck: a game's own volume bar, without naming the game
    let laptop = Arc::new(FakeLaptop::new());
    laptop.set_app_level("game.exe", 40);
    let runner = Arc::new(Runner::new(None, laptop.clone()));
    let mut settings = settings();
    settings.profiles[0].pages[0].keys.push(key(
        "Game volume",
        Action::new("app.volume.slider", &[("program", "front")]),
    ));
    let (hub, mut out) = Hub::new(settings, runner);
    let game = hub.settings().profiles[0].pages[0]
        .keys
        .last()
        .unwrap()
        .id
        .clone();
    let words = |hub: &Hub| hub.state_message()["keyWords"][&game].clone();
    // Nothing in front: nothing to show
    hub.read_pc_volumes().await;
    assert_eq!(words(&hub)["text"], "Not playing");
    laptop.set_front("Game.exe");
    hub.read_pc_volumes().await;
    assert_eq!(words(&hub)["text"], "40%");
    hub.handle(
        PHONE,
        &json!({"type": "level", "key": game, "volume": 70, "id": 1}),
    )
    .await;
    assert_eq!(words(&hub)["text"], "70%");
    laptop.set_front("");
    hub.handle(
        PHONE,
        &json!({"type": "level", "key": game, "volume": 20, "id": 2}),
    )
    .await;
    let acks: Vec<Value> = messages(&mut out)
        .into_iter()
        .filter(|m| m["type"] == "ack")
        .collect();
    assert_eq!(
        acks[1]["toast"], "The program in front isn't playing sound",
        "{acks:?}"
    );
}

#[tokio::test]
async fn mute_all_mutes_obs_sounds_and_keeps_their_levels() {
    // Final design, the Mix page: a Mute all that keeps each level
    let mut r = rig().await;
    let mut settings = r.hub.settings();
    settings.profiles[0].pages[0]
        .keys
        .push(key("Mute all", Action::new("mix.mute_all", &[])));
    r.hub.change_settings(settings);
    r.settle().await;
    let before = r.fake.world().volumes.clone();
    let (ack, _) = r.press("Mute all").await;
    assert_eq!(ack["ok"], true, "{ack}");
    assert!(ack["toast"].as_str().unwrap().starts_with("Muted"), "{ack}");
    let mic = {
        let world = r.fake.world();
        let mic = world.mic.clone();
        assert!(
            world.muted["Desktop Audio"] && world.muted[&mic],
            "{:?}",
            world.muted
        );
        assert_eq!(world.volumes, before, "levels kept");
        mic
    };
    let (ack, _) = r.press("Mute all").await;
    assert!(
        ack["toast"].as_str().unwrap().starts_with("Unmuted"),
        "{ack}"
    );
    let world = r.fake.world();
    assert!(!world.muted["Desktop Audio"] && !world.muted[&mic]);
}

#[test]
fn a_running_countdown_says_how_much_is_left_for_its_bar() {
    // Final design, "Bar keys: every state": the timer key's running and ended states
    use deck_core::plan::KeyClock;
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let mut clock = KeyClock::default();
    assert_eq!(clock.share_left(10, start), None, "stopped: no bar");
    clock.since = Some(start);
    assert_eq!(clock.share_left(10, start), Some(100));
    assert_eq!(
        clock.share_left(10, start + Duration::from_secs(150)),
        Some(75)
    );
    assert_eq!(
        clock.share_left(10, start + Duration::from_secs(700)),
        Some(0),
        "over"
    );
}

#[tokio::test]
async fn the_notes_key_marks_the_time_in_homes_notes() {
    // Final design, the Meetings deck: a notes key
    use chrono::TimeZone;
    let runner = Arc::new(Runner::new(None, Arc::new(FakeLaptop::new())));
    let (hub, _out) = Hub::new(settings(), runner);
    let at = chrono::Local
        .with_ymd_and_hms(2026, 12, 22, 14, 5, 0)
        .unwrap();
    let outcome = hub.mark_notes(at);
    assert!(outcome.ok);
    assert_eq!(hub.settings().notes, "14:05 · ");
    hub.mark_notes(at + chrono::Duration::minutes(10));
    assert_eq!(hub.settings().notes, "14:05 ·\n14:15 · ");
}

#[tokio::test]
async fn a_private_snippet_keeps_its_name_on_the_pc_and_waits_for_an_unlocked_pc() {
    // Final design, Work deck: a lock on private snippets, and "Unlock your PC first"
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Arc::new(Runner::new(None, laptop.clone()));
    let mut plain = settings();
    plain.profiles[0].pages[0].keys.push(Key::new(
        "Home address",
        Action::new("text", &[("text", "1 Long Road"), ("private", "on")]),
    ));
    let (hub, _out) = Hub::new(plain, runner.clone());
    let deck = hub.deck_message();
    let text = deck.to_string();
    assert!(text.contains("Private snippet"), "{text}");
    assert!(!text.contains("Home address") && !text.contains("1 Long Road"));
    laptop.set_front("LockApp.exe");
    let typed = runner
        .run(&Action::new("text", &[("text", "hi")]), false)
        .await;
    assert!(!typed.ok);
    assert_eq!(typed.text, "Unlock your PC first");
    laptop.set_front("notepad.exe");
    assert!(
        runner
            .run(&Action::new("text", &[("text", "hi")]), false)
            .await
            .ok
    );
}

#[test]
fn an_app_key_whose_program_is_gone_says_not_found() {
    // Final design, Editing a key: "Not found" with Replace for an app that's gone
    let gone = std::env::temp_dir().join("krez-no-such-program.exe");
    let gone = gone.to_string_lossy().to_string();
    assert!(deck_core::hub::path_gone(&gone));
    assert!(!deck_core::hub::path_gone(
        &std::env::temp_dir().to_string_lossy()
    ));
    assert!(
        !deck_core::hub::path_gone("notepad.exe"),
        "a name alone isn't checked"
    );
    let runner = Arc::new(Runner::new(None, Arc::new(FakeLaptop::new())));
    let mut plain = settings();
    let key = Key::new("Old app", Action::new("app", &[("path", gone.as_str())]));
    let id = key.id.clone();
    plain.profiles[0].pages[0].keys.push(key);
    let (hub, _out) = Hub::new(plain, runner);
    let said = hub.state_message()["keyWords"][&id].clone();
    assert_eq!(said["text"], "Not found", "{said}");
}

#[test]
fn a_long_silence_is_said_in_minutes() {
    use deck_core::precheck::long_words;
    assert_eq!(long_words(45), "45 seconds");
    assert_eq!(long_words(908), "15 minutes");
    assert_eq!(long_words(9000), "2 hours");
}

// Noise: what a broken or hostile phone could send

/// A small repeatable stand-in for chance: the same numbers in every run, so a failure here
/// can be run again.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides as u64) as usize
    }

    fn value(&mut self, known: &[String]) -> Value {
        match self.roll(14) {
            0 => Value::Null,
            1 => json!(true),
            2 => json!(-1),
            3 => json!(i64::MIN),
            4 => json!(u64::MAX),
            5 => json!(f64::MAX),
            6 => json!(0.1),
            7 => json!(""),
            8 => json!("é".repeat(3000)),
            9 => json!("\u{0}\n<b>{date}</b>"),
            10 => json!([self.roll(9), "a", null]),
            11 => json!({"name": "x", "id": 3, "parts": [{"title": "a", "minutes": -5}]}),
            _ => json!(known[self.roll(known.len())]),
        }
    }
}

#[tokio::test]
async fn whatever_a_phone_sends_is_answered_and_nothing_stops() {
    const TYPES: &str = "press panic undo bring_back panic_again giveaway mic_guard profile level \
        timer mic quick go_live sound sound_stop transition sound_test fix mic_test opened chat \
        picture preview_first preview_scene scene numbers desk_sign mode plan call_both call_step \
        present mark plan_start plan_next plan_stop break on_air nonsense";
    const FIELDS: &str = "deck key slot what name kind level set value step minutes seconds parts \
        scene sign on text job page hold id source width volume part answer reason muted delta";
    let types: Vec<&str> = TYPES.split_whitespace().collect();
    let fields: Vec<&str> = FIELDS.split_whitespace().collect();
    let mut r = rig().await;
    let mut known: Vec<String> = ["Gameplay", MIC, "BRB", "tap", "long_press", "start", "stop"]
        .map(String::from)
        .to_vec();
    known.push(r.deck_id());
    for label in ["Gameplay", "Mic", "Cam", "More", "Chat"] {
        known.push(r.key_id(label));
    }
    let mut dice = Dice(0x5eed_1224);
    // A hundred at a time, as several phones would, so what they do also crosses
    for batch in 0..5 {
        let mut asking = tokio::task::JoinSet::new();
        for turn in 0..100 {
            let mut message = json!({"type": types[dice.roll(types.len())]});
            for _ in 0..dice.roll(6) {
                let field = fields[dice.roll(fields.len())];
                message[field] = dice.value(&known);
            }
            if message["type"] == "press" && dice.roll(2) == 0 {
                message["deck"] = json!(r.deck_id());
            }
            message["id"] = json!(batch * 100 + turn);
            let hub = r.hub.clone();
            asking.spawn(async move {
                let answer =
                    tokio::time::timeout(Duration::from_secs(60), hub.handle(PHONE, &message));
                assert!(answer.await.is_ok(), "never answered: {message}");
            });
        }
        while let Some(done) = asking.join_next().await {
            done.expect("a message stopped the app");
        }
        r.drain();
    }
    // And a real tap still works
    let deck = r.hub.deck_message();
    assert_eq!(deck["type"], "deck");
    r.settle().await;
    let (ack, _) = r.ask(json!({"type": "numbers"})).await;
    assert_eq!(ack["ok"], true, "{ack}");
}
