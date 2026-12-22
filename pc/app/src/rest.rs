//! When the app may rest (Windows' Efficiency mode, the green leaf in Task Manager): only
//! while its window is hidden, no phone is connected, OBS is closed, nothing is live
//! anywhere and nothing of the app's own is on the screen. Resting lowers the app's
//! priority, and a key press, Panic and Mic Guard must never wait for that, so it goes to
//! rest slowly and wakes at once.
//!
//! Routines and timers go on while it rests: they're looked at as often as before. A
//! countdown that is running keeps it awake all the same, since someone is waiting for it.

use std::time::{Duration, Instant};

use serde_json::Value;

use crate::view::View;

/// How long everything has to be quiet first.
pub const AFTER: Duration = Duration::from_secs(30);

/// Whether nothing waits on the app now. `window_open`: its window is on the screen.
pub fn may_rest(view: &View, window_open: bool) -> bool {
    let settings = &view.settings;
    let on_screen = window_open
        || settings.mini_deck
        || settings.mic_light != "off"
        || settings.chat_overlay != "off";
    let phones = view.phones.iter().any(|phone| phone.connected)
        || view.asking.is_some()
        || view.pairing.is_some();
    let live = view.state["live"] == true
        || view.state["recording"] == true
        || view.state["otherLive"]
            .as_array()
            .is_some_and(|others| !others.is_empty());
    let counting = view.state["keyWords"]
        .as_object()
        .is_some_and(|keys| keys.values().any(|key| key["timeLeft"] != Value::Null));
    !on_screen && !phones && !view.obs.connected && !live && !counting && view.alerts.is_empty()
}

/// Resting or not, and since when it could.
#[derive(Debug, Default)]
pub struct Rest {
    quiet_since: Option<Instant>,
    resting: bool,
}

impl Rest {
    /// Look again. Some(true): go to rest now; Some(false): wake now; None: no change.
    pub fn look(&mut self, may: bool, now: Instant) -> Option<bool> {
        if !may {
            self.quiet_since = None;
            return std::mem::take(&mut self.resting).then_some(false);
        }
        let since = *self.quiet_since.get_or_insert(now);
        if self.resting || now.duration_since(since) < AFTER {
            return None;
        }
        self.resting = true;
        Some(true)
    }
}
