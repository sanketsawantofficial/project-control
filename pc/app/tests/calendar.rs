//! Your calendar in the window, used as a person would (final design, "Home in Evening
//! mode" and "Tablet: Meetings"): the link pasted in Settings › Other apps, Tomorrow on
//! Home with tomorrow's events, Read now, a bad link saying so, and the next call going to
//! the phones without the link.

//! One test: the window's platform can be set once per run.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use chrono::{Duration as Days, Local, TimeZone};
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

fn ics(events: &[(&str, chrono::DateTime<Local>, i64, &str)]) -> String {
    let mut text = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n");
    for (at, (title, start, minutes, location)) in events.iter().enumerate() {
        let utc = start.with_timezone(&chrono::Utc);
        let end = utc + Days::minutes(*minutes);
        text.push_str(&format!(
            "BEGIN:VEVENT\r\nUID:e{at}\r\nDTSTART:{}\r\nDTEND:{}\r\nSUMMARY:{title}\r\nLOCATION:{location}\r\nEND:VEVENT\r\n",
            utc.format("%Y%m%dT%H%M%SZ"),
            end.format("%Y%m%dT%H%M%SZ"),
        ));
    }
    text.push_str("END:VCALENDAR\r\n");
    text
}

#[test]
fn the_calendar_shows_tomorrow_and_the_next_call() {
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
    let folder = std::env::temp_dir().join(format!("deck-calendar-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("pc")).unwrap();
    let mut home = deck_core::modes::plain_home();
    home.insert(
        0,
        deck_core::modes::Widget {
            kind: "tomorrow".into(),
            size: "l".into(),
        },
    );
    let settings = Settings {
        profiles: vec![Profile::new(
            "Main",
            vec![Page::new(
                "Main",
                vec![
                    Key::new("Clip", Action::new("replay.save", &[])),
                    Key::new("Join", Action::new("calendar.join", &[])),
                ],
            )],
        )],
        welcomed: true,
        seen_tips: deck_app::tips::TIPS
            .iter()
            .map(|tip| tip.0.to_string())
            .collect(),
        home,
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

    // No calendar: Tomorrow waits, off Home, and fetches nothing
    assert!(
        !window
            .get_home_cells()
            .iter()
            .any(|cell| cell.kind == "tomorrow"),
        "without a calendar the card isn't on Home"
    );
    assert!(laptop.calls().iter().all(|(call, _)| call != "fetch"));

    // Tomorrow's dentist and a Teams call soon: the link pasted in Settings
    let now = Local::now();
    let tomorrow = (now.date_naive() + Days::days(1))
        .and_hms_opt(9, 30, 0)
        .unwrap();
    let tomorrow = Local.from_local_datetime(&tomorrow).earliest().unwrap();
    let soon = now + Days::minutes(40);
    laptop.set_web(Some(&ics(&[
        ("Dentist", tomorrow, 30, ""),
        (
            "Call with Sam",
            soon,
            30,
            "https://teams.microsoft.com/l/meetup-join/1",
        ),
    ])));
    window.set_page("settings".into());
    window.set_settings_category(7);
    settle(&window, &engine);
    window.invoke_set_calendar("webcal://calendar.example/private-abc/basic.ics".into());
    let mut read = false;
    for _ in 0..30 {
        settle(&window, &engine);
        if engine.snapshot().calendar_read > 0 {
            read = true;
            break;
        }
    }
    assert!(read, "the calendar was read once the link was set");
    assert_eq!(
        engine.snapshot().settings.calendar_link,
        "https://calendar.example/private-abc/basic.ics",
        "webcal reads as https"
    );
    assert!(laptop.calls().contains(&(
        "fetch".into(),
        "https://calendar.example/private-abc/basic.ics".into()
    )));
    settle(&window, &engine);
    assert!(!shown(&window, "Read now").is_empty());
    let words = window.get_settings().calendar_words.to_string();
    assert!(words.contains("2 events in the next 2 days"), "{words}");

    // Home: Tomorrow lists the dentist
    window.set_page("home".into());
    settle(&window, &engine);
    assert!(window
        .get_home_cells()
        .iter()
        .any(|cell| cell.kind == "tomorrow"));
    let rows: Vec<(String, String)> = window
        .get_home_widgets()
        .tomorrow
        .iter()
        .map(|row| (row.time.to_string(), row.title.to_string()))
        .collect();
    assert!(
        rows.contains(&("9:30 AM".to_string(), "Dentist".to_string())),
        "{rows:?}"
    );
    assert!(!shown(&window, "Dentist").is_empty());

    // The next call goes to the phones; the link never does
    let state = engine.snapshot();
    assert_eq!(
        deck_core::calendar::next_call(&state.calendar, chrono::Utc::now().timestamp())
            .map(|e| e.title.clone()),
        Some("Call with Sam".into())
    );

    // Join my next call opens that call's own link on this PC, and nothing else
    let join = "https://teams.microsoft.com/l/meetup-join/1";
    let key = state.settings.profiles[0].pages[0].keys[1].id.clone();
    engine.press(&key);
    let opened = || -> Vec<String> {
        let calls = laptop.calls().into_iter();
        calls
            .filter(|(call, _)| call == "open_website")
            .map(|(_, link)| link)
            .collect()
    };
    for _ in 0..30 {
        settle(&window, &engine);
        if !opened().is_empty() {
            break;
        }
    }
    assert_eq!(opened(), [join]);
    assert!(
        !engine.snapshot().state.to_string().contains("meetup-join"),
        "what the phones hear never has the link"
    );

    // A page that isn't a calendar: Settings says so, and the last read stays on Home
    laptop.set_web(Some("<html>Sign in</html>"));
    window.set_page("settings".into());
    settle(&window, &engine);
    press(&window, "Read now");
    for _ in 0..30 {
        settle(&window, &engine);
        if !engine.snapshot().calendar_problem.is_empty() {
            break;
        }
    }
    assert!(engine
        .snapshot()
        .calendar_problem
        .contains("didn't give a calendar"));
    assert!(
        !window.get_home_widgets().tomorrow.iter().next().is_none(),
        "kept what was read last"
    );

    // A bad link is refused with a reason, and the old one stays
    window.invoke_set_calendar("http://calendar.example/x.ics".into());
    settle(&window, &engine);
    assert_eq!(
        engine.snapshot().settings.calendar_link,
        "https://calendar.example/private-abc/basic.ics"
    );

    // Blank: no calendar, and Tomorrow leaves Home again
    window.invoke_set_calendar("".into());
    for _ in 0..30 {
        settle(&window, &engine);
        if engine.snapshot().calendar.is_empty() {
            break;
        }
    }
    assert!(engine.snapshot().calendar.is_empty());
    assert!(!window
        .get_home_cells()
        .iter()
        .any(|cell| cell.kind == "tomorrow"));

    let _ = std::fs::remove_dir_all(&folder);
}
