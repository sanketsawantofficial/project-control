//! A key pressed on a phone or in the window: what runs, what is held, and the slider keys.

use super::*;

impl Hub {
    pub async fn try_unsaved(&self, key: &Key) -> Outcome {
        if !can_try_unsaved(key) {
            return Outcome::failed("Save first to try this key");
        }
        if let Some(off) = crate::modules::key_off(key, &self.settings()) {
            return Outcome::failed(format!("{off} is off: turn it on in Settings › Modules"));
        }
        let steps = key.steps().to_vec();
        let outcome = match steps.as_slice() {
            [] => Outcome::failed("That key does nothing yet."),
            [step] => self.inner.runner.run(step, false).await,
            _ => {
                self.inner
                    .runner
                    .run_steps(&key.label, &steps, |_, _, _| {})
                    .await
            }
        };
        self.send_state();
        outcome
    }

    pub(super) async fn press(&self, phone: &str, message: &Value, id: &Value) -> Outcome {
        // Letting go counts whatever happened to the deck meanwhile: nothing stays held
        if message["ptt"].as_str() == Some("up") {
            let key = message["key"].as_str().unwrap_or_default();
            if let Some(keys) = self.no_longer_held(phone, key) {
                return self.inner.runner.hold_keys(&keys, false);
            }
            if message["deck"].as_str() != Some(self.state().deck_id.as_str()) {
                self.phone_gone(phone);
                return Outcome::done("");
            }
        }
        let found = {
            let state = self.state();
            if message["deck"].as_str() != Some(state.deck_id.as_str()) {
                return Outcome::failed("The deck changed. Try again.");
            }
            let key_id = message["key"].as_str().unwrap_or_default();
            let Some(key) = find_key(state.settings.profile(), key_id) else {
                return Outcome::failed("That key isn't on the deck any more.");
            };
            if key.is_folder() {
                return Outcome::failed("That's a folder: it opens on the phone.");
            }
            // A module or page switched off (plans 6.35, 6.108): the key stays, and does
            // nothing until it's on
            if let Some(off) = crate::modules::key_off(key, &state.settings) {
                return Outcome::failed(format!(
                    "{off} is off: turn it on in Settings › Modules on your PC."
                ));
            }
            let turn = state.turn.get(&key.id).copied().unwrap_or(0);
            (key.clone(), turn.min(key.turns.len()))
        };
        let (key, turn) = found;
        // A long press, two taps or Shift run their own job; only a tap flips a two-way key
        let slot = message["slot"].as_str();
        // A counter, stopwatch or countdown: a tap counts, a long press with no job resets
        if let [step] = key.steps() {
            if crate::plan::CLOCK_KEYS.contains(&step.id.as_str())
                && (slot.is_none() || (slot == Some(LONG_PRESS) && key.long_press.is_none()))
            {
                return self.key_clock(&key.id, &step.id, slot.is_some());
            }
        }
        let doing: &Key = match slot {
            Some(name) => match key.slot(name) {
                Some(job) => job,
                None => {
                    return Outcome::failed(match name {
                        LONG_PRESS => "This key does nothing on a long press.",
                        DOUBLE_TAP => "This key does nothing on two taps.",
                        SHIFT => "This key does nothing on Shift.",
                        _ => "The phone asked for something this PC doesn't know.",
                    })
                }
            },
            None => match turn {
                0 => &key,
                turn => &key.turns[turn - 1],
            },
        };
        let steps = doing.steps().to_vec();
        let checked = message["checked"].as_bool() == Some(true);
        let outcome = if steps.len() == 1 && steps[0].id == PUSH_TO_TALK {
            self.push_to_talk(phone, &steps[0], message["ptt"].as_str())
                .await
        } else if steps.len() == 1 && steps[0].id == HOLD_KEYS {
            let keys = steps[0].field("keys").unwrap_or_default();
            self.hold_shortcut(phone, &key.id, keys, message["ptt"].as_str())
                .await
        } else if steps.len() == 1 && steps[0].id == "clock.now" {
            Outcome::done(crate::times::of(&chrono::Local::now()))
        } else if steps.len() == 1 && steps[0].id == "number.clips" {
            // The app's own count, from the stream's recap: only while OBS says it's live
            match (self.streaming(), self.state().recap.as_ref()) {
                (true, Some(recap)) => Outcome::done(match recap.clips.len() {
                    1 => "1 clip saved this stream".to_string(),
                    clips => format!("{clips} clips saved this stream"),
                }),
                _ => Outcome::done("Not live"),
            }
        } else if steps.len() == 1 && steps[0].id == "plan.next" {
            self.plan_next().await
        } else if steps.len() == 1 && steps[0].id.starts_with("giveaway.") {
            match steps[0].id.as_str() {
                "giveaway.start" => self.start_giveaway(),
                "giveaway.draw" => self.draw_winner(),
                _ => self.end_giveaway(),
            }
        } else if steps.len() == 1 && steps[0].id.starts_with("float.") {
            self.toggle_float(&steps[0].id)
        } else if steps.len() == 1 && steps[0].id == "break.timer" {
            let minutes = steps[0]
                .field("minutes")
                .and_then(|m| m.trim().parse().ok());
            let scene = steps[0].field("scene").filter(|s| !s.is_empty());
            self.break_toggle(&key.id, Some((minutes.unwrap_or(5), scene)))
                .await
        } else if steps.len() == 1 && steps[0].runs_routine() {
            let name = steps[0].field("name").unwrap_or_default();
            let routine = self
                .settings()
                .routines
                .into_iter()
                .find(|r| r.name == name);
            match routine {
                Some(routine) => {
                    // The key shows "Step 2 of 4" as the routine runs, like a key's own steps
                    let out = self.inner.out.clone();
                    let (phone, id) = (phone.to_string(), id.clone());
                    self.routine_with(&routine.id, move |step, of, wait| {
                        let mut news =
                            json!({"type": "progress", "id": id, "step": step, "of": of});
                        if wait > 0.0 {
                            news["wait"] = json!(wait);
                        }
                        let _ = out.send(Outgoing::To(phone.clone(), news));
                    })
                    .await
                }
                None => Outcome::failed("That routine isn't there any more."),
            }
        } else if steps.len() > 1 {
            let out = self.inner.out.clone();
            let (phone, id) = (phone.to_string(), id.clone());
            self.inner
                .runner
                .run_steps(&doing.label, &steps, move |step, of, wait| {
                    let mut news = json!({"type": "progress", "id": id, "step": step, "of": of});
                    if wait > 0.0 {
                        news["wait"] = json!(wait);
                    }
                    let _ = out.send(Outgoing::To(phone.clone(), news));
                })
                .await
        } else if let Some(step) = steps.first() {
            self.inner.runner.run(step, checked).await
        } else {
            Outcome::failed("That key does nothing yet.")
        };
        let outcome = self.mark_moments(&steps, outcome);
        if outcome.ok && slot.is_none() && !key.turns.is_empty() {
            {
                // The next job next time, then round to the first again
                let mut state = self.state();
                match (turn + 1) % key.ways() {
                    0 => state.turn.remove(&key.id),
                    next => state.turn.insert(key.id.clone(), next),
                };
            }
            self.send_state();
        }
        outcome
    }

