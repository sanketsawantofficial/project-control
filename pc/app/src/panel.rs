//! The panel inside OBS (a custom browser dock): Panic and Undo, the mic and whether OBS
//! is connected, on 127.0.0.1 only. Every request passes `deck_link::panel::check` (the
//! random key, the Host, the Origin). The live connection takes two commands, Panic and
//! Undo, and nothing else: the panel can never run a key, change a deck or pair a phone.

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;

use deck_link::panel::{check, PanelKey, Request, Wanted};

use crate::{Engine, View};

/// The panel's port on 127.0.0.1. Fixed, because OBS keeps the dock's address.
pub const PORT: u16 = 47821;
/// Where the panel's key is kept, in the app's folder.
pub const KEY_FILE: &str = "panel.key";

/// The panel's key: the one kept in `folder`, or a new one, kept from now on.
pub fn key_in(folder: &std::path::Path) -> std::io::Result<PanelKey> {
    let file = folder.join(KEY_FILE);
    if let Ok(kept) = std::fs::read_to_string(&file) {
        let kept = kept.trim();
        if kept.len() >= 43
            && kept
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Ok(PanelKey::from(kept));
        }
    }
    let key = PanelKey::new();
    std::fs::create_dir_all(folder)?;
    std::fs::write(&file, key.as_str())?;
    Ok(key)
}

/// The longest request head the panel reads; anything longer is turned away.
const MOST_HEAD: usize = 8 * 1024;

/// Serve the panel until the app stops.
pub async fn serve(engine: Engine, listener: TcpListener, key: PanelKey) {
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    while let Ok((stream, from)) = listener.accept().await {
        if !from.ip().is_loopback() {
            continue; // bound to 127.0.0.1, so this never happens; checked all the same
        }
        let (engine, key) = (engine.clone(), key.clone());
        tokio::spawn(async move {
            let _ = timeout(Duration::from_secs(10), answer(stream, &engine, &key, port)).await;
        });
    }
}

