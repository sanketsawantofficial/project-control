//! The real Windows calls, run on a Windows computer (plan 8.16): GitHub's Windows
//! computer runs these with `cargo test --workspace`, and so does any Windows PC. They set
//! and free a shortcut and press it, put the tray icon up and take it down, send media
//! keys, let Windows snap and maximise a test window through the app's own title bar, and
//! check the mini deck's window never takes the focus. VoiceMeeter and app volume take
//! their "not installed" and "nothing plays" paths. A test that needs a sound device is
//! skipped when there is none, and says why: GitHub's computer has no microphone, so
//! Mic mute stays an owner test.
#![cfg(windows)]

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use deck_system::{
    apps, float, frame, hotkeys, laptop, load, mic, tray, usage, voicemeeter, volume,
};
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetForegroundWindow,
    GetLayeredWindowAttributes, GetWindowLongPtrW, IsWindow, IsWindowVisible, IsZoomed,
    PostMessageW, RegisterClassW, SendMessageW, ShowWindow, CW_USEDEFAULT, GWL_EXSTYLE, HTCAPTION,
    HTCLIENT, HTLEFT, HTMAXBUTTON, LAYERED_WINDOW_ATTRIBUTES_FLAGS, SW_SHOWNOACTIVATE,
    WINDOW_EX_STYLE, WM_APP, WM_LBUTTONUP, WM_NCHITTEST, WM_NCLBUTTONUP, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_OVERLAPPEDWINDOW,
};

/// The Panic shortcut, as the app asks for it.
const PANIC: &str = "Ctrl+Alt+P";

/// Wait for something Windows does a moment later, a few seconds at most.
fn soon(mut done: impl FnMut() -> bool) -> bool {
    let until = Instant::now() + Duration::from_secs(3);
    while Instant::now() < until {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    done()
}

unsafe extern "system" fn plain(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: Windows' own handling for a test window
    unsafe { DefWindowProcW(window, message, w, l) }
}

/// A plain test window of this thread's own, shown without taking the focus.
fn test_window() -> HWND {
    // SAFETY: a class and window of our own; a second test registering the class again
    // gets an error, which is fine, because the class is already there.
    unsafe {
        let instance = GetModuleHandleW(None).ok().map(|h| h.into());
        let class = WNDCLASSW {
            lpfnWndProc: Some(plain),
            hInstance: instance.unwrap_or_default(),
            lpszClassName: w!("DeckSystemTestWindow"),
            ..Default::default()
        };
        RegisterClassW(&class);
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("DeckSystemTestWindow"),
            w!("Deck system test window"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            800,
            600,
            None,
            None,
            instance,
            None,
        )
        .expect("Windows made the test window");
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
        window
    }
}

fn handle(window: HWND) -> isize {
    window.0 as isize
}

fn extended_style(window: HWND) -> u32 {
    // SAFETY: a plain read of our own window's style
    unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 }
}

/// The PC number keys: Windows says how busy the processor is and how much memory is used,
/// the second look right after costs nothing, and the next one reads again.
#[test]
fn windows_says_how_busy_the_pc_is() {
    let first = load::now();
    let processor = first.cpu.expect("Windows says the processor's figure");
    assert!((0.0..=100.0).contains(&processor), "{processor}%");
    assert!(first.memory_used_mb > 100.0 && first.memory_used_mb < first.memory_total_mb);
    assert!(first.gpu.is_none_or(|gpu| (0.0..=100.0).contains(&gpu)));
    let started = Instant::now();
    assert_eq!(load::now(), first, "shared");
    assert!(
        started.elapsed() < Duration::from_millis(50),
        "no second read"
    );
    std::thread::sleep(Duration::from_millis(1600));
    assert!(load::now().cpu.is_some());
}

#[test]
fn a_shortcut_is_set_pressed_and_freed() {
    let (pressed, heard) = mpsc::channel::<String>();
    let pressed = Mutex::new(pressed);
    let on_press: hotkeys::OnPress = Arc::new(move |name: &str| {
        let _ = pressed.lock().unwrap().send(name.to_string());
    });
    let held = hotkeys::hold(&[PANIC], on_press)
        .unwrap_or_else(|taken| panic!("{taken} is held by another app on this computer"));

    // While we hold it, nobody else can have it
    let again = hotkeys::hold(&[PANIC], Arc::new(|_: &str| {}));
    assert_eq!(again.err().as_deref(), Some(PANIC));

    // Pressed as a person would, it reaches the app
    laptop::hotkey("ctrl+alt+p").expect("Windows took the keys");
    assert_eq!(
        heard.recv_timeout(Duration::from_secs(3)).as_deref(),
        Ok(PANIC),
        "pressing Ctrl+Alt+P didn't reach the app"
    );

    // Dropped, it is free for another app
    drop(held);
    let freed = hotkeys::hold(&[PANIC], Arc::new(|_: &str| {}));
    assert!(freed.is_ok(), "Ctrl+Alt+P wasn't freed: {:?}", freed.err());
}

