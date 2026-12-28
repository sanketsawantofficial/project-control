//! Every key action, pressed once (production plan 8.26): each one of the actions the
//! editor offers, and each one that left the list but still works in older decks, runs through the runner against the stand-in OBS and a pretend PC, and
//! must answer in time with words a person can read. A key that does nothing at all,
//! or an action the runner never learned, fails here before anyone presses it.

use std::sync::Arc;
use std::time::{Duration, Instant};

use deck_core::actions::{FieldKind, ACTIONS, KEY_ONLY, MEDIA_KEYS, OLD_ACTIONS};
use deck_core::deck::Action;
use deck_core::laptop::FakeLaptop;
use deck_core::runner::Runner;
use deck_obs::fake::DEFAULT_SCENES;
use deck_obs::{Client, Events, FakeObs};

/// A value a person could have typed or picked for each kind of field.
fn sample(kind: FieldKind) -> &'static str {
    match kind {
        FieldKind::Scene | FieldKind::VerticalScene => DEFAULT_SCENES[0],
        FieldKind::Source => "Mic/Aux",
        FieldKind::Hidden | FieldKind::Sign | FieldKind::Routine => "",
        FieldKind::Cut => "cut",
        FieldKind::Filter => "Blur",
        FieldKind::File => "C:\\Sounds\\airhorn.mp3",
        FieldKind::Media => MEDIA_KEYS[0],
        FieldKind::Keys => "ctrl+shift+m",
        FieldKind::Path => "C:\\Apps\\notepad.exe",
        FieldKind::Url => "http://192.168.1.20/light",
        FieldKind::Text => "Hello",
        FieldKind::Seconds => "0.1",
        FieldKind::AppMode => "open",
        FieldKind::Minutes => "1",
        FieldKind::Times => "2",
        FieldKind::Program => "notepad.exe",
        FieldKind::When => "is open",
        FieldKind::Name => "Camera 1",
        FieldKind::Channel => "Input 1",
        FieldKind::Compare => "is more than",
        FieldKind::Amount => "-1",
        FieldKind::Private => "on",
        // A bar key's options are left to their usual feel; an on/off key turns it over
        FieldKind::BarOption | FieldKind::Turn | FieldKind::SoundGroup => "",
        FieldKind::Transition => "Fade",
        FieldKind::MediaJob => "start again",
        FieldKind::Level => "40",
        FieldKind::BoardSound => "Airhorn",
        FieldKind::Deck => "Main",
    }
}

/// Actions the runner leaves to others on purpose: the hub runs these keys itself
/// (push to talk holds the mic; the clip number and the sign answer the phone), and
/// Repeat and Only if steer the steps around them (tests/runner.rs runs them as steps).
const RUN_ELSEWHERE: [&str; 15] = [
    "mic.push_to_talk",
    "number.clips",
    "sign.set",
    "message.show",
    "board.play",
    "board.random",
    "board.stop",
    "deck.open",
    "scene.back",
    "transition.set",
    "pc.restart",
    "pc.shutdown",
    "repeat",
    "only.if",
    "value.if",
];

#[tokio::test]
async fn every_action_answers_in_time_with_words() {
    let fake = FakeObs::start().await.unwrap();
    let obs = Arc::new(
        Client::connect(&fake.url(), None, Events::ALL)
            .await
            .unwrap(),
    );
    let laptop = Arc::new(FakeLaptop::new());
    laptop.set_open_apps(&["notepad.exe", "powerpnt.exe", "zoom.exe", "discord.exe"]);
    let runner = Runner::with_timeout(Some(obs), laptop, Duration::from_secs(2));

    let mut problems = Vec::new();
    for kind in ACTIONS.iter().chain(OLD_ACTIONS) {
        let fields: Vec<(&str, &str)> = kind
            .fields
            .iter()
            .map(|field| (field.name, sample(field.kind)))
            .collect();
        let action = Action::new(kind.id, &fields);
        let started = Instant::now();
        let outcome =
            tokio::time::timeout(Duration::from_secs(8), runner.run(&action, false)).await;
        let Ok(outcome) = outcome else {
            problems.push(format!("{}: no answer in 8 s", kind.id));
            continue;
        };
        let words = outcome.text.trim();
        if words.is_empty() {
            problems.push(format!("{}: answered with no words", kind.id));
        }
        let elsewhere = KEY_ONLY.contains(&kind.id) || RUN_ELSEWHERE.contains(&kind.id);
        if words.contains("can't do") && !elsewhere {
            problems.push(format!("{}: the runner doesn't know it ({words})", kind.id));
        }
        if started.elapsed() > Duration::from_secs(6) {
            problems.push(format!("{}: took {:?}", kind.id, started.elapsed()));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(ACTIONS.len() >= 185, "{} actions", ACTIONS.len());
    for id in RUN_ELSEWHERE {
        assert!(
            ACTIONS.iter().any(|kind| kind.id == id),
            "{id} is no longer an action"
        );
    }
}
