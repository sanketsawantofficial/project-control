//! Runs keys against one OBS connection and the PC itself: every action, keys with
//! several steps, Panic in one go, and Undo.
//!
//! Every word a key answers with comes from what OBS (or Windows) confirmed, never
//! from what was asked.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use deck_obs::protocol::status;
use deck_obs::{Client, RequestError};
use serde_json::{json, Value};
use tokio::sync::{watch, Notify};

use crate::actions::{action_type, ActionType};
use crate::deck::Action;
use crate::laptop::{Laptop, PcLoad};
use crate::live::{vendor, Vertical};

mod mics;
pub use mics::turned_on;

/// One tap of Volume up or down.
pub const VOLUME_STEP_DB: f64 = 3.0;
/// How long a key waits for OBS before saying it didn't answer.
pub const TIMEOUT: Duration = Duration::from_secs(2);
const CUT_KIND: &str = "cut_transition";
/// How long "Open it, then switch scene" waits for the app's window: a game can take a
/// while to start on an old laptop.
pub const WINDOW_WAIT: Duration = Duration::from_secs(60);
/// How often it looks for the window meanwhile.
const WINDOW_LOOK: Duration = Duration::from_millis(500);

/// One light on Home's Lights card, as its app says it is now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Light {
    /// "hue" or "elgato"
    pub app: String,
    /// The Hue room or zone; empty for an Elgato light
    pub room: String,
    pub name: String,
    pub on: bool,
    /// Brightness out of 100
    pub level: u8,
    /// Warmth out of 100 (0 the warmest, 100 the coolest); None for lights that don't say
    pub warmth: Option<u8>,
    /// Why its state can't be read; empty when it can
    pub problem: String,
}

impl Light {
    fn problem(app: &str, name: &str, why: &str) -> Light {
        Light {
            app: app.into(),
            name: name.into(),
            problem: why.into(),
            ..Light::default()
        }
    }
}

/// The answer to one press: whether it worked, and a short message for the phone.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub ok: bool,
    pub text: String,
    /// What stopped a stream starting (the check before going live), for the phone to
    /// show with its fixes; `None` when no check was made.
    pub check: Option<Vec<Value>>,
    /// Panic's sheet: one line per Panic step, `{item, words, ok}`, with `problem` when
    /// OBS said no. `None` for anything but Panic.
    pub items: Option<Vec<Value>>,
}

impl Outcome {
    pub fn done(text: impl Into<String>) -> Outcome {
        Outcome {
            ok: true,
            text: text.into(),
            check: None,
            items: None,
        }
    }

    pub fn failed(text: impl Into<String>) -> Outcome {
        Outcome {
            ok: false,
            text: text.into(),
            check: None,
            items: None,
        }
    }
}

/// Why an action didn't finish.
enum Fail {
    Obs(RequestError),
    Laptop(String),
}

impl From<RequestError> for Fail {
    fn from(error: RequestError) -> Fail {
        Fail::Obs(error)
    }
}

type Step = Result<Outcome, Fail>;

/// One OBS request: its type and data.
type Request = (String, Value);
/// One Panic step: what to send, how to undo it, its name for the phone, and which
/// step of Panic it is.
type Planned = (Request, Option<Request>, String, usize);
/// How to put one thing back: the Panic step it undoes, its name, and the request.
type UndoStep = (usize, String, Request);

/// The check before going live: the checks that failed (each with its "words"), for
/// the main stream or, with `true`, the vertical one.
pub type BeforeLive = Arc<dyn Fn(bool) -> Vec<Value> + Send + Sync>;

/// What the hub does for an action only it can: a sound from the board, a deck on the
/// phones, the desk sign. None for an action the runner runs itself.
pub type Elsewhere = Arc<dyn Fn(&Action) -> Option<Doing> + Send + Sync>;
/// An action on its way, and its answer.
pub type Doing = std::pin::Pin<Box<dyn std::future::Future<Output = Outcome> + Send>>;

/// Runs actions against the OBS connection of the moment (or none: laptop keys work
/// without OBS). The app hands it each new connection when OBS comes back.
pub struct Runner {
    obs: Mutex<Option<Arc<Client>>>,
    laptop: Arc<dyn Laptop>,
    timeout: Duration,
    undo: Mutex<Vec<UndoStep>>,
    /// The last Panic's steps, so a step that didn't work can be tried again, and the
    /// scene that was on air before it: Try again works in that scene, not the break scene.
    last_panic: Mutex<(Vec<Action>, String)>,
    /// Panic and Undo never overlap.
    lock: tokio::sync::Mutex<()>,
    /// The key running its steps now, if any: Panic stops it, and only one runs at once.
    running: Mutex<Option<(String, watch::Sender<bool>)>>,
    /// Where other apps are: see [`crate::deck::Settings::connections`].
    connections: Mutex<std::collections::BTreeMap<String, String>>,
    /// The other apps found live at the last check (plan 6.69), so Panic can go
    /// straight to them without asking first.
    other_live: Mutex<Vec<&'static str>>,
    before_live: Mutex<Option<BeforeLive>>,
    elsewhere: Mutex<Option<Elsewhere>>,
    vertical: Mutex<Option<Vertical>>,
    clip_saved: Arc<Notify>,
    /// The stream's bytes sent and duration (ms) at the last look, by OBS's own count:
    /// sending speed is the change between two looks.
    sent: Mutex<Option<(u64, u64)>>,
    /// OBS's frame counts as this stream began: how long it had run, then the counts
    began: Mutex<Option<(u64, [u64; 4])>>,
    /// How long an app key waits for its window, and the bell Panic rings to stop it.
    window_wait: Mutex<Duration>,
    stop_waiting: Notify,
    /// Values by name (plan 6.51 and 9.18), in lowercase: what Set words and Add to a
    /// value keys gave them. Kept in memory: a restart starts them empty.
    values: Mutex<std::collections::BTreeMap<String, String>>,
    /// The calendar as last read, for Join my next call.
    calendar: Mutex<Calendar>,
    /// Every mic muted at once, until something takes it back; one change at a time.
    quiet: Mutex<mics::Quiet>,
    quieting: tokio::sync::Mutex<()>,
}

/// What the PC knows of the person's calendar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Calendar {
    /// No calendar link in Settings.
    #[default]
    Off,
    /// A link is set, and hasn't been read yet.
    NotRead,
    Read(Vec<crate::calendar::Event>),
}

/// One app's check (plan 9.8): passed when every step did, and its steps in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppCheck {
    pub name: String,
    pub ok: bool,
    pub words: String,
}

impl AppCheck {
    pub fn from(name: &str, steps: Vec<deck_apps::check::Step>) -> AppCheck {
        AppCheck {
            name: name.to_string(),
            ok: steps.iter().all(|step| step.ok),
            words: steps
                .iter()
                .map(|step| step.words.as_str())
                .collect::<Vec<_>>()
                .join(". "),
        }
    }
}

/// An app volume bar's program meaning whichever program is in front of the PC.
pub const FRONT_PROGRAM: &str = "front";

const FRAMES: [&str; 4] = [
    "renderSkippedFrames",
    "renderTotalFrames",
    "outputSkippedFrames",
    "outputTotalFrames",
];

/// `general`'s frame counts, less what they were as the stream began.
fn since(began: &mut Option<(u64, [u64; 4])>, duration: u64, general: &mut Value) {
    let now = FRAMES.map(|name| general[name].as_u64());
    if now.contains(&None) {
        return; // OBS didn't say: the numbers stay dashes
    }
    let now = now.map(|count| count.unwrap_or(0));
    let first = match *began {
        // The same stream: its clock runs on, and OBS hasn't started counting anew
        Some((before, first))
            if duration >= before && now.iter().zip(first).all(|(n, f)| *n >= f) =>
        {
            first
        }
        _ => now,
    };
    *began = Some((duration, first));
    for ((name, now), first) in FRAMES.into_iter().zip(now).zip(first) {
        general[name] = json!(now - first);
    }
}

impl Runner {
    pub fn new(obs: Option<Arc<Client>>, laptop: Arc<dyn Laptop>) -> Runner {
        Runner::with_timeout(obs, laptop, TIMEOUT)
    }

    pub fn with_timeout(
        obs: Option<Arc<Client>>,
        laptop: Arc<dyn Laptop>,
        timeout: Duration,
    ) -> Runner {
        Runner {
            obs: Mutex::new(obs),
            laptop,
            timeout,
            undo: Mutex::new(Vec::new()),
            last_panic: Mutex::new((Vec::new(), String::new())),
            lock: tokio::sync::Mutex::new(()),
            running: Mutex::new(None),
            connections: Mutex::new(Default::default()),
            other_live: Mutex::new(Vec::new()),
            before_live: Mutex::new(None),
            elsewhere: Mutex::new(None),
            vertical: Mutex::new(None),
            clip_saved: Arc::new(Notify::new()),
            sent: Mutex::new(None),
            began: Mutex::new(None),
            window_wait: Mutex::new(WINDOW_WAIT),
            stop_waiting: Notify::new(),
            values: Mutex::new(Default::default()),
            calendar: Mutex::new(Default::default()),
            quiet: Mutex::new(Default::default()),
            quieting: tokio::sync::Mutex::new(()),
        }
    }

    /// Every value with a name now (plan 9.18), by its name in lowercase.
    pub fn values(&self) -> std::collections::BTreeMap<String, String> {
        lock(&self.values).clone()
    }

    /// A Set words step: these words become the value of this name; empty words
    /// clear it. Run as the step comes, so a later Only if a value step sees it.
    fn set_value(&self, action: &Action) -> Outcome {
        let key = value_name(action);
        let name = action.field("name").unwrap_or_default().trim();
        if key.is_empty() {
            return Outcome::failed("Give the value a name first");
        }
        let text = fill_in(
            action.field("text").unwrap_or_default(),
            chrono::Local::now(),
        );
        let text: String = text.trim().chars().take(crate::hub::MOST_WORDS).collect();
        let mut values = lock(&self.values);
        if text.is_empty() {
            values.remove(&key);
            Outcome::done(format!("{name} cleared"))
        } else {
            values.insert(key, text.clone());
            Outcome::done(format!("{name}: {text}"))
        }
    }

    /// An Add to a value step: the value goes up by the amount (down when it's below
    /// 0). A value not set yet counts as 0; one that holds words, not a number, stays.
    fn add_to_value(&self, action: &Action) -> Outcome {
        let key = value_name(action);
        let name = action.field("name").unwrap_or_default().trim();
        if key.is_empty() {
            return Outcome::failed("Give the value a name first");
        }
        let by = action.field("by").unwrap_or_default().trim();
        let by = if by.is_empty() {
            Ok(1.0)
        } else {
            by.parse::<f64>()
        };
        let Some(by) = by.ok().filter(|by| by.is_finite()) else {
            return Outcome::failed("Add a number, like 1 or -1");
        };
        let mut values = lock(&self.values);
        let now = values.get(&key).map(String::as_str).unwrap_or("0");
        let Some(now) = number_of(now) else {
            return Outcome::failed(format!("{name} is \"{now}\", not a number"));
        };
        let total = plain_number(now + by);
        values.insert(key, total.clone());
        Outcome::done(format!("{name}: {total}"))
    }

    /// Pick at random: one of the names, or a number of the range. Kept as the value it
    /// names, or under its own list when it names none, so the key can show it.
    fn pick_at_random(&self, action: &Action) -> Outcome {
        let from = action.field("from").unwrap_or_default();
        let (range, choices) = (number_range(from), choices(from));
        if choices.len() < 2 {
            return Outcome::failed("Give it two or more to pick from, like Heads, Tails");
        }
        let mut bytes = [0u8; 8];
        if getrandom::fill(&mut bytes).is_err() {
            return Outcome::failed("This PC gave no random number. Try again.");
        }
        let random = u64::from_le_bytes(bytes);
        let picked = match range {
            // Any range, however long: "1 to 5000" can come up 4999
            Some((low, high)) => {
                let span = high.abs_diff(low).saturating_add(1);
                low.saturating_add_unsigned(random % span).to_string()
            }
            None => choices[crate::giveaway::pick(random, choices.len())].clone(),
        };
        lock(&self.values).insert(random_name(action), picked.clone());
        Outcome::done(match action.field("name").map(str::trim) {
            Some(name) if !name.is_empty() => format!("{name}: {picked}"),
            _ => picked.clone(),
        })
    }

    /// An Only if a value step: whether the steps after it go on.
    fn value_holds(&self, step: &Action) -> Result<(), String> {
        let key = value_name(step);
        let name = step.field("name").unwrap_or_default().trim();
        let compare = step.field("compare").unwrap_or("is");
        let to = step.field("to").unwrap_or_default().trim();
        let values = lock(&self.values);
        let now = values.get(&key).map(String::as_str).unwrap_or_default();
        let shown = if now.is_empty() { "not set" } else { now };
        let holds = match compare {
            "is" => now.to_lowercase() == to.to_lowercase(),
            "is not" => now.to_lowercase() != to.to_lowercase(),
            more_or_less => {
                let (Some(now), Some(to)) = (
                    number_of(if now.is_empty() { "0" } else { now }),
                    number_of(to),
                ) else {
                    return Err(format!("{name} is {shown}, not a number"));
                };
                if more_or_less == "is more than" {
                    now > to
                } else {
                    now < to
                }
            }
        };
        if holds {
            return Ok(());
        }
        let to = if to.is_empty() { "empty" } else { to };
        Err(match compare {
            "is not" => format!("{name} is {shown}"),
            "is" => format!("{name} is {shown}, not {to}"),
            more_or_less => format!(
                "{name} is {shown}, not {} {to}",
                more_or_less.trim_start_matches("is ")
            ),
        })
    }

