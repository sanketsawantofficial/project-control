//! Keys, Panic and Undo, run against the stand-in OBS and a pretend PC (the twin of
//! tests/test_actions.py).

use std::sync::Arc;
use std::time::Duration;

use deck_core::deck::Action;
use deck_core::laptop::FakeLaptop;
use deck_core::live::Vertical;
use deck_core::runner::{Outcome, Runner};
use deck_obs::fake::id;
use deck_obs::{Client, Events, FakeObs, FakeOptions};
use serde_json::json;

const MIC: &str = "Mic/Aux";

struct Rig {
    fake: FakeObs,
    obs: Arc<Client>,
    laptop: Arc<FakeLaptop>,
    runner: Runner,
}

async fn rig_with(fake: FakeObs, timeout: Duration) -> Rig {
    let obs = Arc::new(
        Client::connect(&fake.url(), None, Events::ALL)
            .await
            .unwrap(),
    );
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Runner::with_timeout(Some(obs.clone()), laptop.clone(), timeout);
    Rig {
        fake,
        obs,
        laptop,
        runner,
    }
}

async fn rig() -> Rig {
    rig_with(FakeObs::start().await.unwrap(), Duration::from_secs(2)).await
}

fn act(id: &str, fields: &[(&str, &str)]) -> Action {
    Action::new(id, fields)
}

fn done(text: &str) -> Outcome {
    Outcome::done(text)
}

fn failed(text: &str) -> Outcome {
    Outcome::failed(text)
}

impl Rig {
    async fn run(&self, action: Action) -> Outcome {
        self.runner.run(&action, false).await
    }

    fn sent(&self) -> Vec<String> {
        self.fake
            .requests()
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    }
}

fn panic_steps() -> Vec<Action> {
    vec![
        act("mute", &[("source", MIC)]),
        act("hide", &[("source", "Webcam")]),
        act("scene", &[("name", "BRB"), ("transition", "cut")]),
    ]
}

// Scenes

#[tokio::test]
async fn switches_scene() {
    let r = rig().await;
    assert_eq!(
        r.run(act("scene", &[("name", "Gameplay")])).await,
        done("Switched to Gameplay")
    );
    assert_eq!(r.fake.world().current_scene, "Gameplay");
    assert_eq!(
        r.fake.world().scene_changes,
        [("Gameplay".to_string(), "Fade".to_string())]
    );
}

#[tokio::test]
async fn a_scene_key_follows_a_rename_by_obs_id() {
    let r = rig().await;
    let outcome = r
        .run(act("scene", &[("name", "Old name"), ("uuid", &id("BRB"))]))
        .await;
    assert!(outcome.ok);
    assert_eq!(r.fake.world().current_scene, "BRB");
}

#[tokio::test]
async fn a_missing_scene_says_so() {
    let r = rig().await;
    assert_eq!(
        r.run(act("scene", &[("name", "Outro")])).await,
        failed("Outro not found in OBS")
    );
    assert_eq!(r.fake.world().current_scene, "Starting soon");
}

#[tokio::test]
async fn a_cut_shortens_the_fade_and_puts_its_length_back() {
    let r = rig().await;
    assert!(
        r.run(act("scene", &[("name", "BRB"), ("transition", "cut")]))
            .await
            .ok
    );
    let world = r.fake.world();
    assert_eq!((world.shown.as_deref(), world.shown_ms), (Some("BRB"), 50));
    assert_eq!(
        (world.transition.as_str(), world.transition_ms),
        ("Fade", 300)
    );
}

#[tokio::test]
async fn the_cut_is_found_by_kind_not_by_its_english_name() {
    let fake = FakeObs::start().await.unwrap();
    {
        let mut world = fake.world();
        world.transitions = vec![
            ("Mi stinger".into(), "obs_stinger_transition".into()),
            ("Corte".into(), "cut_transition".into()),
        ];
        world.transition = "Mi stinger".into(); // its length is its own: the Cut takes over
    }
    let r = rig_with(fake, Duration::from_secs(2)).await;
    r.run(act("scene", &[("name", "BRB"), ("transition", "cut")]))
        .await;
    assert_eq!(
        r.fake.world().scene_changes,
        [("BRB".to_string(), "Corte".to_string())]
    );
    assert_eq!(r.fake.world().transition, "Mi stinger");
}

// Sound inputs

#[tokio::test]
async fn mutes_and_unmutes() {
    let r = rig().await;
    assert_eq!(
        r.run(act("mute", &[("source", MIC)])).await,
        done("Mic muted")
    );
    assert!(r.fake.world().muted[MIC]);
    assert_eq!(
        r.run(act("unmute", &[("source", MIC)])).await,
        done("Mic on")
    );
    assert!(!r.fake.world().muted[MIC]);
}

#[tokio::test]
async fn a_toggle_says_what_obs_says() {
    let r = rig().await;
    let toggle = || act("mute.toggle", &[("source", "Desktop Audio")]);
    assert_eq!(r.run(toggle()).await.text, "Desktop Audio muted");
    assert!(r.fake.world().muted["Desktop Audio"]);
    assert_eq!(r.run(toggle()).await.text, "Desktop Audio on");
}

#[tokio::test]
async fn a_missing_source_says_so() {
    let r = rig().await;
    assert_eq!(
        r.run(act("mute", &[("source", "Guest mic")])).await,
        failed("Guest mic not found in OBS")
    );
}

#[tokio::test]
async fn volume_goes_up_and_down_in_steps_never_above_zero() {
    let r = rig().await;
    let up = act("volume.up", &[("source", MIC)]);
    assert_eq!(r.run(up.clone()).await, done("Mic/Aux: 0 dB")); // already at the top
    assert_eq!(
        r.run(act("volume.down", &[("source", MIC)])).await,
        done("Mic/Aux: -3 dB")
    );
    assert_eq!(r.run(up).await, done("Mic/Aux: 0 dB"));
}

// Showing and hiding

#[tokio::test]
async fn hides_and_shows_in_the_live_scene() {
    let r = rig().await;
    assert_eq!(
        r.run(act("hide", &[("source", "Webcam")])).await,
        done("Webcam hidden")
    );
    assert!(!r.fake.world().visible("Starting soon", "Webcam"));
    assert!(r.fake.world().visible("Gameplay", "Webcam"));
    assert_eq!(
        r.run(act("show.toggle", &[("source", "Webcam")]))
            .await
            .text,
        "Webcam showing"
    );
    assert!(r.fake.world().visible("Starting soon", "Webcam"));
}

#[tokio::test]
async fn hides_in_a_named_scene() {
    let r = rig().await;
    assert!(
        r.run(act("hide", &[("source", "Webcam"), ("scene", "Gameplay")]))
            .await
            .ok
    );
    assert!(!r.fake.world().visible("Gameplay", "Webcam"));
    assert!(r.fake.world().visible("Starting soon", "Webcam"));
}

#[tokio::test]
async fn hiding_something_not_in_the_scene_says_where() {
    let r = rig().await;
    assert_eq!(
        r.run(act("hide", &[("source", "Alerts")])).await,
        failed("Alerts not found in Starting soon")
    );
}

// Stream, recording, replay

#[tokio::test]
async fn stream_start_and_stop() {
    let r = rig().await;
    assert_eq!(
        r.run(act("stream.start", &[])).await,
        done("Stream starting")
    );
    assert!(r.fake.world().streaming);
    assert_eq!(
        r.run(act("stream.start", &[])).await,
        failed("You're already live")
    );
    assert_eq!(r.run(act("stream.stop", &[])).await, done("Stream ending"));
    assert_eq!(
        r.run(act("stream.stop", &[])).await,
        failed("You're not live")
    );
}

