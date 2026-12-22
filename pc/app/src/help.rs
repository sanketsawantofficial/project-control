//! Help for each page (plan 6.66): what the page is for, three steps for its main task,
//! the words it uses, and its guide on the website. Opened by the ? beside the page's
//! name, or F1. Only words: nothing is sent anywhere until the guide is opened.

/// One page's help.
pub struct Topic {
    /// The page it's for: the window's page id, or "edit" for Edit deck
    pub page: &'static str,
    pub title: &'static str,
    pub line: &'static str,
    pub steps: [&'static str; 3],
    /// (word, what it means)
    pub words: &'static [(&'static str, &'static str)],
    /// Its guide on the website: site/src/docs/<guide>.md
    pub guide: &'static str,
}

pub static TOPICS: &[Topic] = &[
    Topic {
        page: "home",
        title: "Home",
        line: "How your stream and your safety net are doing, at a glance.",
        steps: [
            "Open OBS Studio: Home says when it's connected.",
            "Press Check before you go live, and fix what it finds.",
            "Go live in OBS, or with Go live here. Panic and Undo stay on this page.",
        ],
        words: &[
            ("The check", "A look at your mic, scenes and sending speed before you go live."),
            ("Panic", "Hides the stream at once: the safe scene, and the mic muted."),
            ("Undo", "Puts back exactly what Panic changed."),
        ],
        guide: "getting-started",
    },
    Topic {
        page: "deck",
        title: "Deck",
        line: "Your keys, as your phones show them. A click runs a key, as a tap on the phone does.",
        steps: [
            "Pick a deck, then a page, from the tabs.",
            "Click a key to run it. Press Edit deck to change it, or right-click it to rename it.",
            "Each change in Edit deck saves itself, and every phone gets it.",
        ],
        words: &[
            ("Deck", "A set of keys for one job, like Streaming or Meetings."),
            ("Page", "One screen of keys in a deck."),
            ("The phone's bar", "Mic, Undo and Panic, always at the edge of the phone, with up to two keys of your own."),
        ],
        guide: "the-deck",
    },
    Topic {
        page: "edit",
        title: "Edit deck",
        line: "Change keys, pages and the phone's bar. Each change saves itself and goes to your phones.",
        steps: [
            "Click a key: the panel on the right changes its name, colour and what it does.",
            "Add a key with the last tile; drag a key to move it.",
            "Each change saves itself. Undo (Ctrl+Z) puts the last one back; Done closes Edit deck.",
        ],
        words: &[
            ("Step", "One thing a key does; a key can do several in order."),
            ("Long press, two taps, Shift", "A key can do something else for each."),
            ("Folder", "A key that opens more keys."),
        ],
        guide: "edit-deck",
    },
    Topic {
        page: "sounds",
        title: "Sounds",
        line: "A soundboard of your own sound files, played on this PC.",
        steps: [
            "Add sound files from this PC. They never leave it.",
            "Click a pad to play it; drag a pad to move it.",
            "Phones show the same pads on their Sounds tab.",
        ],
        words: &[
            ("Pad", "One sound, ready to play."),
            ("Stop all", "Stops every sound playing."),
        ],
        guide: "sounds",
    },
    Topic {
        page: "plan",
        title: "Show plan",
        line: "The parts of your show, in order, with their time and scene.",
        steps: [
            "Make a plan, or start from a ready-made one.",
            "Give each part a name, its minutes and the scene it puts on air.",
            "While live, Next on a key or the phone starts the next part.",
        ],
        words: &[
            ("Part", "One piece of your show, like Starting soon or Main."),
            ("Next part", "Starts the next part and puts its scene on air."),
        ],
        guide: "the-deck",
    },
    Topic {
        page: "chat",
        title: "Chat",
        line: "Your stream's chat, read by your phone, on the phone and over your game.",
        steps: [
            "Type your Twitch, YouTube or Kick channel.",
            "Keep the app open on your phone: it reads the chat.",
            "Turn on Chat on your screen to see chat over your game.",
        ],
        words: &[
            ("Read only", "The app reads chat and never writes in it, with no account."),
            ("Chat on your screen", "See-through chat over your game. It never shows on stream."),
        ],
        guide: "live-chat",
    },
    Topic {
        page: "giveaway",
        title: "Giveaway",
        line: "Viewers type a keyword in chat to enter, and the app draws a winner.",
        steps: [
            "Pick the keyword and a time limit, then tell chat.",
            "Press Start giveaway: each name in chat with the keyword is in once.",
            "Press Spin the wheel. Spin again never picks the same name.",
        ],
        words: &[
            ("Keyword", "The first word a viewer types to enter, like !join."),
            ("Last one left", "Each spin knocks a name out. The last name left wins."),
            ("Wheel on stream", "Copy its address into a Browser source in OBS."),
            ("Never pick", "Names that can't enter or win, like your channel and chat bots."),
        ],
        guide: "giveaway",
    },
    Topic {
        page: "after",
        title: "Chapters",
        line: "Your streams: how the last one went, and what's next.",
        steps: [
            "After a stream, see how long it ran and what was marked.",
            "Marks you made while live show here with their times.",
            "Copy the chapters for YouTube, one list per stream.",
        ],
        words: &[
            ("Mark", "A moment you flagged while live, to find later."),
            ("Recap", "A short summary of the last stream."),
        ],
        guide: "after-the-stream",
    },
    Topic {
        page: "stats",
        title: "Stats",
        line: "Is the stream healthy, and if not, why: the figures OBS gives, every 2 seconds.",
        steps: [
            "Open Stats while you're live to see how the stream is sent.",
            "An amber dot marks a figure that needs a look; the tip says what to change.",
            "Copy a report to paste wherever you ask for help.",
        ],
        words: &[
            ("Dropped frames", "Lost on the way out, usually a busy network."),
            ("Missed by OBS", "Frames OBS couldn't draw in time."),
            ("Skipped by encoder", "Frames the encoder couldn't keep up with."),
        ],
        guide: "stats",
    },
    Topic {
        page: "routines",
        title: "Routines",
        line: "Things that happen by themselves: when you go live, at a time, or from a key.",
        steps: [
            "Make a routine and pick when it starts.",
            "Add its steps; each waits for OBS to say it's done.",
            "Try it, then turn it on.",
        ],
        words: &[
            ("When", "What starts it: going live, the stream ending, a time, or a key."),
            ("Step", "One thing it does, in order."),
        ],
        guide: "routines",
    },
    Topic {
        page: "phones",
        title: "Phones",
        line: "The phones paired with this PC, and adding a new one.",
        steps: [
            "Press Add a phone: a QR code shows.",
            "On the phone, open the app and scan it.",
            "Check the numbers match on both, then press Yes.",
        ],
        words: &[
            ("Paired", "The phone and this PC trust each other; the link is encrypted."),
            ("Forget", "This PC stops trusting that phone."),
        ],
        guide: "connect-phone",
    },
    Topic {
        page: "settings",
        title: "Settings",
        line: "How the app works for you. Each change saves by itself.",
        steps: [
            "Pick a section on the left.",
            "Change what you need: it saves at once.",
            "Press ⓘ beside a setting to see what it does.",
        ],
        words: &[
            ("Module", "A part of the app you can switch off; switched off, it's hidden, never deleted."),
            ("Mic Guard", "Warns you when you talk while muted, or when the mic goes silent."),
        ],
        guide: "settings",
    },
    Topic {
        page: "about",
        title: "About",
        line: "The version you have, and what we promise about your privacy.",
        steps: [
            "See your version here.",
            "Settings › Download gets the newest one.",
            "The privacy page says what stays on your PC and phone: everything.",
        ],
        words: &[("Telemetry", "None: nothing is sent about how you use the app.")],
        guide: "privacy",
    },
];

/// The help for a page; Edit deck has its own.
pub fn topic(page: &str, editing: bool) -> &'static Topic {
    let id = if page == "deck" && editing {
        "edit"
    } else {
        page
    };
    TOPICS
        .iter()
        .find(|topic| topic.page == id)
        .unwrap_or(&TOPICS[0])
}

/// The guide's address on the website.
pub fn guide_url(topic: &Topic) -> String {
    format!("{}/docs/{}.html", deck_core::WEBSITE, topic.guide)
}