    /// OBS connected (or, with `None`, went away). Panic's Undo stays: it names scenes
    /// and sources, which a restarted OBS still has.
    pub fn set_obs(&self, obs: Option<Arc<Client>>) {
        *lock(&self.obs) = obs;
    }

    fn has_obs(&self) -> bool {
        lock(&self.obs).is_some()
    }

    pub fn can_undo(&self) -> bool {
        !lock(&self.undo).is_empty() || self.is_quiet_by_panic()
    }

    /// The check before going live, from the app.
    pub fn set_before_live(&self, check: BeforeLive) {
        *lock(&self.before_live) = Some(check);
    }

    /// The actions the hub runs itself, so they work as a key, a step and in a routine.
    pub fn set_elsewhere(&self, elsewhere: Elsewhere) {
        *lock(&self.elsewhere) = Some(elsewhere);
    }

    /// The calendar as the app last read it.
    pub fn set_calendar(&self, calendar: Calendar) {
        *lock(&self.calendar) = calendar;
    }

    /// Join my next call: open its own link in the web browser, which hands it to Zoom or
    /// Teams. The link stays on this PC; the words name the call and when it starts.
    fn join_next_call(&self, now: i64) -> Step {
        let call = match &*lock(&self.calendar) {
            Calendar::Off => {
                return Ok(Outcome::failed(
                    "Add your calendar first, in Settings › Other apps",
                ))
            }
            Calendar::NotRead => {
                return Ok(Outcome::failed(
                    "Your calendar isn't read yet. Settings › Other apps says more",
                ))
            }
            Calendar::Read(events) => crate::calendar::call_to_join(events, now).cloned(),
        };
        let Some(call) = call else {
            return Ok(Outcome::failed("No call in the next 12 hours"));
        };
        let Some(link) = &call.join else {
            return Ok(Outcome::failed(format!(
                "No link to join in {}. Open it from your calendar",
                call.title
            )));
        };
        self.laptop.open_website(link).map_err(Fail::Laptop)?;
        Ok(Outcome::done(format!(
            "Opening {}, {}",
            call.title,
            crate::calendar::clock(call.start)
        )))
    }

    /// The vertical canvas as OBS last reported it (from the live state).
    pub fn set_vertical(&self, vertical: Option<Vertical>) {
        *lock(&self.vertical) = vertical;
    }

    /// The vertical canvas said it saved a clip (from the live state).
    pub fn clip_saved(&self) {
        self.clip_saved.notify_waiters();
    }

    // One key

    /// Carry out one action. `checked`: the person saw the check before going live and
    /// chose to go anyway.
    pub async fn run(&self, action: &Action, checked: bool) -> Outcome {
        let kind = action_type(&action.id);
        let Some(kind) = kind else {
            return Outcome::failed(format!("This key can't do '{}' yet", action.id));
        };
        if !self.has_obs() && kind.needs_obs {
            return Outcome::failed("OBS is closed");
        }
        let elsewhere = lock(&self.elsewhere).clone();
        if let Some(doing) = elsewhere.and_then(|does| does(action)) {
            return doing.await;
        }
        let starts = matches!(action.id.as_str(), "stream.start" | "vertical.stream.start");
        if starts && !checked {
            let check = lock(&self.before_live).clone();
            if let Some(check) = check {
                let found = check(action.id == "vertical.stream.start");
                if let Some(first) = found.first() {
                    let words = first["words"].as_str().unwrap_or_default();
                    return Outcome {
                        ok: false,
                        text: format!("Not live yet: {words}"),
                        check: Some(found.clone()),
                        items: None,
                    };
                }
            }
        }
        match self.act(action, kind).await {
            Ok(outcome) => outcome,
            Err(Fail::Laptop(words)) => Outcome::failed(words),
            Err(Fail::Obs(RequestError::Refused { code, comment, .. })) => {
                Outcome::failed(refusal(action, code, comment.as_deref()))
            }
            Err(Fail::Obs(RequestError::Closed(_))) => Outcome::failed("OBS is closed"),
            Err(Fail::Obs(RequestError::TimedOut)) => Outcome::failed("OBS didn't answer in time"),
        }
    }

    // A key with several steps

    /// Run a key's steps in order, each after the last one finished. Stops at the first
    /// step that fails, and when Panic is pressed. `on_step(number, of, wait)` says which
    /// step is starting (wait: its seconds, or 0).
    pub async fn run_steps(
        &self,
        name: &str,
        steps: &[Action],
        mut on_step: impl FnMut(usize, usize, f64),
    ) -> Outcome {
        let (stop, mut stopped) = watch::channel(false);
        {
            let mut running = lock(&self.running);
            if let Some((other, _)) = running.as_ref() {
                return Outcome::failed(format!("{other} is still running its steps"));
            }
            *running = Some((name.to_string(), stop));
        }
        let total = steps.len();
        // Macros (plan 9.4): keys a Hold keys down step held, let go at the end however
        // the steps end; and how many times each Repeat step has run.
        let mut held: Vec<String> = Vec::new();
        let mut repeats = vec![0u32; total];
        let outcome = async {
            let mut index = 0;
            let mut since = 0;
            while index < total {
                let step = &steps[index];
                let number = index + 1;
                if *stopped.borrow() {
                    return Outcome::failed(format!(
                        "Stopped by Panic at step {number} of {total}"
                    ));
                }
                if step.id == "repeat" {
                    on_step(number, total, 0.0);
                    let times = step.field("times").and_then(|t| t.parse::<u32>().ok());
                    let times = times.unwrap_or(1).min(crate::actions::MAX_REPEAT);
                    repeats[index] += 1;
                    if repeats[index] < times {
                        index = since;
                    } else {
                        index += 1;
                        since = index;
                    }
                    continue;
                }
                if step.id == "only.if" {
                    on_step(number, total, 0.0);
                    let program = step.field("program").unwrap_or_default().to_lowercase();
                    let anywhere = step.field("when") == Some("is open");
                    let open = if anywhere {
                        self.laptop
                            .running_apps()
                            .iter()
                            .any(|app| app.to_lowercase() == program)
                    } else {
                        self.laptop.front_app().to_lowercase() == program
                    };
                    if !open {
                        return Outcome::done(format!(
                            "{name}: stopped at step {number}, {program} isn't {}",
                            if anywhere { "open" } else { "in front" }
                        ));
                    }
                    index += 1;
                    continue;
                }
                if step.id == "value.if" {
                    on_step(number, total, 0.0);
                    if let Err(why) = self.value_holds(step) {
                        return Outcome::done(format!("{name}: stopped at step {number}, {why}"));
                    }
                    index += 1;
                    continue;
                }
                let wait = if step.id == "wait" {
                    step.field("seconds")
                        .and_then(|s| s.parse::<f64>().ok())
                        .unwrap_or(0.0)
                } else {
                    0.0
                };
                on_step(number, total, wait);
                if step.id == "wait" {
                    let sleep = tokio::time::sleep(Duration::from_secs_f64(wait));
                    tokio::select! {
                        _ = sleep => {}
                        _ = stopped.wait_for(|stop| *stop) => {}
                    }
                    if !*stopped.borrow() {
                        index += 1;
                        continue;
                    }
                }
                if *stopped.borrow() {
                    return Outcome::failed(format!(
                        "Stopped by Panic at step {number} of {total}"
                    ));
                }
                let outcome = self.run(step, false).await;
                if !outcome.ok {
                    return Outcome {
                        ok: false,
                        text: format!("Step {number} of {total}: {}", outcome.text),
                        check: outcome.check,
                        items: None,
                    };
                }
                let keys = step.field("keys").unwrap_or_default();
                match step.id.as_str() {
                    "keys.down" => held.push(keys.to_string()),
                    "keys.up" => held.retain(|k| *k != keys),
                    _ => {}
                }
                index += 1;
            }
            Outcome::done(format!("{name}: done"))
        }
        .await;
        // Never leave a key held down, even after a failed step or Panic.
        for keys in held.iter().rev() {
            let _ = self.laptop.keys_up(keys);
        }
        *lock(&self.running) = None;
        outcome
    }

    /// Where other apps are, from the settings (plan 9.6).
    pub fn set_connections(&self, connections: std::collections::BTreeMap<String, String>) {
        *lock(&self.connections) = connections;
        lock(&self.other_live).clear();
    }

