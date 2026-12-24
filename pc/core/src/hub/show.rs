//! The show: its plan, breaks and timers, the giveaway, clips and marks.

use super::*;

impl Hub {
    /// Every desk sign phone shows this sign now, and keeps it after a restart: from a
    /// key, or from a phone's focus timer starting and ending a block.
    /// The Meetings deck's Notes key (final design): the time on a new line in Home's
    /// Notes, ready to type after on the PC. Notes stay on this PC.
    pub fn mark_notes(&self, now: chrono::DateTime<chrono::Local>) -> Outcome {
        let mut settings = self.settings();
        let time = now.format("%H:%M").to_string();
        let mut notes = settings.notes.trim_end().to_string();
        if !notes.is_empty() {
            notes.push('\n');
        }
        notes.push_str(&format!("{time} · "));
        // Home's Notes keeps 2000 characters: the oldest go first
        let extra = notes.chars().count().saturating_sub(2000);
        settings.notes = notes.chars().skip(extra).collect();
        self.change_and_save(settings);
        Outcome::done(format!("Marked {time} in Home's Notes"))
    }

    /// Mark moment while live goes in After the stream, even when OBS can't add a
    /// chapter to a recording (it isn't recording, or records a kind without
    /// chapters): the mark is the app's own, timed from OBS's live time.
    pub(super) fn mark_moments(&self, steps: &[Action], outcome: Outcome) -> Outcome {
        self.set_words();
        let marks = steps.iter().filter(|step| step.id == "chapter.add").count();
        if marks == 0 || !self.streaming() || self.state().recap.is_none() {
            return outcome;
        }
        let only_a_mark = steps.len() == 1;
        if !outcome.ok && !only_a_mark {
            return outcome; // the steps stopped: which ran is unclear, so no mark
        }
        for _ in 0..marks {
            self.record(|recap, now| recap.mark(now, "Mark key"));
        }
        if outcome.ok {
            outcome
        } else {
            Outcome::done("Moment marked for Chapters")
        }
    }

    /// A new show plan, from a phone or the PC's Settings: kept in the deck file.
    pub fn set_plan(&self, plan: Vec<crate::plan::Part>) -> Outcome {
        let mut settings = self.settings();
        if settings.plan == plan {
            return Outcome::done("Plan saved");
        }
        settings.plan = plan;
        self.change_and_save(settings);
        Outcome::done("Plan saved")
    }

    /// Start the show plan from its first part.
    pub async fn plan_start(&self) -> Outcome {
        self.state().show.run = None;
        self.plan_next().await
    }

    /// The plan's next part (or its first, when it isn't running), with its scene on
    /// air. After the last part the plan stops.
    /// Start a giveaway with Streaming › Giveaway's keyword, time limit and sites
    /// (plan 7.8). One at a time: an open one is kept.
    pub fn start_giveaway(&self) -> Outcome {
        let settings = self.settings();
        if let Some(off) = giveaway_off(&settings) {
            return Outcome::failed(off);
        }
        if self.state().giveaway.as_ref().is_some_and(|g| g.open()) {
            return Outcome::failed("A giveaway is already open: end it first");
        }
        let platforms = giveaway_platforms(&settings);
        let giveaway = crate::giveaway::Giveaway::start(
            &settings.giveaway_keyword,
            settings.giveaway_minutes,
            &platforms,
            unix_now() as i64,
        );
        let words = format!("Giveaway open: type {} in chat to enter", giveaway.keyword);
        self.set_giveaway(giveaway, true);
        Outcome::done(words)
    }