#[tokio::test]
async fn recording() {
    let r = rig().await;
    assert_eq!(r.run(act("record.toggle", &[])).await.text, "Recording");
    assert!(r.fake.world().recording);
    assert_eq!(
        r.run(act("record.start", &[])).await.text,
        "Already recording"
    );
    assert_eq!(
        r.run(act("record.toggle", &[])).await.text,
        "Recording stopped"
    );
    assert_eq!(r.run(act("record.stop", &[])).await.text, "Not recording");
}

#[tokio::test]
async fn saves_a_clip() {
    let r = rig().await;
    assert_eq!(r.run(act("replay.save", &[])).await, done("Clip saved"));
    assert_eq!(r.fake.world().replays_saved, 1);
}

#[tokio::test]
async fn a_clip_with_the_replay_buffer_off_says_how_to_fix_it() {
    let r = rig().await;
    r.fake.world().replay_buffer = false;
    let outcome = r.run(act("replay.save", &[])).await;
    assert!(!outcome.ok && outcome.text.contains("Replay buffer is off"));
}

#[tokio::test]
async fn studio_mode_the_virtual_camera_and_pausing_say_what_obs_did() {
    let r = rig().await;
    assert_eq!(
        r.run(act("studio.transition", &[])).await,
        failed("Studio Mode is off")
    );
    assert_eq!(
        r.run(act("studio.toggle", &[])).await,
        done("Studio Mode on")
    );
    assert_eq!(
        r.run(act("virtualcam.toggle", &[])).await,
        done("Virtual camera on")
    );
    assert_eq!(
        r.run(act("record.pause.toggle", &[])).await,
        failed("You're not recording")
    );
    r.run(act("record.start", &[])).await;
    assert_eq!(
        r.run(act("record.pause.toggle", &[])).await,
        done("Recording paused")
    );
    assert_eq!(
        r.run(act("record.pause.toggle", &[])).await,
        done("Recording again")
    );
    // A recording at Same as stream: OBS says yes and doesn't pause (beta.10's hand test
    // read "Recording again")
    r.fake.world().can_pause = false;
    let said = r.run(act("record.pause.toggle", &[])).await;
    assert!(
        !said.ok && said.text.starts_with("Can't pause: OBS"),
        "{said:?}"
    );
    assert_eq!(r.run(act("chapter.add", &[])).await, done("Moment marked"));
    let filter = act(
        "filter.toggle",
        &[("source", MIC), ("filter", "Compressor")],
    );
    assert_eq!(r.run(filter).await, done("Compressor on"));
    let missing = act("filter.toggle", &[("source", MIC), ("filter", "Reverb")]);
    assert_eq!(r.run(missing).await, failed("Reverb not found on Mic/Aux"));
}

// PC steps

#[tokio::test]
async fn pc_steps() {
    for (action, call, text) in [
        (
            act("sound", &[("file", "C:\\Sounds\\horn.wav")]),
            ("play_sound", "C:\\Sounds\\horn.wav"),
            "Playing horn.wav",
        ),
        (
            act("media", &[("key", "next")]),
            ("media", "next"),
            "Next track",
        ),
        (
            act("hotkey", &[("keys", "ctrl+shift+m")]),
            ("hotkey", "ctrl+shift+m"),
            "Pressed ctrl+shift+m",
        ),
        (
            act("website", &[("url", "https://example.com")]),
            ("open_website", "https://example.com"),
            "Website opened",
        ),
    ] {
        let r = rig().await;
        assert_eq!(r.run(action).await, done(text));
        assert_eq!(r.laptop.calls(), [(call.0.to_string(), call.1.to_string())]);
    }
}

// App keys (module 75)

const SPOTIFY: &str = "C:\\Apps\\Spotify.exe";

#[tokio::test]
async fn an_app_key_starts_the_app_only_when_it_isnt_open() {
    let r = rig().await;
    r.laptop.set_open_apps(&[]);
    assert_eq!(
        r.run(act("app", &[("path", SPOTIFY)])).await,
        done("Opened Spotify")
    );
    assert_eq!(
        r.laptop.calls(),
        [
            ("focus_app".to_string(), "spotify.exe".to_string()),
            ("open_app".to_string(), SPOTIFY.to_string())
        ]
    );
    let r = rig().await;
    r.laptop.set_open_apps(&["Spotify.exe"]);
    assert_eq!(
        r.run(act("app", &[("path", SPOTIFY)])).await,
        done("Spotify is in front"),
        "a second copy is never started"
    );
    assert!(!r.laptop.calls().iter().any(|(call, _)| call == "open_app"));
}

/// F5 alone reloads Google Slides in a browser: a slideshow key presses Ctrl+F5 there,
/// as Google's own shortcuts say, and F5 in PowerPoint
#[tokio::test]
async fn a_slideshow_starts_in_powerpoint_and_in_google_slides() {
    for (open, start, from_here) in [
        ("POWERPNT.EXE", "f5", "shift+f5"),
        ("chrome.exe", "ctrl+f5", "ctrl+shift+f5"),
    ] {
        for (id, keys) in [("present.start", start), ("present.from_here", from_here)] {
            let r = rig().await;
            r.laptop.set_open_apps(&[open]);
            assert!(r.run(act(id, &[])).await.ok, "{id} in {open}");
            let pressed: Vec<_> = r
                .laptop
                .calls()
                .into_iter()
                .filter(|(call, _)| call == "hotkey")
                .map(|(_, keys)| keys)
                .collect();
            assert_eq!(pressed, [keys], "{id} in {open}");
        }
    }
    let r = rig().await;
    r.laptop.set_open_apps(&["notepad.exe"]);
    let outcome = r.run(act("present.start", &[])).await;
    assert!(
        !outcome.ok && outcome.text.contains("isn't open"),
        "{outcome:?}"
    );
}

#[tokio::test]
async fn a_shortcut_with_no_known_program_just_opens() {
    let r = rig().await;
    let link = "C:\\Start Menu\\Music.lnk";
    assert_eq!(
        r.run(act("app", &[("path", link)])).await,
        done("Opened Music")
    );
    assert_eq!(
        r.laptop.calls(),
        [("open_app".to_string(), link.to_string())]
    );
}

#[tokio::test]
async fn bring_to_front_never_starts_the_app() {
    let r = rig().await;
    r.laptop.set_open_apps(&[]);
    let front = act("app", &[("path", SPOTIFY), ("mode", "front")]);
    assert_eq!(r.run(front.clone()).await, failed("Spotify isn't open"));
    assert!(!r.laptop.calls().iter().any(|(call, _)| call == "open_app"));
    r.laptop.set_open_apps(&["spotify.exe"]);
    assert_eq!(r.run(front).await, done("Spotify is in front"));
    let unknown = act("app", &[("path", "C:\\Music.lnk"), ("mode", "front")]);
    assert!(!r.run(unknown).await.ok, "no program, no guess");
}

#[tokio::test]
async fn open_then_switch_scene_waits_for_the_window_first() {
    let r = rig().await;
    r.laptop.set_open_apps(&[]);
    r.runner.set_window_wait(Duration::from_secs(5));
    let game = act(
        "app",
        &[
            ("path", "C:\\Games\\Racer.lnk"),
            ("mode", "scene"),
            ("scene", "Gameplay"),
            ("program", "racer.exe"),
        ],
    );
    let laptop = r.laptop.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(700)).await;
        laptop.set_open_apps(&["racer.exe"]);
    });
    assert_eq!(r.run(game).await, done("Racer is up. Gameplay is on air"));
    assert_eq!(r.fake.world().current_scene, "Gameplay");
}