    /// The other streaming apps that say they're live now (plan 6.69): vMix and
    /// Streamlabs Desktop, where they're set up. An app that doesn't answer or doesn't say
    /// isn't counted: never guessed.
    pub async fn other_apps_live(&self) -> Vec<&'static str> {
        let mut live = Vec::new();
        for (id, name) in [("vmix", "vMix"), ("streamlabs", "Streamlabs Desktop")] {
            let Some(at) = self.connection(id) else {
                continue;
            };
            let said = match id {
                "vmix" => deck_apps::http::request(&at, "GET", "/api", &[], None)
                    .await
                    .ok()
                    .filter(|answer| answer.status == 200)
                    .and_then(|answer| deck_apps::vmix::live(&answer.body)),
                _ => deck_apps::streamlabs::live(&at).await.ok().flatten(),
            };
            if said == Some(true) {
                live.push(name);
            }
        }
        lock(&self.other_live).clone_from(&live);
        live
    }

    /// Settings › Other apps › Check (plan 9.8): every other app that's set up, asked
    /// only things that change nothing, and VoiceMeeter when it's installed. Each
    /// app's steps in plain words.
    pub async fn check_other_apps(&self) -> Vec<AppCheck> {
        use deck_apps::check;
        let mut checks = Vec::new();
        for app in deck_apps::APPS {
            let Some(at_words) = lock(&self.connections).get(app.id).cloned() else {
                continue;
            };
            let safe = lock(&self.connections)
                .get(&format!("{}.safe", app.id))
                .cloned();
            let token = lock(&self.connections)
                .get(&format!("{}.token", app.id))
                .cloned()
                .unwrap_or_default();
            let at = match deck_apps::Connection::read(&app, &at_words, &token) {
                Ok(at) => at,
                Err(error) => {
                    checks.push(AppCheck::from(app.name, vec![check::Step::failed(error)]));
                    continue;
                }
            };
            let steps = match app.id {
                "vmix" => check::vmix(&at, safe.as_deref()).await,
                "streamlabs" => check::streamlabs(&at, safe.as_deref()).await,
                "elgato" => check::elgato(&at).await,
                "hue" => check::hue(&at).await,
                _ => check::homeassistant(&at).await,
            };
            checks.push(AppCheck::from(app.name, steps));
        }
        let laptop = self.laptop.clone();
        let looked = tokio::task::spawn_blocking(move || laptop.voicemeeter_look())
            .await
            .ok()
            .flatten();
        if let Some(said) = looked {
            let step = match said {
                Ok(words) => check::Step::passed(words),
                Err(words) => check::Step::failed(words),
            };
            checks.push(AppCheck::from("VoiceMeeter", vec![step]));
        }
        checks
    }

    /// OBS, asked only things that change nothing (plan 9.8): its version, its scenes,
    /// and Panic's safe scene when one is set.
    pub async fn check_obs(&self, safe: Option<&str>) -> AppCheck {
        use deck_apps::check::Step;
        let version = match self.call("GetVersion", Value::Null).await {
            Ok(version) => version,
            Err(RequestError::Closed(_)) => {
                return AppCheck::from(
                    "OBS",
                    vec![Step::failed(
                        "OBS isn't connected: open OBS, and turn on its WebSocket server in Tools",
                    )],
                )
            }
            Err(error) => {
                return AppCheck::from("OBS", vec![Step::failed(format!("OBS: {error}"))])
            }
        };
        let mut steps = vec![Step::passed(match version["obsVersion"].as_str() {
            Some(number) => format!("OBS {number} answered"),
            None => "OBS answered".into(),
        })];
        match self.call("GetSceneList", Value::Null).await {
            Ok(listed) => {
                let scenes = crate::live::scene_names(&listed["scenes"]);
                steps.push(Step::passed(if scenes.len() == 1 {
                    "1 scene".to_string()
                } else {
                    format!("{} scenes", scenes.len())
                }));
                if let Some(safe) = safe {
                    steps.push(if scenes.iter().any(|scene| scene == safe) {
                        Step::passed(format!("Panic's safe scene {safe} is there"))
                    } else {
                        Step::failed(format!("OBS has no scene named {safe} for Panic"))
                    });
                }
            }
            Err(error) => steps.push(Step::failed(format!("Its scenes: {error}"))),
        }
        AppCheck::from("OBS", steps)
    }

    /// Home's Lights card (final design, "Home in Evening mode"): every light set up in
    /// Settings › Other apps, as each says it is now. An app that doesn't answer is a row
    /// that says so, never a guess at on or off.
    pub async fn lights(&self) -> Vec<Light> {
        let mut lights = Vec::new();
        if let Some(at) = self.connection("elgato") {
            lights.push(match deck_apps::elgato::full(&at).await {
                Ok(((on, level), warmth)) => Light {
                    app: "elgato".into(),
                    room: String::new(),
                    name: "Elgato light".into(),
                    on,
                    level,
                    warmth,
                    problem: String::new(),
                },
                Err(_) => Light::problem(
                    "elgato",
                    "Elgato light",
                    "Didn't answer: is it on and on this network?",
                ),
            });
        }
        if let Some(at) = self.connection("hue") {
            match deck_apps::hue::rooms(&at).await {
                Ok(rooms) if rooms.is_empty() => {
                    lights.push(Light::problem(
                        "hue",
                        "Philips Hue",
                        "The bridge has no rooms yet",
                    ));
                }
                Ok(rooms) => lights.extend(rooms.into_iter().take(8).map(|room| Light {
                    app: "hue".into(),
                    room: room.name.clone(),
                    name: room.name,
                    on: room.on,
                    level: room.level,
                    warmth: room.warmth,
                    problem: String::new(),
                })),
                Err(error) => lights.push(Light::problem("hue", "Philips Hue", &error)),
            }
        }
        lights
    }

    /// A light bar key (final design): a level or warmth, or on and off from its mute
    /// button, set as the light's own app sets it; the words are the light's answer.
    pub async fn set_light(
        &self,
        app: &str,
        room: &str,
        which: &str,
        value: Option<u8>,
        on: Option<bool>,
    ) -> Outcome {
        let said = match app {
            "elgato" => match self.connection("elgato") {
                Some(at) => deck_apps::elgato::set(&at, which, value, on).await,
                None => return Outcome::failed("Set up the Elgato light in Settings › Other apps"),
            },
            "hue" => match self.connection("hue") {
                Some(at) => deck_apps::hue::set(&at, room, which, value, on).await,
                None => return Outcome::failed("Set up Philips Hue in Settings › Other apps"),
            },
            _ => return Outcome::failed("That light isn't set up"),
        };
        match said {
            Ok(words) => Outcome::done(words),
            Err(error) => Outcome::failed(error),
        }
    }

    /// Whether any lights are set up, so Home knows to read them.
    pub fn has_lights(&self) -> bool {
        self.connection("elgato").is_some() || self.connection("hue").is_some()
    }

    /// A press on the Lights card: "toggle", "brighter" or "dimmer" for one light, run as
    /// that light's own key would run it.
    pub async fn light(&self, app: &str, room: &str, job: &str) -> Outcome {
        if !matches!(job, "toggle" | "brighter" | "dimmer") {
            return Outcome::failed("That isn't something a light does");
        }
        let action = match app {
            "elgato" => Action::new(&format!("elgato.{job}"), &[]),
            "hue" => Action::new(&format!("hue.{job}"), &[("room", room)]),
            _ => return Outcome::failed("That light isn't set up"),
        };
        self.run(&action, false).await
    }

    /// Where another app is, read from its settings; None when it isn't set up.
    fn connection(&self, id: &str) -> Option<deck_apps::Connection> {
        let app = deck_apps::app(id)?;
        let (at, token) = {
            let all = lock(&self.connections);
            (
                all.get(id).cloned()?,
                all.get(&format!("{id}.token")).cloned(),
            )
        };
        deck_apps::Connection::read(app, &at, &token.unwrap_or_default()).ok()
    }

    /// Panic while OBS is closed (plan 6.69): through each other streaming app that's
    /// live, to the safe scene set for it. What it couldn't do is said in words.
    async fn panic_elsewhere(&self) -> Outcome {
        // The last check's answer when it found one live (checked every 5 s), so Panic
        // skips a round trip; asked now otherwise. Cutting a stopped app to its safe
        // scene does no harm.
        let known = lock(&self.other_live).clone();
        let live = if known.is_empty() {
            self.other_apps_live().await
        } else {
            known
        };
        if live.is_empty() {
            return Outcome::failed("OBS is closed. Nothing was hidden.");
        }
        let mut done = Vec::new();
        let mut problems = Vec::new();
        for name in live {
            let id = if name == "vMix" { "vmix" } else { "streamlabs" };
            let safe = lock(&self.connections).get(&format!("{id}.safe")).cloned();
            let (Some(safe), Some(at)) = (safe, self.connection(id)) else {
                problems.push(format!(
                    "{name} is live: set its safe scene in Settings › Other apps"
                ));
                continue;
            };
            let said = if id == "vmix" {
                match deck_apps::vmix::path("CutDirect", &safe, "") {
                    Ok(path) => deck_apps::http::request(&at, "GET", &path, &[], None)
                        .await
                        .and_then(|answer| deck_apps::vmix::answer(&answer)),
                    Err(error) => Err(error),
                }
            } else {
                deck_apps::streamlabs::run(&at, &deck_apps::streamlabs::Job::Scene(safe.clone()))
                    .await
                    .map(|_| ())
            };
            match said {
                Ok(()) => done.push(format!("{name} cut to {safe}")),
                Err(error) => problems.push(format!("{name}: {error}")),
            }
        }
        let mut words = done.join("; ");
        if !problems.is_empty() {
            if !words.is_empty() {
                words.push_str("; ");
            }
            words.push_str(&problems.join("; "));
        }
        Outcome {
            ok: problems.is_empty(),
            ..Outcome::done(words)
        }
    }

    /// A key for another app: its words from the app's own answer, never a guess.
    async fn other_app(&self, action: &Action, pack: &str) -> Outcome {
        let Some(app) = deck_apps::app(pack) else {
            return Outcome::failed("That app isn't known");
        };
        let (at, token) = {
            let all = lock(&self.connections);
            (
                all.get(pack).cloned(),
                all.get(&format!("{pack}.token")).cloned(),
            )
        };
        let Some(at) = at else {
            return Outcome::failed(format!("Set up {} in Settings › Other apps", app.name));
        };
        let at = match deck_apps::Connection::read(app, &at, &token.unwrap_or_default()) {
            Ok(at) => at,
            Err(error) => return Outcome::failed(error),
        };
        let field = |name: &str| action.field(name).unwrap_or_default().to_string();
        let said = match action.id.as_str() {
            "vmix.function" => {
                match deck_apps::vmix::path(&field("function"), &field("input"), &field("value")) {
                    Ok(path) => deck_apps::http::request(&at, "GET", &path, &[], None)
                        .await
                        .and_then(|answer| deck_apps::vmix::answer(&answer))
                        .map(|()| format!("vMix: {} done", field("function").trim())),
                    Err(error) => Err(error),
                }
            }
            "elgato.toggle" | "elgato.brighter" | "elgato.dimmer" => {
                use deck_apps::elgato::Job;
                let job = match action.id.as_str() {
                    "elgato.toggle" => Job::Toggle,
                    "elgato.brighter" => Job::Brighter,
                    _ => Job::Dimmer,
                };
                deck_apps::elgato::run(&at, job).await
            }
            "homeassistant.service" => {
                deck_apps::homeassistant::run(&at, &field("service"), &field("entity")).await
            }
            // A tap on a light bar key on the PC turns its light on or off
            "elgato.level" | "elgato.warmth" => {
                deck_apps::elgato::run(&at, deck_apps::elgato::Job::Toggle).await
            }
            "hue.level" | "hue.warmth" => {
                deck_apps::hue::run(&at, &deck_apps::hue::Job::Toggle, &field("room")).await
            }
            hue if hue.starts_with("hue.") => {
                use deck_apps::hue::Job;
                let job = match hue {
                    "hue.on" => Job::On,
                    "hue.off" => Job::Off,
                    "hue.brighter" => Job::Brighter,
                    "hue.dimmer" => Job::Dimmer,
                    "hue.scene" => Job::Scene(field("scene")),
                    _ => Job::Toggle,
                };
                deck_apps::hue::run(&at, &job, &field("room")).await
            }
            id => {
                use deck_apps::streamlabs::Job;
                let job = match id {
                    "streamlabs.scene" => Job::Scene(field("name")),
                    "streamlabs.stream.toggle" => Job::Stream,
                    "streamlabs.record.toggle" => Job::Record,
                    _ => Job::Replay,
                };
                deck_apps::streamlabs::run(&at, &job).await
            }
        };
        match said {
            Ok(words) => Outcome::done(words),
            // "isn't open" and the like are about the app: name it first
            Err(error)
                if [
                    "isn't open",
                    "didn't answer",
                    "stopped answering",
                    "gave an answer",
                ]
                .iter()
                .any(|start| error.starts_with(start)) =>
            {
                Outcome::failed(format!("{} {error}", app.name))
            }
            Err(error) => Outcome::failed(error),
        }
    }

    /// How long an app key waits for its window (shorter in tests).
    pub fn set_window_wait(&self, wait: Duration) {
        *lock(&self.window_wait) = wait;
    }

    /// Panic: the key running its steps stops before its next one, and an app key
    /// waiting for its window stops waiting (its scene stays as it is).
    pub fn stop_steps(&self) {
        self.stop_waiting.notify_waiters();
        if let Some((_, stop)) = lock(&self.running).as_ref() {
            let _ = stop.send(true);
        }
    }

    async fn act(&self, action: &Action, kind: &'static ActionType) -> Step {
        let field = |name: &str| action.field(name).unwrap_or_default().to_string();
        let id = action.id.as_str();
        if id == "wait" {
            let seconds: f64 = field("seconds").parse().unwrap_or(0.0);
            tokio::time::sleep(Duration::from_secs_f64(seconds)).await;
            return Ok(Outcome::done(format!("Waited {} s", number(seconds))));
        }
        if id.starts_with("vertical.") {
            return self.vertical(action).await;
        }
        if id == "app" {
            return self.app(action).await;
        }
        if id.starts_with("call.") {
            return self.call_key(id.trim_start_matches("call."));
        }
        if id == "calendar.join" {
            return self.join_next_call(chrono::Utc::now().timestamp());
        }
        if id == "pc.sleep" {
            return Ok(self.power("sleep").await);
        }
        if crate::actions::KEY_ONLY.contains(&id) && id != "routine.run" {
            return Ok(Outcome::failed("This key works on its own, not as a step"));
        }
        if deck_apps::app(kind.pack).is_some() {
            return Ok(self.other_app(action, kind.pack).await);
        }
        if id == "web.request" {
            // Off the async threads: a device at home can take up to its wait to answer
            let url = action.field("url").unwrap_or_default().to_string();
            let data = action.field("data").unwrap_or_default().to_string();
            let sent = tokio::task::spawn_blocking(move || crate::web::send(&url, &data))
                .await
                .unwrap_or_else(|_| Err("The request stopped".into()));
            let (ok, words) = crate::web::words(&sent);
            return Ok(if ok {
                Outcome::done(words)
            } else {
                Outcome::failed(words)
            });
        }
        if let Some(change) = id.strip_prefix("mic.all.") {
            return self.mics_everywhere(change).await;
        }
        if kind.pack != "obs" {
            return self.on_the_pc(action, kind);
        }
        match id {
            "scene" => {
                if action.field("transition") == Some("cut") {
                    let obs = self.obs()?;
                    let mut asks = vec![("GetSceneTransitionList", Value::Null)];
                    asks.extend(SWITCH_ASKS.map(|ask| (ask, Value::Null)));
                    let seen = obs.batch_within(&asks, false, self.timeout).await?;
                    let at_once =
                        SwitchAtOnce::from(&data(seen.first()), seen.get(1..).unwrap_or_default());
                    self.clear_of_transitions(&at_once).await;
                    let mut requests = at_once.first.clone();
                    requests.push(("SetCurrentProgramScene", scene(action)));
                    let results = obs.batch_within(&requests, false, self.timeout).await?;
                    // The streamer's own transition goes back after the switch, as in Panic
                    self.put_transition_back(&obs, &at_once).await?;
                    if let Some(failed) = results.iter().find(|result| !succeeded(result)) {
                        return Err(as_error(failed).into());
                    }
                } else {
                    self.call("SetCurrentProgramScene", scene(action)).await?;
                }
                Ok(Outcome::done(format!("Switched to {}", field("name"))))
            }
            "mute" | "unmute" => {
                let mut data = input(action);
                data["inputMuted"] = json!(id == "mute");
                self.call("SetInputMute", data).await?;
                Ok(Outcome::done(mute_words(&field("source"), id == "mute")))
            }
            // A press on the transition bar on the PC says how long the transition is
            "transition.slider" => {
                let answer = self.call("GetCurrentSceneTransition", json!({})).await?;
                Ok(match answer["transitionDuration"].as_u64() {
                    Some(ms) => {
                        Outcome::done(format!("Transition: {}", crate::hub::transition_words(ms)))
                    }
                    None => Outcome::done("This transition has no length to set"),
                })
            }
            // Mute all (final design, the Mix page): every mic and desktop sound in OBS, all
            // muted or, when all are, all unmuted; muting keeps each one's level
            "mix.mute_all" => {
                let names = self
                    .sounds_in_obs(
                        &["desktop1", "desktop2", "mic1", "mic2", "mic3", "mic4"],
                        &[&crate::live::DESKTOP_KINDS, &crate::live::MIC_KINDS],
                    )
                    .await?;
                if names.is_empty() {
                    return Ok(Outcome::failed("OBS has no mic or desktop sound set up"));
                }
                let mut any_on = false;
                for name in &names {
                    let answer = self
                        .call("GetInputMute", json!({"inputName": name}))
                        .await?;
                    any_on |= answer["inputMuted"].as_bool() == Some(false);
                }
                for name in &names {
                    self.call(
                        "SetInputMute",
                        json!({"inputName": name, "inputMuted": any_on}),
                    )
                    .await?;
                }
                Ok(Outcome::done(if any_on {
                    format!("Muted {} sounds; each keeps its level", names.len())
                } else {
                    format!("Unmuted {} sounds", names.len())
                }))
            }
            "mute.toggle" | "volume.slider" => {
                let answer = self.call("ToggleInputMute", input(action)).await?;
                let muted = answer["inputMuted"].as_bool() == Some(true);
                Ok(Outcome::done(mute_words(&field("source"), muted)))
            }
            "hide" | "show" | "show.toggle" => {
                let in_scene = match action.field("scene").filter(|s| !s.is_empty()) {
                    Some(scene) => scene.to_string(),
                    None => self.current_scene().await?,
                };
                let listing = self
                    .call("GetSceneItemList", json!({"sceneName": in_scene}))
                    .await?;
                let Some(item) = match_item(&listing["sceneItems"], action) else {
                    return Ok(Outcome::failed(format!(
                        "{} not found in {in_scene}",
                        field("source")
                    )));
                };
                let show = if id == "show.toggle" {
                    item["sceneItemEnabled"].as_bool() != Some(true)
                } else {
                    id == "show"
                };
                let target = json!({"sceneName": in_scene, "sceneItemId": item["sceneItemId"], "sceneItemEnabled": show});
                self.call("SetSceneItemEnabled", target).await?;
                let words = if show { "showing" } else { "hidden" };
                Ok(Outcome::done(format!("{} {words}", field("source"))))
            }
            "stream.start" => {
                self.call("StartStream", Value::Null).await?;
                Ok(Outcome::done("Stream starting"))
            }
            "stream.stop" => {
                self.call("StopStream", Value::Null).await?;
                Ok(Outcome::done("Stream ending"))
            }
            "record.toggle" | "record.start" | "record.stop" => {
                let start = match id {
                    "record.toggle" => {
                        let status = self.call("GetRecordStatus", Value::Null).await?;
                        status["outputActive"].as_bool() != Some(true)
                    }
                    other => other == "record.start",
                };
                if start {
                    self.call("StartRecord", Value::Null).await?;
                    Ok(Outcome::done("Recording"))
                } else {
                    self.call("StopRecord", Value::Null).await?;
                    Ok(Outcome::done("Recording stopped"))
                }
            }
            "replay.save" => {
                self.call("SaveReplayBuffer", Value::Null).await?;
                Ok(Outcome::done("Clip saved"))
            }
            "replay.toggle" => {
                let on =
                    self.call("GetReplayBufferStatus", Value::Null).await?["outputActive"] == true;
                let want = wanted(action, on);
                if want != on {
                    let ask = if want {
                        "StartReplayBuffer"
                    } else {
                        "StopReplayBuffer"
                    };
                    self.call(ask, Value::Null).await?;
                }
                Ok(Outcome::done(if want {
                    "Replay buffer on: Save a clip is ready"
                } else {
                    "Replay buffer off"
                }))
            }
            _ => self.obs_more(action).await,
        }
    }

    /// Volume, filters, Studio Mode, the virtual camera, pausing and chapters. The words
    /// come from what OBS answers, never from what was asked.
    async fn obs_more(&self, action: &Action) -> Step {
        let field = |name: &str| action.field(name).unwrap_or_default().to_string();
        let refused_as = |error: &RequestError, code: u64| error.code() == Some(code);
        match action.id.as_str() {
            "number.live" | "number.dropped" | "number.speed" | "number.cpu" => {
                let numbers = self.numbers().await?;
                Ok(Outcome::done(number_words(&action.id, &numbers)))
            }
            "volume.up" | "volume.down" => {
                let now = self.call("GetInputVolume", input(action)).await?;
                let now = now["inputVolumeDb"].as_f64().unwrap_or(0.0);
                let step = if action.id == "volume.up" {
                    VOLUME_STEP_DB
                } else {
                    -VOLUME_STEP_DB
                };
                let target = (now + step).clamp(-100.0, 0.0); // never louder than as recorded
                let mut data = input(action);
                data["inputVolumeDb"] = json!(target);
                self.call("SetInputVolume", data).await?;
                let confirmed = self.call("GetInputVolume", input(action)).await?;
                let confirmed = confirmed["inputVolumeDb"].as_f64().unwrap_or(0.0);
                Ok(Outcome::done(format!(
                    "{}: {}",
                    field("source"),
                    db_words(confirmed)
                )))
            }
            "filter.toggle" => {
                let place = json!({"sourceName": field("source"), "filterName": field("filter")});
                let on = match self.call("GetSourceFilter", place.clone()).await {
                    Ok(answer) => answer["filterEnabled"].as_bool() == Some(true),
                    Err(error) if refused_as(&error, status::RESOURCE_NOT_FOUND) => {
                        let words = format!("{} not found on {}", field("filter"), field("source"));
                        return Ok(Outcome::failed(words));
                    }
                    Err(error) => return Err(error.into()),
                };
                let mut set = place.clone();
                set["filterEnabled"] = json!(wanted(action, on));
                self.call("SetSourceFilterEnabled", set).await?;
                let on = self.call("GetSourceFilter", place).await?["filterEnabled"].as_bool()
                    == Some(true);
                Ok(Outcome::done(format!(
                    "{} {}",
                    field("filter"),
                    if on { "on" } else { "off" }
                )))
            }
            "volume.set" => {
                let level = field("level").trim().parse::<u8>().unwrap_or(0).min(100);
                let mut data = input(action);
                data["inputVolumeDb"] = json!(crate::levels::fader_db(level));
                self.call("SetInputVolume", data).await?;
                let now = self.call("GetInputVolume", input(action)).await?;
                let now = crate::levels::fader_percent(crate::levels::volume_db(&now));
                Ok(Outcome::done(format!("{} at {now}%", field("source"))))
            }
            "media.source" => self.media_source(action).await,
            "source.refresh" => {
                let mut data = input(action);
                data["propertyName"] = json!("refreshnocache");
                match self.call("PressInputPropertiesButton", data).await {
                    Ok(_) => Ok(Outcome::done(format!("{} refreshed", field("source")))),
                    // No such button (or no such source): it isn't a browser source
                    Err(error) if refused_as(&error, status::RESOURCE_NOT_FOUND) => Ok(
                        Outcome::failed(format!("OBS has no browser source {}", field("source"))),
                    ),
                    Err(error) => Err(error.into()),
                }
            }
            "source.text" => {
                let kind = self.call("GetInputSettings", input(action)).await?;
                let kind = kind["inputKind"].as_str().unwrap_or_default();
                if !kind.starts_with("text_") {
                    return Ok(Outcome::failed(format!(
                        "{} isn't a text source in OBS",
                        field("source")
                    )));
                }
                let words = self.fill_values(&field("text"));
                let mut data = input(action);
                data["inputSettings"] = json!({"text": words});
                data["overlay"] = json!(true);
                self.call("SetInputSettings", data).await?;
                Ok(Outcome::done(if words.is_empty() {
                    format!("{} is empty now", field("source"))
                } else {
                    format!("{}: {words}", field("source"))
                }))
            }
            "stream.picture" => self.stream_picture().await,
            "studio.toggle" => {
                let on = self.call("GetStudioModeEnabled", Value::Null).await?["studioModeEnabled"]
                    == true;
                self.call("SetStudioModeEnabled", json!({"studioModeEnabled": !on}))
                    .await?;
                let on = self.call("GetStudioModeEnabled", Value::Null).await?["studioModeEnabled"]
                    == true;
                Ok(Outcome::done(format!(
                    "Studio Mode {}",
                    if on { "on" } else { "off" }
                )))
            }
            "studio.transition" => {
                match self.call("TriggerStudioModeTransition", Value::Null).await {
                    Ok(_) => Ok(Outcome::done("Transition")),
                    Err(error) if refused_as(&error, status::STUDIO_MODE_NOT_ACTIVE) => {
                        Ok(Outcome::failed("Studio Mode is off"))
                    }
                    Err(error) => Err(error.into()),
                }
            }
            "virtualcam.toggle" => {
                let on = self.call("ToggleVirtualCam", Value::Null).await?["outputActive"] == true;
                Ok(Outcome::done(format!(
                    "Virtual camera {}",
                    if on { "on" } else { "off" }
                )))
            }
            "record.pause.toggle" => {
                let paused = |said: &Value| said["outputPaused"] == true;
                let now = self.call("GetRecordStatus", Value::Null).await?;
                // OBS says yes to a pause even with nothing recording
                if now["outputActive"] != true {
                    return Ok(Outcome::failed("You're not recording"));
                }
                let before = paused(&now);
                self.call("ToggleRecordPause", Value::Null).await?;
                // And when it can't pause (a recording that shares the stream's encoder),
                // so only its own word on the change counts
                for _ in 0..10 {
                    if paused(&self.call("GetRecordStatus", Value::Null).await?) != before {
                        return Ok(Outcome::done(if before {
                            "Recording again"
                        } else {
                            "Recording paused"
                        }));
                    }
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
                Ok(Outcome::failed(
                    "Can't pause: OBS records at Same as stream (OBS Settings › Output)",
                ))
            }
            "chapter.add" => match self.call("CreateRecordChapter", Value::Null).await {
                Ok(_) => Ok(Outcome::done("Moment marked")),
                Err(error) if refused_as(&error, status::OUTPUT_NOT_RUNNING) => {
                    Ok(Outcome::failed("You're not recording"))
                }
                Err(RequestError::Refused { .. }) => Ok(Outcome::failed(
                    "OBS can't mark it: it needs OBS 30.2+, recording Hybrid MP4",
                )),
                Err(error) => Err(error.into()),
            },
            other => Ok(Outcome::failed(format!("This key can't do '{other}' yet"))),
        }
    }

    /// A media source in OBS: play or pause it, start it again, or stop it.
    async fn media_source(&self, action: &Action) -> Step {
        let name = action.field("source").unwrap_or_default().to_string();
        let now = self.call("GetMediaInputStatus", input(action)).await?;
        let playing = now["mediaState"] == "OBS_MEDIA_STATE_PLAYING";
        let paused = now["mediaState"] == "OBS_MEDIA_STATE_PAUSED";
        let (ask, words) = match action.field("job").unwrap_or_default() {
            "stop" => ("STOP", format!("{name} stopped")),
            "start again" => ("RESTART", format!("Playing {name}")),
            _ if playing => ("PAUSE", format!("{name} paused")),
            _ if paused => ("PLAY", format!("Playing {name}")),
            _ => ("RESTART", format!("Playing {name}")),
        };
        let mut data = input(action);
        data["mediaAction"] = json!(format!("OBS_WEBSOCKET_MEDIA_INPUT_ACTION_{ask}"));
        self.call("TriggerMediaInputAction", data).await?;
        Ok(Outcome::done(words))
    }

    /// What's on air, saved as a picture by OBS itself in the person's Pictures folder.
    async fn stream_picture(&self) -> Step {
        let Some(folder) = self.laptop.pictures_folder() else {
            return Ok(Outcome::failed("This PC has no Pictures folder"));
        };
        let folder = folder.join(crate::APP_NAME);
        if std::fs::create_dir_all(&folder).is_err() {
            return Ok(Outcome::failed("Windows didn't let the picture be saved"));
        }
        let scene = self.current_scene().await?;
        let name = format!("{}.png", chrono::Local::now().format("%Y-%m-%d %H-%M-%S"));
        let path = folder.join(&name);
        self.call(
            "SaveSourceScreenshot",
            json!({
                "sourceName": scene,
                "imageFormat": "png",
                "imageFilePath": path.to_string_lossy(),
            }),
        )
        .await?;
        Ok(Outcome::done(format!(
            "Saved in Pictures › {}",
            crate::APP_NAME
        )))
    }

    /// Words with values and the time put in: "Score: {Score}" is "Score: 3". A name in
    /// braces that no value has stays as written.
    pub fn fill_values(&self, text: &str) -> String {
        let mut filled = String::new();
        let mut rest = text;
        while let Some(open) = rest.find('{') {
            let Some(close) = rest[open..].find('}').map(|at| open + at) else {
                break;
            };
            filled.push_str(&rest[..open]);
            let name = rest[open + 1..close].trim().to_lowercase();
            match lock(&self.values).get(&name) {
                Some(value) => filled.push_str(value),
                None => filled.push_str(&rest[open..=close]),
            }
            rest = &rest[close + 1..];
        }
        filled.push_str(rest);
        fill_in(&filled, chrono::Local::now())
    }

    /// A Call key: the same job in whichever call app is open, with that app's own
    /// shortcut. The app in front comes first, then a Zoom meeting, a Meet tab, Teams,
    /// Discord, and Zoom's own window last (it stays open between calls).
    fn call_key(&self, what: &str) -> Step {
        const ZOOM_CALL: &[&str] = &["zoom.exe|meeting", "zoom.exe|webinar"];
        let meet = action_type("meet.mute").map_or(&[][..], |kind| kind.focus);
        let mut open: Vec<(&str, &str, &[&str])> = vec![
            ("zoom", "Zoom", ZOOM_CALL),
            ("meet", "Meet", meet),
            ("teams", "Teams", &["ms-teams.exe", "teams.exe"]),
            ("discord", "Discord", &["discord.exe"]),
            ("zoom", "Zoom", &["zoom.exe"]),
        ];
        let front = self.laptop.front_app().to_lowercase();
        let in_front = |targets: &[&str]| {
            targets
                .iter()
                .any(|target| target.split('|').next() == Some(front.as_str()))
        };
        // The one in front first; the others keep their order
        open.sort_by_key(|(_, _, targets)| !in_front(targets));
        for (app, name, targets) in open {
            if !self.laptop.focus_app(targets).map_err(Fail::Laptop)? {
                continue;
            }
            let Some(kind) = action_type(&format!("{app}.{what}")) else {
                return Ok(Outcome::failed(match (app, what) {
                    ("meet", "leave") => {
                        "Meet has no shortcut to leave: use its red button".to_string()
                    }
                    _ => format!("{name} has no shortcut for that"),
                }));
            };
            self.laptop.hotkey_in_app(kind.keys).map_err(Fail::Laptop)?;
            return Ok(Outcome::done(kind.label.replace(" (hold)", "")));
        }
        Ok(Outcome::failed("No call is open on the PC"))
    }

    /// Sleep, restart or shut down, now. Never while something goes out or is recorded.
    pub(crate) async fn power(&self, what: &str) -> Outcome {
        if let Some(busy) = self.busy().await {
            return Outcome::failed(format!("Not now: {busy}"));
        }
        match self.laptop.power(what) {
            Err(words) => Outcome::failed(words),
            Ok(()) => Outcome::done(match what {
                "sleep" => "Going to sleep",
                "restart" => "Restarting",
                _ => "Shutting down",
            }),
        }
    }

    /// Why the PC mustn't turn off now, if anything says so: a stream or a recording.
    pub(crate) async fn busy(&self) -> Option<&'static str> {
        let vertical = lock(&self.vertical).clone().unwrap_or_default();
        if vertical.streaming || !lock(&self.other_live).is_empty() {
            return Some("you're live");
        }
        if vertical.recording {
            return Some("you're recording");
        }
        for (ask, words) in [
            ("GetStreamStatus", "you're live"),
            ("GetRecordStatus", "you're recording"),
        ] {
            let said = self.call(ask, Value::Null).await;
            if said.is_ok_and(|said| said["outputActive"] == true) {
                return Some(words);
            }
        }
        None
    }

    /// Hold a shortcut down, or let it go, for a Hold a shortcut key.
    pub fn hold_keys(&self, keys: &str, down: bool) -> Outcome {
        if down && self.laptop.front_app().eq_ignore_ascii_case("LockApp.exe") {
            return Outcome::failed("Unlock your PC first");
        }
        let (did, words) = if down {
            (self.laptop.keys_down(keys), format!("Holding {keys}"))
        } else {
            (self.laptop.keys_up(keys), format!("Let go of {keys}"))
        };
        match did {
            Ok(()) => Outcome::done(words),
            Err(error) => Outcome::failed(error),
        }
    }

    /// Stop a sound file a key plays on the PC's speakers.
    pub fn stop_sound_file(&self) {
        self.laptop.stop_sound();
    }

    /// The vertical canvas (the Aitum Vertical plugin). Words come from what it confirms.
    async fn vertical(&self, action: &Action) -> Step {
        let Some(vertical) = lock(&self.vertical).clone() else {
            return Ok(Outcome::failed(
                "No vertical canvas in OBS: it needs the Aitum Vertical plugin",
            ));
        };
        let obs = self.obs()?;
        let ask = |request: &'static str, data: Value| vendor(&obs, request, data, self.timeout);
        match action.id.as_str() {
            "vertical.scene" => {
                let name = action.field("name").unwrap_or_default();
                ask("switch_scene", json!({"scene": name})).await?;
                // The plugin says "done" whatever happened, so ask what is on now
                let on_air = ask("current_scene", json!({})).await?;
                if on_air["scene"].as_str() != Some(name) {
                    return Ok(Outcome::failed(format!("{name} isn't a vertical scene")));
                }
                Ok(Outcome::done(format!("Vertical: {name}")))
            }
            "vertical.stream.start" => {
                if vertical.streaming {
                    return Ok(Outcome::failed("Your vertical stream is already live"));
                }
                ask("start_streaming", json!({})).await?;
                Ok(Outcome::done("Vertical stream starting"))
            }
            "vertical.stream.stop" => {
                if !vertical.streaming {
                    return Ok(Outcome::failed("Your vertical stream isn't live"));
                }
                ask("stop_streaming", json!({})).await?;
                Ok(Outcome::done("Vertical stream ending"))
            }
            "vertical.record.toggle" => {
                ask("toggle_recording", json!({})).await?;
                Ok(Outcome::done(if vertical.recording {
                    "Vertical recording stopping"
                } else {
                    "Vertical recording"
                }))
            }
            _ => {
                if !vertical.backtrack {
                    return Ok(Outcome::failed(
                        "The vertical replay buffer (Backtrack) is off",
                    ));
                }
                let saved = self.clip_saved.notified();
                tokio::pin!(saved);
                saved.as_mut().enable(); // listen before asking, so the news can't slip past
                ask("save_backtrack", json!({})).await?;
                match tokio::time::timeout(Duration::from_secs(3), saved).await {
                    Ok(()) => Ok(Outcome::done("Vertical clip saved")),
                    Err(_) => Ok(Outcome::failed(
                        "The vertical canvas didn't say it saved the clip",
                    )),
                }
            }
        }
    }

    /// An app key: bring the app to the front, or start it, and maybe then put a scene on
    /// air once its window is there. Only what Windows reports counts as open.
    async fn app(&self, action: &Action) -> Step {
        let field = |name: &str| action.field(name).unwrap_or_default().trim().to_string();
        let (path, mode, scene) = (field("path"), field("mode"), field("scene"));
        let program = program_of(&path, &field("program"));
        let name = app_name(&path);
        let laptop = &self.laptop;
        if mode == "scene" && !self.has_obs() {
            return Ok(Outcome::failed("OBS is closed"));
        }
        let in_front = !program.is_empty()
            && laptop
                .focus_app(&[program.as_str()])
                .map_err(Fail::Laptop)?;
        if mode == "front" {
            return Ok(if program.is_empty() {
                Outcome::failed("This key doesn't know the app's program. Pick the app again.")
            } else if in_front {
                Outcome::done(format!("{name} is in front"))
            } else {
                Outcome::failed(format!("{name} isn't open"))
            });
        }
        if !in_front {
            laptop.open_app(&path).map_err(Fail::Laptop)?;
        }
        if mode != "scene" {
            return Ok(Outcome::done(if in_front {
                format!("{name} is in front")
            } else {
                format!("Opened {name}")
            }));
        }
        if !in_front && !self.window_of(&program).await {
            return Ok(Outcome::failed(format!(
                "{name}'s window didn't open, so the scene stays as it is"
            )));
        }
        self.call("SetCurrentProgramScene", json!({ "sceneName": scene }))
            .await?;
        Ok(Outcome::done(format!("{name} is up. {scene} is on air")))
    }

    /// Wait until Windows lists the program's window: false after [`WINDOW_WAIT`], or at
    /// once when Panic is pressed.
    async fn window_of(&self, program: &str) -> bool {
        let wait = *lock(&self.window_wait);
        let started = tokio::time::Instant::now();
        let stopped = self.stop_waiting.notified();
        tokio::pin!(stopped);
        stopped.as_mut().enable(); // listen first, so Panic can't slip past
        loop {
            let open = self.laptop.running_apps();
            if open.iter().any(|app| app.eq_ignore_ascii_case(program)) {
                return true;
            }
            let left = wait.saturating_sub(started.elapsed());
            if left.is_zero() {
                return false;
            }
            tokio::select! {
                _ = tokio::time::sleep(WINDOW_LOOK.min(left)) => {}
                _ = stopped.as_mut() => return false,
            }
        }
    }

    /// Something the PC itself does: a sound, a media key, a shortcut, a program...
    fn on_the_pc(&self, action: &Action, kind: &ActionType) -> Step {
        let field = |name: &str| action.field(name).unwrap_or_default().to_string();
        let laptop = &self.laptop;
        let done = |result: Result<(), String>, words: String| match result {
            Ok(()) => Ok(Outcome::done(words)),
            Err(error) => Err(Fail::Laptop(error)),
        };
        match action.id.as_str() {
            "sound" => done(
                laptop.play_sound(&field("file")),
                format!("Playing {}", file_name(&field("file"))),
            ),
            "media" => {
                let key = field("key");
                done(laptop.media(&key), media_words(&key).to_string())
            }
            "media.now" => done(laptop.media("play_pause"), "Play/pause".into()),
            "keys.down" => done(
                laptop.keys_down(&field("keys")),
                format!("Holding {}", field("keys")),
            ),
            "keys.up" => done(
                laptop.keys_up(&field("keys")),
                format!("Let go of {}", field("keys")),
            ),
            // Windows' lock screen is in front: nothing would go where it's meant to
            "text" | "hotkey" if laptop.front_app().eq_ignore_ascii_case("LockApp.exe") => {
                Ok(Outcome::failed("Unlock your PC first"))
            }
            // The Notes key writes to Home's Notes from the deck; tried alone it says so
            "notes.mark" => Ok(Outcome::done(
                "On the deck, this adds the time to Home's Notes",
            )),
            // A press on an up and down bar: it has no level, so it only says how it works
            "keys.steps" => Ok(Outcome::done("Turn the wheel or drag to step")),
            "hotkey" => done(
                laptop.hotkey(&field("keys")),
                format!("Pressed {}", field("keys")),
            ),
            "folder" | "file" => done(
                laptop.open_app(&field("path")),
                format!("Opened {}", file_name(&field("path"))),
            ),
            "website" => done(laptop.open_website(&field("url")), "Website opened".into()),
            "text" => done(
                laptop.type_text(&fill_in(&field("text"), chrono::Local::now())),
                "Typed".into(),
            ),
            "lock" => done(laptop.lock(), "Locked".into()),
            "number.pc.processor" | "number.pc.graphics" | "number.pc.memory" => {
                Ok(Outcome::done(load_words(&action.id, laptop.pc_load())))
            }
            "voicemeeter.mute" | "voicemeeter.gain.up" | "voicemeeter.gain.down" => {
                let named = field("channel");
                let Some(channel) = voicemeeter_channel(&named) else {
                    return Ok(Outcome::failed("That isn't a VoiceMeeter channel"));
                };
                let change = match action.id.as_str() {
                    "voicemeeter.mute" => "mute",
                    "voicemeeter.gain.up" => "up",
                    _ => "down",
                };
                // What VoiceMeeter read back, never what was asked
                let now = laptop.voicemeeter(&channel, change).map_err(Fail::Laptop)?;
                Ok(Outcome::done(match change {
                    "mute" if now >= 0.5 => format!("{named} muted"),
                    "mute" => format!("{named} on"),
                    _ => format!("{named} at {now:+.0} dB"),
                }))
            }
            "pc.volume.set" => {
                let level = field("level").trim().to_string();
                let set = laptop.windows_volume(&format!("set:{level}"));
                Ok(match set.map_err(Fail::Laptop)? {
                    None => Outcome::failed("No speakers on this PC"),
                    Some((level, _)) => Outcome::done(format!("PC at {level}%")),
                })
            }
            "app.volume.set" => {
                let (program, level) = (field("program"), field("level").trim().to_string());
                let set = laptop.app_volume(&program, &format!("set:{level}"));
                Ok(match set.map_err(Fail::Laptop)? {
                    None => Outcome::failed(format!("{program} isn't playing sound")),
                    Some((level, _)) => Outcome::done(format!("{program} at {level}%")),
                })
            }
            "pc.volume.slider" => {
                Ok(match laptop.windows_volume("mute").map_err(Fail::Laptop)? {
                    None => Outcome::failed("No speakers on this PC"),
                    Some((_, true)) => Outcome::done("PC muted"),
                    Some((level, false)) => Outcome::done(format!("PC at {level}%")),
                })
            }
            "app.volume.up" | "app.volume.down" | "app.mute.toggle" | "app.volume.slider" => {
                let program = field("program");
                let change = match action.id.as_str() {
                    "app.volume.up" => "up",
                    "app.volume.down" => "down",
                    _ => "mute",
                };
                // What Windows read back, never what was asked
                Ok(
                    match laptop.app_volume(&program, change).map_err(Fail::Laptop)? {
                        None => Outcome::failed(format!("{program} isn't playing sound")),
                        Some((_, true)) => Outcome::done(format!("{program} muted")),
                        Some((level, false)) => Outcome::done(format!("{program} at {level}%")),
                    },
                )
            }
            "routine.run" => Ok(Outcome::failed("A routine runs from a key of its own")),
            "words.set" => Ok(self.set_value(action)),
            "value.add" => Ok(self.add_to_value(action)),
            "value.random" => Ok(self.pick_at_random(action)),
            "words.show" => Ok(Outcome::done(
                "Shows the value a Set words or Add to a value key gives it".to_string(),
            )),
            "present.start" | "present.from_here" => {
                // PowerPoint starts its show with F5; Google Slides in a browser needs
                // Ctrl too (Google's own shortcut), since F5 alone reloads the page
                if laptop.focus_app(&["powerpnt.exe"]).map_err(Fail::Laptop)? {
                    return done(laptop.hotkey(kind.keys), kind.label.to_string());
                }
                if !laptop.focus_app(&kind.focus[1..]).map_err(Fail::Laptop)? {
                    return Ok(Outcome::failed(format!("{} isn't open", kind.app)));
                }
                done(
                    laptop.hotkey(&format!("ctrl+{}", kind.keys)),
                    kind.label.to_string(),
                )
            }
            _ if !kind.keys.is_empty() => {
                // A micro control: bring its app to the front, then press its shortcut
                if !kind.focus.is_empty() && !laptop.focus_app(kind.focus).map_err(Fail::Laptop)? {
                    return Ok(Outcome::failed(format!("{} isn't open", kind.app)));
                }
                let pressed = if kind.focus.is_empty() {
                    laptop.hotkey(kind.keys)
                } else {
                    laptop.hotkey_in_app(kind.keys)
                };
                done(pressed, kind.label.replace(" (hold)", ""))
            }
            other => Ok(Outcome::failed(format!("This key can't do '{other}' yet"))),
        }
    }

    // Panic and Undo

    /// Run every Panic step in one OBS batch, with a Cut, and remember how to undo it.
    /// A step that fails doesn't stop the others: hiding most things beats hiding none.
    pub async fn panic(&self, steps: &[Action]) -> Outcome {
        self.stop_steps(); // a key still running its steps must not undo Panic's work
        let steps: Vec<Action> = steps
            .iter()
            .filter(|step| action_type(&step.id).is_some_and(|kind| kind.panic))
            .cloned()
            .collect();
        if !self.has_obs() {
            return self.panic_elsewhere().await;
        }
        if steps.is_empty() {
            return Outcome::failed(
                "Panic has no steps, so nothing was hidden. Add them on the PC: Deck › Panic.",
            );
        }
        // Hiding comes first, in one quick batch with its Undo; anything else Panic was
        // given (plan 6.34: a vertical scene, stopping a recording…) runs right after
        let (hiding, more): (Vec<Action>, Vec<Action>) = steps
            .into_iter()
            .partition(|step| crate::actions::panic_runs_at_once(&step.id));
        let mut outcome = if hiding.is_empty() {
            Outcome::done("Done")
        } else {
            let _guard = self.lock.lock().await;
            *lock(&self.last_panic) = (hiding.clone(), String::new()); // the scene comes in hide()
            let numbered: Vec<(usize, &Action)> = hiding.iter().enumerate().collect();
            match self.hide(&numbered, true).await {
                Ok(outcome) => outcome,
                Err(RequestError::TimedOut) => {
                    return Outcome::failed("OBS didn't answer. Check OBS now.")
                }
                Err(_) => return Outcome::failed("OBS is closed. Nothing was hidden."),
            }
        };
        let mut problems = Vec::new();
        for step in &more {
            let Some(kind) = action_type(&step.id) else {
                continue;
            };
            let elsewhere = lock(&self.elsewhere).clone();
            let doing = elsewhere.and_then(|does| does(step));
            let was_quiet = self.is_quiet();
            let done = match doing {
                Some(doing) => Ok(doing.await),
                None => self.act(step, kind).await,
            };
            if !was_quiet && self.is_quiet() {
                self.panic_made_it_quiet();
            }
            let done = match done {
                Ok(done) => done,
                Err(Fail::Laptop(words)) => Outcome::failed(words),
                Err(Fail::Obs(RequestError::Refused { code, comment, .. })) => {
                    Outcome::failed(refusal(step, code, comment.as_deref()))
                }
                Err(Fail::Obs(_)) => Outcome::failed("OBS didn't answer"),
            };
            if !done.ok {
                problems.push(done.text);
            }
        }
        if !problems.is_empty() {
            outcome.ok = false;
            outcome.text = if outcome.text.starts_with("Panic: ") {
                format!("{}; {}", outcome.text, problems.join("; "))
            } else {
                format!("Panic: {}", problems.join("; "))
            };
        }
        outcome
    }

    /// Try again the Panic steps that didn't work (by their `item` on the sheet), keeping
    /// what already worked and its Undo.
    pub async fn panic_again(&self, items: &[usize]) -> Outcome {
        if !self.has_obs() {
            return Outcome::failed("OBS is closed. Nothing was hidden.");
        }
        let _guard = self.lock.lock().await;
        let (steps, _) = lock(&self.last_panic).clone();
        let numbered: Vec<(usize, &Action)> = steps
            .iter()
            .enumerate()
            .filter(|(index, _)| items.contains(index))
            .collect();
        if numbered.is_empty() {
            return Outcome::failed("Nothing to try again");
        }
        match self.hide(&numbered, false).await {
            Ok(outcome) => outcome,
            Err(RequestError::TimedOut) => Outcome::failed("OBS didn't answer. Check OBS now."),
            Err(_) => Outcome::failed("OBS is closed"),
        }
    }

    /// `fresh`: a new Panic; otherwise a retry. Either way, while an earlier Panic's Undo
    /// is still waiting, the new Undo joins it, so Undo puts back how it was before the
    /// first Panic and not the BRB scene and muted mic the first one left.
    async fn hide(
        &self,
        numbered: &[(usize, &Action)],
        fresh: bool,
    ) -> Result<Outcome, RequestError> {
        let steps: Vec<&Action> = numbered.iter().map(|(_, step)| *step).collect();
        let steps = &steps[..];
        let obs = self.obs().map_err(|_| RequestError::TimedOut)?;
        // 1. What is on now, so Undo can put it back, and which transition is the Cut
        let mutes: Vec<&&Action> = steps
            .iter()
            .filter(|s| matches!(s.id.as_str(), "mute" | "unmute"))
            .collect();
        let mut asks: Vec<(&str, Value)> = vec![
            ("GetCurrentProgramScene", Value::Null),
            ("GetSceneTransitionList", Value::Null),
        ];
        asks.extend(mutes.iter().map(|step| ("GetInputMute", input(step))));
        let looks = asks.len();
        asks.extend(SWITCH_ASKS.map(|ask| (ask, Value::Null)));
        let first = obs.batch_within(&asks, false, self.timeout).await?;
        let on_air = scene_name(&data(first.first()));
        // Before Panic, the scene on air; on Try again, the one that was on air before
        // Panic cut away (steps without a scene act there, and Undo goes back there)
        let current = {
            let mut last = lock(&self.last_panic);
            if (fresh && lock(&self.undo).is_empty()) || last.1.is_empty() {
                last.1 = on_air;
            }
            last.1.clone()
        };
        let at_once =
            SwitchAtOnce::from(&data(first.get(1)), first.get(looks..).unwrap_or_default());
        let was_muted: Vec<Option<bool>> = (0..mutes.len())
            .map(|index| {
                first
                    .get(2 + index)
                    .filter(|result| succeeded(result))
                    .and_then(|result| result["responseData"]["inputMuted"].as_bool())
            })
            .collect();

        // 2. The items to hide or show, in each scene they are in
        let place = |step: &Action| -> String {
            action_field(step, "scene")
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| current.clone())
        };
        let mut item_scenes: Vec<String> = steps
            .iter()
            .filter(|s| matches!(s.id.as_str(), "hide" | "show"))
            .map(|s| place(s))
            .collect();
        item_scenes.sort();
        item_scenes.dedup();
        let lists: Vec<(&str, Value)> = item_scenes
            .iter()
            .map(|scene| ("GetSceneItemList", json!({"sceneName": scene})))
            .collect();
        let listed = if lists.is_empty() {
            Vec::new()
        } else {
            obs.batch_within(&lists, false, self.timeout).await?
        };
        let items_in = |scene: &str| -> Value {
            item_scenes
                .iter()
                .position(|s| s == scene)
                .and_then(|index| listed.get(index))
                .filter(|result| succeeded(result))
                .map(|result| result["responseData"]["sceneItems"].clone())
                .unwrap_or(json!([]))
        };

        // 3. One batch: the Cut, then every step in order
        let mut problems: Vec<String> = Vec::new();
        let mut planned: Vec<Planned> = Vec::new();
        let mut items: Vec<Value> = Vec::new();
        let mut mute_index = 0;
        for (&(number, _), step) in numbered.iter().zip(steps) {
            let field = |name: &str| action_field(step, name).unwrap_or_default().to_string();
            items.push(json!({"item": number, "words": panic_words(step), "ok": false}));
            match step.id.as_str() {
                "scene" => planned.push((
                    ("SetCurrentProgramScene".into(), scene(step)),
                    Some((
                        "SetCurrentProgramScene".into(),
                        json!({"sceneName": current}),
                    )),
                    field("name"),
                    number,
                )),
                "mute" | "unmute" => {
                    let previous = was_muted.get(mute_index).copied().flatten();
                    mute_index += 1;
                    let undo = previous.map(|was| {
                        let mut data = input(step);
                        data["inputMuted"] = json!(was);
                        ("SetInputMute".to_string(), data)
                    });
                    let mut data = input(step);
                    data["inputMuted"] = json!(step.id == "mute");
                    planned.push((("SetInputMute".into(), data), undo, field("source"), number));
                }
                _ => {
                    let in_scene = place(step);
                    let items_found = items_in(&in_scene);
                    let Some(item) = match_item(&items_found, step) else {
                        let problem = format!("{} not found in {in_scene}", field("source"));
                        if let Some(line) = items.last_mut() {
                            line["problem"] = json!(problem);
                        }
                        problems.push(problem);
                        continue;
                    };
                    let target = |enabled: Value| json!({"sceneName": in_scene, "sceneItemId": item["sceneItemId"], "sceneItemEnabled": enabled});
                    planned.push((
                        (
                            "SetSceneItemEnabled".into(),
                            target(json!(step.id == "show")),
                        ),
                        Some((
                            "SetSceneItemEnabled".into(),
                            target(item["sceneItemEnabled"].clone()),
                        )),
                        field("source"),
                        number,
                    ));
                }
            }
        }
        let at_once = if steps.iter().any(|s| s.id == "scene") {
            at_once
        } else {
            SwitchAtOnce::default()
        };
        self.clear_of_transitions(&at_once).await;
        let mut requests = at_once.first.clone();
        let lead = requests.len();
        requests.extend(
            planned
                .iter()
                .map(|((kind, data), _, _, _)| (kind.as_str(), data.clone())),
        );
        let results = if requests.is_empty() {
            Vec::new()
        } else {
            obs.batch_within(&requests, false, self.timeout).await?
        };
        let step_results = results.get(lead..).unwrap_or_default();

        let mut undo: Vec<UndoStep> = Vec::new();
        for ((_, undo_request, name, number), result) in planned.iter().zip(step_results) {
            let line = items.iter_mut().find(|line| line["item"] == json!(number));
            if succeeded(result) {
                // OBS's own answer to this request confirms it
                undo.extend(
                    undo_request
                        .clone()
                        .map(|request| (*number, name.clone(), request)),
                );
                if let Some(line) = line {
                    line["ok"] = json!(true);
                }
            } else {
                let problem = batch_problem(name, result);
                if let Some(line) = line {
                    line["problem"] = json!(problem);
                }
                problems.push(problem);
            }
        }
        for _ in step_results.len()..planned.len() {
            problems.push("OBS didn't finish every step".into());
        }

        // 4. The streamer's own transition goes back, after the switch
        self.put_transition_back(&obs, &at_once).await?;
        undo.reverse();
        {
            // These go back first, then what the earlier Panic changed, so the last word is
            // how it was before the first Panic
            let mut kept = lock(&self.undo);
            undo.extend(kept.drain(..));
            *kept = undo;
        }
        let mut outcome = if problems.is_empty() {
            Outcome::done("Hidden. Tap Undo to bring it back.")
        } else {
            Outcome::failed(format!("Panic: {}", problems.join("; ")))
        };
        outcome.items = Some(items);
        Ok(outcome)
    }

    /// What [`SwitchAtOnce`] changed for one switch goes back to how the streamer had it.
    async fn put_transition_back(
        &self,
        obs: &Client,
        switch: &SwitchAtOnce,
    ) -> Result<(), RequestError> {
        if switch.after.is_empty() {
            return Ok(());
        }
        if switch.settle {
            self.wait_for_transition().await;
        }
        obs.batch_within(&switch.after, false, self.timeout).await?;
        Ok(())
    }

    /// Before another transition is used: OBS says a transition is over about 40 ms before
    /// it is.
    async fn clear_of_transitions(&self, switch: &SwitchAtOnce) {
        if switch.swaps {
            tokio::time::sleep(TRANSITION_TAIL).await;
        }
    }

    /// Wait until OBS isn't in the middle of a fade (at most 2 s).
    async fn wait_for_transition(&self) {
        for _ in 0..40 {
            match self.call(SWITCH_ASKS[0], Value::Null).await {
                Ok(answer) if fading(&answer) => {
                    tokio::time::sleep(Duration::from_millis(50)).await
                }
                _ => return,
            }
        }
    }

    /// Use another transition from now on. Changed in the middle of a fade, OBS would show
    /// no scene change after it, so this waits for the fade to end.
    pub async fn use_transition(&self, name: &str) -> Result<Value, RequestError> {
        self.wait_for_transition().await;
        tokio::time::sleep(TRANSITION_TAIL).await;
        self.call("SetCurrentSceneTransition", json!({"transitionName": name}))
            .await
    }

    /// Put back what the last Panic changed.
    pub async fn undo(&self) -> Outcome {
        let _guard = self.lock.lock().await;
        let undo = lock(&self.undo).clone();
        let quiet = self.is_quiet_by_panic();
        if undo.is_empty() && !quiet {
            return Outcome::failed("Nothing to undo");
        }
        let Ok(obs) = self.obs() else {
            return Outcome::failed("OBS is closed");
        };
        let requests: Vec<(&str, Value)> = undo
            .iter()
            .map(|(_, _, (kind, data))| (kind.as_str(), data.clone()))
            .collect();
        let results = if requests.is_empty() {
            Vec::new()
        } else {
            match obs.batch_within(&requests, false, self.timeout).await {
                Ok(results) => results,
                Err(RequestError::TimedOut) => return Outcome::failed("OBS didn't answer in time"),
                Err(_) => return Outcome::failed("OBS is closed"),
            }
        };
        lock(&self.undo).clear();
        let heard = !quiet || self.mics_everywhere("unmute").await.is_ok();
        if heard && results.len() == requests.len() && results.iter().all(succeeded) {
            Outcome::done("Back as it was")
        } else {
            Outcome::failed("Some things couldn't be put back. Check OBS.")
        }
    }

    /// Bring back one thing Panic changed (its `item` on the sheet), leaving the rest.
    pub async fn bring_back(&self, item: usize) -> Outcome {
        let _guard = self.lock.lock().await;
        let mine: Vec<UndoStep> = lock(&self.undo)
            .iter()
            .filter(|(number, _, _)| *number == item)
            .cloned()
            .collect();
        let Some((_, name, _)) = mine.first().cloned() else {
            return Outcome::failed("Nothing to bring back");
        };
        let Ok(obs) = self.obs() else {
            return Outcome::failed("OBS is closed");
        };
        let requests: Vec<(&str, Value)> = mine
            .iter()
            .map(|(_, _, (kind, data))| (kind.as_str(), data.clone()))
            .collect();
        let results = match obs.batch_within(&requests, false, self.timeout).await {
            Ok(results) => results,
            Err(RequestError::TimedOut) => return Outcome::failed("OBS didn't answer in time"),
            Err(_) => return Outcome::failed("OBS is closed"),
        };
        if !results.is_empty() && results.iter().all(succeeded) {
            lock(&self.undo).retain(|(number, _, _)| *number != item);
            Outcome::done(format!("Back: {name}"))
        } else {
            Outcome::failed(format!("{name} couldn't be put back. Check OBS."))
        }
    }

    // The sound board

    /// Play a board sound: into OBS (viewers hear it), or on this PC's speakers when the
    /// person chose that or OBS is closed. In Test mode, with OBS open, it goes into OBS
    /// for the streamer's headphones only: the PC's speakers could reach the stream
    /// through OBS's desktop sound. Into OBS it plays on `source`, from `start_ms`.
    #[allow(clippy::too_many_arguments)]
    pub async fn play_board_sound(
        &self,
        path: &std::path::Path,
        name: &str,
        loudness: f64,
        on_laptop: bool,
        test: bool,
        source: &str,
        start_ms: u64,
    ) -> Outcome {
        // A sound board copied to another PC, or a file deleted by hand: OBS would play
        // nothing and the phone would still say Playing, so say what's wrong instead.
        if !path.is_file() {
            return Outcome::failed(format!(
                "{name}'s file isn't on this PC any more: add it again on the Sounds page"
            ));
        }
        let obs = lock(&self.obs).clone();
        match obs {
            Some(obs) if !on_laptop || test => {
                match crate::sounds::play_in_obs(&obs, path, loudness, test, source, start_ms).await
                {
                    Ok(()) if test => Outcome::done(format!("Playing {name}: only you hear it")),
                    Ok(()) => Outcome::done(format!("Playing {name}")),
                    Err(text) => Outcome::failed(text),
                }
            }
            _ => match self.laptop.play_sound(&path.to_string_lossy()) {
                Ok(()) => Outcome::done(format!("Playing {name} on the PC")),
                Err(text) => Outcome::failed(text),
            },
        }
    }

    /// OBS now, if it's open (for the board's fades and quieter music).
    pub fn obs_client(&self) -> Option<Arc<Client>> {
        lock(&self.obs).clone()
    }

    /// Stop one of the board's sources (a trimmed sound reaching its end).
    pub async fn stop_board_source(&self, source: &str) {
        let obs = lock(&self.obs).clone();
        if let Some(obs) = obs {
            let _ = crate::sounds::stop_source(&obs, source).await;
        }
    }

    /// One of our own tones on this PC's speakers (plan 4.29); never waits for it.
    pub fn play_tone(&self, tone: crate::tones::Tone) {
        let laptop = self.laptop.clone();
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn_blocking(move || {
                if let Ok(path) = crate::tones::file(tone) {
                    let _ = laptop.play_sound(&path.to_string_lossy());
                }
            });
        }
    }

    pub async fn stop_board_sound(&self) -> Outcome {
        let Some(obs) = lock(&self.obs).clone() else {
            return Outcome::done("Stopped");
        };
        match crate::sounds::stop_in_obs(&obs).await {
            Ok(()) => Outcome::done("Stopped"),
            Err(text) => Outcome::failed(text),
        }
    }

    // Asking OBS

    fn obs(&self) -> Result<Arc<Client>, Fail> {
        lock(&self.obs)
            .clone()
            .ok_or(Fail::Obs(RequestError::Closed(Default::default())))
    }

    /// How busy the whole PC is, read off this thread: Windows' counters take a moment.
    pub async fn pc_load(&self) -> Option<PcLoad> {
        let laptop = self.laptop.clone();
        tokio::task::spawn_blocking(move || laptop.pc_load())
            .await
            .ok()
            .flatten()
    }

    /// The numbers keys show, from OBS's own stream status: `liveFor` (seconds),
    /// `dropped` and `frames`, and `kbps` once two looks are 2 s or more apart; `cpu`,
    /// OBS's processor use in percent, from its stats. Empty
    /// while the stream is off: the phone shows dashes, never a guess.
    pub async fn numbers(&self) -> Result<Value, RequestError> {
        let status = self.call("GetStreamStatus", Value::Null).await?;
        if status["outputActive"].as_bool() != Some(true) {
            *lock(&self.sent) = None;
            // Only the vertical stream is live (plan 6.68): its time on air, from when the
            // plugin said it started, and OBS's processor use. Its plugin shares no speed
            // or dropped frames, so those stay dashes
            let vertical_since = lock(&self.vertical)
                .as_ref()
                .filter(|v| v.streaming)
                .and_then(|v| v.live_since);
            let Some(since) = vertical_since else {
                return Ok(json!({}));
            };
            let wall = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs() as i64);
            let live_for = (wall - since).max(0);
            let mut numbers = json!({"liveFor": live_for, "vertical": true});
            self.add_cpu(&mut numbers, live_for as u64 * 1000).await;
            return Ok(numbers);
        }
        let duration = status["outputDuration"].as_u64().unwrap_or(0);
        let bytes = status["outputBytes"].as_u64().unwrap_or(0);
        let mut numbers = json!({
            "liveFor": duration / 1000,
            "dropped": status["outputSkippedFrames"].as_u64().unwrap_or(0),
            "frames": status["outputTotalFrames"].as_u64().unwrap_or(0),
        });
        {
            let mut last = lock(&self.sent);
            match *last {
                // bytes × 8 per millisecond is kilobits per second
                Some((was, at)) if duration >= at + 2000 && bytes >= was => {
                    numbers["kbps"] = json!((bytes - was) * 8 / (duration - at));
                    *last = Some((bytes, duration));
                }
                Some((_, at)) if duration >= at => {} // too soon: keep the older look
                _ => *last = Some((bytes, duration)),
            }
        }
        self.add_cpu(&mut numbers, duration).await;
        Ok(numbers)
    }

    /// OBS counts the frames it missed since OBS was opened, so a slow start hours ago would
    /// warn all through a stream. This takes off what was there as the stream began (or at
    /// the first look, when this app was opened during it). `duration`: the stream's own
    /// clock, in milliseconds.
    pub fn since_live(&self, duration: u64, general: &mut Value) {
        since(&mut lock(&self.began), duration, general);
    }

    /// OBS's own processor use, and for the phone's Stats its frames a second and the
    /// frames it drew too late of all it drew; each left out (dashes) if OBS doesn't say.
    async fn add_cpu(&self, numbers: &mut Value, duration: u64) {
        if let Ok(mut stats) = self.call("GetStats", Value::Null).await {
            self.since_live(duration, &mut stats);
            if let Some(cpu) = stats["cpuUsage"].as_f64().filter(|cpu| cpu.is_finite()) {
                numbers["cpu"] = json!(cpu.max(0.0).round() as u64);
            }
            if let Some(fps) = stats["activeFps"].as_f64().filter(|fps| fps.is_finite()) {
                numbers["fps"] = json!(fps.max(0.0).round() as u64);
            }
            if let (Some(missed), Some(drawn)) = (
                stats["renderSkippedFrames"].as_u64(),
                stats["renderTotalFrames"].as_u64(),
            ) {
                numbers["missed"] = json!(missed);
                numbers["drawn"] = json!(drawn);
            }
        }
    }

    /// A slider key's volume on the PC (plan 9.13): Windows' own when `program` is
    /// empty, else that program's in Windows' mixer. `change` is "read", "set:45" or
    /// "mute"; the answer is what Windows read back, or None when nothing plays.
    pub async fn pc_volume(
        &self,
        program: &str,
        change: &str,
    ) -> Result<Option<(u8, bool)>, String> {
        let laptop = self.laptop.clone();
        let (program, change) = (program.to_string(), change.to_string());
        tokio::task::spawn_blocking(move || {
            // "front": the program in front of the PC, usually the game (final design's
            // Gaming deck: a game's own volume bar without naming the game)
            let program = if program == FRONT_PROGRAM {
                let front = laptop.front_app().to_lowercase();
                if front.is_empty() {
                    return Ok(None);
                }
                front
            } else {
                program
            };
            if program.is_empty() {
                laptop.windows_volume(&change)
            } else {
                laptop.app_volume(&program, &change)
            }
        })
        .await
        .map_err(|_| "Windows didn't answer".to_string())?
    }

    /// Ask OBS something directly, within this runner's timeout (the phone's Levels).
    pub async fn call_obs(&self, request: &str, data: Value) -> Result<Value, RequestError> {
        self.call(request, data).await
    }

    async fn call(&self, request: &str, data: Value) -> Result<Value, RequestError> {
        let Some(obs) = lock(&self.obs).clone() else {
            return Err(RequestError::Closed(Default::default()));
        };
        obs.call_within(request, data, self.timeout).await
    }

    async fn current_scene(&self) -> Result<String, RequestError> {
        Ok(scene_name(
            &self.call("GetCurrentProgramScene", Value::Null).await?,
        ))
    }
}