/// Meet's chat and Chat on your screen are both Ctrl+Alt+C: a key meant for Meet gets past
/// the app's own shortcut, which works again right after.
#[test]
fn a_shortcut_the_app_holds_is_let_through_to_the_app_in_front() {
    const CHAT: &str = "Ctrl+Alt+Shift+F11";
    let (pressed, heard) = mpsc::channel::<String>();
    let pressed = Mutex::new(pressed);
    let on_press: hotkeys::OnPress = Arc::new(move |name: &str| {
        let _ = pressed.lock().unwrap().send(name.to_string());
    });
    // Beside another one, so the right one of the two is let go
    let _held = hotkeys::hold(&["Ctrl+Alt+Shift+F10", CHAT], on_press)
        .unwrap_or_else(|taken| panic!("{taken} is held by another app on this computer"));
    let moment = Duration::from_millis(500);

    laptop::hotkey("ctrl+alt+shift+f11").expect("Windows took the keys");
    assert_eq!(
        heard.recv_timeout(Duration::from_secs(3)).as_deref(),
        Ok(CHAT),
        "a plain press comes back to the app"
    );
    for _ in 0..3 {
        laptop::hotkey_in_app("ctrl+alt+shift+f11").expect("Windows took the keys");
        assert!(
            heard.recv_timeout(moment).is_err(),
            "the app took a press meant for another"
        );
        // Ours again: nobody else can have it, and pressing it reaches us
        assert!(hotkeys::hold(&[CHAT], Arc::new(|_: &str| {})).is_err());
        laptop::hotkey("ctrl+alt+shift+f11").expect("Windows took the keys");
        assert_eq!(
            heard.recv_timeout(Duration::from_secs(3)).as_deref(),
            Ok(CHAT)
        );
    }
    // While it's let go, anyone could take it: so it really is free
    hotkeys::let_through(CHAT, || {
        hotkeys::hold(&[CHAT], Arc::new(|_: &str| {})).map(drop)
    })
    .expect("free for the moment of the press");
    // A shortcut nobody here holds is simply pressed
    assert_eq!(
        hotkeys::let_through("ctrl+alt+shift+f12", || Ok(())),
        Ok(())
    );
}

#[test]
fn a_shortcut_that_cant_be_read_is_refused_before_windows_is_asked() {
    assert!(hotkeys::hold(&["Shift+P"], Arc::new(|_: &str| {})).is_err());
    assert!(hotkeys::hold(&["Ctrl+Alt"], Arc::new(|_: &str| {})).is_err());
}

/// Years of meetings are a few MB, and the next one can be at the very end of the file.
#[test]
fn a_whole_calendar_is_read_however_long() {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/basic.ics", listener.local_addr().unwrap());
    let old = "BEGIN:VEVENT\r\nSUMMARY:Caf\u{e9}\r\nEND:VEVENT\r\n".repeat(60_000);
    let text = format!("BEGIN:VCALENDAR\r\n{old}SUMMARY:The last one\r\nEND:VCALENDAR\r\n");
    let sent = text.clone();
    let serving = std::thread::spawn(move || {
        let (mut to, _) = listener.accept().unwrap();
        let _ = to.read(&mut [0; 4096]);
        let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", sent.len());
        to.write_all(head.as_bytes()).unwrap();
        to.write_all(sent.as_bytes()).unwrap();
    });
    let read = deck_system::startup::fetch_calendar(&url).expect("the calendar was read");
    serving.join().unwrap();
    assert!(read == text, "{} of {} bytes", read.len(), text.len());
}

#[test]
fn efficiency_mode_goes_on_and_off() {
    use deck_system::rest;
    assert!(!rest::is_resting());
    assert!(rest::set(true), "Windows takes Efficiency mode");
    assert!(rest::is_resting(), "the lowest priority while resting");
    assert!(rest::set(false));
    assert!(!rest::is_resting(), "and full speed again");
}

