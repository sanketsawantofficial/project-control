//! How much the PC app costs while live (plan 6.39): the real engine against the stand-in
//! OBS while streaming, with a paired stand-in phone and the window drawn as on a screen
//! (Slint's software renderer, only what changed). Prints how often the window is drawn
//! again, the time that takes, and the process's CPU and memory.
//!
//!     cargo run --release -p deck-app --example perf -- [seconds]
//!
//! A Linux figure on this computer, to compare changes with each other: the promise
//! (under 2% CPU on the owner's laptop) is measured there (spikes/RESULTS.md).

use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use deck_app::{ui, Engine, ObsChoice, Options};
use deck_core::deck::{Action, Key, Page, Profile, Settings};
use deck_core::laptop::FakeLaptop;
use deck_link::server::local_address;
use deck_link::{StandInPhone, Timing};
use deck_obs::FakeObs;
use slint::platform::software_renderer::{
    MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType,
};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize, PlatformError};

struct Headless {
    window: Rc<MinimalSoftwareWindow>,
    start: Instant,
}

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.window.clone())
    }

    fn duration_since_start(&self) -> Duration {
        self.start.elapsed()
    }
}

/// This process's CPU time so far (user and system), from /proc.
fn cpu_time() -> Duration {
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let after = stat.rsplit_once(')').map_or("", |(_, rest)| rest);
    let fields: Vec<&str> = after.split_whitespace().collect();
    let ticks = |i: usize| {
        fields
            .get(i)
            .and_then(|f| f.parse::<u64>().ok())
            .unwrap_or(0)
    };
    // utime and stime are fields 14 and 15; after the name they are the 12th and 13th
    Duration::from_millis((ticks(11) + ticks(12)) * 10)
}

/// Resident memory in MB.
fn memory_mb() -> f64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    status
        .lines()
        .find(|line| line.starts_with("VmRSS:"))
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|kb| kb.parse::<f64>().ok())
        .map_or(0.0, |kb| kb / 1024.0)
}

fn main() {
    let seconds: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(30);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime");
    let fake = runtime
        .block_on(FakeObs::start())
        .expect("the stand-in OBS");
    let data = std::env::temp_dir().join(format!("deck-perf-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(data.join("pc")).expect("a data folder");
    let scene = |name: &str| Key::new(name, Action::new("scene", &[("name", name)]));
    let settings = Settings {
        profiles: vec![Profile::new(
            "Streaming",
            vec![Page::new(
                "Main",
                vec![
                    scene("Starting soon"),
                    scene("Gameplay"),
                    scene("BRB"),
                    Key::new("Mic", Action::new("mute.toggle", &[("source", "Mic/Aux")])),
                    Key::new("Clip", Action::new("replay.save", &[])),
                ],
            )],
        )],
        welcomed: true,
        ..Settings::default()
    };
    deck_core::store::save(
        &data.join("pc").join(deck_core::store::DECK_FILE),
        &settings,
    )
    .expect("the deck");
    let options = Options {
        folder: data.join("pc"),
        obs: ObsChoice::At {
            url: fake.url(),
            password: None,
        },
        port: Some(0),
        laptop: Arc::new(FakeLaptop::new()),
        pc_name: "Streaming PC".into(),
        timing: Timing::default(),
        retry: Duration::from_millis(200),
        // As the app: OBS's stream figures every 2 seconds
        stats_every: Duration::from_secs(2),
        announce: false,
    };
    let engine = runtime
        .block_on(Engine::start(options))
        .expect("the engine");
    let deadline = Instant::now() + Duration::from_secs(10);
    while !engine.snapshot().obs.connected {
        assert!(Instant::now() < deadline, "OBS never connected");
        std::thread::sleep(Duration::from_millis(20));
    }
    // A paired phone, as on a stream
    let link = engine.show_pairing();
    engine.hide_pairing();
    let ticket = link
        .split("&t=")
        .nth(1)
        .and_then(|rest| rest.split('&').next())
        .unwrap()
        .to_string();
    let view = engine.snapshot();
    let _phone = runtime.block_on(async {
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
    fake.set_output("stream", true);

    let adapter = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
    slint::platform::set_platform(Box::new(Headless {
        window: adapter.clone(),
        start: Instant::now(),
    }))
    .expect("the platform");
    let window = ui::window().expect("the window");
    ui::connect(&window, &engine);
    window.show().expect("shown");
    let (width, height) = (1280u32, 800u32);
    adapter.window().set_size(PhysicalSize::new(width, height));
    let mut buffer = vec![PremultipliedRgbaColor::default(); (width * height) as usize];

    let mut changes = engine.view();
    let mut latest = engine.snapshot();
    ui::show(&window, &latest);
    // Settle first: the first frames draw everything
    let settle = Instant::now() + Duration::from_secs(3);
    let frame = |buffer: &mut Vec<PremultipliedRgbaColor>| {
        slint::platform::update_timers_and_animations();
        adapter.draw_if_needed(|renderer| {
            renderer.render(buffer, width as usize);
        })
    };
    while Instant::now() < settle {
        if changes.has_changed().unwrap_or(false) {
            latest = changes.borrow_and_update().clone();
            ui::show(&window, &latest);
        }
        frame(&mut buffer);
        std::thread::sleep(Duration::from_millis(16));
    }

    let (cpu0, wall0) = (cpu_time(), Instant::now());
    let (mut shows, mut show_time, mut frames, mut frame_time) =
        (0u32, Duration::ZERO, 0u32, Duration::ZERO);
    let mut ticks = 0u32;
    let (mut show_frames, mut show_frame_time) = (0u32, Duration::ZERO);
    let mut after_show = false;
    let mut next_tick = Instant::now() + Duration::from_secs(1);
    while wall0.elapsed() < Duration::from_secs(seconds) {
        if changes.has_changed().unwrap_or(false) {
            latest = changes.borrow_and_update().clone();
            let at = Instant::now();
            ui::show(&window, &latest);
            show_time += at.elapsed();
            shows += 1;
            after_show = true;
        }
        // The window's own clock (time on air), once a second, as main.rs
        if Instant::now() >= next_tick {
            ui::tick(&window, &latest);
            ticks += 1;
            next_tick += Duration::from_secs(1);
        }
        let at = Instant::now();
        if frame(&mut buffer) {
            frame_time += at.elapsed();
            frames += 1;
            if after_show {
                show_frame_time += at.elapsed();
                show_frames += 1;
            }
        }
        after_show = false;
        // A screen's frame: the real window waits for its next event the same way
        std::thread::sleep(Duration::from_millis(16));
    }
    let wall = wall0.elapsed().as_secs_f64();
    let cpu = (cpu_time() - cpu0).as_secs_f64();
    println!("seconds {wall:.0}");
    println!("cpu {:.2}% of one core", 100.0 * cpu / wall);
    println!("memory {:.0} MB", memory_mb());
    println!(
        "redraws of the model {shows} ({:.1}/s), {:.2} ms each",
        shows as f64 / wall,
        show_time.as_secs_f64() * 1000.0 / shows.max(1) as f64
    );
    println!(
        "frames drawn {frames} ({:.1}/s), {:.2} ms each; clock ticks {ticks}",
        frames as f64 / wall,
        frame_time.as_secs_f64() * 1000.0 / frames.max(1) as f64
    );
    println!(
        "frames after a model redraw {show_frames}, {:.2} ms each",
        show_frame_time.as_secs_f64() * 1000.0 / show_frames.max(1) as f64
    );
    engine.stop();
    let _ = std::fs::remove_dir_all(&data);
}
