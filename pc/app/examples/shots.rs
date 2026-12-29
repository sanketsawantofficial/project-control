//! Pictures of the PC window in each of its states, drawn without a screen: the real
//! engine against a stand-in OBS and a stand-in phone, and Slint's software renderer.
//!
//!     cargo run -p deck-app --example shots -- <folder> [scale] [text size]
//!
//! A text size (135, 150) draws every screen with it: how each one takes bigger words.
//! The pictures are for checking each screen (docs/design/build-guide.md, 10); the
//! names and figures in them come from the stand-ins.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use deck_app::{ui, Engine, ObsChoice, Options, View};
use deck_core::deck::{Action, Key, Page, Profile, Settings};
use deck_core::laptop::FakeLaptop;
use deck_link::server::local_address;
use deck_link::{StandInPhone, Timing};
use deck_obs::FakeObs;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize, PlatformError};

/// A window with no screen, and a clock the pictures move on by hand, so toasts and
/// other timers end as they would on a real screen.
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

/// The deck in the pictures: a few streaming keys and a Clip key.
fn deck() -> Settings {
    let scene = |name: &str| Key::new(name, Action::new("scene", &[("name", name)]));
    let keys = vec![
        scene("Starting soon"),
        scene("Gameplay"),
        scene("BRB"),
        Key::new("Mic", Action::new("mute.toggle", &[("source", "Mic/Aux")])),
        Key::new("Clip", Action::new("replay.save", &[])),
        Key::new("Mark", Action::new("chapter.add", &[])),
    ];
    let mut settings = Settings {
        edit_all_tools: true,
        profiles: vec![
            Profile::new("Streaming", vec![Page::new("Main", keys)]),
            Profile::new(
                "Meetings",
                vec![Page::new(
                    "Calls",
                    vec![Key::new("Mute", Action::new("mic.all.toggle", &[]))],
                )],
            ),
        ],
        panic: vec![
            Action::new("mute", &[("source", "Mic/Aux")]),
            Action::new("scene", &[("name", "BRB"), ("transition", "cut")]),
            Action::new("hide", &[("source", "Webcam")]),
            Action::new("record.stop", &[]),
        ],
        welcomed: true,
        // The first-time tips are closed in every picture but their own
        seen_tips: deck_app::tips::TIPS
            .iter()
            .map(|tip| tip.0.to_string())
            .collect(),
        ..Settings::default()
    };
    settings.me_name = "Riya".into();
    settings
}

