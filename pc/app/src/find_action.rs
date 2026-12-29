//! Finding a key by what a person calls it: "hotkey", "shut down", "soundboard" or
//! "spotify" find the right action even though its name says something else. Any order of
//! words works. The words live here, not in the action table, so the table stays the list
//! of what a key does.

use deck_core::actions::ActionType;

/// Words people use, and the actions they mean: an id, or "browser.*" for every id that
/// starts so.
const ALSO: &[(&str, &[&str])] = &[
    (
        "zoom bigger larger text eyesight accessibility",
        &["work.magnify", "work.magnify_less", "work.magnify_off"],
    ),
    (
        "screen reader blind read aloud accessibility",
        &["work.narrator"],
    ),
    (
        "hotkey keybind keyboard keystroke key combo press",
        &[
            "hotkey",
            "hotkey.hold",
            "keys.down",
            "keys.up",
            "keys.steps",
        ],
    ),
    (
        "macro multi action several sequence automation",
        &["wait", "repeat", "only.if", "value.if", "routine.run"],
    ),
    (
        "shut down turn off power switch off computer laptop",
        &["pc.shutdown", "pc.sleep", "pc.restart"],
    ),
    ("reboot", &["pc.restart"]),
    ("suspend hibernate standby", &["pc.sleep"]),
    (
        "soundboard sound board sfx effect meme jingle airhorn audio",
        &["board.play", "board.random", "board.stop", "sound"],
    ),
    (
        "spotify youtube music song track player pause play skip next stop",
        &["media", "media.now", "media.source", "app.volume.*", "app"],
    ),
    (
        "louder quieter sound level loudness mixer",
        &[
            "volume.*",
            "app.volume.*",
            "pc.volume.*",
            "voicemeeter.*",
            "media",
            "mix.mute_all",
        ],
    ),
    (
        "microphone mic silence",
        &[
            "mute",
            "unmute",
            "mute.toggle",
            "mic.*",
            "call.mute",
            "slack.mute",
        ],
    ),
    (
        "webcam cam video face",
        &["call.camera", "virtualcam.toggle", "show.toggle"],
    ),
    (
        "brb away pause screen",
        &["break.timer", "scene", "scene.back"],
    ),
    (
        "start streaming broadcast online air",
        &["stream.start", "vertical.stream.start"],
    ),
    (
        "stop streaming offline finish",
        &["stream.stop", "vertical.stream.stop"],
    ),
    (
        "highlight instant replay last seconds shadowplay",
        &[
            "replay.save",
            "replay.toggle",
            "gamebar.clip",
            "vertical.clip",
            "streamlabs.replay.save",
        ],
    ),
    (
        "screenshot snip print screen capture photo image",
        &["work.screenshot", "stream.picture", "gamebar.picture"],
    ),
    (
        "capture record video",
        &["work.record_screen", "gamebar.record", "record.toggle"],
    ),
    (
        "dictate dictation speech speak write",
        &["work.voice_typing"],
    ),
    (
        "subtitles cc deaf hearing",
        &["work.live_captions", "youtube.captions"],
    ),
    (
        "monitor projector display hdmi tv duplicate extend",
        &["work.second_screen", "work.other_screen"],
    ),
    (
        "wifi bluetooth brightness night airplane network",
        &["work.quick_settings"],
    ),
    ("speakers headphones output device", &["work.sound_output"]),
    ("frozen stuck kill slow cpu ram", &["work.task_manager"]),
    (
        "lamp bulb led ring light turn off on",
        &[
            "elgato.toggle",
            "hue.toggle",
            "hue.off",
            "elgato.*",
            "hue.*",
        ],
    ),
    (
        "timer alarm clock time",
        &["countdown", "stopwatch", "clock.now", "break.timer"],
    ),
    (
        "smart home plug fan ac switch",
        &["homeassistant.service", "web.request", "hue.*"],
    ),
    ("http api webhook ifttt url", &["web.request"]),
    ("link page site url", &["website"]),
    ("program launch start game software exe", &["app"]),
    (
        "files documents downloads explorer",
        &["folder", "file", "work.explorer"],
    ),
    (
        "paste phrase email address canned reply signature template",
        &["text"],
    ),
    ("dice roll coin flip choose who name", &["value.random"]),
    (
        "bitrate fps frames stats health",
        &["number.speed", "number.dropped", "number.live"],
    ),
    (
        "raffle wheel lucky winner",
        &["giveaway.draw", "value.random"],
    ),
    (
        "score points wins deaths kills tally count",
        &[
            "counter",
            "value.add",
            "words.show",
            "words.set",
            "source.text",
        ],
    ),
    (
        "pomodoro focus alarm timer study",
        &["countdown", "stopwatch", "break.timer"],
    ),
    (
        "reminder notify notification alert water stretch",
        &["message.show"],
    ),
    ("time date hour", &["clock.now"]),
    ("profile layout page change", &["deck.open"]),
    (
        "fade stinger wipe",
        &["transition.set", "transition.slider", "studio.transition"],
    ),
    (
        "reload fix overlay alerts widget stuck",
        &["source.refresh", "browser.reload"],
    ),
    ("title label caption overlay words", &["source.text"]),
    ("intro outro video playlist", &["media.source"]),
    (
        "ptt walkie talkie push talk hold",
        &["mic.push_to_talk", "hotkey.hold"],
    ),
    ("hang up end call quit meeting", &["call.leave"]),
    (
        "calendar meeting appointment zoom teams google meet webex",
        &["calendar.join"],
    ),
    ("pick up accept incoming ring", &["teams.answer"]),
    ("reject ignore incoming ring", &["teams.decline"]),
    (
        "powerpoint ppt google slides slideshow clicker",
        &["present.*"],
    ),
    (
        "vscode cursor ide editor developer programming",
        &["code.*"],
    ),
    (
        "chrome edge firefox brave internet",
        &[
            "browser.*",
            "work.new_tab",
            "work.close_tab",
            "work.reopen_tab",
        ],
    ),
    ("game bar xbox gaming", &["gamebar.*"]),
    ("gif emote smiley", &["work.emoji"]),
    ("sign busy status door", &["sign.set", "slack.status"]),
];

