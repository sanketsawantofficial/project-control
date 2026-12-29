//! The keys that came after the first set: one call key for every call app, the sound
//! board's keys, the replay buffer, sources in OBS, the PC's power, a shortcut held down,
//! picking at random, and the keys only the hub can run, as a key and as a step.

use std::sync::Arc;
use std::time::Duration;

use deck_core::deck::{Action, Body, Key, Page, PhoneJob, Pin, Profile, Settings};
use deck_core::hub::{Hub, Outgoing};
use deck_core::laptop::{FakeLaptop, Laptop};
use deck_core::live::Live;
use deck_core::routines::{Routine, When};
use deck_core::runner::{choices, Calendar, Runner};
use deck_obs::{Client, Events, FakeObs, FakeOptions};
use serde_json::{json, Value};
use tokio::sync::mpsc::UnboundedReceiver;

const PHONE: &str = "phone-1";

/// A stand-in OBS with one of each source these keys work on.
async fn obs() -> FakeObs {
    let inputs = [
        ("Desktop Audio", "wasapi_output_capture"),
        ("Mic/Aux", "wasapi_input_capture"),
        ("Guest", "asio_input_capture"),
        ("Alerts", "browser_source"),
        ("Score", "text_gdiplus_v3"),
        ("Intro", "ffmpeg_source"),
    ];
    FakeObs::with(FakeOptions {
        inputs: inputs
            .iter()
            .map(|(name, kind)| (name.to_string(), kind.to_string()))
            .collect(),
        ..FakeOptions::default()
    })
    .await
    .unwrap()
}

struct Rig {
    fake: FakeObs,
    laptop: Arc<FakeLaptop>,
    runner: Arc<Runner>,
}

async fn rig() -> Rig {
    let fake = obs().await;
    let client = Client::connect(&fake.url(), None, Events::ALL).await;
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Arc::new(Runner::new(Some(Arc::new(client.unwrap())), laptop.clone()));
    Rig {
        fake,
        laptop,
        runner,
    }
}

impl Rig {
    async fn run(&self, id: &str, fields: &[(&str, &str)]) -> (bool, String) {
        let outcome = self.runner.run(&Action::new(id, fields), false).await;
        (outcome.ok, outcome.text)
    }

    /// The shortcuts pressed so far.
    fn pressed(&self) -> Vec<String> {
        calls(&self.laptop, "hotkey")
    }
}

fn calls(laptop: &FakeLaptop, name: &str) -> Vec<String> {
    laptop
        .calls()
        .into_iter()
        .filter(|(call, _)| call == name)
        .map(|(_, value)| value)
        .collect()
}

fn said(ok: bool, words: &str) -> (bool, String) {
    (ok, words.to_string())
}

// In OBS

#[tokio::test]
async fn the_replay_buffer_key_makes_save_a_clip_ready() {
    let r = rig().await;
    r.fake.world().replay_buffer = false;
    let (ok, words) = r.run("replay.save", &[]).await;
    assert!(!ok);
    assert!(words.contains("A Replay buffer key turns it on"), "{words}");
    assert!(r.run("replay.toggle", &[]).await.0);
    assert!(r.fake.world().replay_buffer);
    assert_eq!(r.run("replay.save", &[]).await, said(true, "Clip saved"));
    // Always on: a second press leaves it on
    assert!(r.run("replay.toggle", &[("turn", "on")]).await.0);
    assert!(r.fake.world().replay_buffer);
    assert_eq!(
        r.run("replay.toggle", &[]).await,
        said(true, "Replay buffer off")
    );
    assert!(!r.fake.world().replay_buffer);
}

#[tokio::test]
async fn a_volume_is_set_to_one_level_and_read_back() {
    let r = rig().await;
    let level = [("source", "Desktop Audio"), ("level", "50")];
    assert_eq!(
        r.run("volume.set", &level).await,
        said(true, "Desktop Audio at 50%")
    );
    r.laptop.set_windows_level(Some(80));
    r.laptop.set_app_level("spotify.exe", 100);
    assert_eq!(
        r.run("pc.volume.set", &[("level", "30")]).await,
        said(true, "PC at 30%")
    );
    let spotify = [("program", "spotify.exe"), ("level", "20")];
    assert_eq!(
        r.run("app.volume.set", &spotify).await,
        said(true, "spotify.exe at 20%")
    );
    let closed = [("program", "vlc.exe"), ("level", "20")];
    assert_eq!(
        r.run("app.volume.set", &closed).await,
        said(false, "vlc.exe isn't playing sound")
    );
}

