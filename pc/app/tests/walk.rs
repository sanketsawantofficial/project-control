//! Walk-through tests (plan 8.11): the real window, driven like a person would: find a
//! button by the words a screen reader hears and press it, then see that something
//! happened. A button that does nothing fails here. One test: the window's platform can
//! be set once per run.

use std::sync::Arc;
use std::time::Duration;

use deck_app::{ui, Engine, ObsChoice, Options};
use deck_core::laptop::FakeLaptop;
use deck_link::server::local_address;
use deck_link::{StandInPhone, Timing};
use deck_obs::FakeObs;
use i_slint_backend_testing::{ElementHandle, ElementRoot};
use slint::{ComponentHandle, Model};

/// Press the first thing whose spoken words are `label`, as a person would.
fn press(window: &ui::AppWindow, label: &str) {
    // Let a new page appear and its fade-in finish first, as a person waits to see it
    let _ = ElementHandle::find_by_accessible_label(window, label).count();
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(500));
    let found: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(window, label)
        .filter(|element| element.size().width > 0.0 && element.computed_opacity() > 0.0)
        .collect();
    let first = found.first().unwrap_or_else(|| {
        let all: Vec<String> = window
            .root_element()
            .query_descendants()
            .find_all()
            .iter()
            .filter(|e| e.accessible_label().is_some_and(|l| l.contains(label)))
            .map(|e| {
                format!(
                    "{:?} {:?} {}",
                    e.type_name(),
                    e.size(),
                    e.computed_opacity()
                )
            })
            .collect();
        panic!("nothing on screen says \"{label}\"; near it: {all:?}")
    });
    first.invoke_accessible_default_action();
}

/// Buttons that say the same word on every row ("More") differ in what a screen reader
/// hears after it: press the one whose description names the row.
fn press_described(window: &ui::AppWindow, label: &str, description: &str) {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(500));
    ElementHandle::find_by_accessible_label(window, label)
        .find(|e| {
            e.accessible_description().as_deref() == Some(description) && e.size().width > 0.0
        })
        .unwrap_or_else(|| panic!("no \"{label}\" button for \"{description}\""))
        .invoke_accessible_default_action();
}

fn described(window: &ui::AppWindow, label: &str, description: &str) -> bool {
    ElementHandle::find_by_accessible_label(window, label)
        .any(|e| e.accessible_description().as_deref() == Some(description))
}

/// Let the window catch up with what the engine knows.
fn settle(window: &ui::AppWindow, engine: &Engine) {
    for _ in 0..3 {
        std::thread::sleep(Duration::from_millis(60));
        i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(300));
        ui::show(window, &engine.snapshot());
    }
}

