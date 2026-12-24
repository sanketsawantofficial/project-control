//! What beta.10's hand test found, driven as a person does: with the mouse and the keys, in
//! the same window the app's pictures are drawn in. One test: the window's platform can be
//! set once per run.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use deck_app::{ui, Engine, ObsChoice, Options};
use deck_core::deck::{Action, Key, Page, Profile, Settings};
use deck_core::laptop::FakeLaptop;
use deck_link::Timing;
use deck_obs::FakeObs;
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, PointerEventButton, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model, PhysicalSize, PlatformError};

struct Headless {
    window: Rc<MinimalSoftwareWindow>,
    clock: Rc<Cell<Duration>>,
}

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.window.clone())
    }
    fn duration_since_start(&self) -> Duration {
        self.clock.get()
    }
}

thread_local! {
    static CLOCK: std::cell::RefCell<Option<Rc<Cell<Duration>>>> = const { std::cell::RefCell::new(None) };
}

/// Move the test's clock on and draw a frame, as the screen would.
fn tick(window: &ui::AppWindow, by: Duration) {
    CLOCK.with(|clock| {
        let clock = clock.borrow();
        let clock = clock.as_ref().unwrap();
        clock.set(clock.get() + by);
    });
    slint::platform::update_timers_and_animations();
    let _ = window.window().take_snapshot();
}

fn settle(window: &ui::AppWindow, engine: &Engine) {
    for _ in 0..4 {
        std::thread::sleep(Duration::from_millis(60));
        ui::show(window, &engine.snapshot());
        tick(window, Duration::from_millis(400));
    }
}

fn shown(window: &ui::AppWindow, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, label)
        .filter(|e| e.size().width > 0.0 && e.computed_opacity() > 0.0)
        .collect()
}

fn press(window: &ui::AppWindow, label: &str) {
    shown(window, label)
        .first()
        .unwrap_or_else(|| panic!("nothing on screen says \"{label}\""))
        .invoke_accessible_default_action();
}

fn middle(e: &ElementHandle) -> LogicalPosition {
    let p = e.absolute_position();
    let s = e.size();
    LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0)
}

fn mouse(window: &ui::AppWindow, event: WindowEvent) {
    window.window().dispatch_event(event);
    tick(window, Duration::from_millis(16));
}

fn click(window: &ui::AppWindow, at: LogicalPosition) {
    let button = PointerEventButton::Left;
    mouse(window, WindowEvent::PointerMoved { position: at });
    mouse(
        window,
        WindowEvent::PointerPressed {
            position: at,
            button,
        },
    );
    mouse(
        window,
        WindowEvent::PointerReleased {
            position: at,
            button,
        },
    );
}

fn key(window: &ui::AppWindow, key: impl Into<slint::SharedString>) {
    let text: slint::SharedString = key.into();
    mouse(window, WindowEvent::KeyPressed { text: text.clone() });
    mouse(window, WindowEvent::KeyReleased { text });
}

/// Where the thing with the keyboard is.
fn keyboard(window: &ui::AppWindow) -> (f32, f32) {
    let inner = i_slint_core::window::WindowInner::from_pub(window.window());
    let item = inner.focus_item.borrow().upgrade().expect("a focus");
    let at = item.map_to_window(item.geometry().origin);
    (at.x, at.y)
}

fn first(window: &ui::AppWindow, label: &str) -> ElementHandle {
    shown(window, label)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("nothing on screen says \"{label}\""))
}