/// A PC number key's answer when pressed, in words.
fn load_words(id: &str, load: Option<PcLoad>) -> String {
    let load = load.unwrap_or_default();
    let (figure, busy, unknown) = match id {
        "number.pc.processor" => (load.processor, "The processor is", "The processor"),
        "number.pc.graphics" => (load.graphics, "The graphics card is", "The graphics card"),
        _ => (load.memory, "Memory is", "Memory"),
    };
    match figure {
        Some(percent) if id == "number.pc.memory" => format!("{busy} {}% full", percent.round()),
        Some(percent) => format!("{busy} {}% busy", percent.round()),
        None => format!("{unknown}: Windows hasn't said yet"),
    }
}

/// A number key's answer when pressed, in words.
fn number_words(id: &str, numbers: &Value) -> String {
    let Some(seconds) = numbers["liveFor"].as_u64() else {
        return "Not live".into();
    };
    match id {
        "number.live" => format!(
            "Live for {}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        ),
        "number.dropped" | "number.speed" if numbers["vertical"] == true => {
            "The vertical stream's plugin shares no speed or dropped frames".into()
        }
        "number.dropped" => format!(
            "{} dropped of {} frames",
            numbers["dropped"], numbers["frames"]
        ),
        "number.cpu" => match numbers["cpu"].as_u64() {
            Some(cpu) => format!("OBS uses {cpu}% of the processor"),
            None => "OBS didn't say its processor use".into(),
        },

        _ => match numbers["kbps"].as_u64() {
            Some(kbps) => format!("Sending {kbps} kbps"),
            None => "Sending speed shows after 2 seconds".into(),
        },
    }
}

/// What one Panic step does, as the sheet says it: "Cut to BRB", "Hid Camera".
fn panic_words(step: &Action) -> String {
    let field = |name: &str| action_field(step, name).unwrap_or_default().to_string();
    match step.id.as_str() {
        "scene" => format!("Cut to {}", field("name")),
        "mute" => format!("Muted {}", field("source")),
        "unmute" => format!("Unmuted {}", field("source")),
        "hide" => format!("Hid {}", field("source")),
        "show" => format!("Showed {}", field("source")),
        other => other.to_string(),
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn action_field<'a>(action: &'a Action, name: &str) -> Option<&'a str> {
    action.field(name)
}

/// OBS's own id when the key has it (it follows a rename), else the name.
fn scene(action: &Action) -> Value {
    match action.field("uuid").filter(|uuid| !uuid.is_empty()) {
        Some(uuid) => json!({"sceneUuid": uuid}),
        None => json!({"sceneName": action.field("name").unwrap_or_default()}),
    }
}

fn input(action: &Action) -> Value {
    match action.field("uuid").filter(|uuid| !uuid.is_empty()) {
        Some(uuid) => json!({"inputUuid": uuid}),
        None => json!({"inputName": action.field("source").unwrap_or_default()}),
    }
}

fn scene_name(data: &Value) -> String {
    data["currentProgramSceneName"]
        .as_str()
        .or_else(|| data["sceneName"].as_str())
        .unwrap_or_default()
        .to_string()
}

fn data(result: Option<&Value>) -> Value {
    result
        .map(|result| result["responseData"].clone())
        .unwrap_or(Value::Null)
}

/// What a switch at once asks OBS first, in this order ([`SwitchAtOnce::from`]).
const SWITCH_ASKS: [&str; 4] = [
    "GetCurrentSceneTransitionCursor",
    "GetCurrentSceneTransition",
    "GetStudioModeEnabled",
    "GetCurrentPreviewScene",
];

/// The shortest fade OBS takes, in milliseconds: over before anyone sees it.
const SHORTEST_FADE: u64 = 50;

/// How long after OBS says a transition is over another one can safely be picked.
const TRANSITION_TAIL: Duration = Duration::from_millis(80);

/// Whether OBS is in the middle of a transition.
fn fading(cursor: &Value) -> bool {
    cursor["transitionCursor"]
        .as_f64()
        .is_some_and(|at| at < 1.0)
}

/// How to put a scene on air at once, whatever transition the streamer uses: what goes
/// before the switch, in the same batch, and what goes back after it.
///
/// The streamer's own transition is made as short as OBS allows. Using OBS's Cut instead
/// isn't safe: real OBS (30), given another transition while one runs or in the moment it
/// ends, can show no scene change after it, while still answering that each one worked
/// (until a transition is picked again). Only a transition with a length of its own, like
/// a stinger, makes way for the Cut, and only between transitions.
///
/// In Studio Mode OBS ignores a switch in the middle of a fade (and says it worked), so
/// Studio Mode goes off for that moment.
#[derive(Debug, Default)]
struct SwitchAtOnce {
    first: Vec<(&'static str, Value)>,
    after: Vec<(&'static str, Value)>,
    /// The new switch has to end before `after` is sent.
    settle: bool,
    /// Another transition is used for it, so none may be running.
    swaps: bool,
}

impl SwitchAtOnce {
    /// `list`: GetSceneTransitionList's answer; `seen`: the results of [`SWITCH_ASKS`].
    fn from(list: &Value, seen: &[Value]) -> SwitchAtOnce {
        let mut switch = SwitchAtOnce::default();
        let fading = fading(&data(seen.first()));
        if fading && data(seen.get(2))["studioModeEnabled"].as_bool() == Some(true) {
            let studio = |on: bool| ("SetStudioModeEnabled", json!({"studioModeEnabled": on}));
            switch.first.push(studio(false));
            switch.after.push(studio(true));
            let preview = data(seen.get(3));
            if let Some(preview) = preview["currentPreviewSceneName"].as_str() {
                switch
                    .after
                    .push(("SetCurrentPreviewScene", json!({"sceneName": preview})));
            }
            switch.settle = true;
        }
        if let Some(ms) = data(seen.get(1))["transitionDuration"].as_u64() {
            let length = |ms: u64| {
                (
                    "SetCurrentSceneTransitionDuration",
                    json!({"transitionDuration": ms}),
                )
            };
            switch.first.push(length(SHORTEST_FADE));
            switch.after.push(length(ms));
        } else if let (false, (Some(cut), Some(before))) = (fading, cut_from(list)) {
            if cut != before {
                let to =
                    |name: String| ("SetCurrentSceneTransition", json!({"transitionName": name}));
                switch.first.push(to(cut));
                switch.after.push(to(before));
                switch.swaps = true;
            }
        }
        switch
    }
}

/// The name of OBS's Cut transition (it is translated, so found by its kind) and the
/// transition in use now.
fn cut_from(data: &Value) -> (Option<String>, Option<String>) {
    let cut = data["transitions"].as_array().and_then(|transitions| {
        transitions
            .iter()
            .find(|t| t["transitionKind"].as_str() == Some(CUT_KIND))
            .and_then(|t| t["transitionName"].as_str())
            .map(str::to_string)
    });
    (
        cut,
        data["currentSceneTransitionName"]
            .as_str()
            .map(str::to_string),
    )
}

fn match_item<'a>(items: &'a Value, action: &Action) -> Option<&'a Value> {
    let items = items.as_array()?;
    if let Some(uuid) = action.field("uuid").filter(|uuid| !uuid.is_empty()) {
        if let Some(found) = items
            .iter()
            .find(|item| item["sourceUuid"].as_str() == Some(uuid))
        {
            return Some(found);
        }
    }
    let source = action.field("source").unwrap_or_default();
    items
        .iter()
        .find(|item| item["sourceName"].as_str() == Some(source))
}

fn succeeded(result: &Value) -> bool {
    result["requestStatus"]["result"].as_bool() == Some(true)
}

fn as_error(result: &Value) -> RequestError {
    let status = &result["requestStatus"];
    RequestError::Refused {
        request_type: result["requestType"].as_str().unwrap_or("?").to_string(),
        code: status["code"].as_u64().unwrap_or(0),
        comment: status["comment"].as_str().map(str::to_string),
    }
}

fn batch_problem(name: &str, result: &Value) -> String {
    if result["requestStatus"]["code"].as_u64() == Some(status::RESOURCE_NOT_FOUND) {
        format!("{name} not found in OBS")
    } else {
        format!("OBS couldn't change {name}")
    }
}

/// OBS's refusal, in the streamer's words.
fn refusal(action: &Action, code: u64, comment: Option<&str>) -> String {
    let id = action.id.as_str();
    if code == status::RESOURCE_NOT_FOUND {
        let thing = action
            .field("name")
            .or_else(|| action.field("source"))
            .filter(|thing| !thing.is_empty())
            .unwrap_or("That");
        return format!("{thing} not found in OBS");
    }
    match (id, code) {
        ("stream.start", status::OUTPUT_RUNNING) => "You're already live".into(),
        ("stream.stop", status::OUTPUT_NOT_RUNNING) => "You're not live".into(),
        (record, status::OUTPUT_RUNNING) if record.starts_with("record") => {
            "Already recording".into()
        }
        (record, status::OUTPUT_NOT_RUNNING) if record.starts_with("record") => {
            "Not recording".into()
        }
        (_, status::STUDIO_MODE_NOT_ACTIVE) => {
            "Studio Mode is off in OBS. Turn it on first.".into()
        }
        ("replay.save", status::OUTPUT_NOT_RUNNING) => {
            "Replay buffer is off. A Replay buffer key turns it on.".into()
        }
        _ => comment.map_or_else(
            || "OBS couldn't do that, and gave no reason.".to_string(),
            plain_refusal,
        ),
    }
}

/// OBS's own reasons that people meet, as what to do (beta.10's hand test: "OBS said no:
/// Replay buffer is not available" helped nobody). One we don't know stays in OBS's words.
fn plain_refusal(comment: &str) -> String {
    let said = comment.to_lowercase();
    let known = [
        (
            "replay buffer is not available",
            "OBS has no replay buffer yet. In OBS: Settings › Output › Replay Buffer, tick Enable, then start it.",
        ),
        (
            "virtualcam is not available",
            "OBS has no virtual camera on this PC. Installing OBS again puts it back.",
        ),
    ];
    known
        .iter()
        .find(|(theirs, _)| said.contains(theirs))
        .map_or_else(
            || format!("OBS said no: {comment}"),
            |(_, ours)| (*ours).to_string(),
        )
}

fn mute_words(source: &str, muted: bool) -> String {
    let name = if source.to_lowercase().contains("mic") {
        "Mic"
    } else {
        source
    };
    if muted {
        format!("{name} muted")
    } else {
        format!("{name} on")
    }
}

fn media_words(key: &str) -> &'static str {
    match key {
        "play_pause" => "Play/pause",
        "stop" => "Stop the music",
        "next" => "Next track",
        "previous" => "Previous track",
        "volume_up" => "Volume up",
        "volume_down" => "Volume down",
        _ => "Sound on/off",
    }
}