/// Wait until `done` says yes (a slow computer gets up to 10 seconds), then say what it found.
fn until<T>(what: &str, mut done: impl FnMut() -> Option<T>) -> T {
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(found) = done() {
            return found;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "waited 10 s for {what}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The saved deck file, once it holds what `wanted` looks for.
fn saved_when(
    folder: &std::path::Path,
    what: &str,
    wanted: impl Fn(&serde_json::Value) -> bool,
) -> serde_json::Value {
    until(what, || {
        let bytes = std::fs::read(folder.join("pc").join("deck.json")).ok()?;
        let saved: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
        wanted(&saved).then_some(saved)
    })
}

#[test]
fn a_person_walks_through_the_window() {
    i_slint_backend_testing::init_no_event_loop();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let fake = runtime.block_on(FakeObs::start()).unwrap();
    let folder = std::env::temp_dir().join(format!("deck-walk-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let laptop = Arc::new(FakeLaptop::new());
    let options = Options {
        folder: folder.join("pc"),
        obs: ObsChoice::At {
            url: fake.url(),
            password: None,
        },
        port: Some(0),
        laptop: laptop.clone(),
        pc_name: "Streaming PC".into(),
        timing: Timing::default(),
        retry: Duration::from_millis(50),
        stats_every: Duration::from_millis(100),
        announce: false,
    };
    let engine = runtime.block_on(Engine::start(options)).unwrap();
    let _inside = runtime.enter();
    let window = ui::window().unwrap();
    ui::connect(&window, &engine);
    window.show().unwrap();
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 800.0));
    settle(&window, &engine);
    // The first start is the whole page: past it first, as a person goes
    press(&window, "Skip setup");
    settle(&window, &engine);
    // A ready deck, never an empty page: OBS's scenes first
    let scenes = engine.settings().profile().pages[0].keys.len();
    assert_eq!(scenes, 5, "skipping setup left an empty deck");

    // The sidebar takes you to each page
    for (words, page) in [
        ("Sounds", "sounds"),
        ("Streaming", "after"),
        ("Routines", "routines"),
        ("Settings", "settings"),
        ("About", "about"),
        ("Home", "home"),
    ] {
        press(&window, words);
        assert_eq!(window.get_page(), page, "pressing {words}");
    }

    // Streaming is a group (plan 6.108), open at first: Chapters shows under it and the
    // top bar names both. A press while on Chapters folds it shut, kept; another opens it.
    press(&window, "Streaming");
    settle(&window, &engine);
    assert_eq!(window.get_page(), "after");
    assert_eq!(
        window.invoke_page_name(window.get_page()),
        "Streaming › Chapters"
    );
    // A sidebar row (a tab), not the page of the same name
    let shown = |label: &str| {
        ElementHandle::find_by_accessible_label(&window, label).any(|element| {
            element.size().width > 0.0 && format!("{:?}", element.accessible_role()).contains("Tab")
        })
    };
    assert!(shown("Chapters"), "Chapters under Streaming");
    press(&window, "Streaming");
    settle(&window, &engine);
    assert_eq!(window.get_page(), "after", "folding it stays on the page");
    assert!(!shown("Chapters"), "folded away");
    assert_eq!(engine.hub().settings().closed_groups, ["streaming"]);
    press(&window, "Home");
    press(&window, "Streaming");
    settle(&window, &engine);
    assert_eq!(
        window.get_page(),
        "after",
        "a folded group opens on its page"
    );
    assert!(shown("Chapters"), "and opens");
    assert!(engine.hub().settings().closed_groups.is_empty());
    // Show plan and Chat sit under it too, and Streaming opens on the one used last
    for (label, page) in [("Show plan", "plan"), ("Chat", "chat")] {
        ElementHandle::find_by_accessible_label(&window, label)
            .find(|element| {
                element.size().width > 0.0
                    && format!("{:?}", element.accessible_role()).contains("Tab")
            })
            .unwrap_or_else(|| panic!("{label} under Streaming"))
            .invoke_accessible_default_action();
        settle(&window, &engine);
        assert_eq!(window.get_page(), page, "{label}");
    }
    assert_eq!(
        window.invoke_page_name(window.get_page()),
        "Streaming › Chat"
    );
    press(&window, "Home");
    press(&window, "Streaming");
    settle(&window, &engine);
    assert_eq!(window.get_page(), "chat", "the Streaming page used last");
    // Settings › Modules: each Streaming page has its switch, with Open beside it
    press(&window, "Settings");
    ElementHandle::find_by_accessible_label(&window, "Settings categories")
        .find(|list| list.size().width > 0.0)
        .expect("Settings shows its categories")
        .query_descendants()
        .match_accessible_label("Modules")
        .find_first()
        .expect("Modules in Settings' list")
        .invoke_accessible_default_action();
    settle(&window, &engine);
    // Tall enough that the whole Modules list is on screen
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 3000.0));
    settle(&window, &engine);
    for switch in [
        "Show plan",
        "Chat",
        "Chat on your screen",
        "Giveaway",
        "Chapters",
    ] {
        let label = format!("{switch}, part of Streaming");
        assert!(
            ElementHandle::find_by_accessible_label(&window, &label).any(|e| e.size().width > 0.0),
            "{label}"
        );
    }
    press_described(&window, "Open", "Open Streaming › Chapters");
    settle(&window, &engine);
    assert_eq!(window.get_page(), "after", "Modules' Open goes to Chapters");
    // Chat switched off while it is open (from a phone, say): the app moves to the next
    // Streaming page, says so, and Turn on opens Settings › Modules
    ElementHandle::find_by_accessible_label(&window, "Chat")
        .find(|element| {
            element.size().width > 0.0 && format!("{:?}", element.accessible_role()).contains("Tab")
        })
        .expect("Chat under Streaming")
        .invoke_accessible_default_action();
    settle(&window, &engine);
    assert_eq!(window.get_page(), "chat");
    engine.change_settings(|s| s.hidden_modules.push("chat".into()));
    settle(&window, &engine);
    assert_eq!(
        window.get_page(),
        "after",
        "the next Streaming page that is on"
    );
    assert!(!shown("Chat"), "Chat leaves the sidebar");
    assert_eq!(window.invoke_off_name("chat".into()), "Chat");
    assert!(
        ElementHandle::find_by_accessible_label(&window, "Chat is off")
            .any(|e| e.size().width > 0.0),
        "a note says why"
    );
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 3000.0));
    press(&window, "Turn on");
    settle(&window, &engine);
    assert_eq!(window.get_page(), "settings");
    assert!(
        ElementHandle::find_by_accessible_label(&window, "Chat, part of Streaming")
            .any(|e| e.size().width > 0.0),
        "Settings opens at Modules"
    );
    engine.change_settings(|s| s.hidden_modules.retain(|hidden| hidden != "chat"));
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 3000.0));
    settle(&window, &engine);
    // Streaming › Giveaway (plan 7.8): start one, the sidebar counts its entries, End ends it
    ElementHandle::find_by_accessible_label(&window, "Giveaway")
        .find(|element| {
            element.size().width > 0.0 && format!("{:?}", element.accessible_role()).contains("Tab")
        })
        .expect("Giveaway under Streaming")
        .invoke_accessible_default_action();
    settle(&window, &engine);
    assert_eq!(window.get_page(), "giveaway");
    assert_eq!(
        window.invoke_page_name(window.get_page()),
        "Streaming › Giveaway"
    );
    // No channel yet: the page offers to add one, and Start waits for it
    assert!(
        ElementHandle::find_by_accessible_label(&window, "Add a channel")
            .any(|e| e.size().width > 0.0),
        "a giveaway needs a channel to take entries from"
    );
    engine.change_settings(|s| s.chat_twitch = "walker".into());
    settle(&window, &engine);
    press(&window, "Start giveaway");
    settle(&window, &engine);
    assert!(
        engine.hub().giveaway().is_some_and(|g| g.open()),
        "Start giveaway opens one"
    );
    assert!(
        ElementHandle::find_by_accessible_label(&window, "0 entries").any(|e| e.size().width > 0.0),
        "the page counts the entries"
    );
    press(&window, "End");
    settle(&window, &engine);
    assert!(
        engine.hub().giveaway().is_some_and(|g| !g.open()),
        "End ends it"
    );
    // Giveaway off in Settings › Modules: its page leaves the sidebar
    engine.change_settings(|s| s.hidden_modules.push("giveaway".into()));
    settle(&window, &engine);
    assert_ne!(
        window.get_page(),
        "giveaway",
        "the page goes when its switch is off"
    );
    assert!(!shown("Giveaway"));
    engine.change_settings(|s| {
        s.hidden_modules.retain(|hidden| hidden != "giveaway");
        s.chat_twitch.clear();
    });
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 800.0));
    settle(&window, &engine);
    press(&window, "Home");

    // Settings › About › Guide opens the guide on the website
    press(&window, "Settings");
    settle(&window, &engine);
    press(&window, "About");
    press(&window, "Guide");
    until("Guide to open the guide", || {
        laptop
            .calls()
            .iter()
            .any(|(what, at)| what == "open_website" && at.ends_with("/guide.html"))
            .then_some(())
    });

    // An empty Routines page: one click adds a ready-made routine
    press(&window, "Routines");
    press(&window, deck_app::routine_editor::STARTERS[0]);
    saved_when(&folder, "the starter's routine", |saved| {
        saved["routines"].as_array().map(Vec::len) == Some(1)
    });

    // Edit deck: a new page, started with the Streaming set, saved for the phones
    press(&window, "Deck");
    press(&window, "Edit deck");
    press(&window, "New page");
    press(&window, deck_app::editor::PAGE_STARTERS[0]);
    press(&window, "Done");
    saved_when(&folder, "the new page with the Streaming set", |saved| {
        saved["profiles"][0]["pages"]
            .as_array()
            .and_then(|pages| pages.last())
            .and_then(|last| last["keys"].as_array())
            .map(Vec::len)
            == Some(6)
    });

    // Panic's own panel: Add a step adds a step to Panic, and it reaches the file
    press(&window, "Deck");
    press(
        &window,
        "Panic: hides the stream. Open to change what it does",
    );
    let kind = deck_app::setup::panic_kinds()
        .into_iter()
        .zip(deck_app::setup::panic_kind_needs())
        .find(|(_, needs)| needs.is_empty())
        .map(|(kind, _)| kind)
        .expect("a Panic step that needs no scene or source");
    let before = saved_when(&folder, "the deck file", |_| true)["panic"]
        .as_array()
        .map_or(0, Vec::len);
    press(&window, "Pick what Panic should do");
    press(&window, &kind);
    press(&window, "Add step");
    saved_when(&folder, "Panic's new step", |saved| {
        saved["panic"].as_array().map(Vec::len) == Some(before + 1)
    });

    // Pair a phone without the camera: the PC asks, and Yes pairs it
    press(&window, "Phones");
    press(&window, "Add a phone");
    let view = engine.snapshot();
    let address = local_address(view.link.port);
    let fingerprint = view.link.fingerprint.clone();
    let asking = runtime.spawn(async move {
        let mut phone = StandInPhone::connect(address, &fingerprint, false)
            .await
            .unwrap();
        phone.pair_with_numbers("Old tablet").await.unwrap();
        phone.next().await
    });
    until("the PC to ask about Old tablet", || {
        engine.snapshot().asking.is_some().then_some(())
    });
    settle(&window, &engine);
    press(&window, "Yes, pair it");
    let paired = runtime.block_on(asking).unwrap().expect("the PC answered");
    assert_eq!(paired["type"], "paired", "{paired}");
    until("Old tablet in the phone list", || {
        engine
            .snapshot()
            .phones
            .iter()
            .any(|phone| phone.name == "Old tablet")
            .then_some(())
    });
    // The page they're on says so too: it went on waiting in beta.10's hand test
    settle(&window, &engine);
    assert!(
        ElementHandle::find_by_accessible_label(&window, "Old tablet is paired")
            .any(|words| words.size().width > 0.0),
        "Add a phone still waits for a phone"
    );

    // Settings › Streaming › Check your apps: OBS and vMix each say what they answered,
    // and vMix is only read (plan 9.8)
    let vmix = runtime.block_on(deck_apps::fake::FakeVmix::start(&["BRB"]));
    let mut settings = engine.hub().settings();
    settings
        .connections
        .insert("vmix".into(), format!("127.0.0.1:{}", vmix.at.port));
    engine.save_settings(settings).unwrap();
    press(&window, "Settings");
    // Other apps, an item of its own in Settings' grouped list (final design)
    let list = ElementHandle::find_by_accessible_label(&window, "Settings categories")
        .find(|list| list.size().width > 0.0)
        .expect("Settings shows its categories");
    list.query_descendants()
        .match_accessible_label("Other apps")
        .find_first()
        .expect("Other apps in Settings' list")
        .invoke_accessible_default_action();
    assert_eq!(window.get_page(), "settings");
    // A tall window, so Other apps is in view without scrolling
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 3000.0));
    settle(&window, &engine);
    press(&window, "Check");
    let checks = until("Check to say what each app answered", || {
        let view = engine.snapshot();
        (!view.checking_apps && !view.app_checks.is_empty()).then_some(view.app_checks)
    });
    let names: Vec<&str> = checks.iter().map(|check| check.name.as_str()).collect();
    assert_eq!(names, ["OBS", "vMix"], "{checks:?}");
    assert!(checks.iter().all(|check| check.ok), "{checks:?}");
    settle(&window, &engine);
    let said = "vMix: vMix 27 answered. It's not live";
    assert_eq!(
        ElementHandle::find_by_accessible_label(&window, said).count(),
        1,
        "the window shows vMix's answer"
    );
    assert!(vmix.asked().iter().all(|path| path == "/api"));
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 800.0));

    // Edit deck › a deck's ⋯ › Comes up by itself: pick a program that's open instead
    // of typing its file name (plan 6.100)
    laptop.set_open_apps(&["spotify.exe", "obs64.exe"]);
    press(&window, "Deck");
    press(&window, "Edit deck");
    let deck = engine.hub().settings().profiles[0].name.clone();
    press(&window, &format!("Options for the deck {deck}"));
    press(&window, "Comes up by itself…");
    until("the open programs to be read", || {
        (engine.snapshot().running.len() == 2).then_some(())
    });
    settle(&window, &engine);
    press(&window, "Or pick a program that's open");
    press(&window, "spotify.exe");
    settle(&window, &engine);
    // It shows in the list at once (it stayed hidden until the panel closed)
    let listed: Vec<String> = window
        .get_deck()
        .auto_app_list
        .iter()
        .map(|app| app.to_string())
        .collect();
    assert_eq!(listed, ["spotify.exe"]);
    press(&window, "Done");
    saved_when(&folder, "spotify.exe in the deck's programs", |saved| {
        saved["profiles"][0]["switchWhen"]["apps"]
            .as_array()
            .is_some_and(|apps| apps.iter().any(|app| app == "spotify.exe"))
    });

    // Sounds as a list: a row is Play, its volume and More; moving and removing are inside
    // More (plan 6.100)
    for name in ["Air horn.wav", "Drum roll.wav"] {
        let file = folder.join(name);
        std::fs::write(&file, format!("RIFF    WAVEfmt data{name}")).unwrap();
        engine.add_sound(&file, "").unwrap();
    }
    engine.set_sounds_pads(false);
    until("the sounds to be added", || {
        (engine.snapshot().sounds.len() == 2).then_some(())
    });
    press(&window, "Sounds");
    settle(&window, &engine);
    assert!(!described(&window, "Move down", "Move down: Air horn"));
    press_described(&window, "More", "More settings: Air horn");
    press_described(&window, "Move down", "Move down: Air horn");
    until("Air horn to move down", || {
        let sounds = engine.snapshot().sounds.clone();
        (sounds.last().map(|sound| sound.name.as_str()) == Some("Air horn")).then_some(())
    });

    // A key open in the panel on a laptop-sized window: the keys move left of the panel,
    // so none hides under it (plan 6.100)
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 800.0));
    press(&window, "Deck");
    press(&window, "Edit deck");
    // Six keys on a new page, enough for a row that runs under the panel
    press(&window, "New page");
    press(&window, deck_app::editor::PAGE_STARTERS[0]);
    settle(&window, &engine);
    window.invoke_key_clicked(0);
    settle(&window, &engine);
    let panel_left = 1280.0 - 420.0;
    let add = ElementHandle::find_by_accessible_label(&window, "Add a key")
        .find(|e| e.size().width > 0.0)
        .expect("the Add a key tile");
    let right = add.absolute_position().x + add.size().width;
    assert!(
        right <= panel_left,
        "Add a key ends at {right}, under the panel at {panel_left}"
    );

    engine.stop();
}
