//! What a key can do to the PC itself on Windows: press a shortcut or a media key, type
//! text, open a program or a website, lock the PC. These only send; nothing is read.

use std::mem::size_of;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FILENAME, SND_NODEFAULT};
use windows::Win32::Media::Multimedia::mciSendStringW;
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC, VIRTUAL_KEY,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::keys;

/// A key by its code, down or up. It carries the keyboard's own scan code too, since many
/// games read that and not the key's name.
fn named_key(code: u32, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    // SAFETY: plain numbers; 0 when the keyboard has no such key, which Windows ignores.
    let scan = unsafe { MapVirtualKeyW(code, MAPVK_VK_TO_VSC) };
    key(code as u16, scan as u16, flags | extended(code))
}

fn key(code: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(code),
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn send(inputs: &[INPUT]) -> Result<(), String> {
    // SAFETY: a slice of fully built INPUTs, with their true size.
    let sent = unsafe { SendInput(inputs, size_of::<INPUT>() as i32) };
    if sent as usize == inputs.len() {
        Ok(())
    } else {
        Err("Windows didn't take the keys. An app running as administrator may be in front.".into())
    }
}

/// The arrows, Home, End, Page Up and Down, Insert, Delete and Win are "extended" keys:
/// without the flag Windows may read an arrow as the number pad's.
fn extended(code: u32) -> KEYBD_EVENT_FLAGS {
    if matches!(code, 0x21..=0x28 | 0x2D | 0x2E | 0x5B) {
        KEYEVENTF_EXTENDEDKEY
    } else {
        KEYBD_EVENT_FLAGS(0)
    }
}

/// Press these keys down in order, then let them go in reverse.
pub(crate) fn press_codes(codes: &[u32]) -> Result<(), String> {
    let mut inputs: Vec<INPUT> = codes
        .iter()
        .map(|c| named_key(*c, KEYBD_EVENT_FLAGS(0)))
        .collect();
    inputs.extend(codes.iter().rev().map(|c| named_key(*c, KEYEVENTF_KEYUP)));
    send(&inputs)
}

/// Hold "ctrl+alt" down, in order (a macro's Hold keys down step, plan 9.4).
pub fn keys_down(text: &str) -> Result<(), String> {
    let codes = keys::hold_order(text)?;
    let inputs: Vec<INPUT> = codes
        .iter()
        .map(|c| named_key(*c, KEYBD_EVENT_FLAGS(0)))
        .collect();
    send(&inputs)
}

/// Let them go, last first.
pub fn keys_up(text: &str) -> Result<(), String> {
    let codes = keys::hold_order(text)?;
    let inputs: Vec<INPUT> = codes
        .iter()
        .rev()
        .map(|c| named_key(*c, KEYEVENTF_KEYUP))
        .collect();
    send(&inputs)
}

/// "ctrl+shift+m".
pub fn hotkey(text: &str) -> Result<(), String> {
    press_codes(&keys::press_order(text)?)
}

/// The same for the app in front, even when it's a shortcut this app holds itself.
pub fn hotkey_in_app(text: &str) -> Result<(), String> {
    crate::hotkeys::let_through(text, || hotkey(text))
}

/// "play_pause", "next", "volume_up" and the rest of `MEDIA_KEYS`.
pub fn media(name: &str) -> Result<(), String> {
    let code = keys::media_key(name).ok_or_else(|| format!("'{name}' isn't a media key"))?;
    press_codes(&[code])
}

/// Type text into the app in front, as if typed, letter by letter.
pub fn type_text(text: &str) -> Result<(), String> {
    let inputs: Vec<INPUT> = text
        .encode_utf16()
        .flat_map(|unit| {
            [
                key(0, unit, KEYEVENTF_UNICODE),
                key(0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP),
            ]
        })
        .collect();
    send(&inputs)
}

pub fn lock() -> Result<(), String> {
    // SAFETY: no arguments.
    unsafe { LockWorkStation() }.map_err(|_| "Windows didn't lock".to_string())
}

/// Sleep, restart or turn off, now. No wait is given to Windows' own shutdown program: with
/// one it closes every program by force, and unsaved work would be lost.
pub fn power(what: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use windows::Win32::System::Power::SetSuspendState;
    const NO_WINDOW: u32 = 0x0800_0000;
    let job = match what {
        "sleep" => {
            // SAFETY: plain booleans: sleep, not hibernate; ask programs; wake timers stay.
            return if unsafe { SetSuspendState(false, false, false) } {
                Ok(())
            } else {
                Err("Windows didn't go to sleep: this PC may not allow it.".into())
            };
        }
        "restart" => "/r",
        _ => "/s",
    };
    let folder = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let program = std::path::Path::new(&folder).join("System32\\shutdown.exe");
    let done = std::process::Command::new(program)
        .args([job, "/t", "0"])
        .creation_flags(NO_WINDOW)
        .status();
    if done.is_ok_and(|status| status.success()) {
        Ok(())
    } else {
        Err("Windows didn't take that. Use the Start menu.".into())
    }
}

/// This user's Pictures folder, wherever Windows keeps it (OneDrive moves it).
pub fn pictures_folder() -> Option<std::path::PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Pictures, SHGetKnownFolderPath, KF_FLAG_DEFAULT};
    // SAFETY: Windows makes the string and we free it once, after reading it.
    unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_Pictures, KF_FLAG_DEFAULT, None).ok()?;
        let text = path.to_string().ok();
        CoTaskMemFree(Some(path.0 as *const _));
        text.map(std::path::PathBuf::from)
    }
}