fn db_words(db: f64) -> String {
    if db <= -100.0 {
        "silent".into()
    } else {
        format!("{db:.0} dB")
    }
}

/// The last part of a Windows or other path: "C:\Sounds\horn.wav" is "horn.wav".
/// The program an app key looks for: the one worked out when the key was made, or a
/// plain program's own file name ("spotify.exe"). Empty when neither is known.
pub fn program_of(path: &str, program: &str) -> String {
    if !program.trim().is_empty() {
        return program.trim().to_lowercase();
    }
    let name = file_name(path.trim()).to_lowercase();
    if name.ends_with(".exe") {
        name
    } else {
        String::new()
    }
}

/// "Spotify" for C:\Apps\Spotify.exe or a Start menu shortcut named Spotify.lnk.
fn app_name(path: &str) -> String {
    let name = file_name(path.trim());
    match name.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => stem.to_string(),
        _ => name,
    }
}

fn file_name(path: &str) -> String {
    let name = path.rsplit(['\\', '/']).next().unwrap_or_default();
    if name.is_empty() {
        path.to_string()
    } else {
        name.to_string()
    }
}

/// "Input 1" → "Strip[0]", "Output 2" → "Bus[1]": VoiceMeeter's own names.
fn voicemeeter_channel(words: &str) -> Option<String> {
    let at = crate::actions::VOICEMEETER_CHANNELS
        .iter()
        .position(|c| *c == words)?;
    Some(if at < 8 {
        format!("Strip[{at}]")
    } else {
        format!("Bus[{}]", at - 8)
    })
}

