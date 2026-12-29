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
            "Go live and End stream are here too, or use OBS. Panic and Undo stay on this page.",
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
        line: "Your keys, as your phones show them. A click runs a key, as a tap on the phone does. One you hold there asks first.",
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
            "Add a key with the last tile: search in your own words, like clip or turn off. Drag a key to move it.",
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
            "Start the show here, on a key or on the phone; Next part goes on.",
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
        line: "Things that happen by themselves: when you go live, when a scene goes on air, every hour, or from a key.",
        steps: [
            "Make a routine and pick when it starts.",
            "Add its steps; each waits for OBS to say it's done.",
            "Try it, then turn it on.",
        ],
        words: &[
            ("When", "What starts it: the stream, a recording, a scene, a program, a time, or a key."),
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
            ("Mic Guard", "Warns you when you talk while muted, or when the mic is silent or too loud."),
        ],
        guide: "settings",
    },
    // One for each item of Settings' own list, in its order (SETTINGS below)
    Topic {
        page: "settings-profile",
        title: "Profile",
        line: "Your name and picture, shown at the foot of the side menu.",
        steps: [
            "Type your name.",
            "Pick a picture from this PC, or a ready-made one.",
            "Both show at once, and stay on this PC.",
        ],
        words: &[("Profile", "Only your name and picture. There's no account.")],
        guide: "settings",
    },
    Topic {
        page: "settings-look",
        title: "Look and feel",
        line: "How the app and your keys look, on this PC and on your phones.",
        steps: [
            "Pick a look, or System to follow Windows.",
            "Pick an accent and a text size; Preview shows a key with them.",
            "Turn on Use on phones too to give every phone the same look.",
        ],
        words: &[
            ("Accent", "The one colour for the main button and for links."),
            ("Contrast", "How much text stands out from its background."),
        ],
        guide: "make-it-yours",
    },
    Topic {
        page: "settings-tips",
        title: "Tips and reminders",
        line: "What the app may tell you by itself, and what it never repeats.",
        steps: [
            "Turn on Quiet mode to stop every tip at once.",
            "Or switch each kind off on its own.",
            "Problems with your stream always show: they're not tips.",
        ],
        words: &[("Quiet mode", "No tips and no pop-ups, except when your stream has a problem.")],
        guide: "settings",
    },
    Topic {
        page: "settings-modules",
        title: "Modules",
        line: "Switch off the parts you don't use. They hide on this PC and your phones.",
        steps: [
            "Find a part you never use.",
            "Switch it off: its pages and keys hide.",
            "Switch it on again any time: everything in it comes back.",
        ],
        words: &[("Module", "One part of the app, like Sounds or Gaming.")],
        guide: "settings",
    },
    Topic {
        page: "settings-modes",
        title: "Modes",
        line: "The app can change its look and deck by itself, for what you're doing.",
        steps: [
            "Add a mode, or open one in the list.",
            "Say when it starts: a program in front, going live or a time.",
            "Pick what it changes. The first mode that fits wins.",
        ],
        words: &[
            ("Mode", "A set of changes that comes on together, like Gaming."),
            ("Picked by hand", "Stays until the next thing that starts a mode."),
        ],
        guide: "settings",
    },
    Topic {
        page: "settings-streaming",
        title: "Streaming",
        line: "How the app talks to OBS, and what it warns you about.",
        steps: [
            "Open OBS. The app finds it by itself.",
            "If it doesn't, press Look again now, or type OBS's password.",
            "Pick which warnings you want while live.",
        ],
        words: &[
            ("OBS's password", "OBS keeps one for apps that control it. It stays on this PC."),
            ("Panel inside OBS", "Panic and your keys in OBS's own window."),
        ],
        guide: "check-connection",
    },
    Topic {
        page: "settings-games",
        title: "Games and keys",
        line: "Your keys and a mic light on top of a game.",
        steps: [
            "Turn on Show the mini deck and pick its page of keys.",
            "Use See-through so the game shows behind it.",
            "Pick a corner for the mic light. Clicks go through it.",
        ],
        words: &[("Mini deck", "A small window of keys that stays on top.")],
        guide: "settings",
    },
    Topic {
        page: "settings-apps",
        title: "Other apps",
        line: "Connect vMix, Streamlabs, your lights, Home Assistant and your calendar.",
        steps: [
            "Type where the app is. ⓘ says where to find that.",
            "Press Test: it says what the app answered.",
            "Its keys are ready in Edit deck.",
        ],
        words: &[
            ("Address", "Where the app is on your home network, like 192.168.1.20."),
            ("Token", "A long password the app makes for you. It stays on this PC."),
        ],
        guide: "settings",
    },
    Topic {
        page: "settings-phones",
        title: "Phones and devices",
        line: "The phones, tablets, watches and browsers paired with this PC.",
        steps: [
            "Press Open to see the Phones page.",
            "Add a phone there with its QR code.",
            "Remove one you no longer use.",
        ],
        words: &[("Paired", "The phone and this PC trust each other. The link is encrypted.")],
        guide: "connect-phone",
    },
    Topic {
        page: "settings-speed",
        title: "Battery and speed",
        line: "Less movement and fewer effects, for an older PC or a laptop on battery.",
        steps: [
            "Pick Best look, Balanced or Saver.",
            "Turn on Saver on battery to switch by itself when unplugged.",
            "Turn off scene pictures if OBS is busy.",
        ],
        words: &[
            ("Saver", "No glow, no movement, and pictures less often."),
            ("Hardware acceleration", "Lets the graphics card help draw the window."),
        ],
        guide: "settings",
    },
    Topic {
        page: "settings-safety",
        title: "Safety",
        line: "What Panic does, when Mic Guard warns you, and the check before you go live.",
        steps: [
            "Pick Panic's safe scene and what it mutes.",
            "Pick the mic to watch and how soon to warn you.",
            "Press Check before you go live on Home to try it all.",
        ],
        words: &[
            ("Panic", "Hides the stream at once: the safe scene, and the mic muted."),
            ("Mic Guard", "Warns you when you talk while muted, or when the mic is silent or too loud."),
            ("Safe scene", "A scene with nothing private in it, like Be right back."),
        ],
        guide: "panic-undo",
    },
    Topic {
        page: "settings-security",
        title: "Security",
        line: "What keeps your PC safe from anyone else. These are always on.",
        steps: [
            "Pair a phone only from this PC, with its QR code.",
            "Remove a phone you lost on the Phones page.",
            "Keys that could do harm are only added on this PC.",
        ],
        words: &[("Encrypted", "No one else on your network can read it.")],
        guide: "privacy",
    },
    Topic {
        page: "settings-privacy",
        title: "Privacy and data",
        line: "What the app keeps on this PC, and how to clear it.",
        steps: [
            "See what's kept: each line says what and for how long.",
            "Switch off what you don't want kept.",
            "Forget the counts to clear what it learned.",
        ],
        words: &[("Usage tracking", "None. Nothing about how you use the app is sent.")],
        guide: "privacy",
    },
    Topic {
        page: "settings-backups",
        title: "Backups",
        line: "Save your decks to a file, bring one in, or go back to an earlier copy.",
        steps: [
            "Press Save to put your decks in a file.",
            "Add decks from a file: it shows what's inside before it adds them.",
            "Pick a backup and press Restore to go back.",
        ],
        words: &[
            ("Backup", "A copy the app makes by itself, on this PC."),
            ("Password", "Locks a deck file. No one can open it without the password, you included."),
        ],
        guide: "share-decks",
    },
    Topic {
        page: "settings-shortcuts",
        title: "Shortcuts",
        line: "Keys on your keyboard that work in any app, like Panic from a game.",
        steps: [
            "Find what you want to do in the list.",
            "Press its keys together, like Ctrl and K.",
            "The line under each says where it works: in any app, or in this window.",
        ],
        words: &[("Shortcut", "Two or more keys pressed together.")],
        guide: "settings",
    },
    Topic {
        page: "settings-start",
        title: "Starting and updates",
        line: "How the app starts, closes and gets new versions.",
        steps: [
            "Turn on Start with Windows to have it ready each day.",
            "Pick what the window's × does: hide it, or quit.",
            "Leave Check for updates on. It asks before it installs one.",
        ],
        words: &[("Beta", "A newer version that's still being tested.")],
        guide: "getting-started",
    },
    Topic {
        page: "settings-reset",
        title: "Remove and reset",
        line: "Take every phone off, or start again from the first screen.",
        steps: [
            "Save your decks to a file first, in Backups.",
            "Press Remove every phone, or Start over.",
            "It asks once more before it does it.",
        ],
        words: &[("Start over", "The app goes back to how it was when you installed it.")],
        guide: "settings",
    },
    Topic {
        page: "settings-report",
        title: "Test report",
        line: "Times your taps and Panic on this PC, so you can see how fast they are.",
        steps: [
            "Turn on Time taps and Panic.",
            "Tap keys on your phone as usual.",
            "Press Copy report to paste the times where you ask for help.",
        ],
        words: &[("Tap time", "From your finger on the phone to OBS's answer.")],
        guide: "settings",
    },
    Topic {
        page: "about",
        title: "About",
        line: "The version you have, and what we promise about your privacy.",
        steps: [
            "See your version here.",
            "What's new says what changed. Settings › Starting and updates gets the newest one.",
            "The privacy page says what stays on your PC and phone: everything.",
        ],
        words: &[("Telemetry", "None: nothing is sent about how you use the app.")],
        guide: "privacy",
    },
];

/// Settings' own list, in its order (settings.slint, `cats`); About, the last, is a page.
pub const SETTINGS: [&str; 18] = [
    "settings-profile",
    "settings-look",
    "settings-tips",
    "settings-modules",
    "settings-modes",
    "settings-streaming",
    "settings-games",
    "settings-apps",
    "settings-phones",
    "settings-speed",
    "settings-safety",
    "settings-security",
    "settings-privacy",
    "settings-backups",
    "settings-shortcuts",
    "settings-start",
    "settings-reset",
    "settings-report",
];

/// The help for a page; Edit deck has its own, and so does each item of Settings.
pub fn topic(page: &str, editing: bool, setting: usize) -> &'static Topic {
    let id = match page {
        "deck" if editing => "edit",
        "settings" => SETTINGS.get(setting).copied().unwrap_or(page),
        page => page,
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
