//! Windows that float on top (module 77): the mic light and the mini deck. They never
//! take the focus from a game, stay off the taskbar and Alt+Tab, the mic light lets
//! every click through, and the mini deck lets clicks through the gaps between its keys. Elsewhere these do nothing, so the app's tests run on Linux.

/// Keep this window out of the way: it never becomes the active window, and has no
/// taskbar button. With `click_through`, clicks go to whatever is under it and it is a
/// little see-through. `window` is the HWND; false if it isn't one yet.
pub fn keep_quiet(window: isize, click_through: bool) -> bool {
    #[cfg(windows)]
    return on_windows::keep_quiet(window, click_through);
    #[cfg(not(windows))]
    {
        let _ = click_through;
        window != 0
    }
}

/// Take Windows' own frame off this window for good. The window is made without one, yet
/// keeps the title bar's style bits, and Windows drew an old grey title bar over the mini
/// deck (beta.10's hand test). Taking the bits off once wasn't enough: the window's own
/// library puts them back whenever it changes the window, so this also answers Windows for
/// the frame from then on. Call it before anything else changes the window; calling it
/// again changes nothing.
pub fn no_title_bar(window: isize) -> bool {
    #[cfg(windows)]
    return on_windows::no_title_bar(window);
    #[cfg(not(windows))]
    {
        window != 0
    }
}

/// Let clicks through everywhere but these parts of the window (x, y, width, height, in
/// physical pixels from its top-left corner); Windows draws only them, so the game shows
/// in the gaps. False if the window isn't one yet.
pub fn shape(window: isize, parts: &[(i32, i32, i32, i32)]) -> bool {
    #[cfg(windows)]
    return on_windows::shape(window, parts);
    #[cfg(not(windows))]
    {
        let _ = parts;
        window != 0
    }
}

/// How opaque the window is, 255 for solid: the mini deck's See-through.
pub fn opacity(window: isize, alpha: u8) -> bool {
    #[cfg(windows)]
    return on_windows::opacity(window, alpha);
    #[cfg(not(windows))]
    {
        let _ = alpha;
        window != 0
    }
}

/// Whether clicks on this window go through to whatever is under it (the chat window
/// lets them through except while the pointer is on its strip or its corner). False if
/// the window isn't one yet.
pub fn pass_clicks(window: isize, through: bool) -> bool {
    #[cfg(windows)]
    return on_windows::pass_clicks(window, through);
    #[cfg(not(windows))]
    {
        let _ = through;
        window != 0
    }
}

/// Where the pointer is on the screen, in physical pixels, and whether the left button
/// is held. None where it can't be read (and on other systems).
pub fn pointer() -> Option<(i32, i32, bool)> {
    #[cfg(windows)]
    return on_windows::pointer();
    #[cfg(not(windows))]
    None
}

/// Keep this window out of screen and window captures, so a display capture in OBS
/// doesn't put it on stream (Windows 10 2004 and newer). False where Windows says no.
pub fn keep_off_capture(window: isize) -> bool {
    #[cfg(windows)]
    return on_windows::keep_off_capture(window);
    #[cfg(not(windows))]
    {
        window != 0
    }
}

/// The main screen's area without the taskbar: (x, y, width, height) in physical pixels.
pub fn work_area() -> Option<(i32, i32, i32, i32)> {
    #[cfg(windows)]
    return on_windows::work_area();
    #[cfg(not(windows))]
    None
}

/// Whether a window whose top-left corner is here would be on a screen that exists now
/// (a second screen may have gone). Elsewhere: yes.
pub fn on_a_screen(x: i32, y: i32) -> bool {
    #[cfg(windows)]
    return on_windows::on_a_screen(x, y);
    #[cfg(not(windows))]
    {
        let _ = (x, y);
        true
    }
}

