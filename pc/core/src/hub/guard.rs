//! Mic Guard: the mic's level, the warning, its buttons, the mic test, and the fixes offered.

use super::*;

impl Hub {
    /// The mic's latest level in dB: OBS's meter while OBS is open, Windows' otherwise.
    pub fn mic_level(&self) -> Option<f64> {
        let state = self.state();
        match &state.live {
            Some(live) => live.mic_level(),
            None => state.windows.level,
        }
    }

    /// Whether Windows' mic should be read now: OBS is closed and Mic Guard is on.
    pub fn wants_windows_mic(&self) -> bool {
        let state = self.state();
        state.live.is_none() && state.settings.mic_guard.on
    }

    /// One reading of Windows' own mic while OBS is closed: its level (0 to 1) and
    /// whether Windows has it muted, or `None` when there is no mic. Only a number:
    /// nothing is recorded. Talking while Windows has the mic muted raises Mic Guard's
    /// alert; unmuting clears it. While OBS is open, OBS's mute counts instead.
    pub fn windows_mic(&self, now: f64, reading: Option<(f64, bool)>) {
        let alert = {
            let mut state = self.state();
            let on = state.live.is_none() && state.settings.mic_guard.on;
            let threshold = state.settings.mic_guard.threshold_db;
            let windows = &mut state.windows;
            windows.guard.detector.threshold_db = threshold;
            windows.level = reading.map(|(level, _)| to_db(level));
            match reading {
                Some((level, muted)) if on => {
                    if let Some(seconds) = windows.pause_for.take() {
                        windows.guard.pause_until(now + seconds);
                    }
                    windows.guard.set_muted(muted);
                    let heard = windows.guard.feed(now, to_db(level)).is_some();
                    if heard && !windows.alert {
                        windows.alert = true;
                        Some(windows_alert(&windows.call))
                    } else if !muted && windows.alert {
                        windows.alert = false;
                        Some(alert_message(&Alert::Cleared { kind: "mic_guard" }))
                    } else {
                        None
                    }
                }
                _ => {
                    windows.guard.reset();
                    if std::mem::take(&mut windows.alert) {
                        Some(alert_message(&Alert::Cleared { kind: "mic_guard" }))
                    } else {
                        None
                    }
                }
            }
        };
        if let Some(alert) = alert {
            self.send(Outgoing::All(alert));
        }
    }

    /// The call program open on the PC, looked at every few seconds. A change goes to
    /// the phones: the tablet's Work panel shows the call, its time and call notes.
    pub fn set_call(&self, call: Option<String>) {
        {
            let mut state = self.state();
            if state.windows.call == call {
                return;
            }
            state.windows.call_since = if call.is_some() { unix_now() } else { 0 };
            state.windows.call = call;
        }
        self.send_state();
    }

    /// The tablet's Mic and camera (final design, "Tablet: Meetings"): the open call
    /// program's own mute and camera shortcuts, one after the other. The call apps don't
    /// tell other programs whether either is on, so both turn the other way.
    /// One of the call app's own shortcuts, for Home's This call (final design, Home in a
    /// meeting): raise hand or leave, in whichever call program is open.
    pub(super) async fn call_step(&self, what: &str) -> Outcome {
        let call = self.state().windows.call.clone();
        let Some(app) = call else {
            return Outcome::failed("No call is open on the PC");
        };
        let prefix = match app.as_str() {
            "Zoom" => "zoom",
            "Google Meet" | "Meet" => "meet",
            _ => "teams",
        };
        if !matches!(what, "hand" | "leave") {
            return Outcome::failed("That isn't something This call can do");
        }
        if what == "leave" && prefix == "meet" {
            return Outcome::failed("Meet has no shortcut to leave: use its red button");
        }
        let outcome = self
            .inner
            .runner
            .run(&Action::new(&format!("{prefix}.{what}"), &[]), false)
            .await;
        if !outcome.ok {
            return outcome;
        }
        Outcome::done(match what {
            "hand" => format!("Hand raised or lowered in {app}"),
            _ => format!("Asked {app} to leave the call"),
        })
    }

