//! The sound board and Mix page: which sounds play, how loud, and what stops them.

use super::*;

impl Hub {
    /// Open the sound board; every phone hears its list.
    pub fn set_sounds(&self, library: crate::sounds::Library) {
        *self.inner.sounds.lock().unwrap_or_else(|e| e.into_inner()) = Some(library);
        self.sounds_changed();
    }

    /// Change the board (add, rename, volume, remove) and tell every phone.
    pub fn change_sounds<T>(
        &self,
        change: impl FnOnce(&mut crate::sounds::Library) -> T,
    ) -> Option<T> {
        let result = {
            let mut sounds = self.inner.sounds.lock().unwrap_or_else(|e| e.into_inner());
            sounds.as_mut().map(change)
        };
        self.sounds_changed();
        result
    }

    /// Read the board (for the PC's Sounds page).
    pub fn with_sounds<T>(&self, read: impl FnOnce(&crate::sounds::Library) -> T) -> Option<T> {
        self.inner
            .sounds
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .map(read)
    }

    pub(super) fn sounds_message(&self) -> Option<Value> {
        self.with_sounds(|library| json!({"type": "sounds", "sounds": library.info()}))
    }

    pub(super) fn sounds_changed(&self) {
        if let Some(message) = self.sounds_message() {
            self.send(Outgoing::All(message));
        }
        // The board's level rides on the state
        self.send_state();
    }

    /// Play a board sound, for a phone or the PC's own Sounds page.
    pub async fn play_sound(&self, id: &str) -> Outcome {
        self.play_sound_as(id, false).await
    }

    /// Hear a sound before using it: into OBS for the streamer's headphones only, as in
    /// the phone's test mode, so viewers never hear a preview (or on the PC when OBS is
    /// closed, when nothing is going out).
    pub async fn listen_to_sound(&self, id: &str) -> Outcome {
        self.play_sound_as(id, true).await
    }

    pub(super) async fn play_sound_as(&self, id: &str, preview: bool) -> Outcome {
        let found = self.with_sounds(|library| {
            library.get(id).map(|sound| {
                (
                    library.path(sound),
                    sound.name.clone(),
                    library.loudness(sound),
                    sound.start_ms,
                    sound.plays_for_ms(),
                    library.both,
                    sound.fade,
                    library.duck,
                )
            })
        });
        let Some((path, name, loudness, start_ms, plays_for, both, fade, duck)) = found.flatten()
        else {
            return Outcome::failed("That sound isn't on the board any more");
        };
        // A double tap plays once
        let now = std::time::Instant::now();
        // A second tap on the sound that's playing stops it (plan 5.17)
        let playing_this = {
            let mut state = self.state();
            let recent = state.last_play.as_ref().is_some_and(|(last, at)| {
                last == id
                    && now.duration_since(*at)
                        < std::time::Duration::from_millis(crate::sounds::SHORT_WAIT_MS)
            });
            let playing = !recent
                && state.now_playing.as_ref().is_some_and(|(now, _)| now == id)
                && state
                    .live
                    .as_ref()
                    .is_some_and(|live| live.state().board_playing);
            if playing {
                state.last_play = None;
            }
            playing
        };
        if playing_this {
            let outcome = self.inner.runner.stop_board_sound().await;
            return if outcome.ok {
                Outcome::done(format!("Stopped {name}"))
            } else {
                outcome
            };
        }
        let (on_laptop, test, source, play, desktop) = {
            let mut state = self.state();
            let again = state.last_play.as_ref().is_some_and(|(last, at)| {
                last == id
                    && now.duration_since(*at)
                        < std::time::Duration::from_millis(crate::sounds::SHORT_WAIT_MS)
            });
            if again {
                return Outcome::done(format!("Playing {name}"));
            }
            state.last_play = Some((id.to_string(), now));
            // Play both: while the first source plays, the next sound goes to the second
            let first_busy = state
                .live
                .as_ref()
                .is_some_and(|live| live.state().board_sources[0]);
            let [first, second] = crate::sounds::board_sources();
            let which = usize::from(both && first_busy);
            let source = if which == 1 { second } else { first };
            state.plays[which] += 1;
            let play = (which, state.plays[which]);
            let desktop = state
                .live
                .as_ref()
                .and_then(|live| live.state().desktop.clone());
            (
                state.settings.sounds_on_laptop,
                state.sound_test || preview,
                source,
                play,
                desktop,
            )
        };
        // Into OBS, a fading sound starts silent and comes up
        let into_obs = !on_laptop || test;
        let fades = fade && into_obs;
        let first = if fades { 0.0 } else { loudness };
        let outcome = self
            .inner
            .runner
            .play_board_sound(&path, &name, first, on_laptop, test, &source, start_ms)
            .await;
        if outcome.ok {
            // Shown as playing only once OBS says the board's source started
            self.state().now_playing = Some((id.to_string(), name));
            if duck && into_obs && !test {
                if let Some(desktop) = desktop {
                    self.duck(&desktop).await;
                }
            }
            if fades || plays_for.is_some() {
                let hub = self.clone();
                tokio::spawn(async move {
                    hub.follow_sound(play, source, loudness, fades, plays_for)
                        .await;
                });
            }
        }
        outcome
    }

