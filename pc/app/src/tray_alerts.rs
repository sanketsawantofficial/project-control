//! What the tray says while the window is closed (module 69): a pop-up, without a sound
//! (OBS could broadcast it), when Mic Guard or the stream's health warns, and, while live, when a phone loses
//! its link or OBS stops answering, or OBS saves a clip. Settings can turn off OBS's and
//! the clips'; Mic Guard's and a lost phone's always show while live.

use std::collections::BTreeSet;

use crate::view::View;

/// What was true at the last look, to tell what is new.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    alerts: BTreeSet<String>,
    obs: bool,
    phones: BTreeSet<String>,
    live: bool,
    /// Clips OBS saved in the stream that's live now.
    clips: usize,
    /// The last message a Show a message step sent, by its count.
    message: u64,
}

/// The stream that's live now, if OBS says so.
fn live_recap(view: &View) -> Option<&deck_core::recap::Recap> {
    if !crate::words::live_any(&view.state) {
        return None;
    }
    view.recaps.first().filter(|recap| recap.ended.is_none())
}

impl Seen {
    pub fn of(view: &View) -> Seen {
        Seen {
            alerts: view.alerts.keys().cloned().collect(),
            obs: view.obs.connected,
            phones: view
                .phones
                .iter()
                .filter(|phone| phone.connected)
                .map(|phone| phone.id.clone())
                .collect(),
            live: crate::words::live_any(&view.state),
            clips: live_recap(view).map_or(0, |recap| recap.clips.len()),
            message: view.message.as_ref().map_or(0, |message| message.serial),
        }
    }
}

/// A mode with quiet alerts is on (final design, Settings › Modes): only Mic Guard's
/// pop-ups show meanwhile.
pub fn quiet(view: &View) -> bool {
    view.mode.as_deref().is_some_and(|id| {
        view.settings
            .modes
            .iter()
            .any(|mode| mode.id == id && mode.quiet)
    })
}

/// The pop-ups to show now, as (title, words), given what was seen before.
pub fn news(before: &Seen, view: &View) -> Vec<(String, String)> {
    let mut said = Vec::new();
    for (kind, text) in &view.alerts {
        if !before.alerts.contains(kind) {
            let stream = deck_core::health::is_stream(kind);
            if stream && quiet(view) {
                continue;
            }
            let title = if stream { "Stream health" } else { "Mic Guard" };
            said.push((title.to_string(), text.clone()));
        }
    }
    if quiet(view) {
        return said;
    }
    let settings = &view.settings;
    if before.live && settings.alert_obs && before.obs && !view.obs.connected {
        said.push((
            "OBS Studio stopped answering".to_string(),
            "Your keys wait until it's back. Open OBS to see what happened.".to_string(),
        ));
    }
    if before.live {
        for phone in &view.phones {
            if before.phones.contains(&phone.id) && !phone.connected {
                said.push((
                    format!("{} lost its link", phone.name),
                    "Panic still works here: Ctrl+Alt+P.".to_string(),
                ));
            }
        }
    }
    said
}

/// The words a Show a message step sent since the last look: your own, so they show
/// whatever is quiet and whether the window is open or not.
pub fn new_message(before: &Seen, view: &View) -> Option<String> {
    let message = view.message.as_ref()?;
    (message.serial > before.message).then(|| message.text.clone())
}

/// A clip OBS saved since the last look, while live: (title, words, the file), so a
/// click on the pop-up can show it in its folder. The newest only: one pop-up at a time.
pub fn new_clip(before: &Seen, view: &View) -> Option<(String, String, String)> {
    if !view.settings.alert_clips || view.settings.quiet_mode || quiet(view) {
        return None;
    }
    let recap = live_recap(view)?;
    if recap.clips.len() <= before.clips {
        return None;
    }
    let clip = recap.clips.last()?;
    let words = if clip.from.is_empty() {
        clip.name.clone()
    } else {
        format!("{}. Click to show it in its folder.", clip.name)
    };
    Some(("Clip saved".to_string(), words, clip.from.clone()))
}