#[tokio::test]
async fn a_media_source_plays_pauses_and_stops() {
    let r = rig().await;
    let intro = [("source", "Intro")];
    assert_eq!(
        r.run("media.source", &intro).await,
        said(true, "Playing Intro")
    );
    assert_eq!(
        r.run("media.source", &intro).await,
        said(true, "Intro paused")
    );
    let stop = [("source", "Intro"), ("job", "stop")];
    assert_eq!(
        r.run("media.source", &stop).await,
        said(true, "Intro stopped")
    );
    let gone = [("source", "Outro")];
    assert_eq!(
        r.run("media.source", &gone).await,
        said(false, "Outro not found in OBS")
    );
}

#[tokio::test]
async fn a_stuck_browser_source_loads_again() {
    let r = rig().await;
    assert_eq!(
        r.run("source.refresh", &[("source", "Alerts")]).await,
        said(true, "Alerts refreshed")
    );
    assert_eq!(r.fake.world().refreshed, ["Alerts"]);
    assert_eq!(
        r.run("source.refresh", &[("source", "Intro")]).await,
        said(false, "OBS has no browser source Intro")
    );
}

#[tokio::test]
async fn words_on_stream_take_a_value() {
    let r = rig().await;
    r.run("value.add", &[("name", "Wins"), ("by", "3")]).await;
    let text = [("source", "Score"), ("text", "Wins: {wins} {Losses}")];
    assert_eq!(
        r.run("source.text", &text).await,
        said(true, "Score: Wins: 3 {Losses}"),
        "a name no value has stays as written"
    );
    assert_eq!(
        r.fake.world().input_settings["Score"]["text"],
        "Wins: 3 {Losses}"
    );
    let empty = [("source", "Score")];
    assert_eq!(
        r.run("source.text", &empty).await,
        said(true, "Score is empty now")
    );
    let mic = [("source", "Mic/Aux"), ("text", "Hi")];
    assert_eq!(
        r.run("source.text", &mic).await,
        said(false, "Mic/Aux isn't a text source in OBS")
    );
}

#[tokio::test]
async fn a_picture_of_the_stream_goes_in_the_pictures_folder() {
    let r = rig().await;
    let (ok, words) = r.run("stream.picture", &[]).await;
    assert!(ok, "{words}");
    let requests = r.fake.requests();
    let (_, asked) = requests
        .iter()
        .find(|(name, _)| name == "SaveSourceScreenshot")
        .unwrap();
    let file = asked["imageFilePath"].as_str().unwrap();
    assert!(file.contains(deck_core::APP_NAME) && file.ends_with(".png"));
    assert_eq!(asked["sourceName"], r.fake.world().current_scene.as_str());
}

#[tokio::test]
async fn a_filter_key_can_always_turn_it_on() {
    let r = rig().await;
    let on = [
        ("source", "Mic/Aux"),
        ("filter", "Noise Suppression"),
        ("turn", "on"),
    ];
    for _ in 0..2 {
        assert_eq!(
            r.run("filter.toggle", &on).await,
            said(true, "Noise Suppression on")
        );
    }
}

// One call key for every call app

#[tokio::test]
async fn a_call_key_works_in_the_call_that_is_open() {
    let r = rig().await;
    r.laptop.set_open_apps(&["notepad.exe"]);
    assert_eq!(
        r.run("call.mute", &[]).await,
        said(false, "No call is open on the PC")
    );
    r.laptop.set_open_apps(&["ms-teams.exe"]);
    assert_eq!(
        r.run("call.mute", &[]).await,
        said(true, "Teams: mute on/off")
    );
    // Zoom's meeting comes before Teams, which stays open all day
    r.laptop.set_open_apps(&["ms-teams.exe", "zoom.exe"]);
    assert!(r.run("call.camera", &[]).await.1.starts_with("Zoom"));
    // But the one in front is the one you mean
    r.laptop.set_front("ms-teams.exe");
    assert!(r.run("call.leave", &[]).await.1.starts_with("Teams"));
    assert_eq!(r.pressed(), ["ctrl+shift+m", "alt+v", "ctrl+shift+h"]);
}

/// The keys for one call app left the list on 28 December 2026: a deck that has one keeps
/// it, and the Call key that took its place presses the very same shortcut in that app.
#[tokio::test]
async fn an_old_key_for_one_call_app_still_works_as_its_call_key_does() {
    use deck_core::actions::{is_offered, OLD_ACTIONS};
    let r = rig().await;
    for old in OLD_ACTIONS {
        assert!(!is_offered(old.id), "{}", old.id);
        let (app, job) = old.id.split_once('.').unwrap();
        r.laptop.set_open_apps(&["notepad.exe"]);
        assert_eq!(
            r.run(old.id, &[]).await,
            said(false, &format!("{} isn't open", old.app))
        );
        r.laptop.set_open_apps(&[match app {
            "teams" => "ms-teams.exe",
            "zoom" => "zoom.exe",
            _ => "msedge.exe",
        }]);
        let before = r.pressed().len();
        let (ok, words) = r.run(old.id, &[]).await;
        assert!(ok, "{}: {words}", old.id);
        let (ok, words) = r.run(&format!("call.{job}"), &[]).await;
        assert!(ok, "call.{job} for {}: {words}", old.id);
        assert_eq!(r.pressed()[before..], [old.keys, old.keys], "{}", old.id);
    }
}