#[test]
fn what_the_hand_test_found_stays_fixed() {
    let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let clock = Rc::new(Cell::new(Duration::ZERO));
    slint::platform::set_platform(Box::new(Headless {
        window: adapter.clone(),
        clock: clock.clone(),
    }))
    .unwrap();
    CLOCK.with(|c| *c.borrow_mut() = Some(clock));
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let fake = runtime.block_on(FakeObs::start()).unwrap();
    let folder = std::env::temp_dir().join(format!("deck-hand-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    let deck = |name: &str| {
        let scene = Key::new("Scene", Action::new("scene", &[("name", "Gameplay")]));
        Profile::new(name, vec![Page::new("Main", vec![scene])])
    };
    let names = [
        "Streaming at night",
        "Meetings and calls",
        "Video editing",
        "Music and lights",
        "Everything else",
    ];
    let settings = Settings {
        profiles: names.map(deck).to_vec(),
        welcomed: true,
        seen_tips: deck_app::tips::TIPS
            .iter()
            .map(|tip| tip.0.to_string())
            .collect(),
        ..Settings::default()
    };
    deck_core::store::save(
        &folder.join("pc").join(deck_core::store::DECK_FILE),
        &settings,
    )
    .unwrap();
    let options = Options {
        folder: folder.join("pc"),
        obs: ObsChoice::At {
            url: fake.url(),
            password: None,
        },
        port: Some(0),
        laptop: Arc::new(FakeLaptop::new()),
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
    adapter
        .window()
        .dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: 1.0 });
    adapter.set_size(PhysicalSize::new(1024, 700));
    ui::draw_whole();
    settle(&window, &engine);

    // The mic key on the Deck page says that the mic is muted
    press(&window, "Deck");
    settle(&window, &engine);
    let mic = |muted: bool| {
        let words = if muted { "Mic, muted" } else { "Mic" };
        shown(&window, &format!("{words}, on the phone's bar")).len()
    };
    assert_eq!((mic(false), mic(true)), (1, 0));
    fake.set_muted("Mic/Aux", true);
    settle(&window, &engine);
    assert_eq!((mic(false), mic(true)), (0, 1), "a muted mic doesn't show");

    // Many decks in a small window: the chosen one's tab stays in sight
    press(&window, "Edit deck");
    settle(&window, &engine);
    let last = names.len() - 1;
    window.invoke_deck_picked(last as i32);
    settle(&window, &engine);
    let tab = first(&window, names[last]);
    let add = first(&window, "New deck");
    assert!(
        tab.absolute_position().x + tab.size().width <= add.absolute_position().x + 1.0,
        "the chosen deck is behind New deck"
    );
    assert!(!shown(&window, "Earlier decks").is_empty(), "no arrow");

    // One click on a template makes the deck
    click(&window, middle(&add));
    settle(&window, &engine);
    let decks = window.get_deck().decks.row_count();
    let card = window
        .get_deck()
        .templates
        .iter()
        .flat_map(|group| group.cards.iter().collect::<Vec<_>>())
        .next()
        .expect("templates");
    let tile = first(&window, &format!("{}: {}", card.name, card.line));
    click(&window, middle(&tile));
    settle(&window, &engine);
    assert_eq!(
        window.get_deck().decks.row_count(),
        decks + 1,
        "one click on a template made no deck"
    );

    // A name typed over the old one the moment the key is picked: every letter counts
    // (tried on Windows, 23 Dec: "Tea Time" over "BRB" came out as "Bea TimeRB")
    window.invoke_deck_picked(0);
    settle(&window, &engine);
    let tile = shown(&window, "Scene")
        .into_iter()
        .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .expect("the key");
    click(&window, middle(&tile));
    // The panel has come in; nothing else has redrawn the deck since
    for _ in 0..30 {
        tick(&window, Duration::from_millis(16));
    }
    let name = shown(&window, "Name on the key")
        .into_iter()
        .find(|e| e.accessible_role() == Some(AccessibleRole::TextInput))
        .expect("the name's box");
    click(&window, middle(&name));
    let control: slint::SharedString = slint::platform::Key::Control.into();
    mouse(
        &window,
        WindowEvent::KeyPressed {
            text: control.clone(),
        },
    );
    key(&window, "a");
    mouse(&window, WindowEvent::KeyReleased { text: control });
    for letter in "Tea Time".chars() {
        key(&window, letter);
        tick(&window, Duration::from_millis(20));
    }
    assert_eq!(
        name.accessible_value().as_deref(),
        Some("Tea Time"),
        "the name typed isn't the name in the box"
    );
    settle(&window, &engine);

    // A list is picked from with the keys alone
    press(&window, "Routines");
    settle(&window, &engine);
    press(&window, "New routine");
    settle(&window, &engine);
    let before = window.get_routines().draft.when.clone();
    let when = shown(&window, "When")
        .into_iter()
        .find(|e| e.accessible_role() == Some(AccessibleRole::Combobox))
        .expect("the When list");
    click(&window, middle(&when));
    tick(&window, Duration::from_millis(300));
    key(&window, slint::platform::Key::DownArrow);
    key(&window, slint::platform::Key::Return);
    settle(&window, &engine);
    let after = window.get_routines().draft.when.clone();
    assert_ne!(before, after, "the arrow keys and Enter picked nothing");

    // Ctrl+K finds a setting and opens its row
    let control: slint::SharedString = slint::platform::Key::Control.into();
    mouse(
        &window,
        WindowEvent::KeyPressed {
            text: control.clone(),
        },
    );
    key(&window, "k");
    mouse(&window, WindowEvent::KeyReleased { text: control });
    settle(&window, &engine);
    assert!(window.get_palette_open(), "Ctrl+K didn't open");
    for letter in "text size".chars() {
        key(&window, letter);
    }
    tick(&window, Duration::from_millis(300));
    key(&window, slint::platform::Key::Return);
    settle(&window, &engine);
    assert!(!window.get_palette_open());
    let row = first(&window, "Text size");
    let y = row.absolute_position().y;
    assert!(
        (0.0..700.0).contains(&y),
        "Text size is out of sight at {y}"
    );

    // The keyboard came along: Tab goes on from the setting, not from the top of the window
    key(&window, slint::platform::Key::Tab);
    let (x, at) = keyboard(&window);
    // The sidebar is folded at this width: its icons end at 64
    assert!(x > 100.0, "Tab went to the sidebar, {x}");
    assert!((at - y).abs() < 80.0, "Tab went to {at}, the row is at {y}");
    // And a page just opened starts with its own first thing
    window.set_page("stats".into());
    settle(&window, &engine);
    key(&window, slint::platform::Key::Tab);
    let (x, _) = keyboard(&window);
    assert!(x > 70.0, "Tab went to the sidebar, {x}");

    // A pop-up closes and takes the button that had the keyboard with it: Ctrl+4 still works
    window.set_page("home".into());
    window.set_asking(true);
    tick(&window, Duration::from_millis(300));
    key(&window, slint::platform::Key::Tab);
    window.set_asking(false);
    tick(&window, Duration::from_millis(300));
    let control: slint::SharedString = slint::platform::Key::Control.into();
    let four = |window: &ui::AppWindow| {
        mouse(
            window,
            WindowEvent::KeyPressed {
                text: control.clone(),
            },
        );
        key(window, "4");
        mouse(
            window,
            WindowEvent::KeyReleased {
                text: control.clone(),
            },
        );
    };
    ui::keep_the_keyboard(&window); // as before every key press in the running app
    four(&window);
    assert_ne!(window.get_page(), "home", "Ctrl+4 went nowhere");

    // Ending the stream asks first: from Home's button, and from a key that a phone holds
    fake.set_output("stream", true);
    window.set_page("home".into());
    settle(&window, &engine);
    assert!(window.get_home().live);
    press(&window, "End stream");
    assert_eq!(window.get_sure_for(), "end-stream");
    settle(&window, &engine);
    press(&window, "Not now");
    settle(&window, &engine);
    assert_eq!(window.get_sure_for(), "");
    let mut settings = engine.settings();
    let end = Key::new("End stream (hold)", Action::new("stream.stop", &[]));
    let id = end.id.clone();
    settings.profiles[0].pages[0].keys.push(end);
    engine.save_settings(settings).unwrap();
    window.invoke_palette_run(format!("key:{id}").into());
    settle(&window, &engine);
    assert_eq!(
        window.get_sure_for(),
        id.as_str(),
        "one Enter ended a stream"
    );
    assert_eq!(window.get_sure_title(), "End stream?");
    assert!(window.get_home().live, "it ended before the answer");
    press(&window, "Run it");
    settle(&window, &engine);
    settle(&window, &engine);
    assert!(!window.get_home().live, "yes didn't end it");

    // Edit deck stays open while Settings changes: its next save took the change back
    let label = |engine: &Engine| {
        let deck = &engine.settings().profiles[0];
        deck.pages[0].keys[0].label.clone()
    };
    window.set_page("deck".into());
    window.invoke_edit_deck();
    settle(&window, &engine);
    window.invoke_set_text_size(110);
    settle(&window, &engine);
    window.invoke_key_clicked(0);
    window.invoke_set_label("Game".into());
    settle(&window, &engine);
    assert_eq!(label(&engine), "Game");
    assert_eq!(engine.settings().text_size, 110, "Settings went back");
    // Closed while live, the deck waits for the end; what changed meanwhile stays then too
    fake.set_output("stream", true);
    settle(&window, &engine);
    assert!(window.get_home().live);
    window.invoke_set_label("Game on".into());
    window.invoke_save_deck();
    settle(&window, &engine);
    assert_eq!(label(&engine), "Game", "it went to the phones while live");
    window.invoke_set_text_size(100);
    fake.set_output("stream", false);
    settle(&window, &engine);
    settle(&window, &engine);
    assert_eq!(label(&engine), "Game on");
    assert_eq!(engine.settings().text_size, 100, "Settings went back");

    // Ctrl+K brings a setting into sight every time: once Settings was left while the row
    // was still lit, the next one stayed out of sight
    let bottom = window.window().size().height as f32 / window.window().scale_factor();
    for time in ["first", "second"] {
        window.set_page("settings".into());
        window.invoke_palette_run("setting:1:Background glow".into());
        for _ in 0..4 {
            tick(&window, Duration::from_millis(100));
        }
        let y = first(&window, "Background glow").absolute_position().y;
        assert!((0.0..bottom - 40.0).contains(&y), "the {time} time: at {y}");
        window.set_page("home".into());
        tick(&window, Duration::from_millis(100));
    }

    // Settings › Modules: each Open sits right beside its switch, in one line down the page
    // (they stood in the middle of the row, each somewhere else)
    window.set_page("settings".into());
    window.set_settings_category(3);
    settle(&window, &engine);
    let right = |e: &ElementHandle| e.absolute_position().x + e.size().width;
    let opens = shown(&window, "Open");
    // The row ends where its switch does, however wide the switch itself is
    let end = right(&first(&window, "Show plan, part of Streaming"));
    assert!(opens.len() > 1, "{} pages to open", opens.len());
    for open in &opens {
        let gap = end - right(open);
        assert!(
            (60.0..=140.0).contains(&gap),
            "Open is {gap} px from the row's end"
        );
    }
    let _ = std::fs::remove_dir_all(&folder);
}
