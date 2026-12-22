//! Efficiency mode: the app rests only while nothing waits on it, and wakes at once.

use std::sync::Arc;
use std::time::{Duration, Instant};

use deck_app::rest::{may_rest, Rest, AFTER};
use deck_app::view::{PhoneView, View};
use serde_json::json;

fn quiet() -> View {
    let mut view = View::default();
    let mut settings = (*view.settings).clone();
    settings.mini_deck = false;
    settings.mic_light = "off".into();
    settings.chat_overlay = "off".into();
    view.settings = Arc::new(settings);
    view.state = json!({"live": false});
    view
}

#[test]
fn it_rests_only_when_nothing_waits_on_it() {
    assert!(may_rest(&quiet(), false));
    assert!(!may_rest(&quiet(), true), "its window is open");

    let mut view = quiet();
    view.phones = vec![PhoneView {
        id: "p1".into(),
        name: "Phone".into(),
        connected: true,
        paired: 0,
        seen: 0,
        health: None,
    }];
    assert!(!may_rest(&view, false), "a phone's press must be quick");
    view.phones[0].connected = false;
    assert!(may_rest(&view, false), "a paired phone that isn't here");

    let mut view = quiet();
    view.obs.connected = true;
    assert!(!may_rest(&view, false), "Panic and Mic Guard may be needed");

    for state in [
        json!({"live": true}),
        json!({"recording": true}),
        json!({"otherLive": ["vmix"]}),
        json!({"keyWords": {"k1": {"text": "4:10", "timeLeft": 80}}}),
    ] {
        let mut view = quiet();
        view.state = state.clone();
        assert!(!may_rest(&view, false), "{state}");
    }

    let mut view = quiet();
    let mut settings = (*view.settings).clone();
    settings.mini_deck = true;
    view.settings = Arc::new(settings);
    assert!(!may_rest(&view, false), "the mini deck is on the screen");
}

#[test]
fn it_goes_to_rest_slowly_and_wakes_at_once() {
    let mut rest = Rest::default();
    let start = Instant::now();
    assert_eq!(rest.look(true, start), None);
    assert_eq!(rest.look(true, start + AFTER / 2), None);
    // Something happens: the wait starts again
    assert_eq!(rest.look(false, start + AFTER / 2), None);
    assert_eq!(rest.look(true, start + AFTER), None);
    assert_eq!(rest.look(true, start + AFTER * 2), Some(true));
    assert_eq!(rest.look(true, start + AFTER * 3), None, "told once");
    let moment = start + AFTER * 3 + Duration::from_millis(1);
    assert_eq!(rest.look(false, moment), Some(false), "at once");
    assert_eq!(rest.look(false, moment), None);
}