/// Read the request head without taking it, so a live connection's handshake still
/// finds it.
async fn peek_head(stream: &TcpStream) -> Option<String> {
    let mut buffer = vec![0u8; MOST_HEAD];
    for _ in 0..50 {
        let seen = stream.peek(&mut buffer).await.ok()?;
        if let Some(end) = buffer[..seen].windows(4).position(|w| w == b"\r\n\r\n") {
            return String::from_utf8(buffer[..end].to_vec()).ok();
        }
        if seen == MOST_HEAD || seen == 0 {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    None
}

fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines().skip(1).find_map(|line| {
        let (field, value) = line.split_once(':')?;
        field
            .trim()
            .eq_ignore_ascii_case(name)
            .then(|| value.trim())
    })
}

async fn answer(mut stream: TcpStream, engine: &Engine, key: &PanelKey, port: u16) {
    let Some(head) = peek_head(&stream).await else {
        return;
    };
    let mut first = head.lines().next().unwrap_or("").split(' ');
    let (method, target) = (first.next().unwrap_or(""), first.next().unwrap_or(""));
    let request = Request {
        target,
        host: header(&head, "host"),
        origin: header(&head, "origin"),
    };
    let allowed = check(&request, key, port);
    if !matches!((method, &allowed), ("GET", Ok(Wanted::Live))) {
        // Take the request off the line before answering, or closing would reset it
        let mut skip = vec![0u8; head.len() + 4];
        let _ = tokio::io::AsyncReadExt::read_exact(&mut stream, &mut skip).await;
    }
    match (method, allowed) {
        ("GET", Ok(Wanted::Page)) => {
            let body = page();
            let reply = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n\
                 Content-Length: {}\r\nCache-Control: no-store\r\n\
                 Content-Security-Policy: default-src 'none'; script-src 'unsafe-inline'; \
                 style-src 'unsafe-inline'; connect-src 'self'\r\n\
                 X-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(reply.as_bytes()).await;
        }
        ("GET", Ok(Wanted::Live)) => live(stream, engine).await,
        _ => {
            let _ = stream
                .write_all(
                    b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .await;
        }
    }
}

/// What the panel shows, from the view: only OBS-confirmed state, as the phones get it.
pub fn panel_state(view: &View) -> Value {
    // Mic Guard's warning first, then a silent mic: the words the phones show
    let guard = ["mic_guard", "silent_mic"]
        .iter()
        .find_map(|kind| view.alerts.get(*kind))
        .or_else(|| view.alerts.values().next())
        .cloned();
    json!({
        "obs": view.obs.connected,
        "mic": view.state.get("mic").cloned().unwrap_or(Value::Null),
        "canUndo": view.state.get("canUndo").cloned().unwrap_or(Value::Bool(false)),
        "toast": view.toast.as_ref().map(|t| t.text.clone()),
        // The scene OBS has on air, and whether the stream is live: the tally
        "scene": view.state.get("scene").cloned().unwrap_or(Value::Null),
        "live": view.state.get("live").cloned().unwrap_or(Value::Bool(false)),
        "guard": guard,
    })
}

async fn live(stream: TcpStream, engine: &Engine) {
    let Ok(socket) = tokio_tungstenite::accept_async(stream).await else {
        return;
    };
    let (mut sending, mut hearing) = socket.split();
    let mut view = engine.view();
    let first = panel_state(&view.borrow_and_update());
    if sending
        .send(Message::text(first.to_string()))
        .await
        .is_err()
    {
        return;
    }
    loop {
        tokio::select! {
            changed = view.changed() => {
                if changed.is_err() {
                    return;
                }
                let now = panel_state(&view.borrow_and_update());
                if sending.send(Message::text(now.to_string())).await.is_err() {
                    return;
                }
            }
            heard = hearing.next() => {
                let Some(Ok(Message::Text(text))) = heard else {
                    return;
                };
                let asked: Value = serde_json::from_str(text.as_str()).unwrap_or(Value::Null);
                match asked["type"].as_str() {
                    Some("panic") => engine.panic(),
                    Some("undo") => engine.undo(),
                    _ => {} // nothing else, ever
                }
            }
        }
    }
}

/// The panel's page: plain text only (state is set with textContent, never as HTML).
fn page() -> String {
    let name = deck_core::APP_NAME
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    PAGE.replace("{name}", &name)
        .replace("{panic}", crate::shortcuts::PANIC)
}

const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>{name}</title>
<meta name="viewport" content="width=device-width">
<style>
body{margin:0;padding:12px;background:#0e0f14;color:#e9e9f0;font:14px system-ui,sans-serif}
button{display:block;width:100%;min-height:56px;margin:0 0 10px;padding:8px;border:0;border-radius:10px;font:600 16px system-ui,sans-serif;cursor:pointer;overflow-wrap:anywhere}
#panic{background:#e5484d;color:#fff}
#undo{background:#2a2b36;color:#e9e9f0}
#undo[hidden]{display:none}
p{margin:6px 0;color:#a9aab8;overflow-wrap:anywhere}
#tally{margin:0 0 10px;padding:10px;border-radius:10px;background:#1b1c25;color:#e9e9f0;font-weight:600;overflow-wrap:anywhere}
#tally.live{background:#e5484d;color:#fff}
#tally:empty,#guard:empty{display:none}
#guard{margin:0 0 10px;padding:10px;border-radius:10px;background:#3b1d22;color:#ffd7d9;font-weight:600;overflow-wrap:anywhere}
small{display:block;margin-top:10px;color:#7d7e8c}
</style></head><body>
<div id="guard" role="alert"></div>
<div id="tally" role="status"></div>
<button id="panic">Panic: hide the stream</button>
<button id="undo" hidden>Undo</button>
<p id="obs">Connecting…</p><p id="mic"></p><p id="toast" role="status"></p>
<small>{panic} runs Panic from any app.</small>
<script>
const key = new URLSearchParams(location.search).get("k") || "";
const $ = (id) => document.getElementById(id);
let socket;
function connect() {
  socket = new WebSocket(`ws://${location.host}/panel/live?k=${encodeURIComponent(key)}`);
  socket.onmessage = (event) => {
    const s = JSON.parse(event.data);
    $("obs").textContent = s.obs ? "OBS Studio connected" : "OBS Studio is closed";
    $("mic").textContent = s.mic === "muted" ? "Mic: muted" : s.mic === "on" ? "Mic: on" : "";
    $("undo").hidden = !s.canUndo;
    $("toast").textContent = s.toast || "";
    // On air only while OBS says the stream is live; otherwise the scene OBS shows
    $("tally").textContent = s.obs && s.scene ? (s.live ? "On air: " : "Showing: ") + s.scene : "";
    $("tally").className = s.obs && s.live ? "live" : "";
    $("guard").textContent = s.guard || "";
  };
  socket.onclose = () => { $("obs").textContent = "The app isn't running. Trying again…"; setTimeout(connect, 2000); };
}
$("panic").onclick = () => socket && socket.readyState === 1 && socket.send('{"type":"panic"}');
$("undo").onclick = () => socket && socket.readyState === 1 && socket.send('{"type":"undo"}');
connect();
</script></body></html>
"#;