/// The app holds Ctrl+Alt+C for Chat on your screen, and Meet's chat is the same shortcut:
/// pressed plainly, Windows gives it back to this app and Meet gets nothing.
#[tokio::test]
async fn meets_chat_gets_its_shortcut_though_the_app_holds_the_same_one() {
    let r = rig().await;
    r.laptop.hold_shortcuts(&["ctrl+alt+c"]);
    r.laptop.set_open_apps(&["chrome.exe"]);
    assert!(r.run("call.chat", &[]).await.0);
    assert!(r.run("meet.chat", &[]).await.0, "a deck's old key too");
    assert_eq!(r.pressed(), ["ctrl+alt+c", "ctrl+alt+c"]);
    assert!(calls(&r.laptop, "own_shortcut").is_empty());
    // A key a person made to press this app's own shortcut still does that
    assert!(r.run("hotkey", &[("keys", "ctrl+alt+c")]).await.0);
    assert_eq!(calls(&r.laptop, "own_shortcut"), ["ctrl+alt+c"]);
}

#[tokio::test]
async fn one_key_opens_the_next_call_on_the_calendar() {
    let r = rig().await;
    let join = "calendar.join";
    let opened = |r: &Rig| calls(&r.laptop, "open_website");
    let (ok, words) = r.run(join, &[]).await;
    assert!(!ok && words.contains("Settings › Other apps"), "{words}");
    r.runner.set_calendar(Calendar::NotRead);
    assert!(r.run(join, &[]).await.1.contains("isn't read yet"));
    r.runner.set_calendar(Calendar::Read(Vec::new()));
    assert_eq!(
        r.run(join, &[]).await,
        said(false, "No call in the next 12 hours")
    );
    let now = chrono::Utc::now().timestamp();
    let call = |title: &str, start: i64, link: Option<&str>| deck_core::calendar::Event {
        title: title.into(),
        start,
        end: start + 1800,
        all_day: false,
        call: true,
        join: link.map(str::to_string),
    };
    let zoom = "https://us02web.zoom.us/j/1?pwd=secret";
    let review = call(
        "Review",
        now + 7200,
        Some("https://meet.google.com/abc-defg-hij"),
    );
    r.runner.set_calendar(Calendar::Read(vec![
        call("Design", now + 300, Some(zoom)),
        review.clone(),
    ]));
    let (ok, words) = r.run(join, &[]).await;
    assert!(ok && words.starts_with("Opening Design, "), "{words}");
    assert!(!words.contains("zoom.us"), "the link is never in the words");
    assert_eq!(opened(&r), [zoom]);
    // An invite with no link to join says which call it is, and opens nothing else
    r.runner.set_calendar(Calendar::Read(vec![
        call("Design", now + 300, None),
        review,
    ]));
    assert_eq!(
        r.run(join, &[]).await,
        said(
            false,
            "No link to join in Design. Open it from your calendar"
        )
    );
    assert_eq!(opened(&r).len(), 1);
}

#[tokio::test]
async fn a_call_app_without_that_shortcut_says_so() {
    let r = rig().await;
    r.laptop.set_open_apps(&["discord.exe"]);
    assert_eq!(
        r.run("call.mute", &[]).await,
        said(true, "Discord: mute on/off")
    );
    assert_eq!(
        r.run("call.camera", &[]).await,
        said(false, "Discord has no shortcut for that")
    );
    r.laptop.set_open_apps(&["chrome.exe"]);
    r.laptop.set_front("chrome.exe");
    assert!(r.run("call.leave", &[]).await.1.contains("red button"));
    assert_eq!(r.pressed(), ["ctrl+shift+m"], "nothing else was pressed");
}

// The PC

