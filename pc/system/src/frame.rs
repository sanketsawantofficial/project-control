//! The app's own top bar instead of Windows' title bar (plan 6.6). The window has no
//! frame; Windows still moves, snaps, maximises and resizes it, because this answers
//! Windows' "what is under the mouse?" (`WM_NCHITTEST`) for the bar: its empty space is
//! the caption (drag, double-click, Aero Snap, the system menu), the maximise button is
//! the maximise button (Windows 11's Snap layouts), and a thin band round the edge
//! resizes. How VS Code, Windows Terminal and Chromium do it.
//!
//! [`hit`] decides, and is tested on any computer; the Windows part only asks it.

/// What a point of the window is, as Windows wants to know it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// The app's own: a button, the search box, the page
    Client,
    /// The bar's empty space: drag to move, double-click to maximise
    Caption,
    /// The maximise button: Windows 11 shows Snap layouts over it
    Maximize,
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// How thick the band round the window that resizes it is, in logical pixels.
pub const EDGE: f32 = 6.0;
/// How far from a corner the corner's diagonal resize reaches along each side.
pub const CORNER: f32 = 16.0;

/// The bar as the window draws it now, in logical pixels from the window's top-left.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bar {
    /// The bar's height: the caption is only ever in it
    pub height: f32,
    /// The parts of the bar that are the app's own (x from, x to): the buttons, search
    pub controls: Vec<(f32, f32)>,
    /// The maximise button (x from, x to); none when the window has Windows' own bar
    pub maximize: Option<(f32, f32)>,
}

/// What is at (x, y) of a window this wide and tall (logical pixels). A maximised
/// window has no edge to resize.
pub fn hit(bar: &Bar, x: f32, y: f32, width: f32, height: f32, maximized: bool) -> Hit {
    if !maximized {
        let left = x < EDGE;
        let right = x >= width - EDGE;
        let top = y < EDGE;
        let bottom = y >= height - EDGE;
        let near_left = x < CORNER;
        let near_right = x >= width - CORNER;
        let near_top = y < CORNER;
        let near_bottom = y >= height - CORNER;
        if (top && near_left) || (left && near_top) {
            return Hit::TopLeft;
        }
        if (top && near_right) || (right && near_top) {
            return Hit::TopRight;
        }
        if (bottom && near_left) || (left && near_bottom) {
            return Hit::BottomLeft;
        }
        if (bottom && near_right) || (right && near_bottom) {
            return Hit::BottomRight;
        }
        if left {
            return Hit::Left;
        }
        if right {
            return Hit::Right;
        }
        if bottom {
            return Hit::Bottom;
        }
        // The top band stops at the window's own buttons, so their tops still click
        let over_button = bar.maximize.is_some_and(|(from, to)| x >= from && x < to)
            || bar.controls.iter().any(|&(from, to)| x >= from && x < to);
        if top && !over_button {
            return Hit::Top;
        }
    }
    if y < 0.0 || y >= bar.height {
        return Hit::Client;
    }
    if bar.maximize.is_some_and(|(from, to)| x >= from && x < to) {
        return Hit::Maximize;
    }
    if bar.controls.iter().any(|&(from, to)| x >= from && x < to) {
        return Hit::Client;
    }
    Hit::Caption
}

/// Let the app's bar be the title bar of this window (the HWND): `bar` says where its
/// parts are now (none: Windows' own title bar is on, so Windows answers alone), `hover` hears when the mouse is on the maximise button or leaves it
/// (Windows sends the app no mouse moves there). Calling it again for the same window
/// replaces the two. False if the window isn't one yet, or elsewhere than Windows.
pub fn take_over(
    window: isize,
    bar: impl Fn() -> Option<Bar> + 'static,
    hover: impl Fn(bool) + 'static,
) -> bool {
    #[cfg(windows)]
    return on_windows::take_over(window, Box::new(bar), Box::new(hover));
    #[cfg(not(windows))]
    {
        let _ = (bar, hover);
        let _ = window;
        false
    }
}

