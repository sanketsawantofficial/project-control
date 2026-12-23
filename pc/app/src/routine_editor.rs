//! The Routines page's editor (module 76): a working copy of one routine. Its steps are
//! filled in with the same field rules as a key's steps, and checked the same way before
//! Save. Made on this PC only.

use deck_core::actions::action_type;
use deck_core::deck::{self, Action, Body, Key, Page, Profile, Settings};
use deck_core::routines::{self, Routine, When, MAX_STEPS};
use deck_core::times;

/// The When list's words, in order.
pub const WHEN_WORDS: [&str; 12] = [
    "Only when I run it",
    "At a time of day",
    "Every so many minutes",
    "A program opens",
    "A program closes",
    "A program comes to the front",
    "I go live",
    "The stream ends",
    "Recording starts",
    "Recording stops",
    "A scene goes on air",
    "A phone connects",
];

/// The days list's words: every day, Monday to Friday, Saturday and Sunday.
pub const DAYS_WORDS: [&str; 3] = ["Every day", "Weekdays", "Weekends"];

pub fn when_words(when: &When) -> &'static str {
    WHEN_WORDS[match when {
        When::KeyOnly => 0,
        When::Time { .. } => 1,
        When::Every(_) => 2,
        When::AppOpens(_) => 3,
        When::AppCloses(_) => 4,
        When::AppFront(_) => 5,
        When::GoLive => 6,
        When::StreamEnds => 7,
        When::RecordingStarts => 8,
        When::RecordingStops => 9,
        When::SceneOnAir(_) => 10,
        When::PhoneConnects => 11,
    }]
}

pub fn days_words(days: &[u8]) -> &'static str {
    match days {
        [0, 1, 2, 3, 4] => DAYS_WORDS[1],
        [5, 6] => DAYS_WORDS[2],
        _ => DAYS_WORDS[0],
    }
}

#[derive(Clone, Debug)]
pub struct RoutineEditor {
    pub draft: Routine,
    /// The step whose fields are shown.
    pub step: usize,
    /// Not saved yet: Delete just throws it away.
    pub new: bool,
    /// What's typed for a time or a program, kept while it isn't valid yet.
    pub time: String,
    pub app: String,
    pub minutes: String,
    pub scene: String,
}

impl RoutineEditor {
    /// A new routine: run by hand until a When is picked; its first step comes next.
    pub fn new_routine() -> RoutineEditor {
        RoutineEditor {
            draft: Routine {
                id: deck::new_id(),
                name: "New routine".into(),
                on: true,
                when: When::KeyOnly,
                steps: Vec::new(),
                waits_while_live: false,
            },
            step: 0,
            new: true,
            time: times::minute(9 * 60),
            app: String::new(),
            minutes: "60".into(),
            scene: String::new(),
        }
    }

    pub fn edit(routine: &Routine) -> RoutineEditor {
        let mut editor = RoutineEditor {
            draft: routine.clone(),
            new: false,
            ..RoutineEditor::new_routine()
        };
        match &routine.when {
            When::Time { minute, .. } => editor.time = times::minute(*minute),
            When::AppOpens(app) | When::AppCloses(app) | When::AppFront(app) => {
                editor.app = app.clone()
            }
            When::Every(minutes) => editor.minutes = minutes.to_string(),
            When::SceneOnAir(scene) => editor.scene = scene.clone(),
            _ => {}
        }
        editor
    }

    pub fn set_name(&mut self, name: &str) {
        self.draft.name = name.chars().take(100).collect();
    }

    /// Pick When from its words. A time or program typed before is kept.
    pub fn set_when(&mut self, words: &str) {
        let days = match &self.draft.when {
            When::Time { days, .. } => days.clone(),
            _ => Vec::new(),
        };
        let minute = times::parse(&self.time).unwrap_or(9 * 60);
        let app = app_file(&self.app);
        self.draft.when = match WHEN_WORDS.iter().position(|w| *w == words) {
            Some(1) => When::Time { minute, days },
            Some(2) => When::Every(minutes_typed(&self.minutes).unwrap_or(60)),
            Some(3) => When::AppOpens(app),
            Some(4) => When::AppCloses(app),
            Some(5) => When::AppFront(app),
            Some(6) => When::GoLive,
            Some(7) => When::StreamEnds,
            Some(8) => When::RecordingStarts,
            Some(9) => When::RecordingStops,
            Some(10) => When::SceneOnAir(self.scene.clone()),
            Some(11) => When::PhoneConnects,
            _ => When::KeyOnly,
        };
    }