/// A number of seconds as Python's "g" writes it: 3, 1.5.
fn number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// A value's name as it's kept: trimmed and in lowercase, so Round and round are one.
fn value_name(action: &Action) -> String {
    action
        .field("name")
        .unwrap_or_default()
        .trim()
        .to_lowercase()
}

/// The value a Pick at random key keeps what came up in: the one it names, or one of its
/// own for its list. Its own starts with a mark no one can type as a name.
pub fn random_name(action: &Action) -> String {
    match value_name(action) {
        name if name.is_empty() => format!(
            "\u{1}{}",
            action
                .field("from")
                .unwrap_or_default()
                .trim()
                .to_lowercase()
        ),
        name => name,
    }
}

/// "1 to 6" as its lowest and highest number; None when it's a list of names.
fn number_range(from: &str) -> Option<(i64, i64)> {
    let (first, last) = from.split_once(" to ")?;
    let (first, last) = (first.trim().parse().ok()?, last.trim().parse().ok()?);
    Some((std::cmp::min(first, last), std::cmp::max(first, last)))
}

/// What Pick at random picks from: "Riya, Arjun, Dev", or the numbers of "1 to 6" (the
/// first 1000 of a longer range).
pub fn choices(from: &str) -> Vec<String> {
    if let Some((low, high)) = number_range(from) {
        return (low..=high)
            .take(1000)
            .map(|number| number.to_string())
            .collect();
    }
    from.split(',')
        .map(str::trim)
        .filter(|one| !one.is_empty())
        .map(|one| one.chars().take(crate::hub::MOST_WORDS).collect())
        .collect()
}