/// Open a program, a file or a website, as a double-click would.
fn open(target: &str) -> Result<(), String> {
    let target = HSTRING::from(target);
    // SAFETY: wide strings that live until the call returns.
    let done = unsafe {
        ShellExecuteW(
            None,
            &HSTRING::from("open"),
            &target,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // Above 32 means it opened (Windows' own rule for ShellExecute)
    if done.0 as isize > 32 {
        Ok(())
    } else {
        Err("Windows couldn't open it. Check the path still exists.".into())
    }
}

pub fn open_app(path: &str) -> Result<(), String> {
    if path.trim().is_empty() {
        return Err("This key has no program".into());
    }
    open(path.trim())
}

pub fn open_website(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("Websites must start with https://".into());
    }
    open(url)
}

/// The name Windows' MCI player knows the last sound by, so the next one stops it.
const SOUND: &str = "deck_sound";

/// Play a sound file on this PC's speakers: .wav with Windows' own player, MP3 and the
/// rest with its MCI player. A new sound stops the last one. Nothing is recorded.
pub fn play_sound(file: &str) -> Result<(), String> {
    let path = std::path::Path::new(file);
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if !path.is_file() {
        return Err(format!("{name} isn't there any more"));
    }
    let mci = |command: &str| {
        // SAFETY: a wide string that lives until the call returns; no reply wanted.
        unsafe { mciSendStringW(&HSTRING::from(command), None, None) }
    };
    mci(&format!("close {SOUND}"));
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("wav"))
    {
        // SAFETY: a wide string that lives until the call returns; played in the background.
        let played = unsafe {
            PlaySoundW(
                &HSTRING::from(file),
                None,
                SND_FILENAME | SND_ASYNC | SND_NODEFAULT,
            )
        };
        return if played.as_bool() {
            Ok(())
        } else {
            Err(format!("Windows couldn't play {name}"))
        };
    }
    if file.contains('"') {
        return Err("That sound's file name has a quote mark in it. Rename it.".into());
    }
    for command in [
        format!("open \"{file}\" type mpegvideo alias {SOUND}"),
        format!("play {SOUND}"),
    ] {
        if mci(&command) != 0 {
            return Err(format!(
                "Windows couldn't play {name}. Try a .wav or .mp3 file."
            ));
        }
    }
    Ok(())
}

/// Stop the sound a key plays, if it still does.
pub fn stop_sound() {
    // SAFETY: a wide string that lives until the call returns, and no sound at all.
    unsafe {
        mciSendStringW(&HSTRING::from(format!("close {SOUND}")), None, None);
        let _ = PlaySoundW(PCWSTR::null(), None, SND_ASYNC);
    }
}

/// File Explorer, with the file picked. The path is passed as one argument without a
/// shell; Windows paths can't hold a quote.
pub fn show_file(path: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    if path.trim().is_empty() || path.contains('"') {
        return Err("OBS didn't say where it saved this clip.".into());
    }
    if !std::path::Path::new(path).exists() {
        return Err("That clip isn't there any more: it was moved or deleted.".into());
    }
    std::process::Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{path}\""))
        .spawn()
        .map(|_| ())
        .map_err(|_| "Windows didn't open the folder.".into())
}

/// Put text on the clipboard as Unicode text, as Ctrl+C would.
pub fn copy_text(text: &str) -> Result<(), String> {
    use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Ole::CF_UNICODETEXT;

    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    let failed = || "Windows didn't take the text. Try Copy again.".to_string();
    // SAFETY: the clipboard is opened and closed here; the memory block is the size of
    // `wide` and is written only while locked. Once SetClipboardData takes it, Windows
    // owns it; only if that fails is it freed here.
    unsafe {
        OpenClipboard(None).map_err(|_| failed())?;
        let done = (|| {
            EmptyClipboard().map_err(|_| failed())?;
            let block: HGLOBAL =
                GlobalAlloc(GMEM_MOVEABLE, wide.len() * size_of::<u16>()).map_err(|_| failed())?;
            let target = GlobalLock(block) as *mut u16;
            if target.is_null() {
                let _ = GlobalFree(Some(block));
                return Err(failed());
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), target, wide.len());
            let _ = GlobalUnlock(block);
            if SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(block.0))).is_err() {
                let _ = GlobalFree(Some(block));
                return Err(failed());
            }
            Ok(())
        })();
        let _ = CloseClipboard();
        done
    }
}