    /// The time typed, like "9:30 PM" or "21:30". Kept as typed; the routine takes it once it reads as a time.
    pub fn set_time(&mut self, text: &str) {
        self.time = text.trim().to_string();
        if let (When::Time { minute, .. }, Some(typed)) =
            (&mut self.draft.when, times::parse(&self.time))
        {
            *minute = typed;
        }
    }

    /// How many minutes, as typed; the routine takes it once it's a number it can keep.
    pub fn set_minutes(&mut self, text: &str) {
        self.minutes = text.trim().to_string();
        if let (When::Every(minutes), Some(typed)) =
            (&mut self.draft.when, minutes_typed(&self.minutes))
        {
            *minutes = typed;
        }
    }

    /// The scene that starts it, from OBS's list.
    pub fn set_scene(&mut self, name: &str) {
        self.scene = name.trim().to_string();
        if let When::SceneOnAir(scene) = &mut self.draft.when {
            scene.clone_from(&self.scene);
        }
    }

    pub fn set_days(&mut self, words: &str) {
        if let When::Time { days, .. } = &mut self.draft.when {
            *days = match DAYS_WORDS.iter().position(|w| *w == words) {
                Some(1) => vec![0, 1, 2, 3, 4],
                Some(2) => vec![5, 6],
                _ => Vec::new(),
            };
        }
    }

    /// The program, by its file name: "zoom.exe". ".exe" is added if it's left off.
    pub fn set_app(&mut self, text: &str) {
        self.app = text.trim().to_string();
        let file = app_file(&self.app);
        match &mut self.draft.when {
            When::AppOpens(app) | When::AppCloses(app) | When::AppFront(app) => *app = file,
            _ => {}
        }
    }

    pub fn set_waits(&mut self, waits: bool) {
        self.draft.waits_while_live = waits;
    }

    pub fn select_step(&mut self, index: usize) {
        if index < self.draft.steps.len() {
            self.step = index;
        }
    }

    pub fn add_step(&mut self, action: &str) -> Result<(), String> {
        let kind = action_type(action).ok_or("That action isn't in the list")?;
        if kind.id == "routine.run" {
            return Err("A routine can't start another routine".into());
        }
        if deck_core::actions::KEY_ONLY.contains(&kind.id) {
            return Err("That one works on a key of its own".into());
        }
        if self.draft.steps.len() >= MAX_STEPS {
            return Err(format!("A routine runs {MAX_STEPS} steps at most"));
        }
        self.draft.steps.push(crate::editor::new_action(kind));
        self.step = self.draft.steps.len() - 1;
        Ok(())
    }

    pub fn remove_step(&mut self) {
        if self.step < self.draft.steps.len() {
            self.draft.steps.remove(self.step);
            self.step = self.step.saturating_sub(1);
        }
    }

    /// Move the step shown earlier (-1) or later (+1).
    pub fn move_step(&mut self, by: isize) {
        let to = self.step as isize + by;
        if to >= 0 {
            self.move_step_to(self.step, to as usize);
        }
    }

    /// Drag and drop (plan 7.1): the step at `from` goes to `to`; the step shown stays shown.
    pub fn move_step_to(&mut self, from: usize, to: usize) -> bool {
        let moved = deck_core::order::move_to(&mut self.draft.steps, from, to);
        if moved {
            self.step = deck_core::order::follow(self.step, from, to);
        }
        moved
    }

    /// One field of the step shown, by the same rules as a key's. Empty takes it away.
    pub fn set_field(&mut self, name: &str, value: &str) -> Result<(), String> {
        if self.draft.steps.is_empty() {
            return Err("Add a step first".into());
        }
        let mut key = Key::new("Routine", Action::new("wait", &[]));
        key.body = Body::Steps(std::mem::take(&mut self.draft.steps));
        let done = crate::editor::set_field_of(&mut key, self.step, name, value);
        if let Body::Steps(steps) = key.body {
            self.draft.steps = steps;
        }
        done
    }

    /// An app step's app, from the list or Browse…, with the program it starts.
    pub fn set_step_app(&mut self, path: &str, program: Option<&str>) -> Result<(), String> {
        self.set_field("path", path)?;
        let program = deck_core::runner::program_of(path, program.unwrap_or_default());
        self.set_field("program", &program)
    }