#[tokio::test]
async fn no_window_or_panic_leaves_the_scene_alone() {
    let r = rig().await;
    r.laptop.set_open_apps(&[]);
    let before = r.fake.world().current_scene.clone();
    let game = act(
        "app",
        &[
            ("path", "C:\\Games\\Racer.lnk"),
            ("mode", "scene"),
            ("scene", "Gameplay"),
            ("program", "racer.exe"),
        ],
    );
    r.runner.set_window_wait(Duration::from_millis(600));
    let outcome = r.run(game.clone()).await;
    assert!(
        !outcome.ok && outcome.text.contains("didn't open"),
        "{outcome:?}"
    );
    assert_eq!(r.fake.world().current_scene, before);

    r.runner.set_window_wait(Duration::from_secs(30));
    let started = std::time::Instant::now();
    let panic = async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        r.runner.stop_steps();
    };
    let (outcome, ()) = tokio::join!(r.run(game), panic);
    assert!(!outcome.ok);
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "Panic stops the wait"
    );
    assert_eq!(r.fake.world().current_scene, before);
}

#[tokio::test]
async fn a_failed_pc_step_gives_its_reason() {
    let r = rig().await;
    r.laptop.fail("play_sound", "horn.wav isn't there any more");
    assert_eq!(
        r.run(act("sound", &[("file", "horn.wav")])).await,
        failed("horn.wav isn't there any more")
    );
}

#[tokio::test]
async fn an_app_shortcut_needs_its_app_open() {
    let r = rig().await;
    r.laptop.set_open_apps(&["obs64.exe"]);
    assert_eq!(
        r.run(act("teams.mute", &[])).await,
        failed("Teams isn't open")
    );
    r.laptop.set_open_apps(&["ms-teams.exe"]);
    assert!(r.run(act("teams.mute", &[])).await.ok);
    assert_eq!(
        r.laptop.calls().last().unwrap(),
        &("hotkey".to_string(), "ctrl+shift+m".to_string())
    );
}

#[tokio::test]
async fn the_mic_for_every_app_says_what_windows_read_back() {
    let r = rig().await;
    assert_eq!(
        r.run(act("mic.all.mute", &[])).await,
        done("Mic muted for every app")
    );
    assert_eq!(
        r.run(act("mic.all.toggle", &[])).await,
        done("Mic on for every app")
    );
    r.laptop.set_mic(None);
    r.runner.set_obs(None);
    assert_eq!(
        r.run(act("mic.all.toggle", &[])).await,
        failed("No microphone on this PC")
    );
}

#[tokio::test]
async fn pc_keys_work_with_obs_closed() {
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Runner::new(None, laptop.clone());
    assert!(
        runner
            .run(&act("media", &[("key", "next")]), false)
            .await
            .ok
    );
    assert_eq!(
        runner.run(&act("scene", &[("name", "BRB")]), false).await,
        failed("OBS is closed")
    );
}

// When OBS is gone or slow

#[tokio::test]
async fn obs_closed_is_said_plainly() {
    let r = rig().await;
    r.fake.drop_clients();
    r.obs.closed().await;
    assert_eq!(
        r.run(act("scene", &[("name", "BRB")])).await,
        failed("OBS is closed")
    );
    let panic = r.runner.panic(&[act("mute", &[("source", MIC)])]).await;
    assert!(panic.text.starts_with("OBS is closed"), "{}", panic.text);
}

#[tokio::test]
async fn a_slow_obs_is_never_reported_as_done() {
    let fake = FakeObs::with(FakeOptions {
        delay: Duration::from_millis(300),
        ..FakeOptions::default()
    })
    .await
    .unwrap();
    let r = rig_with(fake, Duration::from_millis(100)).await;
    assert_eq!(
        r.run(act("scene", &[("name", "BRB")])).await,
        failed("OBS didn't answer in time")
    );
}

#[tokio::test]
async fn going_live_waits_for_the_check_before_going_live() {
    let r = rig().await;
    r.runner.set_before_live(Arc::new(|_vertical| {
        vec![json!({"ok": false, "words": "Your mic is muted"})]
    }));
    let held = r.runner.run(&act("stream.start", &[]), false).await;
    assert_eq!(held.text, "Not live yet: Your mic is muted");
    assert_eq!(held.check.unwrap().len(), 1);
    assert!(!r.fake.world().streaming);
    assert!(
        r.runner.run(&act("stream.start", &[]), true).await.ok,
        "going anyway"
    );
}

// Keys with several steps

#[tokio::test]
async fn steps_run_in_order_and_say_each_one() {
    let r = rig().await;
    let steps = [
        act("scene", &[("name", "Starting soon")]),
        act("wait", &[("seconds", "0.1")]),
        act("stream.start", &[]),
    ];
    let mut seen = Vec::new();
    let outcome = r
        .runner
        .run_steps("Go live", &steps, |n, of, wait| seen.push((n, of, wait)))
        .await;
    assert_eq!(outcome, done("Go live: done"));
    assert_eq!(seen, [(1, 3, 0.0), (2, 3, 0.1), (3, 3, 0.0)]);
    assert!(r.fake.world().streaming);
}

#[tokio::test]
async fn steps_stop_at_the_first_that_fails() {
    let r = rig().await;
    let steps = [act("scene", &[("name", "Nope")]), act("stream.start", &[])];
    let outcome = r.runner.run_steps("Go live", &steps, |_, _, _| {}).await;
    assert_eq!(outcome, failed("Step 1 of 2: Nope not found in OBS"));
    assert!(!r.fake.world().streaming);
}

#[tokio::test]
async fn panic_stops_a_key_in_the_middle_of_its_steps() {
    let r = rig().await;
    let steps = [act("wait", &[("seconds", "5")]), act("stream.start", &[])];
    let (outcome, _) = tokio::join!(r.runner.run_steps("Go live", &steps, |_, _, _| {}), async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        r.runner.panic(&panic_steps()).await
    });
    assert_eq!(outcome, failed("Stopped by Panic at step 1 of 2"));
    assert!(!r.fake.world().streaming);
}

// Panic and Undo

#[tokio::test]
async fn panic_hides_everything_at_once() {
    let r = rig().await;
    r.fake.set_scene("Gameplay");
    let outcome = r.runner.panic(&panic_steps()).await;
    assert_eq!(
        (outcome.ok, outcome.text.as_str()),
        (true, "Hidden. Tap Undo to bring it back.")
    );
    // The sheet: one line per step, each confirmed by OBS's own answer
    assert_eq!(
        outcome.items.unwrap(),
        [
            json!({"item": 0, "words": format!("Muted {MIC}"), "ok": true}),
            json!({"item": 1, "words": "Hid Webcam", "ok": true}),
            json!({"item": 2, "words": "Cut to BRB", "ok": true}),
        ]
    );
    let world = r.fake.world();
    assert!(world.muted[MIC]);
    assert!(!world.visible("Gameplay", "Webcam"));
    assert_eq!(world.current_scene, "BRB");
    assert_eq!((world.shown.as_deref(), world.shown_ms), (Some("BRB"), 50));
    assert_eq!(
        (world.transition.as_str(), world.transition_ms),
        ("Fade", 300)
    );
    drop(world);
    assert!(r.runner.can_undo());
}

/// Real OBS can show no scene change any more once another transition is picked in the middle
/// of a fade, though it answers that each one worked (seen on OBS 30, 22 December 2026).
#[tokio::test]
async fn panic_in_the_middle_of_a_fade_hides_and_leaves_obs_working() {
    let r = rig().await;
    r.fake.set_scene("Gameplay");
    r.fake.world().transition_cursor = 0.4;
    assert!(r.runner.panic(&panic_steps()).await.ok);
    {
        let world = r.fake.world();
        assert_eq!(world.shown.as_deref(), Some("BRB"));
        assert!(!world.stuck);
        assert_eq!(
            (world.transition.as_str(), world.transition_ms),
            ("Fade", 300)
        );
    }
    assert!(r.runner.undo().await.ok);
    assert_eq!(r.fake.world().shown.as_deref(), Some("Gameplay"));
}

