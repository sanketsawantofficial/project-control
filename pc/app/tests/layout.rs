//! Layout check (plan 6.98): the Deck page at the window widths people have, from a small
//! laptop to a big monitor. No key may sit under the phone's bar, and no key may be cut
//! off by the window's edge; the decks, the pages and the view switch share one row, and
//! the phone's picture sits in the middle (plan 6.97). One test: the window's platform can
//! be set once per run.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use deck_app::{ui, Engine, ObsChoice, Options};
use deck_core::deck::{Action, Key, Page, Profile, Settings};
use deck_core::laptop::FakeLaptop;
use deck_link::Timing;
use deck_obs::FakeObs;
use i_slint_backend_testing::{ElementHandle, ElementRoot};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize, PlatformError};

/// The same window as the app's pictures: drawn by the software renderer, no screen.
/// The overlap at 1920 only showed in a real drawing, not in the testing backend's.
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

/// The window the renderer draws into, and the clock the test moves by hand.
type Screen = (Rc<MinimalSoftwareWindow>, Rc<Cell<Duration>>);

thread_local! {
    static SCREEN: std::cell::RefCell<Option<Screen>> = const { std::cell::RefCell::new(None) };
}

/// Resize as a person does, then draw a frame, as the screen would.
fn resize(window: &ui::AppWindow, width: f32, height: f32) {
    SCREEN.with(|screen| {
        let screen = screen.borrow();
        let (adapter, clock) = screen.as_ref().unwrap();
        adapter
            .window()
            .dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: 1.0 });
        adapter.set_size(PhysicalSize::new(width as u32, height as u32));
        ui::draw_whole();
        // A frame, ten seconds, a frame: as the app's pictures are taken
        let _ = window.window().take_snapshot();
        slint::platform::update_timers_and_animations();
        clock.set(clock.get() + Duration::from_secs(10));
        slint::platform::update_timers_and_animations();
        let _ = window.window().take_snapshot();
    });
}

/// Widths to check: 1280 and 1366 laptops, 1536 (1920 at 125%), 1920 and 2560 monitors.
const SIZES: [(f32, f32); 5] = [
    (1280.0, 800.0),
    (1366.0, 768.0),
    (1536.0, 864.0),
    (1920.0, 1080.0),
    (2560.0, 1440.0),
];