/// What an on/off key asks for: on or off when it says which, else the other way round.
fn wanted(action: &Action, on: bool) -> bool {
    match action.field("turn") {
        Some("on") => true,
        Some("off") => false,
        _ => !on,
    }
}

/// A value read as a number, if it is one: "3", " -1.5 ".
fn number_of(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|n| n.is_finite())
}

/// A number as a key shows it: 4, -1, 2.5; never 4.0 or 0.30000000000000004.
fn plain_number(value: f64) -> String {
    let rounded = (value * 1_000_000.0).round() / 1_000_000.0;
    if rounded.fract() == 0.0 && rounded.abs() < 1e15 {
        format!("{}", rounded as i64)
    } else {
        format!("{rounded}")
    }
}

/// A snippet's fill-ins, as the time is when it's typed: {date} "4 December 2026",
/// {time} "3:05 PM", {day} "Friday". Anything else in braces stays as written.
pub fn fill_in(text: &str, now: chrono::DateTime<chrono::Local>) -> String {
    text.replace("{date}", &now.format("%-d %B %Y").to_string())
        .replace("{time}", &crate::times::of(&now))
        .replace("{day}", &now.format("%A").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_counts_start_with_the_stream() {
        let stats = |missed: u64, drawn: u64| {
            json!({"renderSkippedFrames": missed, "renderTotalFrames": drawn,
                   "outputSkippedFrames": 2, "outputTotalFrames": drawn})
        };
        let mut began = None;
        let mut look = |duration: u64, missed: u64, drawn: u64| {
            let mut general = stats(missed, drawn);
            since(&mut began, duration, &mut general);
            [
                &general["renderSkippedFrames"],
                &general["renderTotalFrames"],
                &general["outputSkippedFrames"],
            ]
            .map(|n| n.as_u64().unwrap())
        };
        assert_eq!(look(2_000, 3887, 160_000), [0, 0, 0]);
        assert_eq!(look(4_000, 3890, 160_060), [3, 60, 0]);
        // The next stream: its clock starts again, and so do the counts
        assert_eq!(look(1_000, 3950, 200_000), [0, 0, 0]);
        // OBS counts anew after its video settings change
        assert_eq!(look(3_000, 5, 90), [0, 0, 0]);
        let mut silent = json!({"cpuUsage": 3.0});
        since(&mut None, 0, &mut silent);
        assert_eq!(silent, json!({"cpuUsage": 3.0}), "dashes stay dashes");
    }
}