#[cfg(windows)]
mod on_windows {
    use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Gdi::{
        CombineRgn, CreateRectRgn, DeleteObject, MonitorFromPoint, SetWindowRgn,
        MONITOR_DEFAULTTONULL, RGN_OR,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, GetWindowLongPtrW, IsWindow, SetLayeredWindowAttributes,
        SetWindowDisplayAffinity, SetWindowLongPtrW, SetWindowPos, ShowWindow,
        SystemParametersInfoW, GWL_EXSTYLE, GWL_STYLE, LWA_ALPHA, SPI_GETWORKAREA, STYLESTRUCT,
        SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_HIDE,
        SW_SHOWNOACTIVATE, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WDA_EXCLUDEFROMCAPTURE,
        WM_NCACTIVATE, WM_NCDESTROY, WM_NCPAINT, WM_STYLECHANGING, WS_CAPTION, WS_EX_LAYERED,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_MAXIMIZEBOX, WS_MINIMIZEBOX,
        WS_POPUP, WS_SYSMENU, WS_THICKFRAME,
    };

    /// How see-through a click-through window is: 235 of 255.
    const ALPHA: u8 = 235;

    pub fn keep_quiet(window: isize, click_through: bool) -> bool {
        if window == 0 {
            return false;
        }
        let hwnd = HWND(window as *mut _);
        // SAFETY: a window handle Slint's own winit window gave us, checked with IsWindow;
        // only its extended style and opacity change.
        unsafe {
            if !IsWindow(Some(hwnd)).as_bool() {
                return false;
            }
            let mut style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            style |= (WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0) as isize;
            if click_through {
                style |= (WS_EX_TRANSPARENT.0 | WS_EX_LAYERED.0) as isize;
            }
            // Hidden while the style changes, so the taskbar drops its button; shown again
            // without taking the focus.
            let _ = ShowWindow(hwnd, SW_HIDE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
            if click_through {
                let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), ALPHA, LWA_ALPHA);
            }
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        true
    }

    /// The title bar and its buttons, the edge that resizes.
    const FRAME: u32 =
        WS_CAPTION.0 | WS_THICKFRAME.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0 | WS_MAXIMIZEBOX.0;
    /// Our own number for the messages `frameless` answers.
    const FRAMELESS: usize = 0x4B5A;

    /// Answers this window's messages about its frame: the frame's style bits never come
    /// back, and there is nothing of it to draw.
    unsafe extern "system" fn frameless(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        match message {
            WM_STYLECHANGING if wparam.0 as i32 == GWL_STYLE.0 && lparam.0 != 0 => {
                // SAFETY: with this message Windows passes its own STYLESTRUCT to change.
                let style = unsafe { &mut *(lparam.0 as *mut STYLESTRUCT) };
                style.styleNew = (style.styleNew & !FRAME) | WS_POPUP.0;
                LRESULT(0)
            }
            WM_NCPAINT => LRESULT(0),
            // -1: change who is active without drawing the title bar
            WM_NCACTIVATE => unsafe { DefSubclassProc(hwnd, message, wparam, LPARAM(-1)) },
            WM_NCDESTROY => unsafe {
                let _ = RemoveWindowSubclass(hwnd, Some(frameless), FRAMELESS);
                DefSubclassProc(hwnd, message, wparam, lparam)
            },
            _ => unsafe { DefSubclassProc(hwnd, message, wparam, lparam) },
        }
    }