    pub(super) async fn call_both(&self) -> Outcome {
        let call = self.state().windows.call.clone();
        let Some(app) = call else {
            return Outcome::failed("No call is open on the PC");
        };
        let prefix = match app.as_str() {
            "Zoom" => "zoom",
            "Google Meet" | "Meet" => "meet",
            _ => "teams",
        };
        for what in ["mute", "camera"] {
            let step = Action::new(&format!("{prefix}.{what}"), &[]);
            let outcome = self.inner.runner.run(&step, false).await;
            if !outcome.ok {
                return outcome;
            }
        }
        Outcome::done(format!("Mic and camera switched in {app}"))
    }

    /// While Mic Guard's talking alert shows, the phones get "your voice right now": a
    /// level in dB, about five times a second, so the meter moves as you speak. A
    /// number only; nothing is recorded.
    pub fn voice_tick(&self) {
        let level = {
            let state = self.state();
            let obs_alert = state
                .live
                .as_ref()
                .is_some_and(|live| live.alerts().contains_key("mic_guard"));
            if !obs_alert && !state.windows.alert {
                return;
            }
            match state.live.as_ref() {
                Some(live) if obs_alert => live.mic_level(),
                _ => state.windows.level,
            }
        };
        if let Some(db) = level {
            self.send(Outgoing::All(
                json!({"type": "voice", "db": (db * 10.0).round() / 10.0}),
            ));
        }
    }

    pub(super) async fn mic_guard(&self, message: &Value) -> Outcome {
        match message["answer"].as_str().unwrap_or_default() {
            "meant_it" => self.meant_it(),
            "quiet" => {
                let cleared = match self.state().live.as_mut() {
                    Some(live) => live.quiet_on_purpose(),
                    None => Vec::new(),
                };
                for alert in cleared {
                    self.send(Outgoing::All(alert_message(&alert)));
                }
                Outcome::done("Mic Guard asks again in 5 minutes")
            }
            "unmute" => self.guard_unmute().await,
            "pause" => self.pause_guard(),
            "resume" => self.resume_guard(),
            "mic_settings" => self.open_mic_settings().await,
            _ => Outcome::failed("The PC app doesn't know that answer yet. Update it."),
        }
    }

    pub(super) fn meant_it(&self) -> Outcome {
        let cleared = {
            let mut state = self.state();
            match state.live.as_mut() {
                Some(live) => live.meant_it(),
                None => {
                    // OBS is closed: the alert came from Windows' mic
                    let windows = &mut state.windows;
                    windows.guard.meant_it();
                    if std::mem::take(&mut windows.alert) {
                        vec![Alert::Cleared { kind: "mic_guard" }]
                    } else {
                        Vec::new()
                    }
                }
            }
        };
        for alert in cleared {
            self.send(Outgoing::All(alert_message(&alert)));
        }
        Outcome::done("")
    }

    /// A silent mic: open the mic's own settings window in OBS, on the PC, to pick the
    /// right device. Nothing on the stream changes.
    pub(super) async fn open_mic_settings(&self) -> Outcome {
        let mic = {
            let state = self.state();
            state.live.as_ref().map(|live| live.state().mic.clone())
        };
        match mic {
            None => Outcome::failed("OBS is closed"),
            Some(None) => Outcome::failed("OBS has no mic set up"),
            Some(Some(mic)) => match self
                .inner
                .runner
                .call_obs("OpenInputPropertiesDialog", json!({"inputName": mic}))
                .await
            {
                Ok(_) => Outcome::done("The mic's settings are open in OBS, on your PC"),
                Err(error) => Outcome::failed(error.to_string()),
            },
        }
    }