/// The call apps a Call key works in, as people type them. Its name says none of them, and
/// "mute zoom" has to find it.
const CALL_APPS: &str = "zoom google meet teams discord";

/// The apps an action works in, in small letters, to find it by.
fn apps(kind: &ActionType) -> String {
    match kind.id.starts_with("call.") {
        true => CALL_APPS.to_string(),
        false => kind.app.to_lowercase(),
    }
}

/// Whether an entry of [`ALSO`] names this action.
fn names(entry: &str, id: &str) -> bool {
    match entry.strip_suffix('*') {
        Some(start) => id.starts_with(start),
        None => entry == id,
    }
}

/// How well an action matches what's typed: 0 is best, None is no match. Its own name
/// comes before its group or app, and those before a word people use for it.
fn place(kind: &ActionType, group: &str, typed: &str, words: &[&str]) -> Option<(u8, usize)> {
    let label = kind.label.to_lowercase();
    if label.starts_with(typed) {
        return Some((0, 0));
    }
    // "zoom" is Zoom's own keys, then the Call keys, before everything else that zooms
    let app = format!(" {CALL_APPS}").contains(&format!(" {typed}"));
    if app && typed.len() > 2 && kind.id.starts_with("call.") {
        return Some((0, 1));
    }
    if label.contains(typed) {
        return Some((1, 0));
    }
    let starts_a_word = |text: &str, word: &str| {
        text.split(|c: char| !c.is_alphanumeric())
            .any(|one| one.starts_with(word))
    };
    if words.iter().all(|word| starts_a_word(&label, word)) {
        return Some((2, 0));
    }
    let own = format!("{label} {}", apps(kind));
    if own.contains(typed) || words.iter().all(|word| starts_a_word(&own, word)) {
        return Some((3, 0));
    }
    // "shutdown" is Shut down, and "play pause" is Play/pause
    let letters = |text: &str| -> String { text.chars().filter(|c| c.is_alphanumeric()).collect() };
    let together = letters(typed);
    if together.len() > 3 && letters(&label).contains(&together) {
        return Some((3, 0));
    }
    // How far down a word's own list this action is: the likeliest is first there. A
    // letter or two would start nearly every word, so they count only as a whole one
    let also = |word: &str| {
        ALSO.iter()
            .filter(|(said, _)| match word.len() {
                0..3 => said.split(' ').any(|one| one == word), // "hang up", "tv"
                _ => starts_a_word(said, word),
            })
            .filter_map(|(_, actions)| actions.iter().position(|entry| names(entry, kind.id)))
            .min()
    };
    let far: Option<usize> = words
        .iter()
        .map(|word| match starts_a_word(&own, word) {
            true => Some(0),
            false => also(word),
        })
        .sum();
    if let Some(far) = far {
        return Some((4, far));
    }
    // Last, everything in a group of that name
    let grouped = format!("{own} {}", group.to_lowercase());
    words
        .iter()
        .all(|word| starts_a_word(&grouped, word) || also(word).is_some())
        .then_some((5, 0))
}

