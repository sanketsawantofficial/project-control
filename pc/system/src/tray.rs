//! The app's icon in the Windows tray (by the clock): click it to open the window; its
//! menu has Open, Panic, Undo, the mini deck, the mic light and Quit. It also pops up alerts, silently. Closing the window keeps the app here, so phones and
//! Ctrl+Alt+P keep working.

/// What the person chose from the tray.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Open,
    Panic,
    Undo,
    /// Show or hide the mini deck.
    MiniDeck,
    /// Turn the mic light on (always) or off.
    MicLight,
    Quit,
}

/// The menu, top to bottom: (command id, words, choice). The words come from the app.
pub fn menu(app_name: &str) -> [(usize, String, Choice); MENU_ITEMS] {
    [
        (1, format!("Open {app_name}"), Choice::Open),
        (2, "Panic: hide the stream".to_string(), Choice::Panic),
        (3, "Undo: put back what Panic hid".to_string(), Choice::Undo),
        (4, "Mini deck: show or hide".to_string(), Choice::MiniDeck),
        (5, "Mic light: on or off".to_string(), Choice::MicLight),
        (6, format!("Quit {app_name}"), Choice::Quit),
    ]
}

/// How many lines the menu has.
pub const MENU_ITEMS: usize = 6;

/// The words shown when the pointer rests on the icon, as Windows takes them: at most
/// 127 UTF-16 units, then a zero.
pub fn hover_text(text: &str) -> [u16; 128] {
    wide(text)
}

/// Words as Windows takes them in a fixed box of `N` UTF-16 units: cut to fit, then a
/// zero. An alert's title gets 64, its words 256.
pub fn wide<const N: usize>(text: &str) -> [u16; N] {
    let mut wide = [0u16; N];
    for (slot, unit) in wide.iter_mut().zip(text.encode_utf16().take(N - 1)) {
        *slot = unit;
    }
    wide
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_names_the_app_and_panic_is_plain() {
        let items = menu("Deck");
        assert_eq!(items[0].1, "Open Deck");
        assert_eq!(items[1].2, Choice::Panic);
        assert_eq!(items[2].2, Choice::Undo);
        assert_eq!(items[3].2, Choice::MiniDeck);
        assert_eq!(items[4].2, Choice::MicLight);
        assert_eq!(items[5].1, "Quit Deck");
        let ids: Vec<usize> = items.iter().map(|i| i.0).collect();
        assert_eq!(
            ids,
            [1, 2, 3, 4, 5, 6],
            "ids are never 0, which means nothing chosen"
        );
    }

    #[test]
    fn hover_text_is_cut_to_fit_and_ends_in_zero() {
        let long = "x".repeat(300);
        let wide = hover_text(&long);
        assert_eq!(wide[126], 'x' as u16);
        assert_eq!(wide[127], 0);
        assert_eq!(hover_text("Hi")[2], 0);
        let title: [u16; 64] = super::wide(&"y".repeat(100));
        assert_eq!(title[62], 'y' as u16);
        assert_eq!(title[63], 0);
    }
}

#[cfg(windows)]
pub use on_windows::Tray;