    /// Unmute from the warning. Done only once OBS (or Windows) says the mic is on.
    pub(super) async fn guard_unmute(&self) -> Outcome {
        let mic = {
            let state = self.state();
            state.live.as_ref().map(|live| live.state().mic.clone())
        };
        match mic {
            Some(Some(mic)) => {
                let outcome = self
                    .inner
                    .runner
                    .run(&Action::new("unmute", &[("source", &mic)]), false)
                    .await;
                if !outcome.ok {
                    return outcome;
                }
                self.settled(|live| !live.state().mic_muted).await;
                let still = self
                    .state()
                    .live
                    .as_ref()
                    .is_some_and(|live| live.state().mic_muted);
                if still {
                    Outcome::failed("Didn't work: OBS still has your mic muted")
                } else {
                    Outcome::done("Unmuted")
                }
            }
            Some(None) => Outcome::failed("OBS has no mic to unmute"),
            // OBS is closed: Windows' own mute
            None => {
                self.inner
                    .runner
                    .run(&Action::new("mic.all.unmute", &[]), false)
                    .await
            }
        }
    }

    /// Mic Guard says nothing for 10 minutes, then turns back on by itself.
    pub fn pause_guard(&self) -> Outcome {
        let cleared = {
            let mut state = self.state();
            state.guard_paused_until = Some(unix_now() + GUARD_PAUSE_SECONDS);
            let mut cleared = match state.live.as_mut() {
                Some(live) => live.pause_guard(GUARD_PAUSE_SECONDS as f64),
                None => Vec::new(),
            };
            let windows = &mut state.windows;
            windows.pause_for = Some(GUARD_PAUSE_SECONDS as f64);
            windows.guard.reset();
            if std::mem::take(&mut windows.alert) {
                cleared.push(Alert::Cleared { kind: "mic_guard" });
            }
            cleared
        };
        for alert in cleared {
            self.send(Outgoing::All(alert_message(&alert)));
        }
        self.send_state();
        Outcome::done("Mic Guard paused for 10 minutes")
    }

    /// Mic Guard back on now.
    pub fn resume_guard(&self) -> Outcome {
        {
            let mut state = self.state();
            state.guard_paused_until = None;
            if let Some(live) = state.live.as_mut() {
                live.resume_guard();
            }
            state.windows.pause_for = None;
            state.windows.guard.resume();
        }
        self.send_state();
        Outcome::done("Mic Guard is on")
    }

    /// Seconds Mic Guard stays paused, if it is.
    pub fn guard_paused_left(&self) -> Option<u64> {
        paused_left(&self.state())
    }

    /// The Mic button on the phone's bar: mute or unmute the mic Mic Guard watches.
    pub(super) async fn mic(&self) -> Outcome {
        let mic = {
            let state = self.state();
            let Some(live) = state.live.as_ref() else {
                return Outcome::failed("OBS is closed");
            };
            live.state().mic.clone()
        };
        let Some(mic) = mic else {
            return Outcome::failed("No mic found in OBS");
        };
        let action = Action::new("mute.toggle", &[("source", &mic)]);
        self.inner.runner.run(&action, false).await
    }

    /// The check's mic test (flow review item 44): listen to OBS's mic level for
    /// [`precheck::MIC_TEST_SECONDS`] while the person says a few words, then say how it
    /// sounded. Only levels are read, nothing is recorded.
    pub async fn mic_test(&self) -> Outcome {
        if let Err(stopped) = self.start_mic_test() {
            return stopped;
        }
        tokio::time::sleep(Duration::from_secs(precheck::MIC_TEST_SECONDS)).await;
        self.finish_mic_test()
    }

    /// The mic test's start: `Err` says why it can't run now.
    pub fn start_mic_test(&self) -> Result<(), Outcome> {
        {
            let mut state = self.state();
            if state.mic_testing {
                return Err(Outcome::failed("Already testing your mic"));
            }
            let Some(live) = state.live.as_mut() else {
                return Err(Outcome::failed("OBS is closed"));
            };
            match (&live.state().mic, live.state().mic_muted) {
                (None, _) => return Err(Outcome::failed("OBS has no mic set up")),
                (Some(_), true) => {
                    return Err(Outcome::failed("Your mic is muted. Unmute it first."))
                }
                (Some(_), false) => live.listen(),
            }
            state.mic_testing = true;
        }
        self.send(Outgoing::Meters(true));
        Ok(())
    }

