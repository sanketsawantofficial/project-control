use std::collections::BTreeMap;
use std::sync::Arc;

use deck_app::tray_alerts::{news, Seen};
use deck_app::view::{ObsView, PhoneView, View};
use deck_core::deck::Settings;
use serde_json::json;

fn view(live: bool, obs: bool, phone: bool) -> View {
    View {
        state: json!({"live": live}),
        obs: ObsView {
            connected: obs,
            ..ObsView::default()
        },
        phones: vec![PhoneView {
            id: "p1".into(),
            name: "Asus".into(),
            connected: phone,
            paired: 0,
            seen: 0,
        }],
        settings: Arc::new(Settings::default()),
        ..View::default()
    }
}

#[test]
fn mic_guard_always_pops_up_once() {
    let before = Seen::of(&view(false, true, true));
    let mut now = view(false, true, true);
    now.alerts = BTreeMap::from([(
        "mic_guard".to_string(),
        "You're talking while muted".to_string(),
    )]);
    assert_eq!(
        news(&before, &now),
        [(
            "Mic Guard".to_string(),
            "You're talking while muted".to_string()
        )]
    );
    assert!(
        news(&Seen::of(&now), &now).is_empty(),
        "said once, not every second"
    );
}

#[test]
fn a_lost_phone_or_obs_pops_up_only_while_live() {
    let live = Seen::of(&view(true, true, true));
    let said = news(&live, &view(true, false, false));
    let titles: Vec<&str> = said.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(
        titles,
        ["OBS Studio stopped answering", "Asus lost its link"]
    );
    let off_air = Seen::of(&view(false, true, true));
    assert!(news(&off_air, &view(false, false, false)).is_empty());
}

#[test]
fn settings_turn_off_only_the_obs_pop_up() {
    let live = Seen::of(&view(true, true, true));
    let mut now = view(true, false, false);
    now.settings = Arc::new(Settings {
        alert_obs: false,
        ..Settings::default()
    });
    let said = news(&live, &now);
    assert_eq!(said.len(), 1, "a lost phone always says so while live");
    assert_eq!(said[0].0, "Asus lost its link");
}