#[tokio::test]
async fn panic_in_the_middle_of_a_fade_hides_in_studio_mode_too() {
    let r = rig().await;
    r.fake.set_scene("Gameplay");
    {
        let mut world = r.fake.world();
        world.set_studio_mode(true);
        world.set_preview("Starting soon");
        world.transition_cursor = 0.4;
    }
    assert!(r.runner.panic(&panic_steps()).await.ok);
    let world = r.fake.world();
    assert_eq!(world.shown.as_deref(), Some("BRB"));
    assert!(!world.stuck && world.studio_mode);
    assert_eq!(world.preview_scene, "Starting soon");
    assert_eq!(world.transition_ms, 300);
}

#[tokio::test]
async fn a_key_that_cuts_in_the_middle_of_a_fade_leaves_obs_working() {
    let r = rig().await;
    r.fake.world().transition_cursor = 0.4;
    let cut = act("scene", &[("name", "BRB"), ("transition", "cut")]);
    assert!(r.runner.run(&cut, false).await.ok);
    let world = r.fake.world();
    assert_eq!(world.shown.as_deref(), Some("BRB"));
    assert!(!world.stuck && world.transition == "Fade");
}

#[tokio::test]
async fn panic_sends_its_steps_in_one_batch() {
    let r = rig().await;
    r.fake.clear_requests();
    r.runner.panic(&panic_steps()).await;
    let sent = r.sent();
    let start = sent
        .iter()
        .position(|name| name == "SetCurrentSceneTransitionDuration")
        .unwrap();
    assert_eq!(
        sent[start..start + 4],
        [
            "SetCurrentSceneTransitionDuration",
            "SetInputMute",
            "SetSceneItemEnabled",
            "SetCurrentProgramScene"
        ]
    );
}

#[tokio::test]
async fn undo_puts_back_exactly_what_was_on() {
    let r = rig().await;
    r.fake.set_scene("Gameplay");
    r.fake.set_muted("Desktop Audio", true);
    let mut steps = panic_steps();
    steps.push(act("unmute", &[("source", "Desktop Audio")]));
    r.runner.panic(&steps).await;
    assert!(!r.fake.world().muted["Desktop Audio"]);
    assert_eq!(r.runner.undo().await, done("Back as it was"));
    {
        let world = r.fake.world();
        assert_eq!(world.current_scene, "Gameplay");
        assert!(!world.muted[MIC]);
        assert!(world.muted["Desktop Audio"]);
        assert!(world.visible("Gameplay", "Webcam"));
    }
    assert!(!r.runner.can_undo());
    assert_eq!(r.runner.undo().await, failed("Nothing to undo"));
}

#[tokio::test]
async fn a_second_panic_keeps_the_first_ones_undo() {
    let r = rig().await;
    r.fake.set_scene("Gameplay");
    r.runner.panic(&panic_steps()).await;
    assert_eq!(r.fake.world().current_scene, "BRB");
    // Pressed again while still hidden
    r.runner.panic(&panic_steps()).await;
    assert_eq!(r.runner.undo().await, done("Back as it was"));
    let world = r.fake.world();
    assert_eq!(world.current_scene, "Gameplay");
    assert!(!world.muted[MIC]);
    assert!(world.visible("Gameplay", "Webcam"));
}

#[tokio::test]
async fn undo_leaves_hidden_what_was_already_hidden() {
    let r = rig().await;
    r.fake.set_item_enabled("Starting soon", "Webcam", false);
    r.fake.set_muted(MIC, true);
    r.runner.panic(&panic_steps()).await;
    r.runner.undo().await;
    assert!(!r.fake.world().visible("Starting soon", "Webcam"));
    assert!(r.fake.world().muted[MIC]);
}

#[tokio::test]
async fn panic_keeps_going_when_one_step_is_missing() {
    let r = rig().await;
    let mut steps = vec![
        act("hide", &[("source", "Alerts")]),
        act("mute", &[("source", "Guest mic")]),
    ];
    steps.extend(panic_steps());
    let outcome = r.runner.panic(&steps).await;
    assert!(!outcome.ok);
    assert!(
        outcome.text.contains("Alerts not found in Starting soon"),
        "{}",
        outcome.text
    );
    assert!(
        outcome.text.contains("Guest mic not found in OBS"),
        "{}",
        outcome.text
    );
    assert!(r.fake.world().muted[MIC]);
    assert_eq!(r.fake.world().current_scene, "BRB");
    r.runner.undo().await;
    assert!(!r.fake.world().muted[MIC]);
    assert_eq!(r.fake.world().current_scene, "Starting soon");
}

#[tokio::test]
async fn bring_back_puts_back_one_thing_and_leaves_the_rest_hidden() {
    let r = rig().await;
    r.fake.set_scene("Gameplay");
    r.runner.panic(&panic_steps()).await;
    assert_eq!(r.runner.bring_back(1).await, done("Back: Webcam"));
    {
        let world = r.fake.world();
        assert!(world.visible("Gameplay", "Webcam"));
        assert!(world.muted[MIC], "the mic stays muted");
        assert_eq!(world.current_scene, "BRB");
    }
    assert_eq!(
        r.runner.bring_back(1).await,
        failed("Nothing to bring back")
    );
    // Undo puts back the rest, and leaves the webcam as it is now
    assert_eq!(r.runner.undo().await, done("Back as it was"));
    let world = r.fake.world();
    assert_eq!(world.current_scene, "Gameplay");
    assert!(!world.muted[MIC]);
    assert!(world.visible("Gameplay", "Webcam"));
}

#[tokio::test]
async fn a_step_that_didnt_work_says_why_and_can_be_tried_again() {
    let r = rig().await;
    r.fake.set_scene("Gameplay");
    let mut steps = vec![act("mute", &[("source", "Guest mic")])];
    steps.extend(panic_steps());
    let outcome = r.runner.panic(&steps).await;
    let items = outcome.items.unwrap();
    assert_eq!(items[0]["ok"], false);
    assert_eq!(items[0]["words"], "Muted Guest mic");
    assert!(
        items[0]["problem"]
            .as_str()
            .unwrap()
            .contains("Guest mic not found in OBS"),
        "{items:?}"
    );
    assert!(items[1..].iter().all(|line| line["ok"] == true));

    // Still missing: tried again, it still says why, and what worked stays hidden
    let again = r.runner.panic_again(&[0]).await;
    assert!(!again.ok);
    assert_eq!(again.items.unwrap().len(), 1);
    assert!(r.fake.world().muted[MIC]);

    // Now it's there: tried again, it works, and Undo puts back both tries
    r.fake.rename_input("Desktop Audio", "Guest mic");
    let again = r.runner.panic_again(&[0]).await;
    assert_eq!(
        again.items.unwrap(),
        [json!({"item": 0, "words": "Muted Guest mic", "ok": true})]
    );
    assert!(r.fake.world().muted["Guest mic"]);
    assert_eq!(r.runner.undo().await, done("Back as it was"));
    let world = r.fake.world();
    assert!(!world.muted["Guest mic"] && !world.muted[MIC]);
    assert_eq!(world.current_scene, "Gameplay");
}

