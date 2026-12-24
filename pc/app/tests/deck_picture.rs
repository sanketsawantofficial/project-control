//! Share and add decks, used as a person would (final design, "Share and add decks"): a
//! picture of the deck for posting, cut from the window as a PNG with the app's mark, and
//! a deck file whose keys need a module that's off, added with it turned on.

//! One test: the window's platform can be set once per run.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use deck_app::{ui, Engine, ObsChoice, Options};
use deck_core::deck::{Action, Key, Page, Profile, Settings};
use deck_core::laptop::FakeLaptop;
use deck_link::Timing;
use deck_obs::FakeObs;
use i_slint_backend_testing::ElementHandle;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::Model;
use slint::{ComponentHandle, PlatformError};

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

#[test]
fn a_deck_becomes_a_picture_and_a_file_asks_for_its_module() {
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
    let folder = std::env::temp_dir().join(format!("deck-picture-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    let deck = Profile::new(
        "Streaming",
        vec![Page::new(
            "Main",
            vec![
                Key::new("Clip", Action::new("replay.save", &[])),
                Key::new("Mute", Action::new("mute", &[("source", "Mic/Aux")])),
            ],
        )],
    );
    let settings = Settings {
        profiles: vec![deck],
        welcomed: true,
        seen_tips: deck_app::tips::TIPS
            .iter()
            .map(|tip| tip.0.to_string())
            .collect(),
        modules_off: vec!["gaming".into()],
        ..Settings::default()
    };
    deck_core::store::save(
        &folder.join("pc").join(deck_core::store::DECK_FILE),
        &settings,
    )
    .unwrap();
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
        .set_size(slint::LogicalSize::new(1366.0, 1600.0));
    settle(&window, &engine);

    // Settings › Backups: Make a picture… shows the deck in use's first page
    press(&window, "Settings");
    settle(&window, &engine);
    press(&window, "Backups");
    settle(&window, &engine);
    press(&window, "Make a picture…");
    settle(&window, &engine);
    assert!(window.get_picture_open());
    assert_eq!(window.get_picture_deck(), "Streaming");
    assert_eq!(window.get_picture_keys().row_count(), 2);
    let picture = shown(&window, "Picture of Streaming");
    let picture = picture.first().expect("the picture on screen");
    let (at, size) = (picture.absolute_position(), picture.size());
    let png = ui::deck_picture_png(&window, (at.x, at.y, size.width, size.height)).unwrap();
    assert_eq!(&png[1..4], b"PNG");
    let back = png::Decoder::new(std::io::Cursor::new(&png));
    let info = back.read_info().unwrap().info().clone();
    assert_eq!(
        (info.width, info.height),
        (size.width.round() as u32, size.height.round() as u32),
        "cut to the picture, not the whole window"
    );
    // In every look, a key's edge shows against the card under it: in Daylight both are
    // white, and the picture was only words (seen on Windows, 24 December 2026)
    for look in deck_core::looks::LOOKS {
        engine.change_settings(|s| s.look = look.id.into());
        settle(&window, &engine);
        let key = shown(&window, "Clip")
            .into_iter()
            .find(|e| {
                let p = e.absolute_position();
                p.x >= at.x && p.y >= at.y && p.y < at.y + size.height
            })
            .expect("the key in the picture");
        let shot = window.window().take_snapshot().unwrap();
        let y = (key.absolute_position().y + key.size().height / 2.0) as usize;
        let left = key.absolute_position().x as usize;
        let pixel = |x: usize| shot.as_slice()[y * shot.width() as usize + x];
        let card = pixel(left - 4);
        let most = (left - 3..left + 5)
            .map(|x| pixel(x).g.abs_diff(card.g))
            .max()
            .unwrap();
        assert!(most >= 6, "{}: no edge round a key ({most})", look.id);
    }
    // The pop-up's own Close (the window's title bar has one too)
    shown(&window, "Close")
        .into_iter()
        .find(|e| e.absolute_position().y > at.y)
        .expect("the pop-up's Close")
        .invoke_accessible_default_action();
    settle(&window, &engine);
    assert!(!window.get_picture_open());

    // A deck file whose keys need Gaming, which is off here: asked, then turned on
    let from = Settings {
        profiles: vec![Profile::new(
            "Games",
            vec![Page::new(
                "Main",
                vec![Key::new("Discord mute", Action::new("discord.mute", &[]))],
            )],
        )],
        ..Settings::default()
    };
    let file = folder.join("Games deck.json");
    std::fs::write(
        &file,
        serde_json::to_vec(&deck_core::share::export(&from, None)).unwrap(),
    )
    .unwrap();
    let incoming = engine.read_deck_file(&file, "").unwrap();
    assert_eq!(deck_core::share::modules_words(&incoming), "Gaming");
    engine.add_decks(incoming, true).unwrap();
    settle(&window, &engine);
    let view = engine.snapshot();
    assert!(view.settings.modules_off.is_empty(), "Gaming came on");
    assert!(view
        .settings
        .profiles
        .iter()
        .any(|deck| deck.name == "Games"));

    let _ = std::fs::remove_dir_all(&folder);
}