    /// Turn the wheel (plan 7.8): an even pick from the computer's random source, never
    /// someone drawn before or on the Never pick list. With Who wins set to First name
    /// picked, that name wins; with Last one left, it's out, and the last one left wins.
    pub fn draw_winner(&self) -> Outcome {
        let settings = self.settings();
        if let Some(off) = giveaway_off(&settings) {
            return Outcome::failed(off);
        }
        let never = never_pick(&settings);
        let Some(mut giveaway) = self.state().giveaway.clone() else {
            return Outcome::failed("Start a giveaway first: Streaming › Giveaway");
        };
        if giveaway.entries.is_empty() {
            return Outcome::failed("No one has entered yet");
        }
        if giveaway.drawable(&never).next().is_none() {
            return Outcome::failed("Everyone who entered has been drawn");
        }
        let now = unix_now() as i64;
        if giveaway.spinning(settings.giveaway_spin, now) {
            return Outcome::failed("The wheel is still spinning");
        }
        let was_open = giveaway.open();
        match giveaway.spin(&never, &settings.giveaway_mode, now) {
            Some(turn) => {
                let words = match &turn {
                    crate::giveaway::Turn::Won(winner) => {
                        format!("Winner: {} ({})", winner.name, site_name(&winner.platform))
                    }
                    crate::giveaway::Turn::Out(out, 1) => {
                        format!("{} is out. 1 name left", out.name)
                    }
                    crate::giveaway::Turn::Out(out, left) => {
                        format!("{} is out. {left} names left", out.name)
                    }
                    crate::giveaway::Turn::OutAndWon(out, winner) => format!(
                        "{} is out. Winner: {} ({})",
                        out.name,
                        winner.name,
                        site_name(&winner.platform)
                    ),
                };
                let reach = was_open != giveaway.open();
                self.set_giveaway(giveaway, reach);
                Outcome::done(words)
            }
            None => Outcome::failed("Everyone who entered has been drawn"),
        }
    }

    /// Whether another spin can go now: a giveaway with someone left to land on, and
    /// the wheel stopped. For Spin to the end, which stops once someone wins.
    pub fn can_spin(&self) -> bool {
        let settings = self.settings();
        let never = never_pick(&settings);
        let state = self.state();
        state.giveaway.as_ref().is_some_and(|giveaway| {
            !giveaway.spinning(settings.giveaway_spin, unix_now() as i64)
                && giveaway.still_in(&never).next().is_some()
        })
    }

    /// Close the giveaway's entries (plan 7.8). Its winners stay.
    pub fn end_giveaway(&self) -> Outcome {
        let Some(mut giveaway) = self.state().giveaway.clone().filter(|g| g.open()) else {
            return Outcome::failed("No giveaway is open");
        };
        giveaway.end(unix_now() as i64);
        let count = giveaway.entries.len();
        self.set_giveaway(giveaway, true);
        Outcome::done(match count {
            1 => "Giveaway ended with 1 entry".to_string(),
            n => format!("Giveaway ended with {n} entries"),
        })
    }

    /// Take a name out of the open giveaway by hand.
    pub fn remove_entry(&self, name: &str, platform: &str) -> bool {
        let Some(mut giveaway) = self.state().giveaway.clone() else {
            return false;
        };
        if !giveaway.remove(name, platform) {
            return false;
        }
        self.set_giveaway(giveaway, false);
        true
    }

    /// The giveaway open now or ended last.
    pub fn giveaway(&self) -> Option<crate::giveaway::Giveaway> {
        self.state().giveaway.clone()
    }

    /// A giveaway kept on this PC that was open when the app last quit (plan 7.8): it
    /// carries on taking entries.
    pub fn resume_giveaway(&self, giveaway: crate::giveaway::Giveaway) {
        let open = giveaway.open();
        self.state().giveaway = Some(giveaway);
        if open {
            let deck = deck_message(&self.state());
            self.send(Outgoing::All(deck));
        }
        self.send_state();
    }

    /// Keep a changed giveaway, tell the app, and the phones. `reach` also sends the deck
    /// again: whether phones pass chat on changes when one opens or ends.
    pub(super) fn set_giveaway(&self, giveaway: crate::giveaway::Giveaway, reach: bool) {
        self.state().giveaway = Some(giveaway.clone());
        self.send(Outgoing::Giveaway(Box::new(giveaway)));
        if reach {
            let deck = deck_message(&self.state());
            self.send(Outgoing::All(deck));
        }
        self.send_state();
    }