#[tokio::test]
async fn try_again_works_in_the_scene_that_was_on_air_before_panic() {
    let r = rig().await;
    r.fake.set_scene("Gameplay");
    // The webcam was renamed in OBS, so Panic can't find it
    r.fake.rename_input("Webcam", "Camera");
    let outcome = r.runner.panic(&panic_steps()).await;
    let items = outcome.items.unwrap();
    assert_eq!(items[1]["ok"], false, "{items:?}");
    assert_eq!(r.fake.world().current_scene, "BRB");

    // Renamed back: Try again hides it in Gameplay, not in BRB, which is on air now
    r.fake.rename_input("Camera", "Webcam");
    let again = r.runner.panic_again(&[1]).await;
    assert!(again.ok, "{}", again.text);
    assert!(!r.fake.world().visible("Gameplay", "Webcam"));
    assert_eq!(r.runner.undo().await, done("Back as it was"));
    let world = r.fake.world();
    assert_eq!(world.current_scene, "Gameplay");
    assert!(world.visible("Gameplay", "Webcam"));
    assert!(!world.muted[MIC]);
}

#[tokio::test]
async fn panic_without_steps_says_where_to_add_them() {
    let r = rig().await;
    assert_eq!(
        r.runner.panic(&[]).await,
        failed("Panic has no steps, so nothing was hidden. Add them on the PC: Deck › Panic.")
    );
}

#[tokio::test]
async fn panic_ignores_steps_it_doesnt_allow() {
    let r = rig().await;
    let outcome = r
        .runner
        .panic(&[act("stream.start", &[]), act("mute", &[("source", MIC)])])
        .await;
    assert!(outcome.ok && r.fake.world().muted[MIC]);
    assert!(!r.sent().contains(&"StartStream".to_string()));
}

#[tokio::test]
async fn panic_with_no_scene_step_leaves_the_transition_alone() {
    let r = rig().await;
    r.fake.clear_requests();
    r.runner.panic(&[act("mute", &[("source", MIC)])]).await;
    assert!(!r
        .sent()
        .iter()
        .any(|name| name.starts_with("SetCurrentSceneTransition")));
}

#[tokio::test]
async fn panic_is_fully_hidden_quickly() {
    // CLAUDE.md: Panic fully hidden under 300 ms. The stand-in answers at once, so this
    // checks our own share of it; the real figure is measured on the owner's laptop.
    let r = rig().await;
    let started = std::time::Instant::now();
    assert!(r.runner.panic(&panic_steps()).await.ok);
    assert!(
        started.elapsed() < Duration::from_millis(300),
        "{:?}",
        started.elapsed()
    );
}

// The vertical canvas

#[tokio::test]
async fn vertical_keys_need_the_plugin() {
    let r = rig().await;
    let outcome = r.run(act("vertical.stream.start", &[])).await;
    assert!(
        outcome.text.contains("Aitum Vertical plugin"),
        "{}",
        outcome.text
    );
}

#[tokio::test]
async fn panic_can_also_cut_the_vertical_stream_to_a_safe_scene() {
    let fake = FakeObs::with(FakeOptions {
        vertical: vec!["Vertical main".into(), "Vertical BRB".into()],
        ..FakeOptions::default()
    })
    .await
    .unwrap();
    let r = rig_with(fake, Duration::from_secs(2)).await;
    r.runner.set_vertical(Some(Vertical {
        scene: "Vertical main".into(),
        ..Vertical::default()
    }));
    r.fake.set_scene("Gameplay");
    let mut steps = panic_steps();
    steps.push(act("vertical.scene", &[("name", "Vertical BRB")]));
    let outcome = r.runner.panic(&steps).await;
    assert!(outcome.ok, "{}", outcome.text);
    let world = r.fake.world();
    assert_eq!(world.current_scene, "BRB");
    assert_eq!(world.vertical_scene, "Vertical BRB");
    drop(world);
    assert!(r.runner.can_undo(), "hiding keeps its Undo");
}

#[tokio::test]
async fn vertical_keys_say_what_the_plugin_confirmed() {
    let fake = FakeObs::with(FakeOptions {
        vertical: vec!["Vertical main".into(), "Vertical chat".into()],
        ..FakeOptions::default()
    })
    .await
    .unwrap();
    let r = rig_with(fake, Duration::from_secs(2)).await;
    r.runner.set_vertical(Some(Vertical {
        scene: "Vertical main".into(),
        backtrack: true,
        ..Vertical::default()
    }));
    assert_eq!(
        r.run(act("vertical.scene", &[("name", "Vertical chat")]))
            .await,
        done("Vertical: Vertical chat")
    );
    assert_eq!(
        r.run(act("vertical.scene", &[("name", "Nope")])).await,
        failed("Nope isn't a vertical scene")
    );
    assert_eq!(
        r.run(act("vertical.stream.start", &[])).await,
        done("Vertical stream starting")
    );
    assert!(r.fake.world().vertical_streaming);
    // The clip is saved only when the plugin says so (the live state passes that on)
    let (outcome, _) = tokio::join!(r.run(act("vertical.clip", &[])), async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        r.runner.clip_saved();
    });
    assert_eq!(outcome, done("Vertical clip saved"));
    assert_eq!(r.fake.world().vertical_clips, 1);
}

#[test]
fn a_snippets_fill_ins_become_the_date_time_and_day() {
    use chrono::TimeZone;
    let now = chrono::Local
        .with_ymd_and_hms(2026, 12, 4, 15, 5, 0)
        .unwrap();
    assert_eq!(
        deck_core::runner::fill_in("Sent {date} at {time}, {day}. {name} stays.", now),
        "Sent 4 December 2026 at 3:05 PM, Friday. {name} stays."
    );
}

// Macros (plan 9.4)

fn calls(r: &Rig) -> Vec<String> {
    r.laptop
        .calls()
        .into_iter()
        .map(|(call, what)| format!("{call} {what}"))
        .collect()
}

#[tokio::test]
async fn a_macro_holds_keys_and_lets_them_go() {
    let r = rig().await;
    let steps = [
        act("keys.down", &[("keys", "shift")]),
        act("text", &[("text", "hi")]),
        act("keys.up", &[("keys", "shift")]),
    ];
    let outcome = r.runner.run_steps("Shout", &steps, |_, _, _| {}).await;
    assert_eq!(outcome, done("Shout: done"));
    assert_eq!(
        calls(&r),
        ["keys_down shift", "type_text hi", "keys_up shift"]
    );
}

#[tokio::test]
async fn held_keys_are_let_go_even_when_a_step_fails() {
    let r = rig().await;
    r.laptop.fail("type_text", "No window");
    let steps = [
        act("keys.down", &[("keys", "ctrl")]),
        act("keys.down", &[("keys", "alt")]),
        act("text", &[("text", "x")]),
    ];
    let outcome = r.runner.run_steps("Oops", &steps, |_, _, _| {}).await;
    assert!(!outcome.ok);
    let all = calls(&r);
    assert_eq!(all[all.len() - 2..], ["keys_up alt", "keys_up ctrl"]);
}

#[tokio::test]
async fn repeat_runs_the_steps_above_it_again() {
    let r = rig().await;
    let steps = [
        act("hotkey", &[("keys", "f1")]),
        act("repeat", &[("times", "2")]),
        act("hotkey", &[("keys", "down")]),
        act("repeat", &[("times", "3")]),
    ];
    let mut seen = Vec::new();
    let outcome = r
        .runner
        .run_steps("Walk", &steps, |n, _, _| seen.push(n))
        .await;
    assert_eq!(outcome, done("Walk: done"));
    assert_eq!(
        calls(&r),
        [
            "hotkey f1",
            "hotkey f1",
            "hotkey down",
            "hotkey down",
            "hotkey down"
        ]
    );
    assert_eq!(seen, [1, 2, 1, 2, 3, 4, 3, 4, 3, 4]);
}