#[test]
fn the_tray_icon_comes_answers_a_click_and_goes() {
    let (chose, heard) = mpsc::channel::<tray::Choice>();
    let chose = Mutex::new(chose);
    let icon = tray::Tray::show("Deck system test", "Test icon", move |choice| {
        let _ = chose.lock().unwrap().send(choice);
    })
    .expect("Windows showed the tray icon");
    let window = HWND(icon.window() as *mut _);
    // SAFETY: a plain check of a handle
    assert!(unsafe { IsWindow(Some(window)) }.as_bool());

    // A click on the icon opens the app, as Windows reports one (WM_APP + 1 is the icon's)
    // SAFETY: a message to the icon's own window
    unsafe {
        PostMessageW(
            Some(window),
            WM_APP + 1,
            WPARAM(0),
            LPARAM(WM_LBUTTONUP as isize),
        )
        .expect("the message was posted");
    }
    assert_eq!(
        heard.recv_timeout(Duration::from_secs(3)),
        Ok(tray::Choice::Open)
    );

    // A silent pop-up by the clock doesn't fail or block
    icon.alert("Deck system test", "A test pop-up");

    // Dropped, the icon and its window go
    drop(icon);
    // SAFETY: a plain check of a handle
    assert!(
        soon(|| !unsafe { IsWindow(Some(window)) }.as_bool()),
        "the tray icon's window stayed"
    );
}

#[test]
fn media_keys_and_shortcuts_reach_windows() {
    // Up then down, so the computer's volume ends where it was
    laptop::media("volume_up").expect("Windows took Volume up");
    laptop::media("volume_down").expect("Windows took Volume down");
    assert!(laptop::media("louder").is_err());
    assert!(laptop::hotkey("ctrl+").is_err());
}

#[test]
fn the_apps_bar_lets_windows_snap_and_maximise_a_test_window() {
    let window = test_window();
    let bar = frame::Bar {
        height: 40.0,
        controls: vec![(10.0, 110.0)],
        maximize: Some((600.0, 650.0)),
    };
    let taken = frame::take_over(handle(window), Box::new(move || Some(bar.clone())), {
        Box::new(|_| {})
    });
    assert!(taken, "the bar didn't take over the test window");

    // SAFETY: plain reads and messages to our own window, on its own thread
    let at = |x: f32, y: f32| unsafe {
        let scale = GetDpiForWindow(window).max(96) as f32 / 96.0;
        let mut point = POINT {
            x: (x * scale) as i32,
            y: (y * scale) as i32,
        };
        assert!(ClientToScreen(window, &mut point).as_bool());
        let place = ((point.y as u32 & 0xFFFF) << 16) | (point.x as u32 & 0xFFFF);
        SendMessageW(window, WM_NCHITTEST, None, Some(LPARAM(place as isize))).0 as u32
    };
    // The bar's empty space is the caption, which Windows drags and snaps
    assert_eq!(at(300.0, 20.0), HTCAPTION);
    // The maximise button is Windows' own, so Windows 11 shows Snap layouts over it
    assert_eq!(at(620.0, 20.0), HTMAXBUTTON);
    // The app's own buttons and the page stay the app's
    assert_eq!(at(50.0, 20.0), HTCLIENT);
    assert_eq!(at(300.0, 300.0), HTCLIENT);
    // The edge resizes
    assert_eq!(at(2.0, 300.0), HTLEFT);

    // Clicking our maximise button maximises the window, and again restores it
    let click = || {
        // SAFETY: a message to our own window, on its own thread
        unsafe {
            SendMessageW(
                window,
                WM_NCLBUTTONUP,
                Some(WPARAM(HTMAXBUTTON as usize)),
                Some(LPARAM(0)),
            )
        };
    };
    click();
    // SAFETY: plain reads of our own window
    assert!(unsafe { IsZoomed(window) }.as_bool(), "it didn't maximise");
    click();
    assert!(!unsafe { IsZoomed(window) }.as_bool(), "it didn't restore");

    assert!(!frame::take_over(0, Box::new(|| None), Box::new(|_| {})));
    // SAFETY: our own window; the bar lets go of it as it goes
    unsafe { DestroyWindow(window).expect("the test window went") };
}