    /// A phone's chat lines, for the open giveaway (plan 7.8).
    pub(super) fn hear_giveaway(&self, message: &Value) {
        let settings = self.settings();
        if giveaway_off(&settings).is_some() {
            return;
        }
        let never = never_pick(&settings);
        let now = unix_now() as i64;
        let changed = {
            let mut state = self.state();
            let Some(giveaway) = state.giveaway.as_mut().filter(|g| g.open()) else {
                return;
            };
            let mut changed = false;
            for line in message["lines"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(crate::chat::Line::read)
            {
                changed |= giveaway.hear(&line, &never, now);
            }
            changed.then(|| giveaway.clone())
        };
        if let Some(giveaway) = changed {
            self.send(Outgoing::Giveaway(Box::new(giveaway)));
            self.send_state();
        }
    }

    pub async fn plan_next(&self) -> Outcome {
        if !crate::modules::shows(&self.settings(), "plan") {
            return Outcome::failed("Show plan is off: turn it on in Settings › Modules");
        }
        let plan = self.settings().plan;
        if plan.is_empty() {
            return Outcome::failed("Make a show plan first: Streaming › Show plan");
        }
        let next = self
            .state()
            .show
            .run
            .as_ref()
            .map_or(0, |run| run.index + 1);
        let Some(part) = plan.get(next).cloned() else {
            self.state().show.run = None;
            self.send_state();
            return Outcome::done("The show plan is done");
        };
        self.state().show.run = Some(crate::plan::Run {
            index: next,
            since: Instant::now(),
        });
        let mut outcome = Outcome::done(format!("Now: {}", part.name));
        if !part.scene.is_empty() {
            let known = self
                .state()
                .live
                .as_ref()
                .map(|live| live.state().scenes.contains(&part.scene));
            let switched = match known {
                None => Outcome::failed("OBS is closed, so the scene stays as it is"),
                Some(false) => Outcome::failed(format!("{} isn't in OBS any more", part.scene)),
                Some(true) => {
                    let action = Action::new("scene", &[("name", &part.scene)]);
                    self.inner.runner.run(&action, false).await
                }
            };
            if !switched.ok {
                outcome = Outcome::failed(format!("Now: {}. {}", part.name, switched.text));
            }
        }
        self.send_state();
        self.keep_ticking();
        outcome
    }

    /// Stop the show plan's clock.
    pub fn plan_stop(&self) -> Outcome {
        self.state().show.run = None;
        self.send_state();
        Outcome::done("Plan stopped")
    }

    /// A break: puts the break scene on air and counts down; the next press (or the
    /// phone's Back) brings back the scene that was on air. `start` is the key's minutes
    /// and scene; without it (the phone's Back) a break only ends.
    pub(super) async fn break_toggle(
        &self,
        key: &str,
        start: Option<(u32, Option<&str>)>,
    ) -> Outcome {
        let running = self.state().show.brb.clone();
        if let Some(brb) = running {
            let action = Action::new("scene", &[("name", &brb.back_to)]);
            let outcome = self.inner.runner.run(&action, false).await;
            if outcome.ok {
                self.state().show.brb = None;
                self.send_state();
                return Outcome::done(format!("Back to {}", brb.back_to));
            }
            return outcome;
        }
        let Some((minutes, scene)) = start else {
            return Outcome::failed("No break is running");
        };
        let (on_air, scene) = {
            let state = self.state();
            let Some(live) = state.live.as_ref() else {
                return Outcome::failed("OBS is closed");
            };
            let live = live.state();
            let scene = match scene {
                Some(name) if live.scenes.iter().any(|s| s == name) => name.to_string(),
                Some(name) => return Outcome::failed(format!("{name} isn't in OBS any more")),
                None => match crate::plan::break_scene(&live.scenes) {
                    Some(name) => name.clone(),
                    None => {
                        return Outcome::failed(
                            "Add a scene named BRB in OBS, or pick the break scene on the key",
                        )
                    }
                },
            };
            (live.scene.clone(), scene)
        };
        if on_air == scene {
            return Outcome::failed(format!("{scene} is already on air"));
        }
        let minutes = minutes.clamp(1, crate::actions::MAX_BREAK_MINUTES);
        let outcome = self
            .inner
            .runner
            .run(&Action::new("scene", &[("name", &scene)]), false)
            .await;
        if !outcome.ok {
            return outcome;
        }
        self.state().show.brb = Some(crate::plan::Break {
            key: key.to_string(),
            until: Instant::now() + Duration::from_secs(minutes as u64 * 60),
            back_to: on_air,
        });
        self.send_state();
        self.keep_ticking();
        Outcome::done(format!("Break: {minutes} min"))
    }

    /// A tap (or a reset) of a counter, stopwatch or countdown key.
    pub(super) fn key_clock(&self, key: &str, kind: &str, reset: bool) -> Outcome {
        let said = {
            let mut state = self.state();
            let clock = state.show.clocks.entry(key.to_string()).or_default();
            if reset {
                *clock = crate::plan::KeyClock::default();
                "Back to 0".to_string()
            } else {
                clock.tap(kind, Instant::now())
            }
        };
        self.send_state();
        self.keep_ticking();
        Outcome::done(said)
    }

    /// A countdown key started for a length picked from its list: only a listed length,
    /// only a countdown key on the deck.
    pub(super) fn timer_pick(&self, message: &Value) -> Outcome {
        let key = message["key"].as_str().unwrap_or_default();
        let minutes = message["minutes"]
            .as_u64()
            .and_then(|m| u32::try_from(m).ok())
            .filter(|m| crate::plan::TIMER_LENGTHS.contains(m));
        let Some(minutes) = minutes else {
            return Outcome::failed("Pick a length from the list");
        };
        let is_timer = {
            let state = self.state();
            all_keys(state.settings.profile()).iter().any(|each| {
                each.id == key && matches!(each.steps(), [step] if step.id == "countdown")
            })
        };
        if !is_timer {
            return Outcome::failed("That key isn't a timer any more");
        }
        {
            let mut state = self.state();
            let clock = state.show.clocks.entry(key.to_string()).or_default();
            *clock = crate::plan::KeyClock {
                since: Some(Instant::now()),
                picked: Some(minutes),
                ..crate::plan::KeyClock::default()
            };
        }
        self.send_state();
        self.keep_ticking();
        Outcome::done(format!("Timer: {minutes} min"))
    }

    /// While the show counts, everyone hears the state once a second, so keys' words
    /// ("Intro: 4:12 left") stay true. Stops by itself once nothing counts.
    pub(super) fn keep_ticking(&self) {
        {
            let mut state = self.state();
            if state.ticking || !state.show.ticking() {
                return;
            }
            state.ticking = true;
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            self.state().ticking = false;
            return;
        };
        let hub = Arc::downgrade(&self.inner);
        runtime.spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(1)).await;
                let Some(inner) = hub.upgrade() else { return };
                let hub = Hub { inner };
                let still = {
                    let mut state = hub.state();
                    let still = state.show.ticking();
                    state.ticking = still;
                    still
                };
                hub.send_state();
                if !still {
                    return;
                }
            }
        });
    }

    /// Clips saved this stream, from the stream's recap: only while OBS says it's live.
    pub(super) fn add_clips(&self, numbers: &mut Value) {
        if numbers.get("liveFor").is_none() {
            return;
        }
        if let Some(recap) = self.state().recap.as_ref() {
            numbers["clips"] = json!(recap.clips.len());
        }
    }
}