    /// Push to talk: the mic is on while the key is held (`down`), muted again when let
    /// go (`up`). A plain tap does nothing, so the mic is never left on by mistake.
    pub(super) async fn push_to_talk(
        &self,
        phone: &str,
        step: &Action,
        ptt: Option<&str>,
    ) -> Outcome {
        let with = |id: &str| Action {
            id: id.into(),
            fields: step.fields.clone(),
        };
        match ptt {
            Some("down") => {
                // Every mic was quiet: they all are again once the key is let go
                let after = if self.inner.runner.is_quiet() {
                    Action::new("mic.all.mute", &[])
                } else {
                    with("mute")
                };
                let outcome = self.inner.runner.run(&with("unmute"), false).await;
                if outcome.ok {
                    self.state().talking.insert(phone.to_string(), after);
                }
                outcome
            }
            Some("up") => {
                let after = self.state().talking.remove(phone);
                let after = after.unwrap_or_else(|| with("mute"));
                self.inner.runner.run(&after, false).await
            }
            _ => Outcome::failed("Hold to talk: the mic is on only while you hold the key."),
        }
    }

    /// Hold a shortcut: its keys are down while the key is held. A plain tap (a watch, or
    /// a phone app from before this key) presses them once.
    pub(super) async fn hold_shortcut(
        &self,
        phone: &str,
        key: &str,
        keys: &str,
        ptt: Option<&str>,
    ) -> Outcome {
        let runner = &self.inner.runner;
        match ptt {
            // Its shortcut changed while it was held: what was held is let go already
            Some("up") => Outcome::done(""),
            Some("down") => {
                if let Some(before) = self.no_longer_held(phone, key) {
                    runner.hold_keys(&before, false);
                }
                let outcome = runner.hold_keys(keys, true);
                if outcome.ok {
                    let held = (phone.to_string(), key.to_string(), keys.to_string());
                    self.state().holding.push(held);
                }
                outcome
            }
            _ => {
                let outcome = runner.hold_keys(keys, true);
                if outcome.ok {
                    tokio::time::sleep(Duration::from_millis(80)).await;
                    runner.hold_keys(keys, false);
                    return Outcome::done(format!("Pressed {keys}"));
                }
                outcome
            }
        }
    }

