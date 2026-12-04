//! System-wide shortcuts on Windows, with RegisterHotKey: Windows tells the app only
//! when one of its own shortcuts is pressed. Nothing else on the keyboard is seen.

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_NOREPEAT,
};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

use crate::keys;

/// Called with the shortcut that was pressed, as it was asked for.
pub type OnPress = Arc<dyn Fn(&str) + Send + Sync>;

/// The next id to ask Windows with: each shortcut gets its own, even across calls.
static NEXT_ID: AtomicI32 = AtomicI32::new(1);

/// Ask Windows for these shortcuts, on a thread of their own that waits for them for as
/// long as the app runs. An error names the first shortcut another app already holds
/// (or one that can't be read); then none are kept.
pub fn listen(shortcuts: &[&str], on_press: OnPress) -> Result<(), String> {
    let combos = shortcuts
        .iter()
        .map(|s| keys::parse(s).map(|c| (s.to_string(), c)))
        .collect::<Result<Vec<_>, _>>()?;
    let first = NEXT_ID.fetch_add(combos.len() as i32, Ordering::Relaxed);
    let (answer, answered) = mpsc::channel();
    thread::Builder::new()
        .name("shortcuts".into())
        .spawn(move || {
            for (index, (name, combo)) in combos.iter().enumerate() {
                let modifiers = HOT_KEY_MODIFIERS(combo.modifiers) | MOD_NOREPEAT;
                // SAFETY: no window (the thread's own queue), an id of ours, plain numbers.
                let taken =
                    unsafe { RegisterHotKey(None, first + index as i32, modifiers, combo.key) };
                if taken.is_err() {
                    for earlier in first..first + index as i32 {
                        // SAFETY: ids this thread registered just above.
                        let _ = unsafe { UnregisterHotKey(None, earlier) };
                    }
                    let _ = answer.send(Err(name.clone()));
                    return;
                }
            }
            let _ = answer.send(Ok(()));
            let mut message = MSG::default();
            // SAFETY: a MSG of our own; GetMessageW fills it. 0 means the app is closing.
            while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
                if message.message == WM_HOTKEY {
                    if let Some((name, _)) =
                        combos.get(message.wParam.0.wrapping_sub(first as usize))
                    {
                        on_press(name);
                    }
                }
            }
        })
        .map_err(|e| e.to_string())?;
    answered
        .recv()
        .map_err(|_| "Windows didn't answer".to_string())?
}