#[tokio::test]
async fn only_if_stops_quietly_when_the_program_is_not_there() {
    let r = rig().await;
    r.laptop.set_front("chrome.exe");
    r.laptop.set_open_apps(&["chrome.exe", "Zoom.exe"]);
    let front = [
        act(
            "only.if",
            &[("program", "zoom.exe"), ("when", "is in front")],
        ),
        act("hotkey", &[("keys", "alt+a")]),
    ];
    let outcome = r.runner.run_steps("Zoom mute", &front, |_, _, _| {}).await;
    assert_eq!(
        outcome,
        done("Zoom mute: stopped at step 1, zoom.exe isn't in front")
    );
    assert!(calls(&r).is_empty());
    let open = [
        act("only.if", &[("program", "zoom.exe"), ("when", "is open")]),
        act("hotkey", &[("keys", "alt+a")]),
    ];
    let outcome = r.runner.run_steps("Zoom mute", &open, |_, _, _| {}).await;
    assert_eq!(outcome, done("Zoom mute: done"));
    assert_eq!(calls(&r), ["hotkey alt+a"]);
}

#[tokio::test]
async fn values_count_up_and_steer_the_steps_after_an_only_if_a_value() {
    let r = rig().await;
    let add = |by: &str| act("value.add", &[("name", "Round"), ("by", by)]);
    // Not set yet counts as 0; empty adds 1; -1 takes one away; halves stay plain
    assert_eq!(r.runner.run(&add(""), false).await, done("Round: 1"));
    assert_eq!(r.runner.run(&add("2"), false).await, done("Round: 3"));
    assert_eq!(r.runner.run(&add("-0.5"), false).await, done("Round: 2.5"));
    assert_eq!(r.runner.run(&add("0.5"), false).await, done("Round: 3"));
    assert_eq!(r.runner.values()["round"], "3");
    assert_eq!(
        r.runner.run(&add("many"), false).await,
        failed("Add a number, like 1 or -1")
    );
    // A value that holds words isn't counted over
    let guest = act("words.set", &[("name", "Guest"), ("text", " Riya ")]);
    assert_eq!(r.runner.run(&guest, false).await, done("Guest: Riya"));
    let wrong = act("value.add", &[("name", "guest")]);
    assert_eq!(
        r.runner.run(&wrong, false).await,
        failed("guest is \"Riya\", not a number")
    );

    // Only if a value: the steps after it run only when it holds
    let only = |compare: &str, to: &str| {
        [
            act(
                "value.if",
                &[("name", "round"), ("compare", compare), ("to", to)],
            ),
            act("hotkey", &[("keys", "alt+a")]),
        ]
    };
    let cases = [
        ("is", "3", None),
        ("is", "4", Some("round is 3, not 4")),
        ("is not", "4", None),
        ("is not", "3", Some("round is 3")),
        ("is more than", "2", None),
        ("is more than", "3", Some("round is 3, not more than 3")),
        ("is less than", "10", None),
        ("is less than", "1", Some("round is 3, not less than 1")),
        ("is more than", "lots", Some("round is 3, not a number")),
    ];
    for (compare, to, stop) in cases {
        let outcome = r
            .runner
            .run_steps("Next", &only(compare, to), |_, _, _| {})
            .await;
        let want = match stop {
            None => done("Next: done"),
            Some(why) => done(&format!("Next: stopped at step 1, {why}")),
        };
        assert_eq!(outcome, want, "{compare} {to}");
    }
    assert_eq!(
        calls(&r).len(),
        4,
        "only the four that held pressed the keys"
    );

    // Steps run in order: a value set earlier in the same key counts at once,
    // words compare in any case, and a value not set yet is empty and counts as 0
    let steps = [
        act("words.set", &[("name", "mode"), ("text", "Game")]),
        act(
            "value.if",
            &[("name", "MODE"), ("compare", "is"), ("to", "game")],
        ),
        act(
            "value.if",
            &[("name", "score"), ("compare", "is"), ("to", "")],
        ),
        act(
            "value.if",
            &[("name", "score"), ("compare", "is less than"), ("to", "1")],
        ),
        act("value.add", &[("name", "score"), ("by", "5")]),
    ];
    let outcome = r.runner.run_steps("Play", &steps, |_, _, _| {}).await;
    assert_eq!(outcome, done("Play: done"));
    assert_eq!(r.runner.values()["score"], "5");
    let unset = [act(
        "value.if",
        &[("name", "lives"), ("compare", "is"), ("to", "3")],
    )];
    let outcome = r.runner.run_steps("Lives", &unset, |_, _, _| {}).await;
    assert_eq!(
        outcome,
        done("Lives: stopped at step 1, lives is not set, not 3")
    );
}

// More key types (plan 9.5)

#[tokio::test]
async fn app_volume_keys_say_what_windows_read_back() {
    let r = rig().await;
    r.laptop.set_app_level("spotify.exe", 50);
    let up = r
        .runner
        .run(&act("app.volume.up", &[("program", "Spotify.exe")]), false)
        .await;
    assert_eq!(up, done("Spotify.exe at 60%"));
    let mute = r
        .runner
        .run(
            &act("app.mute.toggle", &[("program", "spotify.exe")]),
            false,
        )
        .await;
    assert_eq!(mute, done("spotify.exe muted"));
    let none = r
        .runner
        .run(&act("app.volume.down", &[("program", "game.exe")]), false)
        .await;
    assert_eq!(none, failed("game.exe isn't playing sound"));
}

#[tokio::test]
async fn window_keys_press_windows_own_shortcuts() {
    let r = rig().await;
    for (id, keys) in [
        ("work.minimize", "win+down"),
        ("work.minimize_all", "win+m"),
        ("work.close_window", "alt+f4"),
        ("work.sound_output", "win+ctrl+v"),
    ] {
        let outcome = r.runner.run(&act(id, &[]), false).await;
        assert!(outcome.ok, "{id}: {outcome:?}");
        assert_eq!(r.laptop.calls().last().unwrap().1, keys);
    }
    // Close the window asks the phone for a long press
    assert!(
        deck_core::actions::action_type("work.close_window")
            .unwrap()
            .hold
    );
}

#[tokio::test]
async fn clock_keys_never_run_as_a_step() {
    let r = rig().await;
    let outcome = r.runner.run(&act("counter", &[]), false).await;
    assert!(!outcome.ok);
}

// Other streaming apps (plan 9.6)

#[tokio::test]
async fn a_vmix_key_runs_its_function_and_says_what_vmix_said() {
    let r = rig().await;
    let key = act(
        "vmix.function",
        &[("function", "Fade"), ("input", "Camera 1")],
    );
    assert_eq!(
        r.runner.run(&key, false).await,
        failed("Set up vMix in Settings › Other apps")
    );
    let vmix = deck_apps::fake::FakeVmix::start(&["Camera 1"]).await;
    let mut at = std::collections::BTreeMap::new();
    at.insert("vmix".to_string(), format!("127.0.0.1:{}", vmix.at.port));
    r.runner.set_connections(at);
    assert_eq!(r.runner.run(&key, false).await, done("vMix: Fade done"));
    let wrong = act("vmix.function", &[("function", "Cut"), ("input", "Nope")]);
    assert_eq!(
        r.runner.run(&wrong, false).await,
        failed("vMix said no: Input not found")
    );
    assert_eq!(vmix.asked()[0], "/api/?Function=Fade&Input=Camera%201");
    // A closed vMix is named
    let mut at = std::collections::BTreeMap::new();
    at.insert("vmix".to_string(), "127.0.0.1:9".to_string());
    r.runner.set_connections(at);
    let closed = r.runner.run(&key, false).await;
    assert!(closed.text.starts_with("vMix isn't open"), "{closed:?}");
}