    /// The shortcut this phone's key was holding down, which it holds no more.
    pub(super) fn no_longer_held(&self, phone: &str, key: &str) -> Option<String> {
        let mut state = self.state();
        let at = state
            .holding
            .iter()
            .position(|(by, held, _)| by == phone && held == key)?;
        Some(state.holding.remove(at).2)
    }

    /// An action of [`RUN_BY_THE_HUB`]: as a key, a step, or in a routine.
    pub(super) async fn run_here(&self, action: &Action) -> Outcome {
        let field = |name: &str| action.field(name).unwrap_or_default().trim().to_string();
        match action.id.as_str() {
            "sign.set" => self.set_desk_sign(&field("sign")),
            NOTES_MARK => self.mark_notes(chrono::Local::now()),
            "message.show" => {
                let words = self.inner.runner.fill_values(&field("text"));
                if words.trim().is_empty() {
                    return Outcome::failed("This key has no words to show");
                }
                self.send(Outgoing::All(json!({"type": "toast", "text": words})));
                Outcome::done(words)
            }
            "deck.open" => self.use_profile(&field("name")),
            "pc.restart" => self.turn_off("restart").await,
            "pc.shutdown" => self.turn_off("shutdown").await,
            "transition.set" => self.transition(&field("name")).await,
            "scene.back" => {
                let before = self
                    .state()
                    .live
                    .as_ref()
                    .map(|live| live.state().scene_before.clone());
                match before {
                    None => Outcome::failed("OBS is closed"),
                    Some(scene) if scene.is_empty() => {
                        Outcome::failed("No scene was on air before this one yet")
                    }
                    Some(scene) => {
                        let back = Action::new("scene", &[("name", &scene)]);
                        self.inner.runner.run(&back, false).await
                    }
                }
            }
            "board.stop" => {
                self.inner.runner.stop_sound_file();
                self.stop_sound().await
            }
            "board.play" => {
                let name = field("sound");
                match self.sound_named(&name) {
                    Some(id) => self.play_sound(&id).await,
                    None => Outcome::failed(format!("{name} isn't on the sound board any more")),
                }
            }
            _ => match self.random_sound(&field("group")) {
                Some(id) => self.play_sound(&id).await,
                None => Outcome::failed("No sounds yet: add some on the Sounds page"),
            },
        }
    }

    /// Restart or shut down in 15 seconds. Every phone and the PC say so, and a second
    /// press of either key, on any of them, stops it.
    pub(super) async fn turn_off(&self, what: &'static str) -> Outcome {
        let say = |words: &str| self.send(Outgoing::All(json!({"type": "toast", "text": words})));
        let waiting = self.state().turning_off.take();
        if let Some(waiting) = waiting.filter(|task| !task.is_finished()) {
            waiting.abort();
            say("Stopped: the PC stays on");
            return Outcome::done("Stopped: the PC stays on");
        }
        if let Some(busy) = self.inner.runner.busy().await {
            return Outcome::failed(format!("Not now: {busy}"));
        }
        let (hub, wait) = (self.clone(), self.state().shutdown_wait);
        let task = tokio::spawn(async move {
            tokio::time::sleep(wait).await;
            // A stream may have started in those seconds: it asks again
            let outcome = hub.inner.runner.power(what).await;
            if !outcome.ok {
                hub.send(Outgoing::All(
                    json!({"type": "toast", "text": outcome.text}),
                ));
            }
        });
        self.state().turning_off = Some(task.abort_handle());
        let words = match what {
            "restart" => "Restarting in 15 seconds. Press again to stop it.",
            _ => "Shutting down in 15 seconds. Press again to stop it.",
        };
        say(words);
        Outcome::done(words)
    }