    /// The mic test's end: what it heard, in plain words.
    pub fn finish_mic_test(&self) -> Outcome {
        let heard = {
            let mut state = self.state();
            state.mic_testing = false;
            state.live.as_mut().map(Live::heard)
        };
        self.send(Outgoing::Meters(false));
        let Some(heard) = heard else {
            return Outcome::failed("OBS closed during the test");
        };
        match precheck::mic_test_result(&heard) {
            (true, words) => Outcome::done(words),
            (false, words) => Outcome::failed(words),
        }
    }

    /// One tap from the check: put one problem right, then say what's left. `safe`: Fix
    /// the safe ones, every fix in [`SAFE_FIXES`] the check asks for, all at once.
    pub(super) async fn fix(&self, what: &str) -> Outcome {
        if self.state().live.is_none() {
            return Outcome::failed("OBS is closed");
        }
        let mut outcome = if what == "safe" {
            let wanted: Vec<&'static str> = precheck::problems(&self.check(false))
                .iter()
                .map(|check| check.fix)
                .filter(|fix| SAFE_FIXES.contains(fix))
                .collect();
            let want = |fix: &str| wanted.contains(&fix);
            let (unmute, replay, guard) = tokio::join!(
                self.fix_one_if(want("unmute"), "unmute"),
                self.fix_one_if(want("replay"), "replay"),
                self.fix_one_if(want("micguard"), "micguard"),
            );
            let done: Vec<Outcome> = [unmute, replay, guard].into_iter().flatten().collect();
            let fixed = done.iter().filter(|o| o.ok).count();
            match done.iter().find(|o| !o.ok) {
                _ if done.is_empty() => Outcome::failed("Nothing here can be fixed from the phone"),
                None => Outcome::done(format!("Fixed {fixed} of {}", done.len())),
                Some(failed) => {
                    Outcome::failed(format!("Fixed {fixed} of {}. {}", done.len(), failed.text))
                }
            }
        } else {
            self.fix_one(what).await
        };
        let left = precheck::problems(&self.check(false));
        outcome.check = Some(left.iter().map(Check::to_json).collect());
        outcome
    }

    pub(super) async fn fix_one_if(&self, wanted: bool, what: &str) -> Option<Outcome> {
        if wanted {
            Some(self.fix_one(what).await)
        } else {
            None
        }
    }

    /// Put one problem right, waiting for OBS to confirm it.
    pub(super) async fn fix_one(&self, what: &str) -> Outcome {
        let mic = self
            .state()
            .live
            .as_ref()
            .and_then(|live| live.state().mic.clone());
        match (what, mic) {
            ("unmute", Some(mic)) => {
                let action = Action::new("unmute", &[("source", &mic)]);
                let outcome = self.inner.runner.run(&action, false).await;
                self.settled(|live| !live.state().mic_muted).await;
                outcome
            }
            ("replay", _) => {
                let outcome = match self
                    .inner
                    .runner
                    .call_obs("StartReplayBuffer", Value::Null)
                    .await
                {
                    Ok(_) => Outcome::done("Replay buffer on"),
                    Err(_) => Outcome::failed("OBS couldn't start the replay buffer"),
                };
                self.settled(|live| live.state().replay == Some(true)).await;
                outcome
            }
            ("micguard", _) => {
                let mut settings = self.settings();
                if !settings.mic_guard.on {
                    settings.mic_guard.on = true;
                    self.change_and_save(settings);
                }
                self.resume_guard()
            }
            _ => Outcome::failed("That can't be fixed from here"),
        }
    }

    /// Wait a moment for OBS's own report of a change: it can follow the answer.
    pub(super) async fn settled(&self, done: impl Fn(&Live) -> bool) {
        let deadline = Instant::now() + Duration::from_millis(500);
        loop {
            let finished = self.state().live.as_ref().is_none_or(&done);
            if finished || Instant::now() >= deadline {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}