fn wait(engine: &Engine, what: &str, wanted: impl Fn(&View) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !wanted(&engine.snapshot()) {
        let now = engine.snapshot();
        assert!(
            Instant::now() < deadline,
            "waited too long for {what}: {:?} {:?}",
            now.check,
            now.state
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Where the mouse rests for Home's bar tip: on Gameplay in the Last stream card.
const BAR_TIP: (f32, f32) = (500.0, 446.0);

struct Camera {
    adapter: Rc<MinimalSoftwareWindow>,
    clock: Rc<Cell<Duration>>,
    window: ui::AppWindow,
    folder: PathBuf,
    scale: f32,
    /// Every picture in this text size, whatever its own.
    text: Option<u16>,
}

impl Camera {
    fn shoot(&self, name: &str, view: &View, width: u32, height: u32) {
        self.shoot_after(name, view, width, height, Duration::from_secs(10));
    }

    /// The same, `after` this long: a toast is still there after a second.
    fn shoot_after(&self, name: &str, view: &View, width: u32, height: u32, after: Duration) {
        let mut view = view.clone();
        if let Some(size) = self.text {
            Arc::make_mut(&mut view.settings).text_size = size;
        }
        let view = &view;
        let size = PhysicalSize::new(
            (width as f32 * self.scale) as u32,
            (height as f32 * self.scale) as u32,
        );
        self.adapter
            .window()
            .dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged {
                scale_factor: self.scale,
            });
        self.adapter.window().set_size(size);
        ui::draw_whole();
        ui::show(&self.window, view);
        ui::tick(&self.window, view);
        // A first frame makes the parts that just came in (a page, a dialog), whose fade
        // starts as they are made; a while on, the fades are done and a toast from earlier
        // has gone, as they would have
        let _ = self.window.window().take_snapshot();
        slint::platform::update_timers_and_animations();
        self.clock.set(self.clock.get() + after);
        slint::platform::update_timers_and_animations();
        let picture = self.window.window().take_snapshot().expect("a picture");
        save(&self.folder.join(format!("{name}.png")), &picture);
        println!("{name}.png");
    }
}

fn save(path: &Path, picture: &slint::SharedPixelBuffer<slint::Rgba8Pixel>) {
    let file = std::fs::File::create(path).expect("a file for the picture");
    let mut encoder = png::Encoder::new(
        std::io::BufWriter::new(file),
        picture.width(),
        picture.height(),
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("a picture header");
    writer
        .write_image_data(picture.as_bytes())
        .expect("the picture");
}

fn main() {
    let mut args = std::env::args().skip(1);
    // Always told where: a default folder once filled pc/app/shots with stale pictures
    let Some(folder) = args.next().map(PathBuf::from) else {
        eprintln!(
            "Say where the pictures go: cargo run -p deck-app --example shots -- <folder> [scale] [text size]"
        );
        std::process::exit(2);
    };
    let scale: f32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let text: Option<u16> = args.next().and_then(|s| s.parse().ok());
    std::fs::create_dir_all(&folder).expect("a folder for the pictures");
    // A day outside the festive season (plan 4.34), so the pictures don't change with the
    // calendar; the festive picture pins Christmas Eve for itself
    let summer = chrono::NaiveDate::from_ymd_opt(2026, 7, 15).expect("a day");
    deck_core::season::pin_today(Some(summer));

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime");
    let fake = runtime
        .block_on(FakeObs::start())
        .expect("the stand-in OBS");
    let data = std::env::temp_dir().join(format!("deck-shots-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(data.join("pc")).expect("a data folder");
    let mut settings = deck();
    // The person's own picture (plan 5.3): a soft two-colour square, made here
    let pixels: Vec<u8> = (0..96u32 * 96)
        .flat_map(|i| {
            let (x, y) = (i % 96, i / 96);
            [(120 + x) as u8, (80 + y) as u8, (230 - x / 2) as u8, 255]
        })
        .collect();
    settings.me_picture = deck_core::pictures::add_pixels(&data.join("pc"), 96, 96, pixels)
        .expect("a picture of the person");
    deck_core::store::save(
        &data.join("pc").join(deck_core::store::DECK_FILE),
        &settings,
    )
    .expect("the deck");
    // Favourites: three weeks of presses on the deck in use, so the Deck page asks
    let mut usage = deck_core::usage::Usage::default();
    let today = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64 / 86_400)
        .unwrap_or(0);
    let profile = settings.profile();
    let counted: Vec<&deck_core::deck::Key> = profile
        .pages
        .iter()
        .flat_map(|page| &page.keys)
        .filter(|key| deck_core::usage::counts(key))
        .collect();
    for (index, key) in counted.iter().rev().take(3).enumerate() {
        for _ in 0..(14 - index * 3) {
            usage.record(&profile.id, &key.id, today - 21);
        }
    }
    std::fs::write(
        data.join("pc").join(deck_core::usage::FILE),
        deck_core::usage::write(&usage),
    )
    .expect("the counts");
    let options = Options {
        folder: data.join("pc"),
        obs: ObsChoice::At {
            url: fake.url(),
            password: None,
        },
        port: Some(0),
        laptop: Arc::new(FakeLaptop::new()),
        pc_name: "Streaming PC".into(),
        // The stand-in phones don't read while the pictures are drawn, so they answer no ping
        timing: Timing {
            quiet: Duration::from_secs(3600),
            ..Timing::default()
        },
        retry: Duration::from_millis(200),
        stats_every: Duration::from_millis(500),
        announce: false,
    };
    let engine = runtime
        .block_on(Engine::start(options))
        .expect("the engine");
    wait(&engine, "OBS", |view| view.obs.connected);

    // A phone, paired with the QR code's ticket
    let link = engine.show_pairing();
    engine.hide_pairing();
    let ticket = link
        .split("&t=")
        .nth(1)
        .and_then(|rest| rest.split('&').next())
        .unwrap()
        .to_string();
    let view = engine.snapshot();
    let mut phone = runtime.block_on(async {
        let mut phone =
            StandInPhone::connect(local_address(view.link.port), &view.link.fingerprint, true)
                .await
                .expect("the stand-in phone");
        phone
            .pair_with_ticket(&ticket, "Riya's phone")
            .await
            .expect("paired");
        phone
    });
    wait(&engine, "the phone", |view| {
        view.phones.iter().any(|phone| phone.connected)
    });

    let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let clock = Rc::new(Cell::new(Duration::ZERO));
    slint::platform::set_platform(Box::new(Headless {
        window: adapter.clone(),
        clock: clock.clone(),
    }))
    .expect("the platform");
    let window = ui::window().expect("the window");
    ui::connect(&window, &engine);
    window.show().expect("shown");
    let camera = Camera {
        adapter,
        clock,
        window,
        folder,
        scale,
        text,
    };

    // Ready
    camera.shoot("home-ready", &engine.snapshot(), 1280, 800);
    camera.shoot("home-small", &engine.snapshot(), 960, 600);

    // Two things to check
    fake.set_muted("Mic/Aux", true);
    fake.set_replay_buffer(false);
    wait(&engine, "two problems", |view| {
        view.check.iter().filter(|check| !check.ok).count() == 2
    });
    camera.shoot("home-check", &engine.snapshot(), 1280, 800);
    camera.window.set_asking(true);
    camera.shoot("home-go-live", &engine.snapshot(), 1280, 800);
    camera.window.set_asking(false);
    // Closing the window asks first (module 69)
    camera.window.set_closing(true);
    camera.shoot("close-ask", &engine.snapshot(), 1280, 800);
    camera.window.set_closing(false);

    // Ctrl+K: the command palette, with nothing typed yet: Panic, then the last picks
    let picked = ["page:sounds".to_string(), "page:phones".to_string()];
    let rows: Vec<ui::PaletteItem> = deck_app::palette::find(&engine.snapshot(), "", &picked)
        .into_iter()
        .map(|item| ui::PaletteItem {
            label: item.label.into(),
            kind: item.kind.into(),
            id: item.id.into(),
        })
        .collect();
    camera
        .window
        .set_palette_items(std::rc::Rc::new(slint::VecModel::from(rows)).into());
    camera.window.set_palette_picked(-1);
    camera.window.set_palette_open(true);
    camera.shoot("palette", &engine.snapshot(), 1280, 800);
    // Settings are found too, by the words people use (plan 4.46)
    camera.window.invoke_palette_find("start with".into());
    camera.shoot("palette-settings", &engine.snapshot(), 1280, 800);
    camera.window.set_palette_open(false);

    // Off air, after three weeks with the deck: the favourites suggestion (never while live)
    camera.window.set_page("deck".into());
    camera.shoot("deck-favourites", &engine.snapshot(), 1280, 800);
    camera.window.set_page("home".into());

    // A newer version is out (plan 10.2): Home's card, never while live
    let mut newer = engine.snapshot();
    newer.update = Some("1.0.0-beta.2".into());
    camera.shoot("home-update", &newer, 1280, 800);

    // Something went wrong last time (plan 10.3): the report to copy, never while live
    let mut crashed = engine.snapshot();
    crashed.crash = Some("What: example".into());
    camera.shoot("home-crash", &crashed, 1280, 800);

    // Home in Evening mode (final design): its own widgets, the song and the week
    let mut evening = engine.snapshot();
    evening.mode = Some("evening".into());
    evening.song = Some(("Midnight City".into(), "M83".into()));
    {
        let mut settings = (*evening.settings).clone();
        for (name, at) in [
            ("elgato", "192.168.1.30"),
            ("hue", "192.168.1.20"),
            ("hue.token", "paired"),
        ] {
            settings.connections.insert(name.into(), at.into());
        }
        settings.calendar_link = "https://calendar.example/private/basic.ics".into();
        evening.settings = std::sync::Arc::new(settings);
    }
    // Tomorrow's calendar, at fixed times on tomorrow's date
    let tomorrow = chrono::Local::now().date_naive() + chrono::Days::new(1);
    let at = |h: u32, m: u32| {
        chrono::TimeZone::from_local_datetime(
            &chrono::Local,
            &tomorrow.and_hms_opt(h, m, 0).unwrap_or_default(),
        )
        .earliest()
        .map_or(0, |at| at.timestamp())
    };
    let event = |title: &str, start: i64, call: bool| deck_core::calendar::Event {
        title: title.into(),
        start,
        end: start + 1800,
        all_day: false,
        call,
        join: None,
    };
    evening.calendar = vec![
        event("Team standup", at(9, 30), true),
        event("Dentist", at(13, 0), false),
        event("Call with Sam", at(16, 0), true),
    ];
    evening.calendar_read = chrono::Utc::now().timestamp();
    let light = |app: &str, name: &str, on: bool, level: u8| deck_core::runner::Light {
        app: app.into(),
        room: if app == "hue" {
            name.into()
        } else {
            String::new()
        },
        name: name.into(),
        on,
        level,
        warmth: None,
        problem: String::new(),
    };
    evening.lights = vec![
        light("elgato", "Elgato light", false, 50),
        light("hue", "Desk", true, 39),
        light("hue", "Living room", true, 80),
    ];
    camera.shoot("home-evening", &evening, 1280, 900);

    // Live, with OBS's figures
    fake.set_muted("Mic/Aux", false);
    fake.set_replay_buffer(true);
    fake.set_scene("Gameplay");
    fake.set_output("stream", true);
    wait(&engine, "live figures", |view| view.stream.is_some());
    // 1 h 24 min in: a stream that has just begun says 0:00, which reads as broken in a picture
    let mut on_air = engine.snapshot();
    for since in ["liveSince", "liveAnySince"] {
        if let Some(began) = on_air.state[since].as_i64() {
            on_air.state[since] = (began - 84 * 60 - 7).into();
        }
    }
    camera.shoot("home-live", &on_air, 1280, 800);
    // End stream asks first (plan 4.47)
    camera.window.invoke_end_live();
    camera.shoot("home-end-live", &on_air, 1280, 800);
    camera.window.set_sure_for("".into());
    // A wide screen (final design): from 2200 pixels, three columns
    camera.shoot("home-wide", &on_air, 2400, 1000);
    // Arrange Home (final design): each widget's bar, the gallery, Reset and Done
    camera.window.set_home_arranging(true);
    camera.shoot("home-arrange", &engine.snapshot(), 1280, 1700);
    camera.window.set_home_arranging(false);
    // Stats while live (final design): OBS's figures and the bitrate so far
    camera.window.set_page("stats".into());
    wait(&engine, "the chart", |view| {
        view.speeds.len() >= 4 && view.obs_stats.is_some()
    });
    camera.shoot("stats-live", &engine.snapshot(), 1280, 800);
    // Stats' other tabs (final design, "Stats: editing"): the whole PC, as Windows says
    let wall = chrono::Utc::now().timestamp();
    let mut editing = engine.snapshot();
    editing.pc_load = Some(deck_system::load::Load {
        cpu: Some(46.0),
        gpu: Some(78.0),
        memory_used_mb: 14.1 * 1024.0,
        memory_total_mb: 16.0 * 1024.0,
        free_mb: Some(38.0 * 1024.0),
    });
    editing.loads = (0..300)
        .map(|n| {
            let wave = |every: i64, low: f64| low + ((n % every) as f64 * 1.5);
            (
                wall - 600 + n * 2,
                Some(wave(40, 22.0)),
                Some(wave(25, 48.0)),
            )
        })
        .collect();
    editing.open_apps = vec!["resolve.exe".into()];
    editing.front_app = "resolve.exe".into();
    camera.window.invoke_stats_tab_picked(1);
    // Twice: opening a chart works its line out again for its width, from the real figures
    camera.shoot("stats-editing", &editing, 1280, 800);
    camera.shoot("stats-editing", &editing, 1280, 800);
    let mut meetings = editing.clone();
    meetings.open_apps = vec!["ms-teams.exe".into()];
    meetings.front_app = "ms-teams.exe".into();
    meetings.windows_mic_muted = Some(false);
    camera.window.invoke_stats_tab_picked(2);
    camera.shoot("stats-meetings", &meetings, 1280, 800);
    camera.window.invoke_stats_tab_picked(0);
    camera.window.set_page("home".into());

    // After the stream, while live: a mark and a clip
    let id = |label: &str| {
        let view = engine.snapshot();
        let keys = &view.settings.profiles[0].pages[0].keys;
        keys.iter().find(|k| k.label == label).unwrap().id.clone()
    };
    engine.press(&id("Mark"));
    wait(&engine, "the mark", |view| {
        view.recaps.first().is_some_and(|r| !r.marks.is_empty())
    });
    engine.press(&id("Clip"));
    wait(&engine, "the clip", |view| {
        view.recaps.first().is_some_and(|r| !r.clips.is_empty())
    });
    let started = engine.snapshot().recaps[0].started;
    engine.rename_mark(started, 0, "First match").unwrap();
    wait(&engine, "the name", |view| {
        view.recaps[0].marks[0].name == "First match"
    });
    camera.window.set_page("after".into());
    camera.shoot("after", &engine.snapshot(), 1280, 800);
    // Streaming's own pages (plan 6.108): the Show plan and Chat, set up, then put back
    {
        let before = (*engine.snapshot().settings).clone();
        let mut settings = before.clone();
        let scenes = engine.snapshot().names.scenes.clone();
        settings.plan = deck_core::plan::from_template("Gaming night", &scenes).unwrap();
        settings.chat_twitch = "riya_plays".into();
        settings.chat_youtube = "@riyaplays".into();
        settings.chat_overlay = "live".into();
        engine.save_settings(settings).unwrap();
        camera.window.set_page("plan".into());
        camera.shoot("streaming-plan", &engine.snapshot(), 1280, 800);
        camera.window.set_page("chat".into());
        camera.shoot("streaming-chat", &engine.snapshot(), 1280, 800);
        // Giveaway (plan 7.8): open, with people in and a winner drawn
        {
            let now = chrono::Local::now().timestamp();
            let mut giveaway = deck_core::giveaway::Giveaway::start("!join", 5, &[], now - 95);
            for (name, platform) in [
                ("nova_k", "twitch"),
                ("pixelmira", "youtube"),
                ("Dhruv", "twitch"),
                ("lofi_lena", "kick"),
                ("arjun.gg", "twitch"),
                ("sam_on_air", "youtube"),
            ] {
                let line = deck_core::chat::Line {
                    name: name.into(),
                    text: "!join".into(),
                    color: String::new(),
                    platform: platform.into(),
                    paid: false,
                };
                giveaway.hear(&line, &[], now - 80);
            }
            giveaway.draw_with(&[], 2, now - 12);
            let mut view = engine.snapshot();
            view.giveaways = vec![giveaway];
            view.chat_heard = Some(std::time::Instant::now());
            camera.window.set_page("giveaway".into());
            camera.shoot("streaming-giveaway", &view, 1280, 800);
            // Last one left: two spins knocked names out; the Wheel section below
            let mut last = view.giveaways[0].clone();
            last.winners.clear();
            last.spin_with(&[], "last", 3, 5, now - 30);
            last.spin_with(&[], "last", 7, 5, now - 20);
            view.giveaways = vec![last];
            let mut settings = (*view.settings).clone();
            settings.giveaway_mode = "last".into();
            view.settings = std::sync::Arc::new(settings);
            camera.shoot("streaming-giveaway-wheel", &view, 1280, 1500);
        }
        engine.save_settings(before).unwrap();
        camera.window.set_page("home".into());
    }
    // A show with both streams (plan 6.107): each its own chapters, and its own bar on Home
    {
        let mut view = engine.snapshot();
        let start = started - 7_200;
        let mut both = deck_core::recap::Recap::new(start);
        both.main_live(start);
        both.scene(start, "Starting soon");
        both.scene(start + 300, "Gameplay");
        both.vertical_scene(start + 120, start + 120, "V: Talk");
        both.vertical_scene(start + 1_500, start + 120, "V: Game");
        both.mark(start + 2_400, "Mark key");
        both.rename(0, "Clutch round");
        both.scene(start + 3_600, "Just Chatting");
        both.vertical_scene(start + 3_620, start + 120, "V: Talk");
        both.vertical_stopped(start + 5_000);
        both.main_stopped(start + 5_400);
        both.ended = Some(start + 5_400);
        view.recaps = vec![both];
        view.stream = None;
        // Off air by then
        for (key, off) in [
            ("live", serde_json::json!(false)),
            ("liveAny", serde_json::json!(false)),
            ("stream", serde_json::json!("off")),
            ("liveSince", serde_json::Value::Null),
            ("liveAnySince", serde_json::Value::Null),
        ] {
            view.state[key] = off;
        }
        camera.shoot("after-both", &view, 1280, 800);
        camera.window.set_page("home".into());
        camera.shoot("home-both", &view, 1280, 800);
        // Just Chatting left out of the chapters by its name under the bar, and the
        // mouse resting on Gameplay: its tip names it (owner, 18 Dec)
        view.recaps[0].leave_out(false, 2, true);
        let point = |x: f32, y: f32| {
            camera
                .adapter
                .window()
                .dispatch_event(slint::platform::WindowEvent::PointerMoved {
                    position: slint::LogicalPosition::new(x, y),
                });
        };
        camera.shoot("home-bar-tip", &view, 1280, 800);
        point(BAR_TIP.0, BAR_TIP.1);
        camera.shoot("home-bar-tip", &view, 1280, 800);
        point(0.0, 0.0);
        camera.window.set_page("after".into());
        camera.shoot("after-bar", &view, 1280, 800);
        camera.window.set_page("home".into());
    }
    camera.window.set_page("home".into());

    // Routines: two of them, one run, one open in the editor
    {
        use deck_core::deck::Action;
        use deck_core::routines::{Routine, When};
        let mut settings = (*engine.snapshot().settings).clone();
        settings.routines = vec![
            Routine {
                id: "show".into(),
                name: "Start the show".into(),
                on: true,
                when: When::GoLive,
                steps: vec![
                    Action::new("scene", &[("name", "Starting soon")]),
                    Action::new("wait", &[("seconds", "30")]),
                    Action::new("scene", &[("name", "Gameplay")]),
                ],
                waits_while_live: false,
            },
            Routine {
                id: "calls".into(),
                name: "Call ready".into(),
                on: true,
                when: When::AppOpens("zoom.exe".into()),
                steps: vec![Action::new("replay.save", &[])],
                waits_while_live: true,
            },
            // A ready-made one, by its own long name
            deck_app::routine_editor::starter(6, &["BRB".to_string()]).unwrap(),
        ];
        engine.save_settings(settings).unwrap();
        engine.run_routine("calls", deck_app::engine::routines_words::TRIED);
        wait(&engine, "the run", |view| !view.runs.is_empty());
        camera.window.set_page("routines".into());
        ui::draw_whole();
        ui::show(&camera.window, &engine.snapshot()); // the window knows the routines
        camera.window.invoke_routine_edit("show".into());
        slint::platform::update_timers_and_animations(); // the editor opens a moment later
        wait(&engine, "OBS's names", |view| !view.names.scenes.is_empty());
        camera.shoot("routines", &engine.snapshot(), 1280, 1000);
        camera.window.invoke_routine_done();
        // A step that didn't work: the end of the line says why
        let mut view = View::clone(&engine.snapshot());
        view.toast = Some(deck_app::view::Toast {
            serial: 9000,
            text: "When my break scene goes on air, mute every mic: Step 1 of 1: No microphone on this PC".into(),
            ok: false,
        });
        camera.shoot_after("routines-problem", &view, 1280, 800, Duration::from_secs(1));
        camera.window.set_page("home".into());
    }

    // The Deck: the keys as the phones show them, then the editor
    camera.window.set_page("deck".into());
    camera.shoot("deck", &engine.snapshot(), 1280, 800);
    // The sizes the build guide asks for (section 10): a small laptop and a big screen
    camera.shoot("deck-small", &engine.snapshot(), 960, 600);
    // The owner's laptop size (plan 6.98)
    camera.shoot("deck-1366", &engine.snapshot(), 1366, 768);
    // The phone on its side (plan 6.15): whole words, the state mark clear of them
    camera.window.set_deck_phone_view(true);
    camera.shoot("deck-upright", &engine.snapshot(), 1280, 900);
    camera.window.set_deck_sideways(true);
    camera.shoot("deck-sideways", &engine.snapshot(), 1280, 900);
    camera.window.set_deck_sideways(false);
    camera.window.set_deck_phone_view(false);
    camera.shoot("deck-large", &engine.snapshot(), 1920, 1080);
    // The sidebar folded to its icons (plan 6.3)
    let mut folded = engine.snapshot();
    std::sync::Arc::make_mut(&mut folded.settings).sidebar_folded = true;
    camera.shoot("deck-folded", &folded, 1280, 800);
    // After Panic the way back is right above the keys (plan 4.46)
    let was = engine.snapshot().state["scene"].clone();
    engine.panic();
    wait(&engine, "Panic", |view| view.state["canUndo"] == true);
    camera.shoot("deck-undo-panic", &engine.snapshot(), 1280, 800);
    engine.undo();
    wait(&engine, "Undo", |view| {
        view.state["canUndo"] != true && view.state["scene"] == was
    });
    // Panic's side panel, opened from the Deck page (plan 6.7)
    camera.window.set_panel("panic".into());
    camera.shoot("deck-panic-panel", &engine.snapshot(), 1280, 800);
    camera.window.set_panel("".into());
    // Help for the page in front (plan 6.66): the ? beside its name, or F1
    camera.window.invoke_open_help();
    camera.shoot("help", &engine.snapshot(), 1280, 800);
    camera.window.set_help_open(false);
    camera.window.invoke_edit_deck();
    wait(&engine, "OBS's names", |view| !view.names.scenes.is_empty());
    // Drag and drop (plan 7.1): the first key on its way to the fourth place
    // Edit deck in its own shape first: keys glide to their places only during a drag
    camera.shoot("deck-drag", &engine.snapshot(), 1280, 800);
    camera.window.set_shot_drag_from(0);
    camera.window.set_shot_drag_to(3);
    camera.shoot("deck-drag", &engine.snapshot(), 1280, 800);
    camera.window.set_shot_drag_from(-1);
    camera.window.set_shot_drag_to(-1);
    // Comes up by itself, from the deck tab's ⋯ (plan 6.64)
    camera.window.set_shot_auto(true);
    camera.shoot("deck-auto", &engine.snapshot(), 1280, 800);
    camera.window.set_shot_auto(false);
    // "+ Add" on the phone's bar: this deck's keys, linked (plan 6.61)
    camera.window.set_shot_bar_adding(true);
    camera.shoot("deck-bar-add", &engine.snapshot(), 1280, 800);
    camera.window.set_shot_bar_adding(false);
    // Several keys at once: three picked, the bar under the keys (plan 6.59)
    camera.window.set_shot_selecting(true);
    camera.window.invoke_key_pick(0, false);
    camera.window.invoke_key_pick(2, true);
    camera.shoot("deck-select", &engine.snapshot(), 1280, 800);
    camera.window.invoke_keys_pick_none();
    camera.window.set_shot_selecting(false);
    // New deck: the templates, then the ready decks for your apps (plan 9.3)
    camera.window.set_shot_new_deck(true);
    camera.shoot("deck-new", &engine.snapshot(), 1280, 3000);
    camera.window.set_shot_new_deck(false);
    // Edit for › Watch and Mini deck (final design): each device's picture
    camera.window.set_deck_edit_device(3);
    camera.shoot("deck-edit-watch", &engine.snapshot(), 1280, 1100);
    camera.window.set_deck_edit_device(2);
    camera.shoot("deck-edit-mini", &engine.snapshot(), 1280, 1100);
    camera.window.set_deck_edit_device(0);
    camera.window.invoke_key_clicked(1);
    camera.shoot("deck-edit", &engine.snapshot(), 1280, 800);
    // The same for someone new: More tools brings the rest (plan 4.46)
    camera.window.invoke_set_all_tools(false);
    camera.shoot("deck-edit-simple", &engine.snapshot(), 1280, 800);
    camera.window.invoke_set_all_tools(true);
    camera.window.invoke_change_action();
    camera.shoot("deck-library", &engine.snapshot(), 1280, 800);
    camera.window.invoke_library_close();
    // Steps: a second step added from the library
    camera.window.invoke_key_step_add();
    camera.window.invoke_library_pick("wait".into());
    camera.shoot("deck-steps", &engine.snapshot(), 1280, 1200);
    // A folder, opened to edit its own keys
    camera.window.invoke_key_clicked(2);
    camera.window.invoke_key_folder_make();
    camera.window.invoke_key_folder_open();
    camera.window.invoke_add_key();
    camera.window.invoke_library_pick("record.toggle".into());
    camera.shoot("deck-folder", &engine.snapshot(), 1280, 800);
    camera.window.invoke_key_folder_close();
    // Find a key
    camera.window.invoke_find_key("rec".into());
    camera.shoot("deck-find", &engine.snapshot(), 1280, 800);
    camera.window.invoke_find_key("".into());
    // Sounds and Chat among the pages: a second page, then Sounds moved before it
    camera.window.invoke_add_page();
    let sounds = slint::Model::iter(&camera.window.get_deck().tabs)
        .position(|tab| tab.kind == "sounds")
        .expect("a Sounds tab") as i32;
    camera.window.invoke_move_tab(sounds, -1);
    camera.window.invoke_tab_picked(sounds - 1);
    camera.shoot("deck-tabs", &engine.snapshot(), 1280, 800);
    camera.window.invoke_cancel_edit();
    camera.window.invoke_find_key("".into());
    camera.window.set_page("home".into());

    // Phones: the list, the QR code, and a phone asking by matching numbers
    camera.window.set_page("phones".into());
    camera.shoot("phones", &engine.snapshot(), 1280, 800);
    engine.show_pairing();
    // A PC on a home Wi-Fi, as a person's would be (the address is made up)
    let mut pairing = engine.snapshot();
    pairing.link.addresses = vec!["192.168.1.20".into()];
    camera.shoot("phones-pair", &pairing, 1280, 800);
    // Windows hiding this PC on a public Wi-Fi, and the four causes open (plan 6.47)
    let mut public = pairing.clone();
    public.link.public_network = true;
    camera.window.set_pair_help_open(true);
    camera.shoot("phones-pair-public", &public, 1280, 900);
    camera.window.set_pair_help_open(false);
    // The deck in a web browser: its own code and address (plan 9.19)
    camera.window.set_pair_browser_open(true);
    let mut browser = pairing.clone();
    browser.browser_pairing = Some(format!(
        "https://192.168.1.20:{}/#t=shot&f={}&n=Riya%27s%20PC",
        browser.link.port, browser.link.fingerprint
    ));
    camera.shoot("phones-pair-browser", &browser, 1280, 900);
    camera.window.set_pair_browser_open(false);
    let view = engine.snapshot();
    let (address, fingerprint) = (local_address(view.link.port), view.link.fingerprint.clone());
    let asking = runtime.spawn(async move {
        let mut tablet = StandInPhone::connect(address, &fingerprint, true)
            .await
            .expect("the stand-in tablet");
        let code = tablet.pair_with_numbers("Old tablet").await.expect("asked");
        (tablet, code)
    });
    wait(&engine, "the question", |view| view.asking.is_some());
    camera.shoot("phones-question", &engine.snapshot(), 1280, 800);
    engine.answer_pairing(true);
    let (mut tablet, _) = runtime.block_on(asking).expect("the tablet");
    runtime.block_on(async { drop(tablet.next().await) });
    wait(&engine, "the tablet in the list", |view| {
        view.phones.len() == 2
    });
    engine.hide_pairing();
    // Each phone says how it is, as the real app does on sign-in
    runtime.block_on(async {
        phone
            .send(&serde_json::json!({"type": "health", "battery": 18, "charging": false,
                "network": "wifi", "android": "14", "app": "0.57.0", "effects": "Auto", "light": true}))
            .await;
        tablet
            .send(&serde_json::json!({"type": "health", "battery": 76, "charging": true,
                "network": "wifi", "android": "9", "app": "0.57.0", "effects": "Light", "light": false}))
            .await;
    });
    wait(&engine, "the phones' news", |view| {
        view.phones.iter().all(|phone| phone.health.is_some())
    });
    camera.shoot("phones-two", &engine.snapshot(), 1280, 800);
    camera.window.set_page("home".into());

    // Sounds: the board with two of the person's own sounds
    for name in ["Air horn.mp3", "Drum roll.wav"] {
        let file = data.join(name);
        std::fs::write(&file, format!("RIFF    WAVEfmt data{name}")).expect("a sound file");
        engine.add_sound(&file, "").expect("added");
    }
    camera.window.set_page("sounds".into());
    camera.shoot("sounds", &engine.snapshot(), 1280, 800);
    // The first time Sounds opens: its tip at the bottom right (plan 6.73)
    let mut fresh = engine.snapshot();
    std::sync::Arc::make_mut(&mut fresh.settings)
        .seen_tips
        .clear();
    // Off air: no tip ever shows while live
    fresh.state["live"] = serde_json::json!(false);
    fresh.state["liveAny"] = serde_json::json!(false);
    camera.shoot("first-tip", &fresh, 1280, 800);
    // The same sounds as pads (plan 6.16)
    engine.set_sounds_pads(true);
    camera.shoot("sounds-pads", &engine.snapshot(), 1280, 800);
    engine.set_sounds_pads(false);
    // The Deck page with its panels, now there are sounds to play from them
    camera.window.set_page("deck".into());
    if let Some(page) =
        slint::Model::iter(&camera.window.get_deck().tabs).position(|tab| tab.kind == "page")
    {
        camera.window.invoke_tab_picked(page as i32);
    }
    camera.window.set_page("home".into());

    // About
    camera.window.set_page("about".into());
    camera.shoot("about", &engine.snapshot(), 1280, 800);
    camera.window.set_page("home".into());

    // The other three looks of the final design
    for (look, accent, name) in [
        ("daylight", "orange", "look-daylight"),
        ("studio", "ember", "look-studio"),
        ("mono", "white", "look-mono"),
    ] {
        engine.change_settings(|s| {
            s.look = look.into();
            s.accent = accent.into();
        });
        wait(&engine, "the look", |view| view.settings.look == look);
        camera.window.set_page("home".into());
        camera.shoot(name, &engine.snapshot(), 1280, 800);
        camera.window.set_page("deck".into());
        camera.shoot(&format!("{name}-deck"), &engine.snapshot(), 1280, 800);
    }
    // The key styles (Settings › Look › Keys), in the default look
    engine.change_settings(|s| s.look = deck_core::looks::DEFAULT_LOOK.into());
    for style in ["solid", "outline"] {
        engine.change_settings(|s| s.key_style = style.into());
        wait(&engine, "the key style", |view| {
            view.settings.key_style == style
        });
        camera.window.set_page("deck".into());
        camera.window.invoke_tab_picked(0);
        camera.shoot(&format!("deck-{style}"), &engine.snapshot(), 1280, 800);
    }
    engine.change_settings(|s| s.key_style = "soft".into());
    wait(&engine, "soft keys again", |view| {
        view.settings.key_style == "soft"
    });

    // Back to the default look for the rest
    engine.change_settings(|s| {
        s.look = deck_core::looks::DEFAULT_LOOK.into();
        s.accent = "orange".into();
    });
    wait(&engine, "the default look again", |view| {
        view.settings.look == deck_core::looks::DEFAULT_LOOK
    });
    camera.window.set_page("home".into());

    // Festive touches (plan 4.34): the lights, the hat and the season's line on Christmas Eve
    deck_core::season::pin_today(chrono::NaiveDate::from_ymd_opt(2026, 12, 24));
    camera.shoot("home-festive", &engine.snapshot(), 1280, 800);
    deck_core::season::pin_today(Some(summer));

    // Settings: the top, then every section in a tall window, with the mic's level live
    fake.world().levels.insert("Mic/Aux".into(), 0.2);
    {
        let _inside = runtime.enter();
        fake.start_meters(Duration::from_millis(50));
    }
    camera.window.set_page("settings".into());
    slint::platform::update_timers_and_animations(); // runs the window's "changed page"
    wait(&engine, "the mic's level", |view| view.mic_level.is_some());
    camera.shoot("settings", &engine.snapshot(), 1280, 800);
    camera.shoot("settings-small", &engine.snapshot(), 960, 600);
    // Settings' grouped list (final design): Streaming, and Look and feel, each its own page
    camera.window.set_settings_category(5);
    camera.shoot("settings-all", &engine.snapshot(), 1280, 2600);
    // Modes (final design): the four starting modes, with Meetings open to edit
    camera.window.set_settings_category(4);
    camera.window.set_mode_editing("meetings".into());
    camera.shoot("settings-modes", &engine.snapshot(), 1280, 1500);
    camera.window.set_mode_editing("".into());
    // Tips and reminders (final design): everything that repeats, a switch each, Quiet mode
    camera.window.set_settings_category(2);
    camera.shoot("settings-tips", &engine.snapshot(), 1280, 1100);
    // Share and add decks (final design): the picture of the deck for posting
    camera.window.invoke_make_deck_picture();
    camera.shoot("deck-picture", &engine.snapshot(), 1280, 800);
    camera.window.set_picture_open(false);
    camera.window.set_settings_category(1);
    camera.shoot("settings-more", &engine.snapshot(), 1280, 2200);
    // Settings › Look: square look tiles (owner, 12 Dec)
    camera.window.set_settings_category(1);
    camera.shoot("settings-look", &engine.snapshot(), 1280, 1100);
    // Privacy, with the test report on and a stand-in run in it (plan 8.14)
    let mut timed = engine.snapshot();
    std::sync::Arc::make_mut(&mut timed.settings).test_report = true;
    let mut report = deck_core::report::TestReport::default();
    for ms in [84, 92, 101, 88, 97, 143, 90, 86, 95, 99] {
        report.tap(ms);
    }
    report.panic(160);
    report.usage(0.8, 58);
    timed.report = std::sync::Arc::new(report);
    camera.window.set_settings_category(17);
    camera.shoot("settings-report", &timed, 1280, 1750);
    camera.window.set_settings_category(1);
    // Your own colour (plan 4.31): the strip, the fine slider, the code and a preview
    let mut own = engine.snapshot();
    std::sync::Arc::make_mut(&mut own.settings).accent = "custom".into();
    std::sync::Arc::make_mut(&mut own.settings).accent_hue = 215;
    camera.window.set_page("settings".into());
    camera.shoot("settings-own-colour", &own, 1280, 1300);
    camera.window.set_show_own_colour(true);
    camera.shoot("settings-own-colour", &own, 1280, 1300);
    camera.window.set_show_own_colour(false);
    // The biggest text size: nothing clips (plan 4.17)
    let mut big = engine.snapshot();
    std::sync::Arc::make_mut(&mut big.settings).text_size = 150;
    camera.shoot("settings-big-text", &big, 1280, 1100);
    camera.window.set_page("home".into());
    camera.shoot("home-big-text", &big, 1280, 800);
    camera.window.set_page("settings".into());
    camera.window.set_settings_category(3);
    // Modules switched off put their settings away; larger text (plan 6.9)
    let mut trimmed = engine.snapshot();
    {
        let settings = std::sync::Arc::make_mut(&mut trimmed.settings);
        settings.hidden_modules = ["chat", "plan"].map(String::from).to_vec();
        // Modules (plan 6.35): Gaming and Editing off, Streaming on with two finer switches off
        settings.modules_off = ["gaming", "editing"].map(String::from).to_vec();
        settings.text_size = 110;
    }
    camera.shoot("settings-modules-off", &trimmed, 1280, 2000);
    // Streaming switched off (plan 6.35): its keys stay and say "Module off"
    let mut no_streaming = engine.snapshot();
    std::sync::Arc::make_mut(&mut no_streaming.settings).modules_off = vec!["streaming".into()];
    camera.window.set_page("deck".into());
    camera.shoot("deck-module-off", &no_streaming, 1280, 800);
    camera.window.set_page("settings".into());
    camera.window.set_settings_category(0);
    camera.window.set_page("home".into());
    slint::platform::update_timers_and_animations();
    fake.stop_meters();

    // OBS closed
    drop(fake);
    wait(&engine, "OBS closed", |view| !view.obs.connected);
    camera.shoot("home-no-obs", &engine.snapshot(), 1280, 800);

    // Starting over brings the first run back
    engine.start_over().expect("started over");
    camera.shoot("first-run", &engine.snapshot(), 1280, 800);
    // What it's for: Gaming and Streaming; Streaming brings OBS's part in
    engine.change_settings(|s| {
        deck_core::deck::toggle_use(s, "gaming");
        deck_core::deck::toggle_use(s, "streaming");
    });
    wait(&engine, "the uses", |view| view.settings.uses.len() == 2);
    camera.window.set_first_run_step(1);
    camera.shoot("first-run-uses", &engine.snapshot(), 1280, 800);
    // Your apps: the ones found in the Start menu, with a switch for their use
    camera.window.set_first_run_step(2);
    let mut with_apps = engine.snapshot();
    with_apps.apps = [
        "OBS Studio",
        "Discord",
        "Spotify",
        "Zoom Workplace",
        "Notepad",
    ]
    .iter()
    .map(|name| deck_core::laptop::InstalledApp {
        name: name.to_string(),
        path: format!("{name}.lnk"),
    })
    .collect();
    camera.shoot("first-run-apps", &with_apps, 1280, 800);
    // Your look
    camera.window.set_first_run_step(4);
    camera.shoot("first-run-look", &engine.snapshot(), 1280, 800);
    // The starting decks, the ones for Gaming and Streaming first
    camera.window.set_first_run_step(5);
    camera.shoot("first-run-decks", &engine.snapshot(), 1280, 800);

    runtime.block_on(async move { drop(phone.next().await) });
    engine.stop();
    let _ = std::fs::remove_dir_all(&data);
}