    /// Restart and Shut down wait this long instead: for the tests.
    #[doc(hidden)]
    pub fn set_shutdown_wait(&self, wait: Duration) {
        self.state().shutdown_wait = wait;
    }

    /// The app is closing: Windows would keep a shortcut held down for ever.
    pub fn let_shortcuts_go(&self) {
        let held = std::mem::take(&mut self.state().holding);
        for (_, _, keys) in held {
            self.inner.runner.hold_keys(&keys, false);
        }
    }

    /// The phone's Levels: the mic's or desktop audio's volume (0 to 100, where OBS's
    /// fader sits) or its mute. Only those two: the phone never names a source.
    /// A light bar key dragged or its button pressed: the light sets it, then the lights
    /// are read again so the bar shows what they say.
    pub(super) async fn light_level(&self, key: &Key, message: &Value) -> Outcome {
        let Some((app, room, warmth)) = light_bar(key) else {
            return Outcome::failed("That key isn't a light bar any more");
        };
        let which = if warmth { "warmth" } else { "level" };
        let outcome = if let Value::Bool(mute) = message["mute"] {
            self.inner
                .runner
                .set_light(app, &room, which, None, Some(!mute))
                .await
        } else {
            match message["volume"].as_u64().filter(|v| *v <= 100) {
                Some(value) => {
                    self.inner
                        .runner
                        .set_light(app, &room, which, Some(value as u8), None)
                        .await
                }
                None => Outcome::failed("The PC couldn't read that. Try again."),
            }
        };
        let lights = self.inner.runner.lights().await;
        self.set_lights(lights);
        if outcome.ok {
            Outcome::done("")
        } else {
            outcome
        }
    }

    /// An up and down bar moved: press its down or up shortcut once a step.
    pub(super) async fn step_bar(&self, id: &str, step: &Action, message: &Value) -> Outcome {
        // − and + on a phone: one step, with no place to track
        let one = message["step"]
            .as_i64()
            .filter(|step| *step == 1 || *step == -1);
        let now = message["volume"].as_u64().filter(|v| *v <= 100);
        let steps = if let Some(one) = one {
            one as i32
        } else if let Some(now) = now {
            let mut places = self
                .inner
                .steps
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let was = match places.get(id) {
                Some((place, when)) if when.elapsed() < STEPS_SETTLE => *place,
                _ => STEPS_REST,
            };
            let (steps, place) = steps_between(was, now as u8);
            places.insert(id.to_string(), (place, std::time::Instant::now()));
            steps
        } else {
            return Outcome::done("");
        };
        if steps == 0 {
            return Outcome::done("");
        }
        let field = if steps > 0 { "up" } else { "down" };
        let keys = step.field(field).unwrap_or_default().to_string();
        if keys.is_empty() {
            return Outcome::failed("This bar has no shortcut for that way yet");
        }
        let press = Action::new("hotkey", &[("keys", keys.as_str())]);
        for _ in 0..steps.abs() {
            let outcome = self.inner.runner.run(&press, false).await;
            if !outcome.ok {
                return outcome;
            }
        }
        Outcome::done("")
    }

