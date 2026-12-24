//! The real PC link with nothing behind it, for the phone app's tests
//! (phone/shared, jvmTest): it prints one line of JSON (port, fingerprint, a pairing
//! ticket, and a web address with a second ticket for a browser), sends a small deck to each phone that signs in, answers "panic" with an ack,
//! and stops when its standard input closes.
//!
//!     cargo run -q -p deck-link --example stand_in_pc
//!
//! For the link's walk on an Android phone (scripts/walk-link.sh) it can also be a PC that
//! stays itself after a restart: `--folder` keeps its identity and phones, `--port` its
//! port, `--announce` a name phones find, `--yes` answers a pairing question, and `--say`
//! prints what phones do, a line each.

use std::io::Read;

use deck_link::{Announcer, Identity, Link, LinkEvent, Phones, Timing};
use serde_json::json;

/// The word after `--name`, when it is there.
fn after(name: &str) -> Option<String> {
    let mut words = std::env::args().skip_while(|word| word != name);
    words.next()?;
    words.next()
}

fn asked(name: &str) -> bool {
    std::env::args().any(|word| word == name)
}

/// What a phone did, for a script to read.
fn say(event: &LinkEvent) {
    match event {
        LinkEvent::Paired { .. } => println!("paired"),
        LinkEvent::Connected { .. } => println!("connected"),
        LinkEvent::Disconnected { .. } => println!("gone"),
        LinkEvent::Message { message, .. } if message["type"] == "press" => {
            println!("press {}", message["key"].as_str().unwrap_or_default());
        }
        _ => {}
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let (identity, phones) = match after("--folder").map(std::path::PathBuf::from) {
        Some(folder) => (
            Identity::load_or_make(&folder),
            Phones::load(&folder.join("phones.json")),
        ),
        None => (Identity::in_memory(), Phones::in_memory()),
    };
    let port = after("--port").map_or(0, |port| port.parse().expect("a port"));
    let name = after("--announce").unwrap_or("Stand-in PC".into());
    let (link, mut events) = Link::start(
        identity.expect("an identity"),
        phones,
        &name,
        Some(port),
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
    // Dropped at the end, so phones stop listing it
    let _listed = asked("--announce")
        .then(|| Announcer::start(&name, link.port(), &link.fingerprint()).expect("a network"));
    let (yes, saying) = (asked("--yes"), asked("--say"));
    // Stop when the test closes our input
    let (done, mut stopped) = tokio::sync::oneshot::channel::<()>();
    std::thread::spawn(move || {
        let _ = std::io::stdin().read_to_end(&mut Vec::new());
        let _ = done.send(());
    });
    loop {
        tokio::select! {
            _ = &mut stopped => return,
            event = events.recv() => match event.inspect(|event| if saying { say(event) }) {
                Some(LinkEvent::PairingAsked { .. }) if yes => {
                    link.answer_pairing(true);
                }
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