#[tokio::test]
async fn a_streamlabs_key_signs_in_with_the_pcs_token() {
    let r = rig().await;
    let fake = deck_apps::fake::FakeStreamlabs::start("secret", &["Game", "BRB"]).await;
    let mut at = std::collections::BTreeMap::new();
    at.insert(
        "streamlabs".to_string(),
        format!("127.0.0.1:{}", fake.at.port),
    );
    r.runner.set_connections(at.clone());
    let scene = act("streamlabs.scene", &[("name", "BRB")]);
    assert_eq!(
        r.runner.run(&scene, false).await,
        failed("Streamlabs Desktop needs its token")
    );
    at.insert("streamlabs.token".to_string(), "secret".to_string());
    r.runner.set_connections(at);
    assert_eq!(
        r.runner.run(&scene, false).await,
        done("BRB on air in Streamlabs")
    );
    let replay = r
        .runner
        .run(&act("streamlabs.replay.save", &[]), false)
        .await;
    assert_eq!(replay, done("Streamlabs saved a replay"));
}

// Apps with no account (plan 9.7)

fn at(pairs: &[(&str, String)]) -> std::collections::BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect()
}

#[tokio::test]
async fn an_elgato_key_says_what_the_light_says() {
    let r = rig().await;
    let light = deck_apps::fake::FakeElgato::start(false, 30).await;
    r.runner
        .set_connections(at(&[("elgato", format!("127.0.0.1:{}", light.at.port))]));
    let toggle = r.runner.run(&act("elgato.toggle", &[]), false).await;
    assert_eq!(toggle, done("Light on, 30%"));
    let dimmer = r.runner.run(&act("elgato.dimmer", &[]), false).await;
    assert_eq!(dimmer, done("Light on, 20%"));
}

#[tokio::test]
async fn a_home_assistant_key_uses_the_pcs_token() {
    let r = rig().await;
    let home = deck_apps::fake::FakeHomeAssistant::start("t0k").await;
    let place = format!("127.0.0.1:{}", home.at.port);
    let key = act(
        "homeassistant.service",
        &[("service", "light.toggle"), ("entity", "light.desk")],
    );
    r.runner
        .set_connections(at(&[("homeassistant", place.clone())]));
    assert_eq!(
        r.runner.run(&key, false).await,
        failed("Home Assistant needs its token")
    );
    r.runner.set_connections(at(&[
        ("homeassistant", place),
        ("homeassistant.token", "t0k".into()),
    ]));
    assert_eq!(r.runner.run(&key, false).await, done("light.desk is on"));
    // Never from a phone: it can reach doors and plugs
    assert!(
        deck_core::actions::action_type("homeassistant.service")
            .unwrap()
            .laptop_only
    );
}

#[tokio::test]
async fn hue_keys_switch_a_room_once_the_bridge_is_paired() {
    let r = rig().await;
    let bridge = deck_apps::fake::FakeHue::start().await;
    let place = format!("127.0.0.1:{}", bridge.at.port);
    let toggle = act("hue.toggle", &[("room", "Desk")]);
    r.runner.set_connections(at(&[("hue", place.clone())]));
    assert_eq!(
        r.runner.run(&toggle, false).await,
        failed("Pair the Hue Bridge first: press its round button, then Pair")
    );
    r.runner.set_connections(at(&[
        ("hue", place),
        ("hue.token", deck_apps::fake::FakeHue::USER.into()),
    ]));
    assert_eq!(r.runner.run(&toggle, false).await, done("Desk off"));
    let everything = act("hue.on", &[]);
    assert_eq!(
        r.runner.run(&everything, false).await,
        done("All lights on")
    );
    let scene = act("hue.scene", &[("scene", "Relax"), ("room", "Living room")]);
    assert_eq!(
        r.runner.run(&scene, false).await,
        done("Relax in Living room")
    );
    assert!(bridge.rooms.lock().unwrap().iter().all(|room| room.1));
}

#[tokio::test]
async fn a_voicemeeter_key_says_what_voicemeeter_read_back() {
    let r = rig().await;
    let mute = act("voicemeeter.mute", &[("channel", "Input 1")]);
    let closed = r.runner.run(&mute, false).await;
    assert!(closed.text.contains("VoiceMeeter isn't open"), "{closed:?}");
    r.laptop.open_voicemeeter();
    assert_eq!(r.runner.run(&mute, false).await, done("Input 1 muted"));
    let down = act("voicemeeter.gain.down", &[("channel", "Output 2")]);
    assert_eq!(r.runner.run(&down, false).await, done("Output 2 at -3 dB"));
    assert_eq!(r.laptop.calls().last().unwrap().1, "Bus[1] down");
}

// Other streaming apps (plan 6.69)

#[tokio::test]
async fn panic_goes_through_another_app_when_obs_is_closed() {
    let laptop = Arc::new(FakeLaptop::new());
    let runner = Runner::new(None, laptop);
    let steps = [act("scene", &[("name", "BRB"), ("transition", "cut")])];
    assert_eq!(
        runner.panic(&steps).await,
        failed("OBS is closed. Nothing was hidden.")
    );
    let vmix = deck_apps::fake::FakeVmix::start(&["BRB"]).await;
    let streamlabs = deck_apps::fake::FakeStreamlabs::start("secret", &["Game", "Away"]).await;
    let connections = at(&[
        ("vmix", format!("127.0.0.1:{}", vmix.at.port)),
        ("streamlabs", format!("127.0.0.1:{}", streamlabs.at.port)),
        ("streamlabs.token", "secret".into()),
    ]);
    runner.set_connections(connections.clone());
    // Neither is live: nothing to hide, and nothing guessed
    assert!(runner.other_apps_live().await.is_empty());
    vmix.set_live(true);
    streamlabs.set_live(true);
    assert_eq!(
        runner.other_apps_live().await,
        ["vMix", "Streamlabs Desktop"]
    );
    // Live without a safe scene: said in words
    let said = runner.panic(&steps).await;
    assert!(
        !said.ok && said.text.contains("set its safe scene"),
        "{said:?}"
    );
    let mut connections = connections;
    connections.insert("vmix.safe".into(), "BRB".into());
    connections.insert("streamlabs.safe".into(), "Away".into());
    runner.set_connections(connections);
    assert_eq!(
        runner.panic(&steps).await,
        done("vMix cut to BRB; Streamlabs Desktop cut to Away")
    );
    assert!(vmix
        .asked()
        .contains(&"/api/?Function=CutDirect&Input=BRB".to_string()));
}

#[tokio::test]
async fn the_check_reads_every_app_that_is_set_up_and_changes_nothing() {
    use deck_apps::fake::{FakeElgato, FakeHomeAssistant, FakeStreamlabs, FakeVmix};
    let r = rig().await;
    // Nothing set up and no VoiceMeeter: nothing to check
    assert_eq!(r.runner.check_other_apps().await, []);
    let vmix = FakeVmix::start(&["BRB"]).await;
    let streamlabs = FakeStreamlabs::start("s3", &["Game"]).await;
    let light = FakeElgato::start(false, 30).await;
    let home = FakeHomeAssistant::start("h0").await;
    r.laptop.open_voicemeeter();
    r.runner.set_connections(at(&[
        ("vmix", format!("127.0.0.1:{}", vmix.at.port)),
        ("vmix.safe", "BRB".into()),
        ("streamlabs", format!("127.0.0.1:{}", streamlabs.at.port)),
        ("streamlabs.token", "s3".into()),
        ("streamlabs.safe", "Away".into()),
        ("elgato", format!("127.0.0.1:{}", light.at.port)),
        ("homeassistant", format!("127.0.0.1:{}", home.at.port)),
        ("homeassistant.token", "h0".into()),
    ]));
    let checks = r.runner.check_other_apps().await;
    let names: Vec<&str> = checks.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "vMix",
            "Streamlabs Desktop",
            "The Elgato light",
            "Home Assistant",
            "VoiceMeeter"
        ]
    );
    assert!(checks[0].ok, "{:?}", checks[0]);
    assert_eq!(
        checks[0].words,
        "vMix 27 answered. It's not live. Panic's safe input BRB is there"
    );
    // A wrong safe scene fails that app's check, and says which scene
    assert!(!checks[1].ok);
    assert!(
        checks[1].words.contains("no scene named Away"),
        "{:?}",
        checks[1]
    );
    assert!(checks[2].ok && checks[3].ok && checks[4].ok, "{checks:?}");
    // Read only: nothing was switched, started or flipped
    assert!(vmix.asked().iter().all(|path| path == "/api"));
    assert!(!streamlabs
        .calls()
        .iter()
        .any(|call| call.contains("makeSceneActive") || call.contains("toggle")));
    assert_eq!(*light.state.lock().unwrap(), (false, 30));
    assert!(home.asked().iter().all(|asked| asked.method == "GET"));
    assert!(r.laptop.calls().is_empty(), "{:?}", r.laptop.calls());
}