    pub fn no_title_bar(window: isize) -> bool {
        if window == 0 {
            return false;
        }
        let hwnd = HWND(window as *mut _);
        // SAFETY: a window handle Slint's own winit window gave us, checked with IsWindow,
        // on the thread that made it; `frameless` takes itself off when the window goes.
        unsafe {
            if !IsWindow(Some(hwnd)).as_bool()
                || !SetWindowSubclass(hwnd, Some(frameless), FRAMELESS, 0).as_bool()
            {
                return false;
            }
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            if style & FRAME as isize == 0 {
                return true;
            }
            SetWindowLongPtrW(hwnd, GWL_STYLE, style);
            SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            )
            .is_ok()
        }
    }

    pub fn shape(window: isize, parts: &[(i32, i32, i32, i32)]) -> bool {
        if window == 0 || parts.is_empty() {
            return false;
        }
        let hwnd = HWND(window as *mut _);
        // SAFETY: a window handle Slint's own winit window gave us, checked with IsWindow.
        // Each region is ours until SetWindowRgn takes the joined one; the parts are
        // deleted once joined. Windows keeps the joined region and frees it itself.
        unsafe {
            if !IsWindow(Some(hwnd)).as_bool() {
                return false;
            }
            let (x, y, w, h) = parts[0];
            let joined = CreateRectRgn(x, y, x + w, y + h);
            if joined.is_invalid() {
                return false;
            }
            for &(x, y, w, h) in &parts[1..] {
                let part = CreateRectRgn(x, y, x + w, y + h);
                if !part.is_invalid() {
                    let _ = CombineRgn(Some(joined), Some(joined), Some(part), RGN_OR);
                    let _ = DeleteObject(part.into());
                }
            }
            if SetWindowRgn(hwnd, Some(joined), true) == 0 {
                let _ = DeleteObject(joined.into());
                return false;
            }
        }
        true
    }

    pub fn opacity(window: isize, alpha: u8) -> bool {
        if window == 0 {
            return false;
        }
        let hwnd = HWND(window as *mut _);
        // SAFETY: a window handle Slint's own winit window gave us, checked with IsWindow;
        // only its layered style and opacity change.
        unsafe {
            if !IsWindow(Some(hwnd)).as_bool() {
                return false;
            }
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) | WS_EX_LAYERED.0 as isize;
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
            SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA).is_ok()
        }
    }

    pub fn pass_clicks(window: isize, through: bool) -> bool {
        if window == 0 {
            return false;
        }
        let hwnd = HWND(window as *mut _);
        // SAFETY: a window handle Slint's own winit window gave us, checked with IsWindow;
        // only its click-through style changes.
        unsafe {
            if !IsWindow(Some(hwnd)).as_bool() {
                return false;
            }
            let mut style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) | WS_EX_LAYERED.0 as isize;
            if through {
                style |= WS_EX_TRANSPARENT.0 as isize;
            } else {
                style &= !(WS_EX_TRANSPARENT.0 as isize);
            }
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
        }
        true
    }

    pub fn pointer() -> Option<(i32, i32, bool)> {
        let mut at = POINT::default();
        // SAFETY: Windows fills our own POINT; the key state is a plain read.
        unsafe {
            GetCursorPos(&mut at).ok()?;
            let held = (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0;
            Some((at.x, at.y, held))
        }
    }

    pub fn keep_off_capture(window: isize) -> bool {
        if window == 0 {
            return false;
        }
        let hwnd = HWND(window as *mut _);
        // SAFETY: a window handle Slint's own winit window gave us, checked with IsWindow;
        // only whether captures include it changes.
        unsafe {
            IsWindow(Some(hwnd)).as_bool()
                && SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE).is_ok()
        }
    }

    pub fn work_area() -> Option<(i32, i32, i32, i32)> {
        let mut area = RECT::default();
        // SAFETY: Windows fills our own RECT.
        unsafe {
            SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                Some(&mut area as *mut RECT as *mut _),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
            .ok()?;
        }
        let (width, height) = (area.right - area.left, area.bottom - area.top);
        (width > 0 && height > 0).then_some((area.left, area.top, width, height))
    }

    pub fn on_a_screen(x: i32, y: i32) -> bool {
        // A little inside the corner: the handle must be reachable
        let point = POINT {
            x: x + 24,
            y: y + 12,
        };
        // SAFETY: a plain point; Windows only looks it up.
        !unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONULL) }.is_invalid()
    }
}
