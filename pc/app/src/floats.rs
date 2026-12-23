//! The windows that float on top (module 77), kept up to date from the engine's view.
//! Everything Windows-only is in `deck_system::float`; this side builds on any computer.

use std::cell::{Cell, RefCell};

use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::winit_030::WinitWindowAccessor;
use slint::ComponentHandle;

use std::rc::Rc;

use crate::chat_overlay;
use crate::mic_light;
use crate::mini_deck;
use crate::ui::{ChatOverlay, ChatRow, KeyTile, MicLight, MiniDeck};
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

/// The chat window's size, screen scale (in hundredths) and opacity when Windows was
/// last told, so it is told again only when one of them changes.
type Shaped = ((i32, i32), i32, u8);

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
    chat: RefCell<Option<ChatOverlay>>,
    chat_quiet: Cell<bool>,
    /// Where chat is and its size while it's moved or resized: saved when let go.
    chat_at: Rc<Cell<(i32, i32)>>,
    chat_size: Rc<Cell<(i32, i32)>>,
    /// The size, scale × 100 and opacity Windows was last given.
    chat_shaped: Cell<Option<Shaped>>,
    /// The chat lines last drawn, so a heartbeat redraws nothing.
    chat_drawn: RefCell<(usize, String, String)>,
    /// While chat shows: looks where the pointer is, so clicks go through the chat to
    /// the game and only the strip and the corner take them.
    chat_watch: slint::Timer,
    /// Whether Windows was last told to let clicks through the chat window.
    chat_through: Rc<Cell<Option<bool>>>,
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
            chat: RefCell::default(),
            chat_quiet: Cell::default(),
            chat_at: Rc::default(),
            chat_size: Rc::default(),
            chat_shaped: Cell::default(),
            chat_drawn: RefCell::default(),
            chat_watch: slint::Timer::default(),
            chat_through: Rc::default(),
        }
    }

    /// Show, change or hide the floating windows to match the view.
    pub fn show(&self, view: &View) {
        self.show_light(view);
        self.show_mini(view);
        self.show_chat(view);
    }

    fn show_chat(&self, view: &View) {
        let wanted = chat_overlay::shown(view);
        let mut slot = self.chat.borrow_mut();
        if slot.is_none() {
            if !wanted {
                return;
            }
            match quietly(ChatOverlay::new) {
                Ok(made) => {
                    self.connect_chat(&made);
                    *slot = Some(made);
                }
                Err(_) => return,
            }
        }
        let Some(chat) = slot.as_ref() else { return };
        let window = chat.window();
        if !wanted {
            if window.is_visible() {
                let _ = window.hide();
            }
            self.chat_watch.stop();
            return;
        }
        let theme = chat.global::<crate::ui::Theme>();
        crate::ui::paint(&theme, &crate::ui::painted(view));
        let settings = &view.settings;
        let (waiting, trouble) = chat_overlay::notes(view, std::time::Instant::now());
        // Redraw the lines only when they changed: chat can be busy, the laptop old
        let newest = view.chat.last().map(|l| l.text.clone()).unwrap_or_default();
        let drawn = (view.chat.len(), newest, trouble.clone());
        if *self.chat_drawn.borrow() != drawn {
            let background = theme.get_surface_1().as_argb_encoded() & 0x00FF_FFFF;
            let start = view.chat.len().saturating_sub(chat_overlay::SHOWN);
            let rows: Vec<ChatRow> = view.chat[start..]
                .iter()
                .map(|line| {
                    let colour = chat_overlay::readable(&line.color, background);
                    ChatRow {
                        name: line.name.as_str().into(),
                        text: line.text.as_str().into(),
                        site: chat_overlay::site(&line.platform).into(),
                        has_color: colour.is_some(),
                        color: colour
                            .map(|c| slint::Color::from_argb_encoded(0xFF00_0000 | c))
                            .unwrap_or_default(),
                        paid: line.paid,
                    }
                })
                .collect();
            chat.set_lines(Rc::new(slint::VecModel::from(rows)).into());
            *self.chat_drawn.borrow_mut() = drawn;
        }
        chat.set_waiting(waiting.into());
        chat.set_trouble(trouble.into());
        chat.set_text_px(chat_overlay::text_px(settings));
        if !window.is_visible() {
            let size = chat_overlay::size(settings);
            chat.set_w(size.0 as f32);
            chat.set_h(size.1 as f32);
            self.chat_size.set(size);
            let _ = window.show();
            let area = deck_system::float::work_area().unwrap_or((0, 0, 1280, 720));
            let at = chat_overlay::place(
                settings.chat_overlay_at,
                deck_system::float::on_a_screen,
                area,
                window.scale_factor(),
            );
            window.set_position(slint::PhysicalPosition::new(at.0, at.1));
            self.chat_at.set(at);
        }
        deck_system::float::no_title_bar(handle(window));
        if !self.chat_quiet.get() {
            // Never the active window, and never in a screen or window capture, so a
            // display capture doesn't put chat on stream
            let quiet = deck_system::float::keep_quiet(handle(window), false);
            let off_capture = deck_system::float::keep_off_capture(handle(window));
            self.chat_quiet.set(quiet && off_capture);
            self.chat_through.set(None);
        }
        if !self.chat_watch.running() {
            self.watch_chat(chat);
        }
        let scale = window.scale_factor();
        let now = (
            self.chat_size.get(),
            (scale * 100.0).round() as i32,
            chat_overlay::alpha(settings),
        );
        if self.chat_quiet.get() && self.chat_shaped.get() != Some(now) {
            // The whole window is drawn (no region, unlike the mini deck's gaps): the
            // pointer watch below decides where clicks go
            if deck_system::float::opacity(handle(window), now.2) {
                self.chat_shaped.set(Some(now));
            }
        }
    }

    /// Every 50 ms while chat shows: let clicks through the window unless the pointer
    /// is on its strip or its corner, or is dragging from there. Windows can't let
    /// clicks through only part of a window that is drawn whole, so this switches it.
    fn watch_chat(&self, chat: &ChatOverlay) {
        let weak = chat.as_weak();
        let at = self.chat_at.clone();
        let size = self.chat_size.clone();
        let through = self.chat_through.clone();
        self.chat_watch.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(50),
            move || {
                let Some(chat) = weak.upgrade() else { return };
                let window = chat.window();
                let Some((x, y, held)) = deck_system::float::pointer() else {
                    return;
                };
                // A press that started on the strip or corner keeps the window's
                // clicks until it's let go, even when the pointer runs ahead
                let dragging = held && through.get() == Some(false);
                let takes = chat_overlay::takes_click(
                    size.get(),
                    window.scale_factor(),
                    at.get(),
                    (x, y),
                    dragging,
                );
                // A press that started on the game stays the game's
                let wanted = !takes || (held && through.get() == Some(true));
                if through.get() != Some(wanted)
                    && deck_system::float::pass_clicks(handle(window), wanted)
                {
                    through.set(Some(wanted));
                }
            },
        );
    }

    fn connect_chat(&self, chat: &ChatOverlay) {
        let hiding = self.engine.clone();
        chat.on_put_away(move || hiding.change_settings(|s| s.chat_overlay = "off".into()));
        let moving = chat.as_weak();
        let at = self.chat_at.clone();
        chat.on_drag(move |dx, dy| {
            let Some(chat) = moving.upgrade() else { return };
            let scale = chat.window().scale_factor();
            let (x, y) = at.get();
            let moved = (
                x + (dx * scale).round() as i32,
                y + (dy * scale).round() as i32,
            );
            chat.window()
                .set_position(slint::PhysicalPosition::new(moved.0, moved.1));
            at.set(moved);
        });
        let saving = self.engine.clone();
        let left = self.chat_at.clone();
        chat.on_dropped(move || {
            let where_left = left.get();
            saving.change_settings(|s| s.chat_overlay_at = Some(where_left));
        });
        // The grip: the pointer's move from where it was pressed, which stays put while
        // the window grows under it, so each move is measured from the size at the press
        let sizing = chat.as_weak();
        let size = self.chat_size.clone();
        let pressed: Rc<Cell<Option<(i32, i32)>>> = Rc::default();
        let start = pressed.clone();
        chat.on_resize(move |dx, dy| {
            let Some(chat) = sizing.upgrade() else { return };
            let from = start.get().unwrap_or_else(|| {
                start.set(Some(size.get()));
                size.get()
            });
            let new = deck_core::deck::chat_overlay_size((
                from.0 + dx.round() as i32,
                from.1 + dy.round() as i32,
            ));
            chat.set_w(new.0 as f32);
            chat.set_h(new.1 as f32);
            size.set(new);
        });
        let keeping = self.engine.clone();
        let kept = self.chat_size.clone();
        chat.on_resized(move || {
            pressed.set(None);
            let new = kept.get();
            keeping.change_settings(|s| s.chat_overlay_size = Some(new));
        });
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
        deck_system::float::no_title_bar(handle(window));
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
                    crate::ui::name_words(&made.global::<crate::ui::KeyWords>());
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
        crate::ui::paint(
            &mini.global::<crate::ui::Theme>(),
            &crate::ui::painted(view),
        );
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
                shown: std::rc::Rc::new(slint::VecModel::from(tile.shown.to_vec())).into(),
                on_watch: tile.on_watch,
                kept_off: tile.kept_off.as_str().into(),
                bar: tile.level.is_some(),
                level: tile.level.map_or(-1, i32::from),
                muted: tile.muted,
                warmth: tile.warmth,
                steps: tile.steps,
                timer_fill: tile.timer_fill.map_or(-1, i32::from),
                bar_step: i32::from(tile.bar_step),
                bar_travel: f32::from(tile.bar_travel) / 100.0,
                does: tile.does.as_str().into(),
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
        deck_system::float::no_title_bar(handle(window));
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
            // Panic is always its last key
            let parts = scaled(mini_deck::shape(keys.len() + 1), scale);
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
        let panicking = self.engine.clone();
        mini.on_panic(move || panicking.panic());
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

/// Logical parts as Windows' physical pixels, each grown to whole pixels.
fn scaled(parts: Vec<(f32, f32, f32, f32)>, scale: f32) -> Vec<(i32, i32, i32, i32)> {
    parts
        .into_iter()
        .map(|(x, y, w, h)| {
            (
                (x * scale).floor() as i32,
                (y * scale).floor() as i32,
                (w * scale).ceil() as i32,
                (h * scale).ceil() as i32,
            )
        })
        .collect()
}