struct Box2 {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

fn rect(e: &ElementHandle) -> Box2 {
    let p = e.absolute_position();
    let s = e.size();
    Box2 {
        x: p.x,
        y: p.y,
        w: s.width,
        h: s.height,
    }
}

fn overlaps(a: &Box2, b: &Box2) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

fn settle(window: &ui::AppWindow, engine: &Engine) {
    for _ in 0..4 {
        std::thread::sleep(Duration::from_millis(60));
        ui::show(window, &engine.snapshot());
        let _ = window.window().take_snapshot();
        SCREEN.with(|screen| {
            let screen = screen.borrow();
            let clock = &screen.as_ref().unwrap().1;
            clock.set(clock.get() + Duration::from_millis(400));
        });
        slint::platform::update_timers_and_animations();
    }
}

fn press(window: &ui::AppWindow, label: &str) {
    let found: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(window, label)
        .filter(|e| e.size().width > 0.0 && e.computed_opacity() > 0.0)
        .collect();
    found
        .first()
        .unwrap_or_else(|| panic!("nothing on screen says \"{label}\""))
        .invoke_accessible_default_action();
}

/// What is wrong with the Deck page at this size, if anything.
fn faults(window: &ui::AppWindow, width: f32, height: f32) -> Vec<String> {
    let mut found = Vec::new();
    let bar: Vec<Box2> = window
        .root_element()
        .query_descendants()
        .find_all()
        .iter()
        .filter(|e| {
            e.accessible_label().is_some_and(|l| {
                l.ends_with("on the phone's bar") || l.starts_with("Panic: hides the stream")
            }) && e.size().width > 0.0
        })
        .map(rect)
        .collect();
    if bar.is_empty() {
        found.push("the phone's bar isn't on the page".into());
    }
    let keys: Vec<(String, Box2)> = window
        .root_element()
        .query_descendants()
        .find_all()
        .iter()
        .filter(|e| {
            e.accessible_role()
                .is_some_and(|r| format!("{r:?}") == "Button")
        })
        .filter(|e| e.size().width >= 100.0 && e.size().height >= 100.0)
        .filter(|e| e.computed_opacity() > 0.0)
        .map(|e| {
            (
                e.accessible_label().unwrap_or_default().to_string(),
                rect(e),
            )
        })
        .collect();
    if keys.is_empty() {
        found.push("no keys on the page".into());
    }
    for (name, k) in &keys {
        if bar.iter().any(|b| overlaps(k, b)) {
            found.push(format!("key \"{name}\" sits under the phone's bar"));
        }
        if k.x + k.w > width + 0.5 {
            found.push(format!("key \"{name}\" is cut off on the right"));
        }
    }
    let _ = height;
    found
}

fn first(window: &ui::AppWindow, label: &str) -> Option<Box2> {
    ElementHandle::find_by_accessible_label(window, label)
        .find(|e| e.size().width > 0.0 && e.computed_opacity() > 0.0)
        .map(|e| rect(&e))
}

const VIEW: &str = "Show the keys, or your phone as you hold it";

/// The calm toolbar (plan 6.97 and 4.45): the decks beside the title at every width, the
/// pages and the view switch on one row under them; never a tab cut off.
fn toolbar_faults(window: &ui::AppWindow) -> Vec<String> {
    let mut found = Vec::new();
    let (Some(decks), Some(pages), Some(view), Some(edit)) = (
        first(window, "Decks"),
        first(window, "Pages on the phone"),
        first(window, VIEW),
        first(window, "Edit deck"),
    ) else {
        return vec!["the decks, the pages or the view switch isn't on the page".into()];
    };
    let middle = |b: &Box2| b.y + b.h / 2.0;
    if (middle(&pages) - middle(&view)).abs() > 4.0 {
        found.push("the pages and the view switch aren't on one row".into());
    }
    if (middle(&decks) - middle(&edit)).abs() > 4.0 {
        found.push("the decks aren't beside the title".into());
    }
    if decks.y + decks.h > pages.y {
        found.push("the decks run into the pages".into());
    }
    let tabs = window
        .root_element()
        .query_descendants()
        .find_all()
        .into_iter()
        .filter(|e| {
            e.accessible_role()
                .is_some_and(|r| format!("{r:?}") == "Tab")
        })
        .filter(|e| e.size().width > 0.0 && e.computed_opacity() > 0.0)
        .map(|e| {
            (
                e.accessible_label().unwrap_or_default().to_string(),
                rect(&e),
            )
        })
        // Keys, Phone upright and On its side are the view switch's own
        .filter(|(name, _)| !["Keys", "Phone upright", "On its side"].contains(&name.as_str()));
    for (name, tab) in tabs {
        let same_row = (middle(&tab) - middle(&view)).abs() <= 4.0;
        // The decks end where Find a key and Edit deck begin
        let edge = if same_row { view.x } else { edit.x };
        if tab.x + tab.w > edge + 0.5 {
            found.push(format!("the tab \"{name}\" is cut off"));
        }
    }
    found
}

/// The phone's picture (plan 6.97): in the middle of the page, and on a big window, whole
/// without scrolling.
fn phone_faults(window: &ui::AppWindow, height: f32, sideways: bool) -> Vec<String> {
    let mut found = Vec::new();
    let name = if sideways {
        "Your deck as a phone shows it, on its side"
    } else {
        "Your deck as a phone shows it, upright"
    };
    let (Some(phone), Some(pages), Some(view)) = (
        first(window, name),
        first(window, "Pages on the phone"),
        first(window, VIEW),
    ) else {
        return vec!["the phone's picture isn't on the page".into()];
    };
    let left = phone.x - pages.x;
    let right = view.x + view.w - (phone.x + phone.w);
    if (left - right).abs() > 8.0 {
        found.push(format!(
            "the phone isn't in the middle ({left:.0} on the left, {right:.0} on the right)"
        ));
    }
    if height >= 1080.0 && phone.y + phone.h > height {
        found.push("the phone runs past the bottom of the window".into());
    }
    found
}

#[test]
fn the_deck_page_fits_every_width() {
    let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let clock = Rc::new(Cell::new(Duration::ZERO));
    slint::platform::set_platform(Box::new(Headless {
        window: adapter.clone(),
        clock: clock.clone(),
    }))
    .unwrap();
    SCREEN.with(|screen| *screen.borrow_mut() = Some((adapter, clock)));
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let fake = runtime.block_on(FakeObs::start()).unwrap();
    let folder = std::env::temp_dir().join(format!("deck-layout-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    // Twelve keys: two or more rows at every width, so a bar over the second row shows
    let keys = (1..=12)
        .map(|n| {
            let name = format!("Scene {n}");
            Key::new(&name, Action::new("scene", &[("name", &name)]))
        })
        .collect();
    // Two decks, as the starter set has: a row each on a laptop, one row on a big monitor
    let settings = Settings {
        profiles: vec![
            Profile::new("Streaming", vec![Page::new("Main", keys)]),
            Profile::new("Meetings", vec![Page::new("Main", Vec::new())]),
        ],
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
    resize(&window, 1280.0, 800.0);
    settle(&window, &engine);
    press(&window, "Deck");
    settle(&window, &engine);
    assert_eq!(window.get_page(), "deck");

    let mut all = Vec::new();
    for (width, height) in SIZES {
        // Straight to this size, then back from the phone views, as a person switches
        resize(&window, width, height);
        for fault in faults(&window, width, height)
            .into_iter()
            .chain(toolbar_faults(&window))
        {
            all.push(format!("{width} × {height}: {fault}"));
        }
        for sideways in [false, true] {
            window.set_deck_phone_view(true);
            window.set_deck_sideways(sideways);
            settle(&window, &engine);
            for fault in phone_faults(&window, height, sideways) {
                all.push(format!("{width} × {height}, phone view: {fault}"));
            }
        }
        window.set_deck_sideways(false);
        window.set_deck_phone_view(false);
        settle(&window, &engine);
        resize(&window, 960.0, 600.0);
        settle(&window, &engine);
        window.set_deck_phone_view(true);
        resize(&window, 1280.0, 900.0);
        settle(&window, &engine);
        window.set_deck_sideways(true);
        settle(&window, &engine);
        window.set_deck_sideways(false);
        window.set_deck_phone_view(false);
        resize(&window, width, height);
        for fault in faults(&window, width, height) {
            all.push(format!("{width} × {height}, after the phone view: {fault}"));
        }
    }
    let _ = std::fs::remove_dir_all(&folder);
    assert!(
        all.is_empty(),
        "the Deck page doesn't fit:\n{}",
        all.join("\n")
    );
}