#[cfg(windows)]
mod on_windows {
    use super::{hit, Bar, Hit};
    use std::cell::RefCell;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Gdi::ScreenToClient;
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        TrackMouseEvent, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT,
    };
    use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClientRect, IsWindow, IsZoomed, ShowWindow, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT,
        HTCAPTION, HTCLIENT, HTLEFT, HTMAXBUTTON, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT,
        SW_MAXIMIZE, SW_RESTORE, WM_MOUSEMOVE, WM_NCDESTROY, WM_NCHITTEST, WM_NCLBUTTONDBLCLK,
        WM_NCLBUTTONDOWN, WM_NCLBUTTONUP, WM_NCMOUSELEAVE, WM_NCMOUSEMOVE,
    };

    /// Our subclass's number on the window.
    const ID: usize = 0x6B72_655A; // "kreZ"

    struct Frame {
        window: isize,
        bar: Box<dyn Fn() -> Option<Bar>>,
        hover: Box<dyn Fn(bool)>,
    }

    thread_local! {
        // The main window's, on the thread that runs its messages
        static FRAME: RefCell<Option<Frame>> = const { RefCell::new(None) };
    }

    pub fn take_over(
        window: isize,
        bar: Box<dyn Fn() -> Option<Bar>>,
        hover: Box<dyn Fn(bool)>,
    ) -> bool {
        if window == 0 {
            return false;
        }
        let hwnd = HWND(window as *mut _);
        // SAFETY: the handle is checked to be a window; the subclass is removed when the
        // window goes (WM_NCDESTROY), and runs on this thread, which owns the window
        unsafe {
            if !IsWindow(Some(hwnd)).as_bool() {
                return false;
            }
            FRAME.with(|frame| {
                *frame.borrow_mut() = Some(Frame { window, bar, hover });
            });
            SetWindowSubclass(hwnd, Some(subclass), ID, 0).as_bool()
        }
    }

    fn hover(on: bool) {
        FRAME.with(|frame| {
            if let Ok(frame) = frame.try_borrow() {
                if let Some(frame) = frame.as_ref() {
                    (frame.hover)(on);
                }
            }
        });
    }

    /// What is under the mouse: `lparam` holds its place on the screen, in physical pixels.
    fn what_is_at(hwnd: HWND, lparam: LPARAM) -> Option<Hit> {
        let x = (lparam.0 & 0xFFFF) as u16 as i16 as i32;
        let y = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
        let mut point = POINT { x, y };
        let mut size = RECT::default();
        // SAFETY: plain reads of our own window's geometry
        let (scale, maximized) = unsafe {
            if !ScreenToClient(hwnd, &mut point).as_bool()
                || GetClientRect(hwnd, &mut size).is_err()
            {
                return None;
            }
            (
                GetDpiForWindow(hwnd).max(96) as f32 / 96.0,
                IsZoomed(hwnd).as_bool(),
            )
        };
        let bar = FRAME.with(|frame| {
            let frame = frame.try_borrow().ok()?;
            let frame = frame.as_ref()?;
            if frame.window == hwnd.0 as isize {
                (frame.bar)()
            } else {
                None
            }
        })?;
        Some(hit(
            &bar,
            point.x as f32 / scale,
            point.y as f32 / scale,
            (size.right - size.left) as f32 / scale,
            (size.bottom - size.top) as f32 / scale,
            maximized,
        ))
    }

    unsafe extern "system" fn subclass(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        let max = HTMAXBUTTON as usize;
        match message {
            WM_NCHITTEST => {
                if let Some(at) = what_is_at(hwnd, lparam) {
                    let code = match at {
                        Hit::Client => HTCLIENT,
                        Hit::Caption => HTCAPTION,
                        Hit::Maximize => HTMAXBUTTON,
                        Hit::Left => HTLEFT,
                        Hit::Right => HTRIGHT,
                        Hit::Top => HTTOP,
                        Hit::Bottom => HTBOTTOM,
                        Hit::TopLeft => HTTOPLEFT,
                        Hit::TopRight => HTTOPRIGHT,
                        Hit::BottomLeft => HTBOTTOMLEFT,
                        Hit::BottomRight => HTBOTTOMRIGHT,
                    };
                    return LRESULT(code as isize);
                }
            }
            // The maximise button is ours to draw and press: Windows mustn't draw its old one
            WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if wparam.0 == max => return LRESULT(0),
            WM_NCLBUTTONUP if wparam.0 == max => {
                // SAFETY: our own window, on its own thread
                unsafe {
                    let _ = ShowWindow(
                        hwnd,
                        if IsZoomed(hwnd).as_bool() {
                            SW_RESTORE
                        } else {
                            SW_MAXIMIZE
                        },
                    );
                }
                hover(false);
                return LRESULT(0);
            }
            WM_NCMOUSEMOVE => {
                let on = wparam.0 == max;
                if on {
                    let mut leave = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE | TME_NONCLIENT,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    // SAFETY: a plain request for WM_NCMOUSELEAVE on our own window
                    let _ = unsafe { TrackMouseEvent(&mut leave) };
                }
                hover(on);
            }
            WM_NCMOUSELEAVE | WM_MOUSEMOVE => hover(false),
            WM_NCDESTROY => {
                FRAME.with(|frame| {
                    if let Ok(mut frame) = frame.try_borrow_mut() {
                        if frame.as_ref().is_some_and(|f| f.window == hwnd.0 as isize) {
                            *frame = None;
                        }
                    }
                });
                // SAFETY: removing our own subclass from a window that is going
                unsafe {
                    let _ = RemoveWindowSubclass(hwnd, Some(subclass), ID);
                }
            }
            _ => {}
        }
        // SAFETY: every other message goes on to winit's own handling
        unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar() -> Bar {
        // A 1000 x 700 window: the fold button and search are the app's, then the
        // minimise, maximise and close buttons, 46 wide each
        Bar {
            height: 48.0,
            controls: vec![(8.0, 48.0), (300.0, 700.0), (862.0, 908.0), (954.0, 1000.0)],
            maximize: Some((908.0, 954.0)),
        }
    }

    #[test]
    fn the_bars_empty_space_moves_the_window_and_its_parts_are_the_apps() {
        let at = |x, y| hit(&bar(), x, y, 1000.0, 700.0, false);
        assert_eq!(at(200.0, 24.0), Hit::Caption);
        assert_eq!(at(20.0, 24.0), Hit::Client, "the fold button");
        assert_eq!(at(500.0, 24.0), Hit::Client, "search");
        assert_eq!(at(930.0, 24.0), Hit::Maximize, "Snap layouts");
        assert_eq!(
            at(980.0, 24.0),
            Hit::Client,
            "close is the app's own button"
        );
        assert_eq!(at(500.0, 300.0), Hit::Client, "the page");
    }

    #[test]
    fn a_thin_edge_resizes_and_the_corners_resize_both_ways() {
        let at = |x, y| hit(&bar(), x, y, 1000.0, 700.0, false);
        assert_eq!(at(2.0, 300.0), Hit::Left);
        assert_eq!(at(998.0, 300.0), Hit::Right);
        assert_eq!(at(500.0, 698.0), Hit::Bottom);
        assert_eq!(at(200.0, 2.0), Hit::Top);
        assert_eq!(at(2.0, 2.0), Hit::TopLeft);
        assert_eq!(
            at(10.0, 2.0),
            Hit::TopLeft,
            "a corner reaches along the side"
        );
        assert_eq!(at(998.0, 10.0), Hit::TopRight);
        assert_eq!(at(2.0, 698.0), Hit::BottomLeft);
        assert_eq!(at(998.0, 698.0), Hit::BottomRight);
        assert_eq!(
            at(930.0, 2.0),
            Hit::Maximize,
            "the top band stops at the buttons"
        );
    }

    #[test]
    fn a_maximised_window_has_no_edge_to_resize() {
        let at = |x, y| hit(&bar(), x, y, 1000.0, 700.0, true);
        assert_eq!(at(2.0, 300.0), Hit::Client);
        assert_eq!(at(200.0, 2.0), Hit::Caption, "the very top still moves it");
        assert_eq!(
            at(930.0, 0.0),
            Hit::Maximize,
            "Fitts: the screen's top edge"
        );
    }

    #[test]
    fn with_windows_own_bar_nothing_is_the_apps_caption() {
        let none = Bar::default();
        assert_eq!(hit(&none, 500.0, 20.0, 1000.0, 700.0, true), Hit::Client);
    }
}
