//! Every app shortcut a key presses (production plan 8.26) is one Windows can press:
//! each reads into key codes the same way the real keyboard code reads it.

use deck_core::actions::{ACTIONS, OLD_ACTIONS};
use deck_system::keys::press_order;

#[test]
fn every_app_shortcut_can_be_pressed() {
    let mut problems = Vec::new();
    let mut count = 0;
    let all = ACTIONS.iter().chain(OLD_ACTIONS);
    for kind in all.filter(|kind| !kind.keys.is_empty()) {
        count += 1;
        // Slideshow keys press Ctrl too in a browser (Google Slides)
        let mut shortcuts = vec![kind.keys.to_string()];
        if kind.id.starts_with("present.start") || kind.id == "present.from_here" {
            shortcuts.push(format!("ctrl+{}", kind.keys));
        }
        for keys in shortcuts {
            match press_order(&keys) {
                Ok(codes) if !codes.is_empty() => {}
                Ok(_) => problems.push(format!("{}: {keys} presses nothing", kind.id)),
                Err(why) => problems.push(format!("{}: {keys}: {why}", kind.id)),
            }
        }
        if !kind.hint.to_lowercase().contains(kind.keys) {
            problems.push(format!("{}: its hint doesn't say {}", kind.id, kind.keys));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(count > 50, "only {count} shortcut keys");
}