#[cfg(windows)]
mod on_windows {
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex, OnceLock};
    use std::thread;

    use windows::core::{w, HSTRING};
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIIF_NOSOUND,
        NIIF_WARNING, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
        DispatchMessageW, GetCursorPos, GetMessageW, LoadIconW, PostMessageW, PostQuitMessage,
        RegisterClassW, SetForegroundWindow, TrackPopupMenu, HWND_MESSAGE, IDI_APPLICATION,
        MF_STRING, MSG, TPM_RETURNCMD, TPM_RIGHTBUTTON, WINDOW_EX_STYLE, WM_APP, WM_CLOSE,
        WM_CONTEXTMENU, WM_DESTROY, WM_LBUTTONUP, WM_RBUTTONUP, WNDCLASSW, WS_OVERLAPPED,
    };

    use super::{hover_text, menu, wide, Choice, MENU_ITEMS};

    /// Windows calls this message when something happens to the icon.
    const ICON_MESSAGE: u32 = WM_APP + 1;
    /// The pop-up by the clock was clicked (NIN_BALLOONUSERCLICK).
    const POPUP_CLICKED: u32 = 0x0405;

    /// The file the last pop-up offers to show, if it offers one.
    static SHOWING: Mutex<Option<String>> = Mutex::new(None);

    type OnChoice = Arc<dyn Fn(Choice) + Send + Sync>;

    struct Shared {
        on_choice: OnChoice,
        menu: [(usize, String, Choice); MENU_ITEMS],
        hover: String,
    }

    /// The one tray icon: Windows' window procedure can't carry it, so it lives here.
    static SHARED: OnceLock<Shared> = OnceLock::new();

    /// The icon, while it lives. Dropping it takes the icon away.
    pub struct Tray {
        window: isize,
    }

    impl Tray {
        /// Put the icon in the tray. `on_choice` runs on the tray's own thread.
        pub fn show(
            app_name: &str,
            hover: &str,
            on_choice: impl Fn(Choice) + Send + Sync + 'static,
        ) -> Result<Tray, String> {
            let shared = Shared {
                on_choice: Arc::new(on_choice),
                menu: menu(app_name),
                hover: hover.to_string(),
            };
            SHARED
                .set(shared)
                .map_err(|_| "The tray icon is already there".to_string())?;
            let (answer, answered) = mpsc::channel();
            thread::Builder::new()
                .name("tray".into())
                .spawn(move || run(answer))
                .map_err(|e| e.to_string())?;
            let window = answered
                .recv()
                .map_err(|_| "Windows didn't answer".to_string())??;
            Ok(Tray { window })
        }

        /// The icon's hidden window, which Windows tells about clicks: tests click the
        /// icon through it (plan 8.16).
        pub fn window(&self) -> isize {
            self.window
        }

        /// Pop up a warning by the clock, without a sound: OBS could broadcast one.
        pub fn alert(&self, title: &str, words: &str) {
            self.pop_up(title, words, None);
        }

        /// Pop up news by the clock, without a sound; a click shows `file` in its folder.
        pub fn alert_file(&self, title: &str, words: &str, file: &str) {
            self.pop_up(title, words, Some(file));
        }

        fn pop_up(&self, title: &str, words: &str, file: Option<&str>) {
            if let Ok(mut showing) = SHOWING.lock() {
                *showing = file.filter(|file| !file.is_empty()).map(str::to_string);
            }
            let mut data = icon_data(HWND(self.window as *mut _));
            data.uFlags = NIF_INFO;
            data.szInfoTitle = wide(title);
            data.szInfo = wide(words);
            let kind = if file.is_some() {
                NIIF_INFO
            } else {
                NIIF_WARNING
            };
            data.dwInfoFlags = kind | NIIF_NOSOUND;
            // SAFETY: our own icon's window and id; Windows copies the words.
            let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
        }
    }

    impl Drop for Tray {
        fn drop(&mut self) {
            // SAFETY: the tray's own window; WM_CLOSE ends its thread after removing the icon.
            let _ = unsafe {
                PostMessageW(
                    Some(HWND(self.window as *mut _)),
                    WM_CLOSE,
                    WPARAM(0),
                    LPARAM(0),
                )
            };
        }
    }

    fn icon_data(window: HWND) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: 1,
            ..Default::default()
        }
    }

    fn run(answer: mpsc::Sender<Result<isize, String>>) {
        // SAFETY: a hidden, message-only window of our own class, on this thread, with
        // its message loop below; every handle comes from Windows.
        unsafe {
            let instance = GetModuleHandleW(None).ok().map(|h| h.into());
            let class = WNDCLASSW {
                lpfnWndProc: Some(procedure),
                hInstance: instance.unwrap_or_default(),
                lpszClassName: w!("DeckTrayWindow"),
                ..Default::default()
            };
            RegisterClassW(&class);
            let Ok(window) = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("DeckTrayWindow"),
                w!(""),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                instance,
                None,
            ) else {
                let _ = answer.send(Err("Windows didn't make the tray icon".into()));
                return;
            };
            let shared = SHARED.get().expect("set before the thread starts");
            let mut data = icon_data(window);
            data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            data.uCallbackMessage = ICON_MESSAGE;
            // The app's own icon (resource 1, built in by pc/app/build.rs), or Windows'.
            data.hIcon = LoadIconW(instance, windows::core::PCWSTR(1 as _))
                .or_else(|_| LoadIconW(None, IDI_APPLICATION))
                .unwrap_or_default();
            data.szTip = hover_text(&shared.hover);
            if !Shell_NotifyIconW(NIM_ADD, &data).as_bool() {
                let _ = DestroyWindow(window);
                let _ = answer.send(Err("Windows didn't show the tray icon".into()));
                return;
            }
            let _ = answer.send(Ok(window.0 as isize));
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).0 > 0 {
                DispatchMessageW(&message);
            }
        }
    }

    unsafe extern "system" fn procedure(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let Some(shared) = SHARED.get() else {
            return DefWindowProcW(window, message, wparam, lparam);
        };
        match message {
            ICON_MESSAGE => {
                let what = (lparam.0 & 0xFFFF) as u32;
                if what == POPUP_CLICKED {
                    let file = SHOWING.lock().ok().and_then(|mut showing| showing.take());
                    match file {
                        Some(file) => show_in_folder(&file),
                        None => (shared.on_choice)(Choice::Open),
                    }
                } else if what == WM_LBUTTONUP {
                    (shared.on_choice)(Choice::Open);
                } else if what == WM_RBUTTONUP || what == WM_CONTEXTMENU {
                    if let Some(choice) = show_menu(window, shared) {
                        (shared.on_choice)(choice);
                    }
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = Shell_NotifyIconW(NIM_DELETE, &icon_data(window));
                let _ = DestroyWindow(window);
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(window, message, wparam, lparam),
        }
    }

    /// File Explorer, with the clip picked: the same as After the stream's Show.
    fn show_in_folder(file: &str) {
        let _ = crate::laptop::show_file(file);
    }

    /// The right-click menu, where the pointer is. The chosen item, if any.
    unsafe fn show_menu(window: HWND, shared: &Shared) -> Option<Choice> {
        let popup = CreatePopupMenu().ok()?;
        for (id, words, _) in &shared.menu {
            let _ = AppendMenuW(popup, MF_STRING, *id, &HSTRING::from(words.as_str()));
        }
        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        // Windows closes the menu on a click elsewhere only if our window is in front.
        let _ = SetForegroundWindow(window);
        let picked = TrackPopupMenu(
            popup,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            at.x,
            at.y,
            None,
            window,
            None,
        );
        let _ = DestroyMenu(popup);
        let picked = picked.0 as usize;
        shared
            .menu
            .iter()
            .find(|(id, _, _)| *id == picked)
            .map(|(_, _, choice)| *choice)
    }
}
