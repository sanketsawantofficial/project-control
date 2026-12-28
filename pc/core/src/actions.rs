//! Everything a key can do: a closed list. A key's action must be one of these, with
//! the fields this list gives it, or the deck won't load. Before the switch the list
//! is generated from the current app's (scripts/export_actions.py).

#[rustfmt::skip]
mod table;
#[rustfmt::skip]
mod old;

pub use old::OLD_ACTIONS;
pub use table::ACTIONS;

/// The media keys a "media" action can press.
pub const MEDIA_KEYS: [&str; 7] = [
    "play_pause",
    "stop",
    "next",
    "previous",
    "volume_up",
    "volume_down",
    "volume_mute",
];
/// The longest one Wait step may be, in seconds.
pub const MAX_WAIT_SECONDS: f64 = 30.0;

/// The groups the editor shows actions in.
pub const PACKS: [(&str, &str); 18] = [
    ("obs", "OBS"),
    ("laptop", "This PC"),
    ("clocks", "Timers and counters"),
    ("work", "Work"),
    ("meetings", "Meetings"),
    ("present", "Presenting"),
    ("gaming", "Gaming"),
    ("browser", "Browser and video"),
    ("editing", "Editing"),
    ("coding", "Coding"),
    ("vertical", "Vertical stream"),
    ("steps", "Steps"),
    ("vmix", "vMix"),
    ("streamlabs", "Streamlabs Desktop"),
    ("voicemeeter", "VoiceMeeter"),
    ("elgato", "Elgato light"),
    ("homeassistant", "Home Assistant"),
    ("hue", "Philips Hue"),
];

/// What a field holds, which says how it is checked and how the editor asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    /// A scene in OBS.
    Scene,
    /// A source (input) in OBS.
    Source,
    /// OBS's own id for a scene or source, so a key follows a rename. Never shown.
    Hidden,
    /// A transition: only "cut" so far.
    Cut,
    /// A filter on a source.
    Filter,
    /// A sound file on this PC.
    File,
    /// One of [`MEDIA_KEYS`].
    Media,
    /// A keyboard shortcut, like "ctrl+shift+m".
    Keys,
    /// A program, file or folder on this PC.
    Path,
    /// A web address.
    Url,
    /// Text to type.
    Text,
    /// A scene on the vertical canvas.
    VerticalScene,
    /// A number of seconds, for Wait.
    Seconds,
    /// One of this PC's routines, by its name.
    Routine,
    /// One of the desk signs, [`crate::deck::DESK_SIGNS`].
    Sign,
    /// What an app key does: one of [`APP_MODES`].
    AppMode,
    /// Whole minutes, 1 to [`MAX_BREAK_MINUTES`].
    Minutes,
    /// How many times a Repeat step runs the steps above it: 2 to [`MAX_REPEAT`].
    Times,
    /// A program by its file name, like "zoom.exe", for an Only if step.
    Program,
    /// When an Only if step goes on: one of [`ONLY_IF`].
    When,
    /// A short name in another app: a vMix function or input, a Streamlabs scene.
    Name,
    /// A VoiceMeeter channel: one of [`VOICEMEETER_CHANNELS`].
    Channel,
    /// How an Only if a value step compares (plan 9.18): one of [`COMPARE`].
    Compare,
    /// A number to add to a value, like 1, -1 or 2.5 (plan 9.18).
    Amount,
    /// A switch that keeps a snippet's words off the phones (final design, Work deck):
    /// "on" or empty.
    Private,
    /// How a bar key feels (final design, "Edit deck: a bar key"): its step, finger travel,
    /// saved level, send when let go, height and tap. The field's name says which, and
    /// [`bar_option_values`] what it takes ("saved" is a level, 0 to 100; "letGo" is "on").
    BarOption,
    /// What a key that turns something on or off does: one of [`TURNS`], or empty for a tap
    /// that turns it on, then off.
    Turn,
    /// One of OBS's transitions, by its name.
    Transition,
    /// What a key does to a media source: one of [`MEDIA_JOBS`].
    MediaJob,
    /// A volume, a whole number from 0 to 100.
    Level,
    /// A sound on the sound board, by its name.
    BoardSound,
    /// A group of the sound board's sounds, by its name.
    SoundGroup,
    /// One of this PC's decks, by its name.
    Deck,
}