/// The Start menu's folders: everyone's, then this user's.
pub fn start_menu_folders() -> Vec<std::path::PathBuf> {
    ["ProgramData", "APPDATA"]
        .iter()
        .filter_map(std::env::var_os)
        .map(|root| {
            std::path::PathBuf::from(root)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
        })
        .collect()
}

/// The program a shortcut (.lnk) starts, like "spotify.exe", as Windows reads it. `None`
/// for anything else, or a shortcut that names no program.
pub fn program_of_shortcut(path: &str) -> Option<String> {
    use windows::core::Interface;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED, STGM_READ,
    };
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

    if !path.to_lowercase().ends_with(".lnk") {
        return None;
    }
    let mut target = [0u16; 1024];
    // SAFETY: COM for this thread, undone below; a buffer of ours with its true size.
    let read = unsafe {
        let started = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let read = (|| -> windows::core::Result<()> {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let file: IPersistFile = link.cast()?;
            file.Load(&HSTRING::from(path), STGM_READ)?;
            link.GetPath(&mut target, std::ptr::null_mut(), 0)
        })();
        if started {
            CoUninitialize();
        }
        read
    };
    read.ok()?;
    let end = target.iter().position(|&c| c == 0).unwrap_or(target.len());
    let program = String::from_utf16_lossy(&target[..end]);
    let name = std::path::Path::new(&program)
        .file_name()?
        .to_string_lossy()
        .to_lowercase();
    name.ends_with(".exe").then_some(name)
}

/// A program's or shortcut's own icon, as File Explorer shows it (32 by 32): width,
/// height and RGBA pixels. `None` when Windows has none for it.
pub fn program_icon(path: &str) -> Option<(u32, u32, Vec<u8>)> {
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HGDIOBJ,
    };
    use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
    use windows::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON};
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};

    let mut info = SHFILEINFOW::default();
    // SAFETY: a struct of ours with its true size; the icon is destroyed below.
    let found = unsafe {
        SHGetFileInfoW(
            &HSTRING::from(path),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if found == 0 || info.hIcon.is_invalid() {
        return None;
    }
    let icon = info.hIcon;
    let mut parts = ICONINFO::default();
    // SAFETY: an icon from Windows and a struct of ours; its bitmaps are deleted below.
    let read = unsafe { GetIconInfo(icon, &mut parts) }.is_ok();
    let pixels = read.then(|| {
        // SAFETY: bitmaps from GetIconInfo, a DC we make and delete, buffers of ours
        // with their true sizes.
        unsafe {
            let mut bitmap = BITMAP::default();
            let colour = parts.hbmColor;
            if colour.is_invalid()
                || GetObjectW(
                    HGDIOBJ(colour.0),
                    size_of::<BITMAP>() as i32,
                    Some(&mut bitmap as *mut _ as *mut _),
                ) == 0
            {
                return None;
            }
            let (width, height) = (bitmap.bmWidth, bitmap.bmHeight);
            if width <= 0 || height <= 0 || width > 256 || height > 256 {
                return None;
            }
            let mut header = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    biHeight: -height, // top row first
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bgra = vec![0u8; (width * height * 4) as usize];
            let dc = CreateCompatibleDC(None);
            let rows = GetDIBits(
                dc,
                colour,
                0,
                height as u32,
                Some(bgra.as_mut_ptr() as *mut _),
                &mut header,
                DIB_RGB_COLORS,
            );
            let _ = DeleteDC(dc);
            if rows == 0 {
                return None;
            }
            // Old icons without see-through parts: every pixel shows
            let no_alpha = bgra.chunks(4).all(|p| p[3] == 0);
            let rgba: Vec<u8> = bgra
                .chunks(4)
                .flat_map(|p| [p[2], p[1], p[0], if no_alpha { 255 } else { p[3] }])
                .collect();
            Some((width as u32, height as u32, rgba))
        }
    });
    // SAFETY: handles from Windows, each let go once.
    unsafe {
        if read {
            let _ = DeleteObject(HGDIOBJ(parts.hbmColor.0));
            let _ = DeleteObject(HGDIOBJ(parts.hbmMask.0));
        }
        let _ = DestroyIcon(icon);
    }
    pixels.flatten()
}
