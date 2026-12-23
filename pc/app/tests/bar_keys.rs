//! The phone's bar in Edit deck (owner, 16 Dec): a key dragged from the deck down onto the
//! bar is pinned there, and a pinned key opens in the key panel like any other key. Driven
//! with the mouse, as a person does, in the same window the app's pictures are drawn in.
//! One test: the window's platform can be set once per run.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use deck_app::{ui, Engine, ObsChoice, Options};
use deck_core::deck::{Action, Key, Page, Pin, Profile, Settings};
use deck_core::laptop::FakeLaptop;
use deck_link::Timing;
use deck_obs::FakeObs;
use i_slint_backend_testing::ElementHandle;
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

/// Press, move there in small steps, and let go: a person dragging with the mouse.
fn drag(window: &ui::AppWindow, from: LogicalPosition, to: LogicalPosition) {
    grab(window, from);
    move_to(window, from, to);
    let button = PointerEventButton::Left;
    mouse(
        window,
        WindowEvent::PointerReleased {
            position: to,
            button,
        },
    );
}

fn grab(window: &ui::AppWindow, at: LogicalPosition) {
    let button = PointerEventButton::Left;
    mouse(window, WindowEvent::PointerMoved { position: at });
    mouse(
        window,
        WindowEvent::PointerPressed {
            position: at,
            button,
        },
    );
}

fn move_to(window: &ui::AppWindow, from: LogicalPosition, to: LogicalPosition) {
    for step in 1..=20 {
        let f = step as f32 / 20.0;
        let position =
            LogicalPosition::new(from.x + (to.x - from.x) * f, from.y + (to.y - from.y) * f);
        mouse(window, WindowEvent::PointerMoved { position });
    }
}

/// The middle of a key that the page shows whole, below its header: where a person points.
fn on_screen_key(window: &ui::AppWindow) -> LogicalPosition {
    (1..=18)
        .flat_map(|n| shown(window, &format!("Scene {n}")))
        .find(|e| {
            e.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::Button)
                && e.absolute_position().y > 120.0
                && e.absolute_position().y + e.size().height < 700.0
        })
        .map(|e| middle(&e))
        .expect("no key shown whole on the page")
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

/// Turn the mouse wheel over the page, as a person scrolls down to the bar.
fn scroll_down(window: &ui::AppWindow) {
    let position = LogicalPosition::new(500.0, 400.0);
    mouse(window, WindowEvent::PointerMoved { position });
    for _ in 0..10 {
        mouse(
            window,
            WindowEvent::PointerScrolled {
                position,
                delta_x: 0.0,
                delta_y: -200.0,
            },
        );
    }
    tick(window, Duration::from_millis(500));
}