#[tokio::test]
async fn the_pc_never_turns_off_while_live_and_a_second_press_stops_it() {
    let mut d = desk(vec![
        key("Off", "pc.shutdown", &[]),
        key("Again", "pc.restart", &[]),
        key("Sleep", "pc.sleep", &[]),
    ])
    .await;
    d.hub.set_shutdown_wait(Duration::from_millis(150));
    let past = Duration::from_millis(400);
    d.fake.set_output("stream", true);
    assert_eq!(
        d.press("Off", None).await,
        said(false, "Not now: you're live")
    );
    d.fake.set_output("stream", false);
    d.fake.set_output("record", true);
    let recording = said(false, "Not now: you're recording");
    assert_eq!(d.press("Sleep", None).await, recording);
    d.fake.set_output("record", false);
    // A second press, of either key, stops it
    assert!(d.press("Off", None).await.0);
    let stopped = said(true, "Stopped: the PC stays on");
    assert_eq!(d.press("Again", None).await, stopped);
    tokio::time::sleep(past).await;
    assert!(calls(&d.laptop, "power").is_empty());
    // A stream that starts in those seconds stops it too
    assert!(d.press("Off", None).await.0);
    d.fake.set_output("stream", true);
    tokio::time::sleep(past).await;
    assert!(calls(&d.laptop, "power").is_empty());
    d.fake.set_output("stream", false);
    // Left alone, the PC turns off
    assert!(d.press("Again", None).await.0);
    tokio::time::sleep(past).await;
    assert!(d.press("Sleep", None).await.0);
    assert_eq!(calls(&d.laptop, "power"), ["restart", "sleep"]);
}

#[tokio::test]
async fn picking_at_random_stays_in_the_list_and_is_kept() {
    let r = rig().await;
    for _ in 0..30 {
        let (ok, words) = r.run("value.random", &[("from", "1 to 6")]).await;
        let rolled: i64 = words.parse().unwrap();
        assert!(ok && (1..=6).contains(&rolled));
    }
    let names = [("from", "Riya, Arjun,, Dev "), ("name", "Next")];
    let (_, words) = r.run("value.random", &names).await;
    let kept = r.runner.values()["next"].clone();
    assert_eq!(words, format!("Next: {kept}"));
    assert!(["Riya", "Arjun", "Dev"].contains(&kept.as_str()));
    assert!(!r.run("value.random", &[("from", "Riya")]).await.0);
    assert_eq!(choices("6 to 4"), ["4", "5", "6"]);
    assert_eq!(choices("Heads, Tails"), ["Heads", "Tails"]);
    assert_eq!(choices("1 to 99999999999").len(), 1000);
}

// The keys only the hub can run

struct Desk {
    fake: FakeObs,
    laptop: Arc<FakeLaptop>,
    hub: Hub,
    out: UnboundedReceiver<Outgoing>,
    events: tokio::sync::broadcast::Receiver<deck_obs::Event>,
    client: Arc<Client>,
}

/// A hub whose first deck has these keys.
async fn desk(keys: Vec<Key>) -> Desk {
    let fake = obs().await;
    let client = Client::connect(&fake.url(), None, Events::ALL).await;
    let client = Arc::new(client.unwrap());
    let events = client.events();
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Arc::new(Runner::new(Some(client.clone()), laptop.clone()));
    let settings = Settings {
        profiles: vec![
            Profile::new("Main", vec![Page::new("Main", keys)]),
            Profile::new("Gaming", vec![Page::new("Game", Vec::new())]),
        ],
        ..Settings::default()
    };
    let (hub, out) = Hub::new(settings.clone(), runner);
    let live = Live::start(
        &client,
        settings.mic_guard.clone(),
        Arc::new(|| 0.0),
        Arc::new(|| 1_800_000_000.0),
    )
    .await;
    hub.attach(live.unwrap());
    let mut desk = Desk {
        fake,
        laptop,
        hub,
        out,
        events,
        client,
    };
    desk.sent();
    desk
}

impl Desk {
    fn sent(&mut self) -> Vec<Outgoing> {
        let mut all = Vec::new();
        while let Ok(message) = self.out.try_recv() {
            all.push(message);
        }
        all
    }

    async fn settle(&mut self) {
        self.client.call("GetVersion", Value::Null).await.unwrap();
        while let Ok(event) = self.events.try_recv() {
            self.hub.obs_event(&event);
        }
    }

    fn id_of(&self, label: &str) -> String {
        let deck = self.hub.deck_message();
        let keys = deck["pages"][0]["keys"].as_array().unwrap().clone();
        let key = keys.iter().find(|key| key["label"] == label).unwrap();
        key["id"].as_str().unwrap().to_string()
    }

    /// Press a key as a phone does: `ptt` "down" or "up" for one that's held.
    async fn press(&mut self, label: &str, ptt: Option<&str>) -> (bool, String) {
        let deck = self.hub.deck_message()["id"].clone();
        let mut message = json!({"type": "press", "id": 7, "deck": deck, "key": self.id_of(label)});
        if let Some(ptt) = ptt {
            message["ptt"] = json!(ptt);
        }
        self.tell(message).await
    }

    async fn tell(&mut self, message: Value) -> (bool, String) {
        self.sent();
        self.hub.handle(PHONE, &message).await;
        self.settle().await;
        let sent = self.sent();
        let ack = sent.iter().find_map(|message| match message {
            Outgoing::To(_, ack) if ack["type"] == "ack" => Some(ack.clone()),
            _ => None,
        });
        let ack = ack.expect("every message gets its ack");
        let words = ack["toast"].as_str().unwrap_or_default().to_string();
        (ack["ok"] == true, words)
    }

