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
            health: None,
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

#[test]
fn a_clip_saved_while_live_pops_up_once_with_its_file() {
    use deck_app::tray_alerts::new_clip;
    use deck_core::recap::Recap;
    let mut now = view(true, true, true);
    now.recaps = vec![Recap::new(1_000)];
    let before = Seen::of(&now);
    assert_eq!(new_clip(&before, &now), None);
    now.recaps[0].clip(1_060, r"C:\Videos\Replay 2026-12-04 21-30-05.mkv");
    assert_eq!(
        new_clip(&before, &now),
        Some((
            "Clip saved".to_string(),
            "Replay 2026-12-04 21-30-05. Click to show it in its folder.".to_string(),
            r"C:\Videos\Replay 2026-12-04 21-30-05.mkv".to_string()
        ))
    );
    assert_eq!(new_clip(&Seen::of(&now), &now), None, "said once");
    let mut quiet = (*now.settings).clone();
    quiet.alert_clips = false;
    now.settings = Arc::new(quiet);
    assert_eq!(new_clip(&before, &now), None, "turned off in Settings");
    let mut off_air = view(false, true, true);
    off_air.recaps = vec![Recap::new(1_000)];
    off_air.recaps[0].clip(1_060, "a.mkv");
    assert_eq!(new_clip(&before, &off_air), None, "only while live");
}

#[test]
fn the_stream_s_health_pops_up_under_its_own_title() {
    let before = Seen::of(&view(true, true, true));
    let mut now = view(true, true, true);
    now.alerts = BTreeMap::from([(
        deck_core::health::DROPPED.to_string(),
        "Dropping frames: 4.0% in the last 10 seconds.".to_string(),
    )]);
    assert_eq!(
        news(&before, &now),
        [(
            "Stream health".to_string(),
            "Dropping frames: 4.0% in the last 10 seconds.".to_string()
        )]
    );
}