/// The actions that match what's typed, best first; all of them, as they came, for
/// nothing typed. Only when no name matches do the lines under them count.
pub fn find(
    kinds: Vec<&'static ActionType>,
    typed: &str,
    group_of: impl Fn(&str) -> &'static str,
) -> Vec<&'static ActionType> {
    let typed = typed.trim().to_lowercase();
    if typed.is_empty() {
        return kinds;
    }
    let mut words: Vec<&str> = typed.split_whitespace().collect();
    if words.iter().any(|word| !SMALL.contains(word)) {
        words.retain(|word| !SMALL.contains(word)); // "clip that" is about a clip
    }
    let mut found: Vec<((u8, usize), &'static ActionType)> = kinds
        .iter()
        .filter_map(|kind| Some((place(kind, group_of(kind.pack), &typed, &words)?, *kind)))
        .collect();
    if found.is_empty() {
        return kinds
            .into_iter()
            .filter(|kind| {
                let hint = kind.hint.to_lowercase();
                words.iter().all(|word| hint.contains(word))
            })
            .collect();
    }
    found.sort_by_key(|(place, _)| *place); // a stable sort: the table's order stays
    found.into_iter().map(|(_, kind)| kind).collect()
}

/// Words that say nothing about which key is meant.
const SMALL: [&str; 12] = [
    "a", "an", "the", "that", "this", "my", "your", "to", "of", "i", "please", "make",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::library;
    use deck_core::actions::ACTIONS;

    fn first(typed: &str) -> &'static str {
        library(typed, "").first().map_or("nothing", |kind| kind.id)
    }

    #[test]
    fn what_people_type_finds_the_right_key() {
        for (typed, wanted) in [
            ("hotkey", "hotkey"),
            ("shut down", "pc.shutdown"),
            ("shutdown", "pc.shutdown"),
            ("soundboard", "board.play"),
            ("replay buffer", "replay.toggle"),
            ("instant replay", "replay.save"),
            ("screenshot", "work.screenshot"),
            ("dice", "value.random"),
            ("spotify", "media"),
            ("subtitles", "work.live_captions"),
            ("reminder", "message.show"),
            ("refresh alerts", "source.refresh"),
            ("clip that", "replay.save"),
            ("turn off my PC", "pc.shutdown"),
            ("bigger text", "work.magnify"),
            ("stop music", "media"),
            ("next song", "media"),
            ("turn off light", "elgato.toggle"),
            ("timer", "break.timer"),
            ("open spotify", "app"),
            ("random name", "value.random"),
            ("bitrate", "number.speed"),
            ("mute zoom", "call.mute"),
            ("teams camera", "call.camera"),
            ("google meet", "call.mute"),
            ("share screen teams", "call.share"),
            ("leave zoom", "call.leave"),
            ("hang up", "call.leave"),
            ("pick up", "teams.answer"),
            ("record zoom", "zoom.record"),
            ("webcam", "call.camera"),
            ("music", "media"),
        ] {
            assert_eq!(first(typed), wanted, "{typed}");
        }
    }

    #[test]
    fn words_in_any_order_and_part_typed_still_match() {
        assert_eq!(first("volume set"), "volume.set");
        assert!(library("mute zoom", "")
            .iter()
            .any(|kind| kind.id == "call.mute"));
        assert!(library("scre", "")
            .iter()
            .any(|kind| kind.id == "work.screenshot"));
        assert!(library("zzzz", "").is_empty());
    }

    #[test]
    fn a_call_apps_name_finds_its_own_keys_then_the_call_keys() {
        let ids =
            |typed: &str| -> Vec<&str> { library(typed, "").iter().map(|kind| kind.id).collect() };
        let call = [
            "call.mute",
            "call.camera",
            "call.hand",
            "call.share",
            "call.chat",
            "call.leave",
        ];
        assert_eq!(ids("zoom")[0], "zoom.record");
        assert_eq!(ids("zoom")[1..7], call);
        assert_eq!(ids("Teams")[..2], ["teams.answer", "teams.decline"]);
        assert_eq!(ids("Teams")[2..8], call);
        assert_eq!(ids("google meet")[..6], call);
        assert_eq!(ids("meet")[..6], call);
    }

    #[test]
    fn an_action_that_left_the_list_is_never_found() {
        for old in deck_core::actions::OLD_ACTIONS {
            for words in ["", old.label, old.app] {
                let found = library(words, "");
                assert!(found.iter().all(|kind| kind.id != old.id), "{}", old.id);
            }
            let steps = crate::editor::step_library("", old.pack);
            assert!(steps.iter().all(|kind| kind.id != old.id), "{}", old.id);
        }
    }

    #[test]
    fn a_name_comes_before_a_word_people_use() {
        let found = library("play", "");
        assert!(found[0].label.to_lowercase().starts_with("play"));
    }

    #[test]
    fn every_action_named_here_is_one() {
        for (words, actions) in ALSO {
            for entry in *actions {
                assert!(
                    ACTIONS.iter().any(|kind| names(entry, kind.id)),
                    "{entry} ({words}) is no action"
                );
            }
        }
    }
}
