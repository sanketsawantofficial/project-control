//! Every mic at once, in Windows and in OBS, and the way back.
//!
//! Windows' own mute alone wasn't enough: OBS often listens to another mic than Windows'
//! own, so that one stayed live; and where it is the same mic, every screen went on saying
//! "Mic on" (hand test, 24 Dec).

use std::path::PathBuf;

use serde_json::json;

use super::{lock, Fail, Outcome, RequestError, Runner, Step, Value};
use crate::live;

/// What "Mute the mic everywhere" did that nothing has taken back yet. Kept in a file too:
/// a mic muted as the stream ended still finds its way back after the PC was off.
#[derive(Default)]
pub(super) struct Quiet {
    /// The mics it muted in OBS; `None` when nothing is quiet because of it.
    muted: Option<Vec<String>>,
    /// Panic did it, so its Undo takes it back.
    by_panic: bool,
    file: Option<PathBuf>,
}

impl Runner {
    /// Where to remember it, and what was remembered there.
    pub fn remember_quiet_in(&self, file: PathBuf) {
        let mut quiet = lock(&self.quiet);
        quiet.muted = std::fs::read(&file)
            .ok()
            .and_then(|text| serde_json::from_slice(&text).ok());
        quiet.file = Some(file);
    }

    /// Whether every mic is quiet because of that key.
    pub fn is_quiet(&self) -> bool {
        lock(&self.quiet).muted.is_some()
    }

    fn set_quiet(&self, muted: Option<Vec<String>>) {
        let mut quiet = lock(&self.quiet);
        if let Some(file) = &quiet.file {
            // A file that can't be written only means a restart forgets
            let _ = match &muted {
                Some(names) => {
                    crate::store::write_whole_file(file, json!(names).to_string().as_bytes())
                }
                None => std::fs::remove_file(file),
            };
        }
        quiet.by_panic &= muted.is_some();
        quiet.muted = muted;
    }

    /// Panic made every mic quiet: its Undo takes that back.
    pub(super) fn panic_made_it_quiet(&self) {
        lock(&self.quiet).by_panic = true;
    }

    pub(super) fn is_quiet_by_panic(&self) -> bool {
        lock(&self.quiet).by_panic
    }

    /// The sources in OBS of these kinds: the ones in its audio settings, by their slots
    /// there, then the ones added to scenes.
    pub(super) async fn sounds_in_obs(
        &self,
        slots: &[&str],
        kinds: &[&[&str]],
    ) -> Result<Vec<String>, RequestError> {
        let special = self.call("GetSpecialInputs", json!({})).await?;
        let mut names: Vec<String> = slots
            .iter()
            .filter_map(|slot| special[*slot].as_str())
            .filter(|name| !name.is_empty())
            .map(String::from)
            .collect();
        let listed = self.call("GetInputList", json!({})).await?;
        for name in kinds
            .iter()
            .flat_map(|kinds| live::inputs_of(&listed, kinds))
        {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        Ok(names)
    }

    async fn mics_in_obs(&self) -> Result<Vec<String>, RequestError> {
        self.sounds_in_obs(&["mic1", "mic2", "mic3", "mic4"], &[&live::MIC_KINDS])
            .await
    }

    async fn is_on(&self, mic: &str) -> Result<bool, RequestError> {
        let answer = self.call("GetInputMute", json!({"inputName": mic})).await?;
        Ok(answer["inputMuted"].as_bool() == Some(false))
    }

    /// Mute the mics that are on in OBS, and keep their names for the way back.
    async fn quiet_in_obs(&self) -> Result<(), RequestError> {
        let mut muted = lock(&self.quiet).muted.clone().unwrap_or_default();
        if self.has_obs() {
            for mic in self.mics_in_obs().await? {
                if self.is_on(&mic).await? {
                    self.call(
                        "SetInputMute",
                        json!({"inputName": mic, "inputMuted": true}),
                    )
                    .await?;
                    if !muted.contains(&mic) {
                        muted.push(mic);
                    }
                }
            }
        }
        self.set_quiet(Some(muted));
        Ok(())
    }

    /// "mute", "unmute" or "toggle" every mic. The ones that were muted in OBS before stay
    /// so afterwards.
    pub(super) async fn mics_everywhere(&self, change: &str) -> Step {
        let _one = self.quieting.lock().await;
        let windows = self.laptop.mic_everywhere(change);
        if matches!(windows, Ok(Some(true))) {
            // Before OBS is asked: even if it doesn't answer, the way back is known
            let muted = lock(&self.quiet).muted.clone().unwrap_or_default();
            self.set_quiet(Some(muted));
        }
        let mics = if self.has_obs() {
            self.mics_in_obs().await?
        } else {
            Vec::new()
        };
        let mute = match (change, &windows) {
            ("mute", _) => true,
            ("unmute", _) => false,
            // Which way a toggle went is Windows' to say; without a mic there, OBS's
            (_, Ok(Some(muted))) => *muted,
            _ => {
                let mut any_on = false;
                for mic in &mics {
                    any_on |= self.is_on(mic).await?;
                }
                any_on
            }
        };
        if mute {
            self.quiet_in_obs().await?;
        } else {
            // Without a mic in Windows it's all up to OBS: then every one there, when nothing
            // is remembered
            let muted = match lock(&self.quiet).muted.clone() {
                None if matches!(windows, Ok(None)) => mics.clone(),
                muted => muted.unwrap_or_default(),
            };
            for mic in mics.iter().filter(|mic| muted.contains(mic)) {
                self.call(
                    "SetInputMute",
                    json!({"inputName": mic, "inputMuted": false}),
                )
                .await?;
            }
            self.set_quiet(None);
        }
        // What Windows read back, never what was asked
        let muted = match windows.map_err(Fail::Laptop)? {
            None if mics.is_empty() => {
                self.set_quiet(None);
                return Ok(Outcome::failed("No microphone on this PC"));
            }
            None => mute,
            Some(muted) => muted,
        };
        Ok(Outcome::done(if muted {
            "Mic muted for every app"
        } else {
            "Mic on for every app"
        }))
    }

    /// A mic was turned on in OBS, by a key, the phone, Undo or in OBS itself: Windows lets
    /// go too, or nobody would hear it while every screen says it's on.
    pub async fn heard_again(&self, mic: &str) {
        let _one = self.quieting.lock().await;
        if !self.is_quiet() || !matches!(self.is_on(mic).await, Ok(true)) {
            return;
        }
        if self.laptop.mic_everywhere("unmute").is_ok() {
            self.set_quiet(None);
        }
    }

    /// OBS opened while every mic is quiet: its mics too, so what the screens say is true.
    /// Not when somebody turned one on meanwhile, in Windows, or in OBS where Windows has no
    /// mic.
    pub async fn stay_quiet(&self) {
        let _one = self.quieting.lock().await;
        if !self.is_quiet() {
            return;
        }
        let still = match self.laptop.mic_muted() {
            Some(muted) => muted,
            None => {
                let mut any_on = false;
                for mic in self.mics_in_obs().await.unwrap_or_default() {
                    any_on |= matches!(self.is_on(&mic).await, Ok(true));
                }
                !any_on
            }
        };
        if still {
            let _ = self.quiet_in_obs().await;
        } else {
            self.set_quiet(None);
        }
    }
}

/// The name of a source OBS says was just turned on.
pub fn turned_on(event: &str, data: &Value) -> Option<String> {
    (event == "InputMuteStateChanged" && data["inputMuted"].as_bool() == Some(false))
        .then(|| data["inputName"].as_str().map(String::from))?
}