    /// While a sound plays: fade it in, then fade it out and stop it at its trimmed end
    /// (or, untrimmed, fade it out at the file's end, as OBS says). Each step first checks
    /// that no newer play took the source.
    pub(super) async fn follow_sound(
        &self,
        play: (usize, u64),
        source: String,
        loudness: f64,
        fades: bool,
        plays_for: Option<u64>,
    ) {
        use crate::sounds::{FADE_MS, FADE_STEPS};
        use std::time::Duration;
        let step = Duration::from_millis(FADE_MS / FADE_STEPS);
        let still = |hub: &Hub| hub.state().plays[play.0] == play.1;
        let obs = || self.inner.runner.obs_client();
        let mut played = 0;
        if fades {
            for n in 1..=FADE_STEPS {
                tokio::time::sleep(step).await;
                let (Some(obs), true) = (obs(), still(self)) else {
                    return;
                };
                let mul = loudness * n as f64 / FADE_STEPS as f64;
                let _ = crate::sounds::set_volume(&obs, &source, mul).await;
            }
            played = FADE_MS;
        }
        // How long it plays: the trim, or the file's length from where it started
        let length = match plays_for {
            Some(ms) => Some(ms),
            None if fades => match obs() {
                Some(obs) => crate::sounds::length_of(&obs, &source).await,
                None => None,
            },
            None => None,
        };
        let Some(length) = length else {
            return;
        };
        let fade_out = if fades { FADE_MS.min(length) } else { 0 };
        let wait = length.saturating_sub(played + fade_out);
        tokio::time::sleep(Duration::from_millis(wait)).await;
        if fades {
            for n in (0..FADE_STEPS).rev() {
                let (Some(obs), true) = (obs(), still(self)) else {
                    return;
                };
                let mul = loudness * n as f64 / FADE_STEPS as f64;
                let _ = crate::sounds::set_volume(&obs, &source, mul).await;
                tokio::time::sleep(step).await;
            }
        }
        if plays_for.is_some() && still(self) {
            self.inner.runner.stop_board_source(&source).await;
        }
    }

    /// Quieter music: turn OBS's desktop sound down while the board plays, once.
    pub(super) async fn duck(&self, desktop: &str) {
        if self.state().ducked.is_some() {
            return;
        }
        let Some(obs) = self.inner.runner.obs_client() else {
            return;
        };
        let Some(before) = crate::sounds::volume_of(&obs, desktop).await else {
            return;
        };
        {
            let mut state = self.state();
            if state.ducked.is_some() {
                return;
            }
            state.ducked = Some((desktop.to_string(), before));
        }
        let _ = crate::sounds::set_volume(&obs, desktop, before * crate::sounds::DUCK_TO).await;
    }

    /// Once the board is quiet, put the desktop sound back where it was.
    pub(super) fn unduck_when_quiet(&self) {
        let back = {
            let mut state = self.state();
            let playing = state
                .live
                .as_ref()
                .is_some_and(|live| live.state().board_playing);
            if playing {
                return;
            }
            state.ducked.take()
        };
        let (Some((desktop, before)), Some(obs)) = (back, self.inner.runner.obs_client()) else {
            return;
        };
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(async move {
                let _ = crate::sounds::set_volume(&obs, &desktop, before).await;
            });
        }
    }

    /// A board source that finished forgets its file (plan 6.32): OBS keeps a media
    /// source's file and plays it when it next opens, so the last sound would play by
    /// itself. Skipped when a newer sound already took the source.
    pub(super) fn empty_board_source(&self, which: usize, play: u64) {
        let Some(obs) = self.inner.runner.obs_client() else {
            return;
        };
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let hub = self.clone();
        runtime.spawn(async move {
            let still = {
                let state = hub.state();
                state.plays[which] == play
                    && !state
                        .live
                        .as_ref()
                        .is_some_and(|live| live.state().board_sources[which])
            };
            if still {
                let source = crate::sounds::board_sources()[which].clone();
                let _ = obs
                    .call(
                        "SetInputSettings",
                        json!({"inputName": source, "inputSettings": {"local_file": ""}, "overlay": true}),
                    )
                    .await;
            }
        });
    }

    /// Stop the board's sound.
    pub async fn stop_sound(&self) -> Outcome {
        self.inner.runner.stop_board_sound().await
    }

    /// The sound board's own level (final design, Sounds sideways): the phones' bar for
    /// every sound at once, as the PC's Sounds page sets it.
    pub(super) fn with_sounds_level(&self, mut state: Value) -> Value {
        if let Some(level) = self.with_sounds(|library| library.master) {
            state["soundsLevel"] = json!(level);
        }
        state
    }

    /// The board sound with this name, by its id.
    pub(super) fn sound_named(&self, name: &str) -> Option<String> {
        self.with_sounds(|library| {
            let found = library.sounds.iter().find(|sound| sound.name == name);
            found.map(|sound| sound.id.clone())
        })
        .flatten()
    }

    /// One of the board's sounds at random, from this group (or all of them), and not the
    /// one picked last while there's another.
    pub(super) fn random_sound(&self, group: &str) -> Option<String> {
        let last = self.state().last_random.clone();
        let mut ids: Vec<String> = self.with_sounds(|library| {
            library
                .sounds
                .iter()
                .filter(|sound| group.is_empty() || sound.group.eq_ignore_ascii_case(group))
                .map(|sound| sound.id.clone())
                .collect()
        })?;
        if ids.len() > 1 {
            ids.retain(|id| *id != last);
        }
        let mut bytes = [0u8; 8];
        getrandom::fill(&mut bytes).ok()?;
        if ids.is_empty() {
            return None;
        }
        let picked = ids.swap_remove(crate::giveaway::pick(u64::from_le_bytes(bytes), ids.len()));
        self.state().last_random = picked.clone();
        Some(picked)
    }
}