/// What an on/off key can do besides turning a thing on, then off.
pub const TURNS: [&str; 2] = ["on", "off"];

/// What a media source key does. The first is a tap that plays, then pauses.
pub const MEDIA_JOBS: [&str; 3] = ["play or pause", "start again", "stop"];

/// What a bar key's option can be, by the field's name; empty for a level or a switch.
pub fn bar_option_values(name: &str) -> &'static [&'static str] {
    match name {
        "barStep" => &["1", "5", "10"],
        "travel" => &["Short", "Normal", "Long"],
        "tall" => &["1", "2", "3"],
        "tap" => &["Open − and +", "Mute or unmute"],
        _ => &[],
    }
}

/// VoiceMeeter's channels as a key names them: its inputs (strips) and outputs (buses).
pub const VOICEMEETER_CHANNELS: [&str; 16] = [
    "Input 1", "Input 2", "Input 3", "Input 4", "Input 5", "Input 6", "Input 7", "Input 8",
    "Output 1", "Output 2", "Output 3", "Output 4", "Output 5", "Output 6", "Output 7", "Output 8",
];

/// A Repeat step (plan 9.4) runs the steps above it at most this many times in all.
pub const MAX_REPEAT: u32 = 20;
/// What an Only if step checks: the program is the one in front, or is open at all.
pub const ONLY_IF: [&str; 2] = ["is in front", "is open"];
/// How an Only if a value step compares its value (plan 9.18).
pub const COMPARE: [&str; 4] = ["is", "is not", "is more than", "is less than"];

/// A break timer runs for at most this many minutes.
pub const MAX_BREAK_MINUTES: u32 = 120;

/// Keys that work on their own only, never as a step of a key or a routine: the PC keeps
/// what they count (a routine, the show plan, a break).
pub const KEY_ONLY: [&str; 13] = [
    "routine.run",
    "float.chat",
    "float.mini",
    "plan.next",
    "giveaway.start",
    "giveaway.draw",
    "giveaway.end",
    "break.timer",
    "counter",
    "stopwatch",
    "countdown",
    "clock.now",
    "hotkey.hold",
];

/// What an app key does. "open" (also when the key has no mode, as keys made before
/// 0.61.0): bring it to the front if it's open, else start it. "scene": the same, then
/// wait for its window and put a scene on air. "front": only if it's open; never starts it.
pub const APP_MODES: [&str; 3] = ["open", "scene", "front"];

/// One field of an action.
#[derive(Debug)]
pub struct Field {
    pub name: &'static str,
    pub kind: FieldKind,
    /// How the editor names it.
    pub label: &'static str,
    pub required: bool,
}

/// One thing a key can do.
#[derive(Debug)]
pub struct ActionType {
    /// What the deck file stores as "do".
    pub id: &'static str,
    /// Its group in the editor: one of [`PACKS`].
    pub pack: &'static str,
    /// How the editor names it.
    pub label: &'static str,
    /// One of the outline icons.
    pub icon: &'static str,
    pub fields: &'static [Field],
    /// Runs something on the PC (a program, a shortcut, a website): a phone may never
    /// make one, or change what one runs.
    pub laptop_only: bool,
    /// Allowed as a Panic step: it always ends in the same place.
    pub panic: bool,
    /// Greyed out on the phone while OBS is closed.
    pub needs_obs: bool,
    /// One plain sentence for the editor.
    pub hint: &'static str,
    /// For an app's fixed shortcut: the keys, pressed after bringing `focus` to the front.
    pub keys: &'static str,
    /// The program (and, after "|", a word in its window title) that gets the shortcut.
    pub focus: &'static [&'static str],
    /// The app's name, for "Teams isn't open".
    pub app: &'static str,
    /// The phone asks for a long press (ending a stream, leaving a call).
    pub hold: bool,
    /// Only one of several steps, never a whole key (Wait).
    pub step_only: bool,
}

impl ActionType {
    /// What a new key for it is called: its own words, without "on/off" and "(hold)". The
    /// key lights up when it's on and shows a hand when it's held, and the shorter name
    /// fits a phone whole. A number's goes without the list's "Number: " and "PC's ": the
    /// key says "Processor" over its number.
    pub fn key_name(&self) -> String {
        let name = self.label.trim_end_matches(" (hold)");
        let name = name.trim_end_matches(" on/off");
        let Some(number) = name.strip_prefix("Number: ") else {
            return name.to_string();
        };
        let mut letters = number.strip_prefix("PC's ").unwrap_or(number).chars();
        letters.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(letters).collect()
        })
    }

    /// The key still has the name this gave it, now or in an older version.
    pub fn named(&self, label: &str) -> bool {
        label == self.key_name() || label == self.label
    }
}

