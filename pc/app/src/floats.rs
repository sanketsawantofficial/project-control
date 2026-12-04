//! The windows that float on top (module 77), kept up to date from the engine's view.
//! Everything Windows-only is in `deck_system::float`; this side builds on any computer.

use std::cell::{Cell, RefCell};

use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::winit_030::WinitWindowAccessor;
use slint::ComponentHandle;

use crate::mic_light;
use crate::ui::MicLight;
use crate::view::View;

thread_local! {
    /// Set while a floating window is being made, for the window hook below.
    static MAKING_QUIET: Cell<bool> = const { Cell::new(false) };
}

/// For Slint's window hook: whether the window being made floats, so it must open
/// without taking the focus.
pub fn making_quiet() -> bool {
    MAKING_QUIET.with(Cell::get)
}

fn quietly<T>(make: impl FnOnce() -> T) -> T {
    MAKING_QUIET.with(|quiet| quiet.set(true));
    let made = make();
    MAKING_QUIET.with(|quiet| quiet.set(false));
    made
}

/// The window's HWND on Windows, once it exists; 0 before, or elsewhere.
fn handle(window: &slint::Window) -> isize {
    window
        .with_winit_window(|winit| match winit.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(win32)) => win32.hwnd.get(),
            _ => 0,
        })
        .unwrap_or(0)
}

/// The mic light, made the first time it's wanted.
#[derive(Default)]
pub struct Floats {
    mic: RefCell<Option<MicLight>>,
    /// Windows has been told to keep it quiet.
    quiet: Cell<bool>,
    /// The corner it was put in.
    corner: RefCell<String>,
}

impl Floats {
    pub fn new() -> Floats {
        Floats::default()
    }

    /// Show, change or hide the floating windows to match the view.
    pub fn show(&self, view: &View) {
        let light = mic_light::light(view);
        let mut slot = self.mic.borrow_mut();
        if slot.is_none() {
            if !light.shown {
                return;
            }
            match quietly(MicLight::new) {
                Ok(made) => *slot = Some(made),
                Err(_) => return,
            }
        }
        let Some(mic) = slot.as_ref() else { return };
        mic.set_state(light.state.into());
        mic.set_words(light.words.into());
        let window = mic.window();
        if !light.shown {
            if window.is_visible() {
                let _ = window.hide();
            }
            return;
        }
        if !window.is_visible() {
            let _ = window.show();
            self.corner.borrow_mut().clear(); // place it again
        }
        if !self.quiet.get() {
            self.quiet
                .set(deck_system::float::keep_quiet(handle(window), true));
        }
        let corner = &view.settings.mic_light_at;
        if *self.corner.borrow() != *corner {
            let area = deck_system::float::work_area().unwrap_or((0, 0, 1280, 720));
            let (x, y) = mic_light::place(corner, area, window.scale_factor());
            window.set_position(slint::PhysicalPosition::new(x, y));
            *self.corner.borrow_mut() = corner.clone();
        }
    }
}