    pub(super) async fn level(&self, message: &Value) -> Outcome {
        let light = message["key"].as_str().and_then(|id| {
            let state = self.state();
            all_keys(state.settings.profile())
                .into_iter()
                .find(|key| key.id == id && light_bar(key).is_some())
                .cloned()
        });
        if let Some(key) = light {
            return self.light_level(&key, message).await;
        }
        // The sound board's level, from a phone's Sounds bar
        if message["which"] == "sounds" {
            let Some(level) = message["volume"].as_u64().filter(|v| *v <= 100) else {
                return Outcome::done("");
            };
            return match self.change_sounds(|library| library.set_master(level as f64)) {
                Some(Ok(())) => Outcome::done(""),
                Some(Err(error)) => Outcome::failed(error),
                None => Outcome::failed("The sound board isn't open"),
            };
        }
        let stepper = message["key"].as_str().and_then(|id| {
            let state = self.state();
            all_keys(state.settings.profile())
                .into_iter()
                .find_map(|key| match key.steps() {
                    [step] if key.id == id && step.id == STEPS_BAR => {
                        Some((key.id.clone(), step.clone()))
                    }
                    _ => None,
                })
        });
        if let Some((id, step)) = stepper {
            return self.step_bar(&id, &step, message).await;
        }
        let transition = message["key"].as_str().is_some_and(|id| {
            let state = self.state();
            all_keys(state.settings.profile()).into_iter().any(|key| {
                key.id == id && matches!(key.steps(), [step] if step.id == TRANSITION_BAR)
            })
        });
        if transition {
            // Mute means nothing for a length: only a place on the bar
            let Some(level) = message["volume"].as_u64().filter(|v| *v <= 100) else {
                return Outcome::done("");
            };
            if self.state().live.is_none() {
                return Outcome::failed("OBS is closed");
            }
            let request = json!({"transitionDuration": transition_ms(level as u8)});
            return match self
                .inner
                .runner
                .call_obs("SetCurrentSceneTransitionDuration", request)
                .await
            {
                Ok(_) => Outcome::done(""), // the key shows what OBS confirms, from its event
                Err(_) => Outcome::failed("OBS didn't change the transition length"),
            };
        }
        // A PC slider key (plan 9.13): Windows' volume or one program's, never OBS
        let pc = message["key"].as_str().and_then(|id| {
            let state = self.state();
            all_keys(state.settings.profile())
                .into_iter()
                .find(|key| key.id == id)
                .and_then(pc_slider)
        });
        if let Some(program) = pc {
            return self.pc_level(&program, message).await;
        }
        let name = {
            let state = self.state();
            let Some(live) = state.live.as_ref() else {
                return Outcome::failed("OBS is closed");
            };
            match (message["which"].as_str(), message["key"].as_str()) {
                (Some("mic"), _) => live.state().mic.clone(),
                (Some("desktop"), _) => live.state().desktop.clone(),
                // A slider key: only the sound that key names, never one the phone picks
                (_, Some(id)) => all_keys(state.settings.profile())
                    .into_iter()
                    .find(|key| key.id == id)
                    .and_then(slider_source),
                _ => None,
            }
        };
        let Some(name) = name else {
            return Outcome::failed("That sound isn't in OBS any more");
        };
        if let Some(mute) = message["mute"].as_bool() {
            let action = Action::new(if mute { "mute" } else { "unmute" }, &[("source", &name)]);
            return self.inner.runner.run(&action, false).await;
        }
        let volume = match &message["volume"] {
            Value::Number(volume) => volume.as_u64().filter(|v| *v <= 100),
            _ => None,
        };
        let Some(volume) = volume else {
            return Outcome::failed("The PC couldn't read that. Try again.");
        };
        let request = json!({"inputName": name, "inputVolumeDb": fader_db(volume as u8)});
        match self.inner.runner.call_obs("SetInputVolume", request).await {
            Ok(_) => Outcome::done(""), // the slider shows what OBS confirms, from its event
            Err(_) => Outcome::failed(format!("OBS didn't change {name}")),
        }
    }

    /// A PC slider key moved or muted on the phone: Windows sets it, and the key shows
    /// what Windows read back, never what was asked.
    pub(super) async fn pc_level(&self, program: &str, message: &Value) -> Outcome {
        let change = match (&message["mute"], &message["volume"]) {
            (Value::Bool(_), _) => "mute".to_string(),
            (_, Value::Number(volume)) => match volume.as_u64().filter(|v| *v <= 100) {
                Some(volume) => format!("set:{volume}"),
                None => return Outcome::failed("The PC couldn't read that. Try again."),
            },
            _ => return Outcome::failed("The PC couldn't read that. Try again."),
        };
        // Mute is a switch on Windows' side: flip it only when the phone asks for the
        // other state than the one Windows has
        if let Value::Bool(want) = message["mute"] {
            let now = self.state().pc_volumes.get(program).map(|level| level.1);
            if now == Some(want) {
                return Outcome::done("");
            }
        }
        let named = if program.is_empty() {
            "The PC"
        } else if program == crate::runner::FRONT_PROGRAM {
            "The program in front"
        } else {
            program
        };
        match self.inner.runner.pc_volume(program, &change).await {
            Ok(Some(level)) => {
                let mut read = self.state().pc_volumes.clone();
                read.insert(program.to_string(), level);
                self.set_pc_volumes(read);
                Outcome::done("")
            }
            Ok(None) if program.is_empty() => Outcome::failed("No speakers on this PC"),
            Ok(None) => Outcome::failed(format!("{named} isn't playing sound")),
            Err(error) => Outcome::failed(error),
        }
    }
}
