//! The windows that float on top (module 77), kept up to date from the engine's view.
//! Everything Windows-only is in `deck_system::float`; this side builds on any computer.

use std::cell::{Cell, RefCell};

use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::winit_030::WinitWindowAccessor;
use slint::ComponentHandle;

use std::rc::Rc;

use crate::mic_light;
use crate::mini_deck;
use crate::ui::{KeyTile, MicLight, MiniDeck};
use crate::view::View;
use crate::Engine;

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
pub(crate) fn handle(window: &slint::Window) -> isize {
    window
        .with_winit_window(|winit| match winit.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(win32)) => win32.hwnd.get(),
            _ => 0,
        })
        .unwrap_or(0)
}

/// The floating windows, each made the first time it's wanted.
pub struct Floats {
    engine: Engine,
    mic: RefCell<Option<MicLight>>,
    /// Windows has been told to keep it quiet.
    quiet: Cell<bool>,
    /// The corner it was put in.
    corner: RefCell<String>,
    mini: RefCell<Option<MiniDeck>>,
    mini_quiet: Cell<bool>,
    /// Where the mini deck is, while it's dragged: saved when it's let go.
    mini_at: Rc<Cell<(i32, i32)>>,
    /// The shape and opacity Windows was last given: (keys, scale × 100, see-through).
    mini_shaped: Cell<Option<(usize, i32, bool)>>,
}

impl Floats {
    pub fn new(engine: Engine) -> Floats {
        Floats {
            engine,
            mic: RefCell::default(),
            quiet: Cell::default(),
            corner: RefCell::default(),
            mini: RefCell::default(),
            mini_quiet: Cell::default(),
            mini_at: Rc::default(),
            mini_shaped: Cell::default(),
        }
    }

    /// Show, change or hide the floating windows to match the view.
    pub fn show(&self, view: &View) {
        self.show_light(view);
        self.show_mini(view);
    }

    fn show_light(&self, view: &View) {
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

    fn show_mini(&self, view: &View) {
        let wanted = view.settings.mini_deck;
        let mut slot = self.mini.borrow_mut();
        if slot.is_none() {
            if !wanted {
                return;
            }
            match quietly(MiniDeck::new) {
                Ok(made) => {
                    self.connect_mini(&made);
                    *slot = Some(made);
                }
                Err(_) => return,
            }
        }
        let Some(mini) = slot.as_ref() else { return };
        let window = mini.window();
        if !wanted {
            if window.is_visible() {
                let _ = window.hide();
            }
            return;
        }
        crate::ui::paint(&mini.global::<crate::ui::Theme>(), &view.settings);
        let keys = mini_deck::keys(view);
        let tiles: Vec<KeyTile> = crate::words::tiles(&keys, view)
            .into_iter()
            .map(|tile| KeyTile {
                id: tile.id.as_str().into(),
                label: tile.label.as_str().into(),
                divider: crate::words::is_divider(&tile.label),
                long: crate::words::is_long(&tile.label),
                icon: tile.icon.into(),
                state: tile.state.as_str().into(),
                tone: tile.tone.into(),
                has_color: tile.color.is_some(),
                color: crate::ui::colour(tile.color),
                folder: tile.folder,
                scene: tile.scene,
                hold: tile.hold,
                words: tile.words,
                // The mini deck stays light: no pictures on top of a game
                has_picture: false,
                picture: Default::default(),
                has_own_picture: tile
                    .own_picture
                    .as_deref()
                    .and_then(crate::ui::own_picture)
                    .is_some(),
                own_picture: tile
                    .own_picture
                    .as_deref()
                    .and_then(crate::ui::own_picture)
                    .unwrap_or_default(),
                own_frames: tile
                    .own_picture
                    .as_deref()
                    .map_or(1, |id| crate::ui::own_motion(id).0),
                own_ms: tile
                    .own_picture
                    .as_deref()
                    .map_or(0, |id| crate::ui::own_motion(id).1),
            })
            .collect();
        mini.set_keys(std::rc::Rc::new(slint::VecModel::from(tiles)).into());
        mini.set_deck_name(view.settings.profile().name.as_str().into());
        if !window.is_visible() {
            let _ = window.show();
            let area = deck_system::float::work_area().unwrap_or((0, 0, 1280, 720));
            let at = mini_deck::place(
                view.settings.mini_deck_at,
                deck_system::float::on_a_screen,
                area,
                window.scale_factor(),
            );
            window.set_position(slint::PhysicalPosition::new(at.0, at.1));
            self.mini_at.set(at);
        }
        if !self.mini_quiet.get() {
            self.mini_quiet
                .set(deck_system::float::keep_quiet(handle(window), false));
        }
        // Clicks go through the gaps between keys; See-through lets the game show
        let scale = window.scale_factor();
        let now = (
            keys.len(),
            (scale * 100.0).round() as i32,
            view.settings.mini_see_through,
        );
        if self.mini_quiet.get() && self.mini_shaped.get() != Some(now) {
            let parts: Vec<(i32, i32, i32, i32)> = mini_deck::shape(keys.len())
                .into_iter()
                .map(|(x, y, w, h)| {
                    (
                        (x * scale).floor() as i32,
                        (y * scale).floor() as i32,
                        (w * scale).ceil() as i32,
                        (h * scale).ceil() as i32,
                    )
                })
                .collect();
            let alpha = if now.2 { mini_deck::SEE_THROUGH } else { 255 };
            let shaped = deck_system::float::shape(handle(window), &parts);
            let faded = deck_system::float::opacity(handle(window), alpha);
            if shaped && faded {
                self.mini_shaped.set(Some(now));
            }
        }
    }

    fn connect_mini(&self, mini: &MiniDeck) {
        let pressing = self.engine.clone();
        mini.on_clicked(move |id| pressing.press(&id));
        let hiding = self.engine.clone();
        mini.on_put_away(move || hiding.change_settings(|s| s.mini_deck = false));
        let moving = mini.as_weak();
        let at = self.mini_at.clone();
        mini.on_drag(move |dx, dy| {
            let Some(mini) = moving.upgrade() else { return };
            let scale = mini.window().scale_factor();
            let (x, y) = at.get();
            let moved = (
                x + (dx * scale).round() as i32,
                y + (dy * scale).round() as i32,
            );
            mini.window()
                .set_position(slint::PhysicalPosition::new(moved.0, moved.1));
            at.set(moved);
        });
        let saving = self.engine.clone();
        let left = self.mini_at.clone();
        mini.on_dropped(move || {
            let where_left = left.get();
            saving.change_settings(|s| s.mini_deck_at = Some(where_left));
        });
    }
}