    /// What a key says on its face now.
    fn face(&self, label: &str) -> String {
        let state = self.hub.state_message();
        let words = &state["keyWords"][self.id_of(label)]["text"];
        words.as_str().unwrap_or_default().to_string()
    }
}

fn key(label: &str, id: &str, fields: &[(&str, &str)]) -> Key {
    Key::new(label, Action::new(id, fields))
}

fn steps(label: &str, steps: Vec<Action>) -> Key {
    Key {
        body: Body::Steps(steps),
        ..Key::new(label, Action::new("wait", &[]))
    }
}

#[tokio::test]
async fn the_sound_board_plays_from_a_key_and_all_sounds_stop() {
    let mut d = desk(vec![
        key("Horn", "board.play", &[("sound", "Horn")]),
        key("Gone", "board.play", &[("sound", "Drum")]),
        key("Any", "board.random", &[("group", "Memes")]),
        key("Quiet", "board.stop", &[]),
    ])
    .await;
    assert!(d.press("Any", None).await.1.contains("No sounds yet"));
    let folder = std::env::temp_dir().join(format!("deck-more-keys-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let mut library = deck_core::sounds::Library::open(&folder);
    library.add("Horn", "horn.mp3", b"ID3").unwrap();
    let ding = library.add("Ding", "ding.mp3", b"ID3a").unwrap();
    library.set_group(&ding.id, "Memes").unwrap();
    d.hub.set_sounds(library);
    assert_eq!(
        d.press("Horn", None).await,
        said(true, "Playing Horn"),
        "by its name, into OBS"
    );
    assert_eq!(d.face("Horn"), "Playing");
    assert_eq!(
        d.press("Gone", None).await,
        said(false, "Drum isn't on the sound board any more")
    );
    assert_eq!(d.press("Any", None).await, said(true, "Playing Ding"));
    assert!(d.press("Quiet", None).await.0);
    assert_eq!(calls(&d.laptop, "stop_sound").len(), 1);
    assert_eq!(d.face("Horn"), "");
}

#[tokio::test]
async fn a_key_switches_the_deck_and_so_does_a_step() {
    let mut d = desk(vec![
        key("Here", "deck.open", &[("name", "Main")]),
        steps(
            "Play",
            vec![
                Action::new("words.set", &[("name", "Now"), ("text", "Game on")]),
                Action::new("deck.open", &[("name", "Gaming")]),
            ],
        ),
        key("Lost", "deck.open", &[("name", "Work")]),
    ])
    .await;
    assert_eq!(d.face("Here"), "On now");
    assert_eq!(
        d.press("Lost", None).await,
        said(false, "There's no deck called Work")
    );
    assert_eq!(d.press("Play", None).await, said(true, "Play: done"));
    assert_eq!(d.hub.settings().profile().name, "Gaming");
}

#[tokio::test]
async fn back_to_the_last_scene_and_a_transition_by_name() {
    let mut d = desk(vec![
        key("Back", "scene.back", &[]),
        key("Cut", "transition.set", &[("name", "Cut")]),
        key("Swirl", "transition.set", &[("name", "Swirl")]),
    ])
    .await;
    assert!(!d.press("Back", None).await.0, "nothing was on air before");
    let first = d.fake.world().current_scene.clone();
    d.fake.set_scene("BRB");
    d.settle().await;
    assert_eq!(d.face("Back"), first);
    assert!(d.press("Back", None).await.0);
    assert_eq!(d.fake.world().current_scene, first);
    assert_eq!(d.face("Back"), "BRB", "and back again");
    assert_eq!(d.press("Cut", None).await, said(true, "Transition: Cut"));
    assert_eq!(d.face("Cut"), "In use");
    assert!(!d.press("Swirl", None).await.0);
}

#[tokio::test]
async fn a_held_shortcut_comes_up_whatever_happens() {
    let mut d = desk(vec![
        key("Talk", "hotkey.hold", &[("keys", "ctrl+space")]),
        key("Lean", "hotkey.hold", &[("keys", "q")]),
    ])
    .await;
    let (down, up) = (Some("down"), Some("up"));
    // Two held at once, each let go on its own
    d.press("Talk", down).await;
    d.press("Lean", down).await;
    assert_eq!(calls(&d.laptop, "keys_down"), ["ctrl+space", "q"]);
    d.press("Talk", up).await;
    assert_eq!(calls(&d.laptop, "keys_up"), ["ctrl+space"]);
    // The phone's link drops while one is held
    d.hub.phone_gone(PHONE);
    assert_eq!(calls(&d.laptop, "keys_up"), ["ctrl+space", "q"]);
    // The deck changes under the finger: letting go still counts
    let old = json!({"type": "press", "id": 7, "deck": d.hub.deck_message()["id"], "key": d.id_of("Talk"), "ptt": "up"});
    d.press("Talk", down).await;
    d.hub.use_deck("Gaming");
    assert!(d.tell(old).await.0);
    assert_eq!(calls(&d.laptop, "keys_up").last().unwrap(), "ctrl+space");
    assert_eq!(calls(&d.laptop, "keys_up").len(), 3);
    // A plain tap, from a watch: pressed once
    d.hub.use_deck("Main");
    assert_eq!(
        d.press("Lean", None).await,
        said(true, "Pressed q"),
        "down and up"
    );
    assert_eq!(calls(&d.laptop, "keys_up").len(), 4);
    // On Windows' lock screen nothing is held
    d.laptop.set_front("LockApp.exe");
    assert!(!d.press("Talk", down).await.0);
}

#[tokio::test]
async fn a_message_reaches_the_phones_from_a_routine_too() {
    let mut d = desk(vec![]).await;
    let mut settings = d.hub.settings();
    settings.routines.push(deck_core::routines::Routine {
        id: "r".into(),
        name: "Drink".into(),
        on: true,
        when: deck_core::routines::When::Every(60),
        steps: vec![
            Action::new("value.add", &[("name", "Glasses")]),
            Action::new("message.show", &[("text", "Water, glass {glasses}")]),
        ],
        waits_while_live: false,
    });
    d.hub.change_settings(settings);
    d.sent();
    assert!(d.hub.run_routine("r").await.ok);
    let words = d.sent().into_iter().find_map(|message| match message {
        Outgoing::All(message) if message["type"] == "toast" => Some(message["text"].clone()),
        _ => None,
    });
    assert_eq!(words, Some(json!("Water, glass 1")));
}

#[tokio::test]
async fn the_desk_sign_and_the_notes_work_as_a_step() {
    let mut d = desk(vec![steps(
        "Meeting",
        vec![
            Action::new("sign.set", &[("sign", "In a meeting")]),
            Action::new("notes.mark", &[]),
        ],
    )])
    .await;
    let mut settings = d.hub.settings();
    let sign = PhoneJob::Sign("Free".into());
    settings.phone_jobs.insert("other".into(), sign);
    d.hub.change_settings(settings);
    let (ok, words) = d.press("Meeting", None).await;
    assert!(ok, "{words}");
    let settings = d.hub.settings();
    assert_eq!(
        settings.phone_jobs["other"],
        PhoneJob::Sign("In a meeting".into())
    );
    assert!(!settings.notes.is_empty());
}

#[tokio::test]
async fn a_key_says_what_it_waits_for_before_anyone_presses_it() {
    let d = desk(vec![
        key("Cut", "vmix.function", &[("function", "Cut")]),
        key("Lamp", "elgato.toggle", &[]),
        key("Mute", "call.mute", &[]),
        key("Buffer", "replay.toggle", &[]),
        key("Clock", "clock.now", &[]),
        key("Dice", "value.random", &[("from", "1 to 6")]),
    ])
    .await;
    assert_eq!(d.face("Cut"), "Set up vMix");
    assert_eq!(d.face("Lamp"), "Set up a light");
    assert_eq!(d.face("Mute"), "", "never guessed before the PC was read");
    d.hub.set_running(&["notepad.exe".into()]);
    assert_eq!(d.face("Mute"), "Open a call app");
    d.hub.set_running(&["Discord.exe".into()]);
    assert_eq!(d.face("Mute"), "");
    assert_eq!(d.face("Buffer"), "On", "as OBS says");
    assert!(!d.face("Clock").is_empty());
    assert_eq!(d.face("Dice"), "", "nothing rolled yet");
}

#[tokio::test]
async fn a_rolled_dice_stays_on_the_key() {
    let mut d = desk(vec![key("Dice", "value.random", &[("from", "1 to 6")])]).await;
    let (_, rolled) = d.press("Dice", None).await;
    assert_eq!(d.face("Dice"), rolled);
}

#[tokio::test]
async fn panic_can_set_the_desk_sign() {
    let d = desk(vec![]).await;
    let mut settings = d.hub.settings();
    let sign = PhoneJob::Sign("Live".into());
    settings.phone_jobs.insert("other".into(), sign);
    settings.panic = vec![Action::new("sign.set", &[("sign", "Free")])];
    d.hub.change_settings(settings);
    let mut d = d;
    let (ok, words) = d.tell(json!({"type": "panic", "id": 9})).await;
    assert!(ok, "{words}");
    assert_eq!(
        d.hub.settings().phone_jobs["other"],
        PhoneJob::Sign("Free".into())
    );
    tokio::time::sleep(Duration::from_millis(1)).await;
}

#[test]
fn keys_and_routines_follow_a_decks_new_name() {
    let to = |name: &str| Action::new("deck.open", &[("name", name)]);
    let mut key = Key::new("Go", to("Work"));
    key.long_press = Some(Box::new(Key::new("Other", to("Play"))));
    key.turns = vec![Key::new("Then", to("Work"))];
    let mut deck = Profile::new("Home", vec![Page::new("Main", vec![key])]);
    deck.bar = vec![Pin::Key(Key::new("Bar", to("Work")))];
    let mut settings = Settings {
        profiles: vec![deck],
        ..Settings::default()
    };
    settings.routines = vec![Routine {
        id: "r".into(),
        name: "Morning".into(),
        on: true,
        when: When::KeyOnly,
        steps: vec![to("Work")],
        waits_while_live: false,
    }];
    assert!(settings.follow_rename("deck.open", "name", "Work", "Office"));
    assert!(!settings.follow_rename("deck.open", "name", "Work", "Office"));
    let said = settings.to_json().to_string();
    assert_eq!(said.matches("\"Office\"").count(), 4, "{said}");
    assert_eq!(said.matches("\"Play\"").count(), 1, "another deck's stays");
    assert!(!said.contains("\"Work\""));
}

#[tokio::test]
async fn a_long_range_can_come_up_high() {
    let mut d = desk(vec![key(
        "Ticket",
        "value.random",
        &[("from", "1001 to 9000")],
    )])
    .await;
    let mut high = 0;
    for _ in 0..40 {
        let (ok, words) = d.press("Ticket", None).await;
        let number: i64 = words.parse().unwrap();
        assert!(ok && (1001..=9000).contains(&number), "{words}");
        high = high.max(number);
    }
    assert!(high > 2100, "the highest of 40 was {high}");
}

#[tokio::test]
async fn closing_the_app_lets_a_held_shortcut_go() {
    let mut d = desk(vec![key("Talk", "hotkey.hold", &[("keys", "ctrl+space")])]).await;
    d.press("Talk", Some("down")).await;
    d.hub.let_shortcuts_go();
    assert_eq!(calls(&d.laptop, "keys_up"), ["ctrl+space"]);
    d.hub.let_shortcuts_go();
    assert_eq!(calls(&d.laptop, "keys_up").len(), 1, "once only");
}

// Every mic at once

/// Which of the two mics are muted in OBS, and Windows' own.
fn muted(desk: &Desk) -> (bool, bool, bool) {
    let world = desk.fake.world();
    let in_windows = desk.laptop.mic_muted().unwrap();
    (world.muted["Mic/Aux"], world.muted["Guest"], in_windows)
}

/// Let OBS's word reach the hub, and what the hub does about it reach Windows.
async fn heard(desk: &mut Desk) {
    for _ in 0..20 {
        desk.settle().await;
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

#[tokio::test]
async fn mute_everywhere_is_every_mic_in_windows_and_in_obs() {
    let mut desk = desk(vec![
        key("All", "mic.all.toggle", &[]),
        key("Mute all", "mic.all.mute", &[]),
        key("Talk", "mic.push_to_talk", &[("source", "Mic/Aux")]),
    ])
    .await;
    let (ok, quiet) = ((false, false, false), (true, true, true));
    assert_eq!(muted(&desk), ok);
    // On and off with one key; what was muted before stays so
    desk.fake.set_muted("Guest", true);
    assert_eq!(
        desk.press("All", None).await,
        said(true, "Mic muted for every app")
    );
    assert_eq!(muted(&desk), quiet);
    assert_eq!(
        desk.press("All", None).await,
        said(true, "Mic on for every app")
    );
    assert_eq!(muted(&desk), (false, true, false));
    // The mic turned on by the phone's own mic key: Windows lets go too
    desk.fake.set_muted("Guest", false);
    assert!(desk.press("Mute all", None).await.0);
    assert_eq!(muted(&desk), quiet);
    assert!(desk.tell(json!({"type": "mic", "id": 8})).await.0);
    heard(&mut desk).await;
    assert_eq!(muted(&desk), (false, true, false));
    // Turned on in OBS itself: the same
    assert!(desk.press("Mute all", None).await.0);
    desk.fake.set_muted("Mic/Aux", false);
    heard(&mut desk).await;
    assert_eq!(muted(&desk), (false, true, false));
    // Push to talk while all are quiet: heard while held, all quiet again after
    assert!(desk.press("Mute all", None).await.0);
    assert!(desk.press("Talk", Some("down")).await.0);
    heard(&mut desk).await;
    assert_eq!(muted(&desk), (false, true, false));
    assert!(desk.press("Talk", Some("up")).await.0);
    heard(&mut desk).await;
    assert_eq!(muted(&desk), quiet);
}

#[tokio::test]
async fn a_pc_without_its_own_mic_mutes_the_ones_in_obs() {
    let r = rig().await;
    r.laptop.set_mic(None);
    assert_eq!(
        r.run("mic.all.toggle", &[]).await,
        said(true, "Mic muted for every app")
    );
    assert!(r.fake.world().muted["Mic/Aux"] && r.fake.world().muted["Guest"]);
    assert_eq!(
        r.run("mic.all.toggle", &[]).await,
        said(true, "Mic on for every app")
    );
    assert!(!r.fake.world().muted["Mic/Aux"] && !r.fake.world().muted["Guest"]);
    // Muted one by one, nothing remembered: "on" still means on
    r.fake.set_muted("Mic/Aux", true);
    r.fake.set_muted("Guest", true);
    assert!(r.run("mic.all.toggle", &[]).await.0);
    assert!(!r.fake.world().muted["Mic/Aux"] && !r.fake.world().muted["Guest"]);
    // Turned on in OBS while the app was closed: it stays on as the app starts again
    assert!(r.run("mic.all.mute", &[]).await.0);
    r.runner.stay_quiet().await;
    assert!(r.runner.is_quiet());
    r.fake.set_muted("Mic/Aux", false);
    r.runner.stay_quiet().await;
    assert!(!r.fake.world().muted["Mic/Aux"] && !r.runner.is_quiet());
}

#[tokio::test]
async fn panics_undo_turns_every_mic_on_again() {
    let r = rig().await;
    let steps = [Action::new("mic.all.mute", &[])];
    assert!(r.runner.panic(&steps).await.ok);
    assert_eq!(r.laptop.mic_muted(), Some(true));
    assert!(r.fake.world().muted["Guest"]);
    assert!(r.runner.can_undo());
    let undone = r.runner.undo().await;
    assert_eq!((undone.ok, undone.text.as_str()), (true, "Back as it was"));
    assert_eq!(r.laptop.mic_muted(), Some(false));
    assert!(!r.fake.world().muted["Guest"]);
    assert!(!r.runner.can_undo());
    // Muted by hand before Panic: Undo leaves that alone
    assert!(r.run("mic.all.mute", &[]).await.0);
    assert!(r.runner.panic(&steps).await.ok);
    assert!(!r.runner.can_undo());
}

#[tokio::test]
async fn quiet_mics_are_remembered_when_the_app_starts_again() {
    let folder = std::env::temp_dir().join(format!("deck-quiet-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("muted-mics.json");
    let r = rig().await;
    r.runner.remember_quiet_in(file.clone());
    assert!(!r.runner.is_quiet());
    // Muted with OBS closed: OBS's mics join as it opens, so every screen says muted
    let obs = Client::connect(&r.fake.url(), None, Events::ALL)
        .await
        .unwrap();
    r.runner.set_obs(None);
    assert!(r.run("mic.all.mute", &[]).await.0);
    assert!(!r.fake.world().muted["Mic/Aux"]);
    r.runner.set_obs(Some(Arc::new(obs)));
    r.runner.stay_quiet().await;
    assert!(r.fake.world().muted["Mic/Aux"]);
    // The next day: a new start of the app still knows why, and lets go in both places
    let obs = Client::connect(&r.fake.url(), None, Events::ALL)
        .await
        .unwrap();
    let next = Runner::new(Some(Arc::new(obs)), r.laptop.clone());
    next.remember_quiet_in(file.clone());
    assert!(next.is_quiet());
    r.fake.set_muted("Mic/Aux", false);
    next.heard_again("Mic/Aux").await;
    assert_eq!(r.laptop.mic_muted(), Some(false));
    assert!(!next.is_quiet() && !file.exists());
    // OBS gone just as it's asked: Windows is muted all the same, and known to be
    let lost = Client::connect(&r.fake.url(), None, Events::ALL)
        .await
        .unwrap();
    lost.close().await;
    next.set_obs(Some(Arc::new(lost)));
    assert!(!next.run(&Action::new("mic.all.mute", &[]), false).await.ok);
    assert!(next.is_quiet() && r.laptop.mic_muted() == Some(true));
    let obs = Client::connect(&r.fake.url(), None, Events::ALL)
        .await
        .unwrap();
    next.set_obs(Some(Arc::new(obs)));
    // Turned on in Windows by hand while OBS was closed: OBS's mic stays on
    assert!(next.run(&Action::new("mic.all.mute", &[]), false).await.ok);
    r.laptop.set_mic(Some(false));
    r.fake.set_muted("Mic/Aux", false);
    next.stay_quiet().await;
    assert!(!r.fake.world().muted["Mic/Aux"] && !next.is_quiet());
    let _ = std::fs::remove_dir_all(&folder);
}