fn bar(window: &ui::AppWindow) -> Vec<String> {
    window
        .get_deck()
        .bar
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[test]
fn keys_drag_onto_the_phones_bar_and_open_from_it() {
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
    let folder = std::env::temp_dir().join(format!("deck-bar-keys-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    // Eighteen keys: with the key panel open the page runs past the window, and the
    // phone's bar under it is out of sight, as on the owner's laptop
    let keys = (1..=18)
        .map(|n| {
            let name = format!("Scene {n}");
            Key::new(&name, Action::new("scene", &[("name", &name)]))
        })
        .collect();
    let settings = Settings {
        profiles: vec![Profile::new("Streaming", vec![Page::new("Main", keys)])],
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
    // The owner's laptop: 1366 × 768
    adapter
        .window()
        .dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: 1.0 });
    adapter.set_size(PhysicalSize::new(1366, 768));
    ui::draw_whole();
    settle(&window, &engine);
    press(&window, "Deck");
    settle(&window, &engine);
    press(&window, "Edit deck");
    settle(&window, &engine);
    // A first deck shows only what it needs (beta.10's hand test); More tools brings the
    // rest, and it's kept for next time
    assert!(!window.get_deck().all_tools);
    assert!(shown(&window, "Select").is_empty());
    let more = "More tools: keys for the tablet, watch and mini deck, several keys at once, holds, second taps and shortcuts";
    press(&window, more);
    settle(&window, &engine);
    assert!(window.get_deck().all_tools, "More tools changed nothing");
    assert!(shown(&window, more).is_empty());
    assert!(!shown(&window, "Select").is_empty());
    settle(&window, &engine);
    assert!(window.get_deck().editing, "Edit deck didn't open");
    assert!(bar(&window).is_empty());

    // 1. With "Scene 2" open in the key panel, the bar is below the window. Drag the key
    // down: a place to drop it on the bar shows at the bottom, and it's pinned there
    let key = shown(&window, "Scene 2")
        .into_iter()
        .next()
        .expect("Scene 2 on screen");
    click(&window, middle(&key));
    settle(&window, &engine);
    assert_eq!(
        window.get_deck().selected,
        1,
        "Scene 2 didn't open in the key panel"
    );
    let tray = shown(&window, "The phone's bar")
        .into_iter()
        .find(|e| format!("{:?}", e.accessible_role()).contains("List"));
    assert!(
        tray.is_none_or(|t| middle(&t).y > 768.0),
        "this check needs the bar out of sight"
    );
    let key = shown(&window, "Scene 2").into_iter().next().unwrap();
    let from = middle(&key);
    let down = LogicalPosition::new(from.x, from.y + 60.0);
    grab(&window, from);
    move_to(&window, from, down);
    let zone = shown(&window, "Drop here to pin it to the phone's bar")
        .into_iter()
        .next()
        .expect("no place to drop the key on the bar while it's dragged");
    let to = middle(&zone);
    move_to(&window, down, to);
    assert!(
        !shown(&window, "Let go to pin it to the phone's bar").is_empty(),
        "the drop place doesn't say the key is over it"
    );
    mouse(
        &window,
        WindowEvent::PointerReleased {
            position: to,
            button: PointerEventButton::Left,
        },
    );
    settle(&window, &engine);
    assert_eq!(
        bar(&window),
        ["Scene 2"],
        "a key dragged onto the bar isn't pinned"
    );
    assert!(
        shown(&window, "Drop here to pin it to the phone's bar").is_empty(),
        "the drop place stayed after the drag"
    );
    assert_eq!(
        window.get_deck().keys.row_count(),
        18,
        "the dragged key left the page"
    );
    // Back to the keys alone: the bar shows under them again
    window.invoke_key_clicked(-1);
    settle(&window, &engine);

    // 2. Dragging inside the deck still moves the key, and pins nothing
    let first = shown(&window, "Scene 1").into_iter().next().unwrap();
    let third = shown(&window, "Scene 3").into_iter().next().unwrap();
    drag(&window, middle(&first), middle(&third));
    settle(&window, &engine);
    let order: Vec<String> = window
        .get_deck()
        .keys
        .iter()
        .map(|k| k.label.to_string())
        .collect();
    assert_eq!(
        order[2], "Scene 1",
        "a drag inside the deck didn't move the key: {order:?}"
    );
    assert_eq!(bar(&window), ["Scene 2"]);

    // 3. A pin opens in the key panel like any key: its name can change, and the bar shows it
    scroll_down(&window);
    let pin = shown(&window, "Scene 2, pinned")
        .into_iter()
        .next()
        .unwrap_or_else(|| {
            let near: Vec<String> =
                ElementHandle::find_by_accessible_label(&window, "Scene 2, pinned")
                    .map(|e| {
                        format!(
                            "{:?} {:?} {}",
                            e.absolute_position(),
                            e.size(),
                            e.computed_opacity()
                        )
                    })
                    .collect();
            panic!("the pin isn't on screen: {near:?}")
        });
    click(&window, middle(&pin));
    settle(&window, &engine);
    let deck = window.get_deck();
    assert_eq!(
        deck.key_label, "Scene 2",
        "the key panel didn't open on the pinned key"
    );
    assert!(deck.selected >= 0, "a linked pin opens its key on the page");

    // 4. A key of the bar's own ("+ Add", a new key just for the bar) opens there too
    window.invoke_key_clicked(-1);
    settle(&window, &engine);
    press(&window, "Add a key to the phone's bar");
    settle(&window, &engine);
    let choice = window
        .get_deck()
        .bar_choices
        .iter()
        .find(|c| c.id.starts_with("new:"))
        .expect("a new key just for the bar");
    window.invoke_bar_link(choice.id.clone());
    settle(&window, &engine);
    let own = choice.label.to_string();
    assert_eq!(bar(&window), ["Scene 2".to_string(), own.clone()]);
    scroll_down(&window);
    let pin = shown(&window, &format!("{own}, pinned"))
        .into_iter()
        .next()
        .expect("its pin");
    click(&window, middle(&pin));
    settle(&window, &engine);
    let deck = window.get_deck();
    assert_eq!(
        deck.pin_selected, 1,
        "the bar's own key didn't open in the key panel"
    );
    assert_eq!(deck.key_label, own.as_str());
    window.invoke_set_label("Mute all".into());
    settle(&window, &engine);
    assert_eq!(
        bar(&window),
        ["Scene 2", "Mute all"],
        "renaming the bar's own key didn't show"
    );
    // The page's keys are untouched by it
    assert_eq!(window.get_deck().keys.row_count(), 18);

    // 5. Pins move along the bar by dragging, and the panel's key goes with its place
    // The key panel now sits beside the keys, so they wrap into more rows: scroll back
    // down to the bar
    scroll_down(&window);
    let own_pin = shown(&window, "Mute all, pinned")
        .into_iter()
        .next()
        .unwrap();
    let first_pin = shown(&window, "Scene 2, pinned")
        .into_iter()
        .next()
        .unwrap();
    drag(&window, middle(&own_pin), middle(&first_pin));
    settle(&window, &engine);
    assert_eq!(
        bar(&window),
        ["Mute all", "Scene 2"],
        "dragging a pin along the bar didn't move it"
    );
    assert_eq!(window.get_deck().pin_selected, 0);

    // 6. Remove in its panel takes it off the bar
    window.invoke_remove_key();
    settle(&window, &engine);
    assert_eq!(bar(&window), ["Scene 2"]);
    assert_eq!(window.get_deck().pin_selected, -1);

    // 7. A pin dragged up off the bar goes back to the deck: a link just comes off
    let pin = shown(&window, "Scene 2, pinned")
        .into_iter()
        .next()
        .unwrap();
    let at = middle(&pin);
    drag(&window, at, LogicalPosition::new(at.x, at.y - 120.0));
    settle(&window, &engine);
    assert!(
        bar(&window).is_empty(),
        "a pin dragged up off the bar stayed on it"
    );
    assert_eq!(window.get_deck().keys.row_count(), 18);
    // Ctrl+Z puts it back, for the save below
    window.invoke_undo_edit();
    settle(&window, &engine);
    assert_eq!(bar(&window), ["Scene 2"]);

    // 8. Right-click on a key opens its menu: Duplicate adds a copy, Remove takes it off
    let at = on_screen_key(&window);
    let button = PointerEventButton::Right;
    mouse(&window, WindowEvent::PointerMoved { position: at });
    mouse(
        &window,
        WindowEvent::PointerPressed {
            position: at,
            button,
        },
    );
    mouse(
        &window,
        WindowEvent::PointerReleased {
            position: at,
            button,
        },
    );
    settle(&window, &engine);
    assert!(
        !shown(&window, "Options for this key").is_empty(),
        "right-click on a key showed no menu"
    );
    press(&window, "Duplicate");
    settle(&window, &engine);
    assert_eq!(window.get_deck().keys.row_count(), 19);
    let at = on_screen_key(&window);
    mouse(
        &window,
        WindowEvent::PointerPressed {
            position: at,
            button,
        },
    );
    mouse(
        &window,
        WindowEvent::PointerReleased {
            position: at,
            button,
        },
    );
    settle(&window, &engine);
    press(&window, "Remove");
    settle(&window, &engine);
    assert_eq!(window.get_deck().keys.row_count(), 18);
    assert!(
        shown(&window, "Options for this key").is_empty(),
        "the key's menu stayed open"
    );
    // The Undo bar says what went, and stays for 10 seconds
    assert!(
        !shown(&window, "Key removed").is_empty(),
        "no Undo bar after a key was removed"
    );
    // (settling above took 1.6 seconds of the ten)
    tick(&window, Duration::from_secs(7));
    assert!(!shown(&window, "Key removed").is_empty());
    tick(&window, Duration::from_secs(2));
    assert!(shown(&window, "Key removed").is_empty());
    // A change after a removal takes the bar away: its Undo would undo that change instead
    let right_click = |at: LogicalPosition| {
        mouse(&window, WindowEvent::PointerMoved { position: at });
        mouse(
            &window,
            WindowEvent::PointerPressed {
                position: at,
                button,
            },
        );
        mouse(
            &window,
            WindowEvent::PointerReleased {
                position: at,
                button,
            },
        );
        settle(&window, &engine);
    };
    right_click(on_screen_key(&window));
    press(&window, "Remove");
    settle(&window, &engine);
    assert_eq!(window.get_deck().keys.row_count(), 17);
    assert!(!shown(&window, "Key removed").is_empty());
    right_click(on_screen_key(&window));
    press(&window, "Duplicate");
    settle(&window, &engine);
    assert_eq!(window.get_deck().keys.row_count(), 18);
    assert!(
        shown(&window, "Key removed").is_empty(),
        "the Undo bar stayed after another change"
    );

    // Quick edit (final design): the menu shows the name to type over and what the key
    // does; the new name saves at once, with no panel, and More options opens the editor
    right_click(on_screen_key(&window));
    assert!(!shown(&window, "More options").is_empty());
    assert!(
        !shown(&window, "Name").is_empty(),
        "the key's menu has no name to type over"
    );
    window.invoke_key_rename(0, "Quick name".into());
    settle(&window, &engine);
    assert_eq!(
        window
            .get_deck()
            .keys
            .row_data(0)
            .map(|key| key.label.to_string()),
        Some("Quick name".to_string())
    );
    assert!(window
        .get_deck()
        .keys
        .row_data(0)
        .is_some_and(|key| !key.does.is_empty()));
    press(&window, "More options");
    settle(&window, &engine);
    window.invoke_key_clicked(-1);
    settle(&window, &engine);

    // Change icon or picture from the menu: the key's panel opens on its icons
    right_click(on_screen_key(&window));
    press(&window, "Change icon or picture");
    settle(&window, &engine);
    // A tall window, so the panel shows down to its icons without scrolling
    window
        .window()
        .set_size(slint::LogicalSize::new(1366.0, 2600.0));
    settle(&window, &engine);
    assert!(
        !shown(&window, "Your own picture…").is_empty(),
        "the key's panel didn't open on its icons"
    );
    window.invoke_key_clicked(-1);
    window
        .window()
        .set_size(slint::LogicalSize::new(1366.0, 768.0));
    settle(&window, &engine);

    // Show on, from the menu: untick Phone, and the menu stays for the next; Back returns
    // to the key's menu, where On the watch picks it for the watch
    let kept_off_phone = |window: &ui::AppWindow| -> Vec<usize> {
        let keys = window.get_deck().keys;
        (0..keys.row_count())
            .filter(|at| {
                keys.row_data(*at)
                    .is_some_and(|key| key.shown.row_data(0) == Some(false))
            })
            .collect()
    };
    assert!(kept_off_phone(&window).is_empty());
    right_click(on_screen_key(&window));
    press(&window, "Show on");
    settle(&window, &engine);
    assert!(
        !shown(&window, "Show this key on").is_empty(),
        "Show on opened no list of screens"
    );
    press(&window, "Phone");
    settle(&window, &engine);
    let picked = kept_off_phone(&window);
    assert_eq!(
        picked.len(),
        1,
        "unticking Phone didn't keep the key off the phone"
    );
    assert!(
        !shown(&window, "Show this key on").is_empty(),
        "Show on closed after one change"
    );
    press(&window, "Watch");
    settle(&window, &engine);
    let key = window.get_deck().keys.row_data(picked[0]).unwrap();
    assert_eq!(key.shown.row_data(3), Some(false));
    assert_eq!(key.kept_off.as_str(), "Kept off the phone and the watch");
    press(&window, "Back");
    settle(&window, &engine);
    assert!(!shown(&window, "Options for this key").is_empty());
    press(&window, "On the watch");
    settle(&window, &engine);
    let key = window.get_deck().keys.row_data(picked[0]).unwrap();
    assert!(key.on_watch, "On the watch didn't pick the key");
    assert_eq!(
        key.shown.row_data(3),
        Some(true),
        "a key picked for the watch stayed kept off it"
    );
    assert!(shown(&window, "Options for this key").is_empty());

    // The saved deck keeps the link and the page's keys
    window.invoke_save_deck();
    settle(&window, &engine);
    let path = folder.join("pc").join(deck_core::store::DECK_FILE);
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    let saved = loop {
        let saved = deck_core::store::load(&path).unwrap().settings;
        if !saved.profiles[0].bar.is_empty() || std::time::Instant::now() > deadline {
            break saved;
        }
        std::thread::sleep(Duration::from_millis(50));
        settle(&window, &engine);
    };
    assert_eq!(saved.profiles[0].pages[0].keys.len(), 18);
    // Where the key shows went into the file with it
    let kept = &saved.profiles[0].pages[0].keys[picked[0]];
    assert_eq!(kept.hidden_on(), ["phone"]);
    assert!(kept.on_watch);
    assert!(
        matches!(saved.profiles[0].bar.as_slice(), [Pin::Link(_)]),
        "the saved bar isn't the one link: {:?}",
        saved.profiles[0].bar
    );
    // The usual shortcuts (owner, 20 Dec): Ctrl+comma opens Settings, Ctrl+1 the first page
    let ctrl = |text: &str| {
        let control: slint::SharedString = slint::platform::Key::Control.into();
        mouse(
            &window,
            WindowEvent::KeyPressed {
                text: control.clone(),
            },
        );
        mouse(&window, WindowEvent::KeyPressed { text: text.into() });
        mouse(&window, WindowEvent::KeyReleased { text: text.into() });
        mouse(&window, WindowEvent::KeyReleased { text: control });
        settle(&window, &engine);
    };
    // Moving a key from the keyboard (final design): Ctrl and an arrow moves the picked
    // key, and the Undo bar says where it went; Ctrl+M opens Move to
    window.invoke_key_clicked(-1);
    settle(&window, &engine);
    press(&window, "Edit deck");
    settle(&window, &engine);
    assert!(window.get_deck().editing, "Edit deck didn't open again");
    // A click on a key opens its panel and leaves the keyboard on the deck
    let name = window
        .get_deck()
        .keys
        .row_data(0)
        .unwrap()
        .label
        .to_string();
    let tile = shown(&window, &name)
        .into_iter()
        .find(|e| e.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::Button))
        .expect("the first key isn't on the page");
    click(&window, middle(&tile));
    settle(&window, &engine);
    let escape: slint::SharedString = slint::platform::Key::Escape.into();
    assert_eq!(window.get_deck().selected, 0, "a click didn't pick the key");
    let first = window.get_deck().keys.row_data(0).unwrap().label;
    let right: slint::SharedString = slint::platform::Key::RightArrow.into();
    ctrl(&right);
    assert_eq!(
        window.get_deck().keys.row_data(1).unwrap().label,
        first,
        "Ctrl and the right arrow didn't move the picked key"
    );
    assert!(
        window.get_undo_note().ends_with("moved to row 1, column 2"),
        "the Undo bar said {:?}",
        window.get_undo_note()
    );
    let left: slint::SharedString = slint::platform::Key::LeftArrow.into();
    ctrl(&left);
    assert_eq!(window.get_deck().keys.row_data(0).unwrap().label, first);
    ctrl(&left);
    assert_eq!(
        window.get_deck().keys.row_data(0).unwrap().label,
        first,
        "a key at the start moved off the end"
    );
    if window.get_deck().move_choices.row_count() > 0 {
        ctrl("m");
        assert!(
            !shown(&window, "Move this key to").is_empty(),
            "Ctrl+M opened no Move to list"
        );
        mouse(
            &window,
            WindowEvent::KeyPressed {
                text: escape.clone(),
            },
        );
        mouse(
            &window,
            WindowEvent::KeyReleased {
                text: escape.clone(),
            },
        );
        settle(&window, &engine);
    }
    // Delete removes the picked key, never a letter of its name (beta.10's hand test)
    let count = window.get_deck().keys.row_count();
    let delete: slint::SharedString = slint::platform::Key::Delete.into();
    for event in [
        WindowEvent::KeyPressed {
            text: delete.clone(),
        },
        WindowEvent::KeyReleased { text: delete },
    ] {
        mouse(&window, event);
    }
    settle(&window, &engine);
    let left_over: Vec<_> = window.get_deck().keys.iter().map(|k| k.label).collect();
    assert_eq!(
        left_over.len(),
        count - 1,
        "Delete removed no key: {left_over:?}"
    );
    assert!(!left_over.contains(&first));
    ctrl("z");
    assert_eq!(window.get_deck().keys.row_data(0).unwrap().label, first);
    window.invoke_key_clicked(0);
    settle(&window, &engine);
    // Esc, on the keys, closes the panel
    mouse(
        &window,
        WindowEvent::KeyPressed {
            text: escape.clone(),
        },
    );
    mouse(&window, WindowEvent::KeyReleased { text: escape });
    settle(&window, &engine);
    assert_eq!(
        window.get_deck().selected,
        -1,
        "Esc on the keys left the panel open"
    );
    window.invoke_key_clicked(-1);
    settle(&window, &engine);
    ctrl(",");
    assert_eq!(window.get_page(), "settings");
    ctrl("1");
    assert_eq!(window.get_page(), "home");
    ctrl("2");
    assert_eq!(window.get_page(), "deck");
    let _ = std::fs::remove_dir_all(&folder);
}