#[tokio::test]
async fn the_check_says_when_an_app_is_closed_or_its_place_is_wrong() {
    let r = rig().await;
    r.runner.set_connections(at(&[
        ("vmix", "127.0.0.1:9".into()),
        ("homeassistant", "127.0.0.1:9".into()),
    ]));
    let checks = r.runner.check_other_apps().await;
    assert_eq!(checks.len(), 2);
    assert!(
        !checks[0].ok && checks[0].words.starts_with("vMix isn't open"),
        "{checks:?}"
    );
    // Home Assistant with no token is refused before anything is sent
    assert!(
        !checks[1].ok && checks[1].words.contains("needs its token"),
        "{checks:?}"
    );
}

#[tokio::test]
async fn the_obs_check_reads_its_version_scenes_and_the_safe_scene() {
    let r = rig().await;
    let check = r.runner.check_obs(Some("BRB")).await;
    assert!(check.ok, "{check:?}");
    assert_eq!(
        check.words,
        "OBS 32.0.0 answered. 5 scenes. Panic's safe scene BRB is there"
    );
    let check = r.runner.check_obs(Some("Away")).await;
    assert!(
        !check.ok
            && check
                .words
                .ends_with("OBS has no scene named Away for Panic")
    );
    assert_eq!(
        r.runner.check_obs(None).await.words,
        "OBS 32.0.0 answered. 5 scenes"
    );
    let closed = Runner::new(None, r.laptop.clone());
    let check = closed.check_obs(None).await;
    assert!(
        !check.ok && check.words.starts_with("OBS isn't connected"),
        "{check:?}"
    );
}

#[tokio::test]
async fn the_lights_card_reads_and_switches_each_light() {
    let r = rig().await;
    assert!(!r.runner.has_lights(), "nothing set up");
    assert!(r.runner.lights().await.is_empty());
    let light = deck_apps::fake::FakeElgato::start(true, 40).await;
    let bridge = deck_apps::fake::FakeHue::start().await;
    r.runner.set_connections(at(&[
        ("elgato", format!("127.0.0.1:{}", light.at.port)),
        ("hue", format!("127.0.0.1:{}", bridge.at.port)),
        ("hue.token", deck_apps::fake::FakeHue::USER.into()),
    ]));
    assert!(r.runner.has_lights());
    let lights = r.runner.lights().await;
    let shown: Vec<(String, bool, u8, String)> = lights
        .iter()
        .map(|l| (l.name.clone(), l.on, l.level, l.problem.clone()))
        .collect();
    assert_eq!(
        shown,
        vec![
            ("Elgato light".into(), true, 40, String::new()),
            ("Desk".into(), true, 39, String::new()),
            ("Living room".into(), false, 79, String::new()),
        ],
        "each as it says it is: the Hue rooms by name, brightness out of 100"
    );
    // A press on the card runs as that light's key does
    assert_eq!(
        r.runner.light("hue", "Desk", "toggle").await,
        done("Desk off")
    );
    assert!(
        !bridge.rooms.lock().unwrap()[0].1,
        "Desk is off at the bridge"
    );
    assert_eq!(
        r.runner.light("elgato", "", "dimmer").await,
        done("Light on, 30%")
    );
    assert!(!r.runner.light("elgato", "", "explode").await.ok);
    let lights = r.runner.lights().await;
    assert!(!lights[1].on, "read back off");
    // A light that doesn't answer says so, never on or off
    r.runner
        .set_connections(at(&[("elgato", "127.0.0.1:1".into())]));
    let lights = r.runner.lights().await;
    assert_eq!(lights.len(), 1);
    assert!(lights[0].problem.starts_with("Didn't answer"));
}

#[tokio::test]
async fn light_bars_set_a_lamps_level_and_warmth() {
    let r = rig().await;
    let light = deck_apps::fake::FakeElgato::start(true, 40).await;
    let bridge = deck_apps::fake::FakeHue::start().await;
    r.runner.set_connections(at(&[
        ("elgato", format!("127.0.0.1:{}", light.at.port)),
        ("hue", format!("127.0.0.1:{}", bridge.at.port)),
        ("hue.token", deck_apps::fake::FakeHue::USER.into()),
    ]));
    // The Elgato light's level, then off at 0, then its warmth
    assert_eq!(
        r.runner
            .set_light("elgato", "", "level", Some(70), None)
            .await,
        done("Light on, 70%")
    );
    assert_eq!(
        r.runner
            .set_light("elgato", "", "level", Some(0), None)
            .await,
        done("Light off")
    );
    assert!(
        r.runner
            .set_light("elgato", "", "warmth", Some(100), None)
            .await
            .ok
    );
    let lights = r.runner.lights().await;
    assert_eq!(
        lights[0].warmth,
        Some(100),
        "as cool as it goes, as the light says"
    );
    assert!(!lights[0].on);
    // A Hue room's level at the bridge, and on and off from the bar's button
    assert_eq!(
        r.runner
            .set_light("hue", "Living room", "level", Some(50), None)
            .await,
        done("Living room 50%")
    );
    assert_eq!(
        bridge.rooms.lock().unwrap()[1],
        ("Living room".into(), true, 127)
    );
    assert_eq!(
        r.runner
            .set_light("hue", "Desk", "level", None, Some(false))
            .await,
        done("Desk off")
    );
    assert!(!bridge.rooms.lock().unwrap()[0].1);
    assert!(
        !r.runner
            .set_light("hue", "Attic", "level", Some(10), None)
            .await
            .ok
    );
    // A tap on a light bar on the PC turns it on or off
    let tap = r.runner.run(&act("elgato.level", &[]), false).await;
    assert_eq!(tap, done("Light on, 70%"), "back on at the level it had");
}

/// Beta.10's hand test: "OBS said no: Replay buffer is not available." told nobody what to do.
#[tokio::test]
async fn obs_reasons_people_meet_say_what_to_do() {
    let r = rig().await;
    r.fake.world().refusals.insert(
        "SaveReplayBuffer".into(),
        (604, "Replay buffer is not available.".into()),
    );
    let outcome = r.runner.run(&act("replay.save", &[]), false).await;
    assert!(!outcome.ok);
    assert!(
        outcome.text.contains("Settings › Output › Replay Buffer"),
        "{}",
        outcome.text
    );
    // A reason we don't know stays in OBS's own words
    r.fake
        .world()
        .refusals
        .insert("SaveReplayBuffer".into(), (604, "Something new.".into()));
    let outcome = r.runner.run(&act("replay.save", &[]), false).await;
    assert_eq!(outcome.text, "OBS said no: Something new.");
}
