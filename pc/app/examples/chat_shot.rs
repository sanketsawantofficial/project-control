//! A picture of Chat on top of your games (plan 7.4), drawn without a screen: the
//! see-through window with a few lines of chat, and its "Waiting for chat" state.
//! Windows makes it see-through; this draws it solid, and scripts/pc-shots.mjs lays it
//! over a game picture at the chosen strength.
//!
//!     cargo run -p deck-app --example chat_shot -- <folder>

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use deck_app::ui;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, Model, ModelRc, PhysicalSize, PlatformError, VecModel};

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

fn row(name: &str, site: &str, text: &str, colour: Option<u32>, paid: bool) -> ui::ChatRow {
    ui::ChatRow {
        name: name.into(),
        site: site.into(),
        text: text.into(),
        has_color: colour.is_some(),
        color: slint::Color::from_argb_encoded(0xFF00_0000 | colour.unwrap_or(0)),
        paid,
    }
}

fn save(path: PathBuf, picture: &slint::SharedPixelBuffer<slint::Rgba8Pixel>) {
    let file = std::fs::File::create(&path).expect("a file for the picture");
    let mut encoder = png::Encoder::new(
        std::io::BufWriter::new(file),
        picture.width(),
        picture.height(),
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(picture.as_bytes()))
        .expect("the picture written");
    println!("{}", path.display());
}

fn main() {
    let folder: PathBuf = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .expect("Say where the pictures go");
    std::fs::create_dir_all(&folder).expect("a folder");
    let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let clock = Rc::new(Cell::new(Duration::ZERO));
    slint::platform::set_platform(Box::new(Headless {
        window: adapter.clone(),
        clock: clock.clone(),
    }))
    .expect("the platform");
    let overlay = ui::ChatOverlay::new().expect("the chat window");
    let scale = 2.0;
    let shoot = |name: &str| {
        adapter
            .window()
            .dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged {
                scale_factor: scale,
            });
        adapter.window().set_size(PhysicalSize::new(
            (320.0 * scale) as u32,
            (380.0 * scale) as u32,
        ));
        let _ = overlay.window().take_snapshot();
        clock.set(clock.get() + Duration::from_secs(5));
        slint::platform::update_timers_and_animations();
        let picture = overlay.window().take_snapshot().expect("a picture");
        save(folder.join(format!("{name}.png")), &picture);
    };

    // The words the overlay shows when the phone is paired but not reading chat
    overlay.set_waiting(
        deck_core::chat::waiting_words(true, true, false, 0)
            .unwrap_or_default()
            .into(),
    );
    shoot("chat-overlay-waiting");

    let lines = VecModel::from(vec![
        row(
            "nightowl_92",
            "Twitch",
            "that clutch was insane",
            Some(0x9B7BFF),
            false,
        ),
        row(
            "Priya",
            "YouTube",
            "first time here, love the overlay setup",
            None,
            false,
        ),
        row(
            "pixelmage",
            "Twitch",
            "GG! what sensitivity do you play on?",
            Some(0x3FC1FF),
            false,
        ),
        row(
            "Arjun K",
            "YouTube",
            "Keep it up! Here's for the next game",
            None,
            true,
        ),
        row(
            "lofi_lena",
            "Twitch",
            "the BRB music is a vibe",
            Some(0xFF7AB6),
            false,
        ),
        row(
            "tanmay",
            "Twitch",
            "push B next round",
            Some(0x7EE081),
            false,
        ),
    ]);
    overlay.set_lines(ModelRc::new(lines));
    assert!(overlay.get_lines().row_count() > 0);
    shoot("chat-overlay");
}
