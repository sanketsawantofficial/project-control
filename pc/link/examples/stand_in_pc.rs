//! The real PC link with nothing behind it, for the phone app's tests
//! (phone/shared, jvmTest): it prints one line of JSON (port, fingerprint, a pairing
//! ticket, and a web address with a second ticket for a browser), sends a small deck to each phone that signs in, answers "panic" with an ack,
//! and stops when its standard input closes.
//!
//!     cargo run -q -p deck-link --example stand_in_pc

use std::io::Read;

use deck_link::{Identity, Link, LinkEvent, Phones, Timing};
use serde_json::json;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let (link, mut events) = Link::start(
        Identity::in_memory().expect("an identity"),
        Phones::in_memory(),
        "Stand-in PC",
        Some(0),
        Timing::default(),
    )
    .await
    .expect("the link");
    link.serve_web_deck(&[("scene", "<svg viewBox='0 0 24 24'></svg>")]);
    println!(
        "{}",
        json!({
            "port": link.port(),
            "fingerprint": link.fingerprint(),
            "ticket": link.new_ticket(),
            "web": link.web_link(&link.new_ticket(), "127.0.0.1"),
        })
    );
    // Stop when the test closes our input
    let (done, mut stopped) = tokio::sync::oneshot::channel::<()>();
    std::thread::spawn(move || {
        let _ = std::io::stdin().read_to_end(&mut Vec::new());
        let _ = done.send(());
    });
    loop {
        tokio::select! {
            _ = &mut stopped => return,
            event = events.recv() => match event {
                Some(LinkEvent::Connected { phone, .. }) => link.send(&phone, &json!({
                    "type": "deck", "id": "d1", "profile": "Streaming", "profiles": ["Streaming"],
                    "pages": [{"id": "p1", "name": "Main", "keys": [
                        {"id": "k1", "label": "Gameplay", "icon": "scene", "kind": "scene",
                         "needsObs": true, "hold": false, "scene": "Gameplay"},
                        {"id": "k2", "label": "Talk", "icon": "mic", "kind": "hotkey.hold",
                         "needsObs": false, "hold": false},
                        {"id": "k3", "label": "Processor", "icon": "cpu",
                         "kind": "number.pc.processor", "needsObs": false, "hold": false}]}],
                    "bar": [], "panic": true, "usesObs": true,
                })),
                Some(LinkEvent::Message { phone, message }) if message["type"] == "press" => {
                    // As the real PC: a press that names no deck, or another one, runs nothing
                    let ok = message["deck"] == "d1";
                    let toast = match message["key"].as_str() {
                        Some(key) if ok => format!("Pressed {key}"),
                        _ => "The deck changed. Try again.".into(),
                    };
                    link.send(&phone, &json!({"type": "ack", "id": message["id"], "ok": ok, "toast": toast}))
                }
                Some(LinkEvent::Message { phone, message }) if message["type"] == "numbers" => {
                    link.send(&phone, &json!({"type": "ack", "id": message["id"], "ok": true,
                        "toast": "", "numbers": {"pcProcessor": 37}}))
                }
                Some(LinkEvent::Message { phone, message }) if message["type"] == "panic" => {
                    link.send(&phone, &json!({"type": "ack", "id": message["id"], "ok": true}))
                }
                Some(_) => {}
                None => return,
            },
        }
    }
}
