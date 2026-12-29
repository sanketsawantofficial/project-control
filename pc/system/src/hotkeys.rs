//! System-wide shortcuts on Windows, with RegisterHotKey: Windows tells the app only
//! when one of its own shortcuts is pressed. Nothing else on the keyboard is seen.

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_NOREPEAT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, PeekMessageW, PostThreadMessageW, MSG, PM_NOREMOVE, WM_APP, WM_HOTKEY, WM_QUIT,
};

use crate::keys::{self, Combo};

/// Called with the shortcut that was pressed, as it was asked for.
pub type OnPress = Arc<dyn Fn(&str) + Send + Sync>;

/// The next id to ask Windows with: each shortcut gets its own, even across calls.
static NEXT_ID: AtomicI32 = AtomicI32::new(1);

/// One shortcut the app holds now, and how to ask the thread that waits for it: only that
/// thread may give it back to Windows or take it again.
struct Holder {
    combo: Combo,
    id: i32,
    thread: u32,
    asks: mpsc::Sender<Ask>,
}

/// Let a shortcut go (`hold` false) or take it again (true). The answer says it's done.
struct Ask {
    id: i32,
    hold: bool,
    done: mpsc::Sender<bool>,
}

/// Every shortcut the app holds, across all its threads.
static HELD: Mutex<Vec<Holder>> = Mutex::new(Vec::new());

/// Wakes a waiting thread to read what it was asked.
const ASKED: u32 = WM_APP + 2;

/// How long Windows may take to hand the keys to the app in front before the shortcut is
/// the app's own again.
const REACHED: Duration = Duration::from_millis(80);

fn held() -> MutexGuard<'static, Vec<Holder>> {
    HELD.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Ask the thread that holds a shortcut to let it go or take it again. False when it
/// didn't, or didn't answer.
fn ask(thread: u32, asks: &mpsc::Sender<Ask>, id: i32, hold: bool) -> bool {
    let (done, answered) = mpsc::channel();
    if asks.send(Ask { id, hold, done }).is_err() {
        return false;
    }
    // SAFETY: a plain message to our own thread's queue, which it made before it held any.
    if unsafe { PostThreadMessageW(thread, ASKED, WPARAM(0), LPARAM(0)) }.is_err() {
        return false;
    }
    answered.recv_timeout(Duration::from_secs(1)) == Ok(true)
}

/// Press a shortcut meant for the app in front. When it's one this app holds itself (Meet's
/// chat and Chat on your screen are both Ctrl+Alt+C), Windows would hand it back to us and
/// the app in front would get nothing: so it's let go for the press, then taken again.
pub fn let_through(
    shortcut: &str,
    press: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    // One at a time, so two presses never let go of the same shortcut at once
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let holder = keys::parse(shortcut).ok().and_then(|combo| {
        held()
            .iter()
            .find(|holder| holder.combo == combo)
            .map(|holder| (holder.thread, holder.asks.clone(), holder.id))
    });
    let Some((thread, asks, id)) = holder else {
        return press();
    };
    let freed = ask(thread, &asks, id, false);
    let pressed = if freed {
        press()
    } else {
        Err(format!("Windows kept {shortcut} for this app. Try again."))
    };
    if freed {
        thread::sleep(REACHED);
    }
    // Taken again whatever happened; another app could only have it in these moments
    for _ in 0..20 {
        if ask(thread, &asks, id, true) {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    pressed
}

/// Ask Windows for these shortcuts, on a thread of their own that waits for them for as
/// long as the app runs. An error names the first shortcut another app already holds
/// (or one that can't be read); then none are kept.
pub fn listen(shortcuts: &[&str], on_press: OnPress) -> Result<(), String> {
    hold(shortcuts, on_press).map(Listening::keep)
}

/// Shortcuts held for as long as this lives: dropping it gives them back to Windows, and
/// returns once they are free for another app (plan 8.16's test sets and frees them).
pub struct Listening {
    thread: u32,
    waiting: Option<JoinHandle<()>>,
}

impl Listening {
    /// Keep the shortcuts until the app closes, as `listen` does.
    fn keep(self) {
        std::mem::forget(self);
    }
}

impl Drop for Listening {
    fn drop(&mut self) {
        // SAFETY: a plain message to our own thread's queue, which it made before saying Ok.
        let _ = unsafe { PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
        if let Some(waiting) = self.waiting.take() {
            let _ = waiting.join();
        }
    }
}

/// As `listen`, but the shortcuts are held only while the answer lives.
pub fn hold(shortcuts: &[&str], on_press: OnPress) -> Result<Listening, String> {
    let combos = shortcuts
        .iter()
        .map(|s| keys::parse(s).map(|c| (s.to_string(), c)))
        .collect::<Result<Vec<_>, _>>()?;
    let first = NEXT_ID.fetch_add(combos.len() as i32, Ordering::Relaxed);
    let (answer, answered) = mpsc::channel();
    let (asks, asked) = mpsc::channel::<Ask>();
    let waiting = thread::Builder::new()
        .name("shortcuts".into())
        .spawn(move || {
            let mut message = MSG::default();
            // SAFETY: a MSG of our own. Peeking makes this thread's queue, so a message
            // posted to it later (the quit) can't be lost.
            let _ = unsafe { PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE) };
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
            // SAFETY: a plain read of this thread's own id.
            let thread = unsafe { GetCurrentThreadId() };
            held().extend(combos.iter().zip(first..).map(|((_, combo), id)| Holder {
                combo: *combo,
                id,
                thread,
                asks: asks.clone(),
            }));
            // Which of them are ours now: one may be let go for a moment
            let mut ours = vec![true; combos.len()];
            let _ = answer.send(Ok(thread));
            // SAFETY: a MSG of our own; GetMessageW fills it. 0 means the app is closing
            // or the shortcuts were dropped.
            while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
                if message.message == WM_HOTKEY {
                    if let Some((name, _)) =
                        combos.get(message.wParam.0.wrapping_sub(first as usize))
                    {
                        on_press(name);
                    }
                } else if message.message == ASKED {
                    while let Ok(ask) = asked.try_recv() {
                        let done = change(&combos, &mut ours, first, &ask);
                        let _ = ask.done.send(done);
                    }
                }
            }
            held().retain(|holder| holder.thread != thread);
            for id in first..first + combos.len() as i32 {
                // SAFETY: ids this thread registered above.
                let _ = unsafe { UnregisterHotKey(None, id) };
            }
        })
        .map_err(|e| e.to_string())?;
    let thread = answered
        .recv()
        .map_err(|_| "Windows didn't answer".to_string())??;
    Ok(Listening {
        thread,
        waiting: Some(waiting),
    })
}

/// Let one of this thread's shortcuts go, or take it again. True once it is as asked.
fn change(combos: &[(String, Combo)], ours: &mut [bool], first: i32, ask: &Ask) -> bool {
    let index = (ask.id - first) as usize;
    let Some(((_, combo), now)) = combos.get(index).zip(ours.get_mut(index)) else {
        return false;
    };
    if *now == ask.hold {
        return true;
    }
    let done = if ask.hold {
        let modifiers = HOT_KEY_MODIFIERS(combo.modifiers) | MOD_NOREPEAT;
        // SAFETY: as when it was first asked for, on the same thread with the same id.
        unsafe { RegisterHotKey(None, ask.id, modifiers, combo.key) }
    } else {
        // SAFETY: an id this thread registered.
        unsafe { UnregisterHotKey(None, ask.id) }
    };
    if done.is_ok() {
        *now = ask.hold;
    }
    done.is_ok()
}