/// What a music key is called: "Play/pause", "Next track".
pub fn media_name(key: &str) -> Option<&'static str> {
    Some(match key {
        "play_pause" => "Play/pause",
        "stop" => "Stop the music",
        "next" => "Next track",
        "previous" => "Previous track",
        "volume_up" => "Volume up",
        "volume_down" => "Volume down",
        "volume_mute" => "Sound on/off",
        _ => return None,
    })
}

/// An action's drawing. A music key shows what it does (play, next, louder), not one note
/// for all of them.
pub fn icon_of(action: &crate::deck::Action) -> &'static str {
    if action.id == "media" {
        match action.field("key").unwrap_or_default() {
            "play_pause" => return "play",
            "stop" => return "stop",
            "next" => return "skipNext",
            "previous" => return "skipBack",
            "volume_up" | "volume_down" | "volume_mute" => return "sound",
            _ => {}
        }
    }
    action_type(&action.id).map_or("", |kind| kind.icon)
}

/// The action with this id, if there is one: one a person can pick, or one that left the
/// list and still works in the decks that have it.
pub fn action_type(id: &str) -> Option<&'static ActionType> {
    ACTIONS
        .iter()
        .chain(OLD_ACTIONS)
        .find(|action| action.id == id)
}

/// Whether a person can pick this action for a key: it hasn't left the list.
pub fn is_offered(id: &str) -> bool {
    ACTIONS.iter().any(|action| action.id == id)
}

/// The ids of every action Panic may use.
/// The Panic steps that run at once, in one OBS batch that Undo puts back (plan 6.62).
/// Every other Panic step runs after them, one by one, without Undo. The runner and the
/// Panic editor both read this, so what the editor says is what happens.
pub const PANIC_AT_ONCE: [&str; 5] = ["scene", "mute", "unmute", "hide", "show"];

pub fn panic_runs_at_once(id: &str) -> bool {
    PANIC_AT_ONCE.contains(&id)
}

pub fn panic_actions() -> impl Iterator<Item = &'static str> {
    ACTIONS.iter().filter(|a| a.panic).map(|a| a.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_id_is_listed_once() {
        let mut ids: Vec<&str> = ACTIONS.iter().chain(OLD_ACTIONS).map(|a| a.id).collect();
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len());
    }

    #[test]
    fn every_action_is_in_a_known_pack() {
        for action in ACTIONS.iter().chain(OLD_ACTIONS) {
            assert!(
                PACKS.iter().any(|(pack, _)| *pack == action.pack),
                "{}",
                action.id
            );
        }
    }

    #[test]
    fn a_shortcut_key_always_says_which_program_gets_it() {
        for action in ACTIONS
            .iter()
            .chain(OLD_ACTIONS)
            .filter(|a| a.pack != "work" && !a.keys.is_empty())
        {
            if action.pack != "gaming" {
                assert!(
                    !action.focus.is_empty(),
                    "{} has keys but no program",
                    action.id
                );
            }
        }
    }

    #[test]
    fn an_action_that_left_the_list_has_a_call_key_that_does_the_same() {
        assert_eq!(OLD_ACTIONS.len(), 15);
        for old in OLD_ACTIONS {
            assert!(action_type(old.id).is_some() && !is_offered(old.id));
            let job = old.id.split('.').nth(1).unwrap();
            let call = action_type(&format!("call.{job}")).unwrap();
            assert!(is_offered(call.id), "{} is a key to pick", call.id);
            assert_eq!(
                (old.icon, old.hold, old.laptop_only, old.pack),
                (call.icon, call.hold, call.laptop_only, call.pack),
                "{}",
                old.id
            );
        }
        // What no Call key does stays in the list
        for id in ["teams.answer", "teams.decline", "zoom.record"] {
            assert!(is_offered(id), "{id}");
        }
    }

    #[test]
    fn panic_steps_never_run_programs() {
        for id in panic_actions() {
            assert!(!action_type(id).unwrap().laptop_only, "{id}");
        }
    }
}