    /// The routine as it would be saved, or what's wrong with it, in plain words.
    pub fn check(&self) -> Result<Routine, Vec<String>> {
        let mut problems = Vec::new();
        let routine = &self.draft;
        if routine.name.trim().is_empty() {
            problems.push("Give the routine a name".to_string());
        }
        match &routine.when {
            When::Time { .. } if times::parse(&self.time).is_none() => {
                problems.push(format!("Type the time, like {}", times::example()))
            }
            When::Every(_) if minutes_typed(&self.minutes).is_none() => problems.push(format!(
                "Type how many minutes, from {} to {}",
                routines::EVERY.start(),
                routines::EVERY.end()
            )),
            When::AppOpens(app) | When::AppCloses(app) | When::AppFront(app) if app.is_empty() => {
                problems.push("Type the program's file name, like zoom.exe".into())
            }
            When::SceneOnAir(scene) if scene.is_empty() => {
                problems.push("Pick the scene that starts it".into())
            }
            _ => {}
        }
        if routine.steps.is_empty() {
            problems.push("Add a step: what the routine does".into());
        } else {
            // The steps are checked as a key's steps are, with the same words
            let probe = Settings {
                profiles: vec![Profile::new(
                    "Routine",
                    vec![Page::new("Steps", vec![probe_key(routine)])],
                )],
                ..Settings::default()
            };
            if let Err(error) = deck::parse(&probe.to_json()) {
                problems.extend(error.problems.iter().map(|problem| {
                    let (_, words) = problem.rsplit_once(": ").unwrap_or(("", problem));
                    step_words(problem, words)
                }));
            }
        }
        if problems.is_empty() {
            let mut kept = routine.clone();
            kept.name = kept.name.trim().to_string();
            Ok(kept)
        } else {
            Err(problems)
        }
    }
}

/// Whole minutes a routine can wait, from what's typed; None for anything else.
fn minutes_typed(text: &str) -> Option<u32> {
    let minutes = text.trim().parse().ok()?;
    routines::EVERY.contains(&minutes).then_some(minutes)
}

/// A program's file name as typed, lower case, with ".exe" if it was left off.
fn app_file(typed: &str) -> String {
    let mut file = typed.trim().to_lowercase();
    if !file.is_empty() && !file.contains('.') {
        file.push_str(".exe");
    }
    file
}

fn probe_key(routine: &Routine) -> Key {
    let mut key = Key::new(&routine.name, Action::new("wait", &[]));
    key.body = Body::Steps(routine.steps.clone());
    key
}

/// "profiles[0]…steps[1].name: must be text." as "Step 2: name must be text."
fn step_words(problem: &str, words: &str) -> String {
    let step = problem
        .split("steps[")
        .nth(1)
        .and_then(|rest| rest.split(']').next())
        .and_then(|number| number.parse::<usize>().ok())
        .or_else(|| problem.contains(".action").then_some(0));
    let field = problem
        .split(": ")
        .next()
        .and_then(|path| path.rsplit('.').next())
        .filter(|field| !field.contains('['))
        .map(|field| format!("{field} "))
        .unwrap_or_default();
    match step {
        Some(step) => format!("Step {}: {field}{words}", step + 1),
        None => words.to_string(),
    }
}

/// Ready-made routines the empty Routines page offers, added in one click (plan 6.83)
pub const STARTERS: [&str; 8] = [
    "When I go live, start recording",
    "When the stream ends, stop recording",
    "When I go live, turn the replay buffer on",
    "When the stream ends, save the replay",
    "When the stream ends, mute every mic",
    "When Zoom opens, set the PC's volume to 50",
    "When my break scene goes on air, mute every mic",
    "Every hour, remind me to stretch and drink water",
];

/// One of STARTERS as a routine, switched on, with its own id
///
/// The one for the break scene takes the one OBS has, or a scene to pick when it has none.
pub fn starter(index: usize, scenes: &[String]) -> Option<Routine> {
    let step = |id: &str| Action::new(id, &[]);
    let (when, step) = match index {
        0 => (When::GoLive, step("record.start")),
        1 => (When::StreamEnds, step("record.stop")),
        2 => (
            When::GoLive,
            Action::new("replay.toggle", &[("turn", "on")]),
        ),
        3 => (When::StreamEnds, step("replay.save")),
        4 => (When::StreamEnds, step("mic.all.mute")),
        5 => (
            When::AppOpens("zoom.exe".into()),
            Action::new("pc.volume.set", &[("level", "50")]),
        ),
        6 => (
            When::SceneOnAir(crate::setup::suggest_safe_scene(scenes).unwrap_or("BRB".into())),
            step("mic.all.mute"),
        ),
        7 => (
            When::Every(60),
            Action::new(
                "message.show",
                &[("text", "Time to stretch and drink some water")],
            ),
        ),
        _ => return None,
    };
    Some(Routine {
        id: deck::new_id(),
        name: STARTERS[index].into(),
        on: true,
        when,
        steps: vec![step],
        // Nobody wants the stretch reminder in the middle of a stream
        waits_while_live: index == 7,
    })
}