#[test]
fn the_mini_decks_window_never_takes_the_focus() {
    let window = test_window();
    assert!(float::keep_quiet(handle(window), false));
    let style = extended_style(window);
    assert_ne!(style & WS_EX_NOACTIVATE.0, 0, "it could take the focus");
    assert_ne!(style & WS_EX_TOOLWINDOW.0, 0, "it has a taskbar button");
    assert_eq!(style & WS_EX_TRANSPARENT.0, 0, "clicks go through it");
    // SAFETY: plain reads of windows
    unsafe {
        assert!(IsWindowVisible(window).as_bool(), "it was hidden");
        assert_ne!(GetForegroundWindow(), window, "it took the focus");
    }

    // Click-through: clicks pass to the window under it, and it is a little see-through
    assert!(float::keep_quiet(handle(window), true));
    let style = extended_style(window);
    assert_ne!(style & WS_EX_TRANSPARENT.0, 0);
    assert_ne!(style & WS_EX_LAYERED.0, 0);
    let mut alpha = 0u8;
    let mut flags = LAYERED_WINDOW_ATTRIBUTES_FLAGS(0);
    // SAFETY: plain reads of our own window
    unsafe {
        GetLayeredWindowAttributes(window, None, Some(&mut alpha), Some(&mut flags))
            .expect("Windows said how see-through it is");
        assert_ne!(GetForegroundWindow(), window, "it took the focus");
    }
    assert_eq!(alpha, 235);

    assert!(float::opacity(handle(window), 128));
    assert!(float::shape(
        handle(window),
        &[(0, 0, 50, 50), (60, 0, 50, 50)]
    ));
    assert!(!float::shape(handle(window), &[]));
    assert!(!float::keep_quiet(0, false));

    let (x, y, width, height) = float::work_area().expect("Windows gave its work area");
    assert!(width > 0 && height > 0);
    assert!(float::on_a_screen(x, y));
    assert!(!float::on_a_screen(-100_000, -100_000));
    // SAFETY: our own window
    unsafe { DestroyWindow(window).expect("the test window went") };
}

#[test]
fn voicemeeter_says_when_it_isnt_installed() {
    let installed = ["ProgramFiles(x86)", "ProgramFiles"]
        .iter()
        .filter_map(std::env::var_os)
        .any(|folder| {
            std::path::Path::new(&folder)
                .join(r"VB\Voicemeeter\VoicemeeterRemote64.dll")
                .exists()
        });
    assert!(voicemeeter::change("Strip[0]", "louder").is_err());
    if installed {
        eprintln!("skipped: VoiceMeeter is installed here, so its not-installed path can't run");
        return;
    }
    assert_eq!(
        voicemeeter::change("Strip[0]", "mute"),
        Err("VoiceMeeter isn't installed on this PC".to_string())
    );
    // Its check (plan 9.8) leaves it out, so nobody is told about an app they don't have
    assert_eq!(voicemeeter::look(), None);
}

#[test]
fn app_volume_finds_nothing_for_a_program_that_plays_nothing() {
    // With or without a speaker: no sound of this program, so nothing changes
    assert_eq!(
        volume::app_volume("no-such-program-krez-test.exe", "up"),
        Ok(None)
    );
    assert_eq!(
        volume::app_volume("no-such-program-krez-test.exe", "mute"),
        Ok(None)
    );
    assert!(volume::app_volume("obs64.exe", "louder").is_err());
}

#[test]
fn the_microphone_is_read_without_being_changed() {
    let Some(_muted) = mic::muted() else {
        eprintln!(
            "skipped: this computer has no microphone, so Mic mute stays an owner test \
             (docs/try-the-app.md)"
        );
        return;
    };
    let level = mic::level().expect("a microphone that has a mute switch has a meter");
    assert!((0.0..=1.0).contains(&level), "level {level}");
    assert!(mic::microphone("louder").is_err());
}

#[test]
fn this_programs_own_name_memory_and_time_are_read() {
    let me = std::env::current_exe().unwrap();
    let name = me.file_name().unwrap().to_string_lossy().to_lowercase();
    assert_eq!(apps::program_of_process(std::process::id()), name);
    assert_eq!(apps::program_of_process(u32::MAX - 3), "");

    let (_cpu_ms, memory, processors) = usage::own().expect("Windows gave this app's usage");
    assert!(memory > 0);
    assert!(processors > 0);

    assert!(laptop::start_menu_folders().iter().any(|f| f.exists()));
    assert_eq!(laptop::program_of_shortcut(r"C:\not-a-shortcut.txt"), None);
}
