//! The OBS panel against the real engine and the stand-in OBS: the page opens, a hostile
//! page is turned away, and the live connection runs Panic and nothing else.

use std::sync::Arc;
use std::time::Duration;

use deck_app::{Engine, ObsChoice, Options};
use deck_core::deck::{Action, Settings};
use deck_core::laptop::FakeLaptop;
use deck_core::store;
use deck_link::panel::PanelKey;
use deck_link::Timing;
use deck_obs::FakeObs;
use futures_util::{SinkExt, StreamExt};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;

async fn start() -> (FakeObs, Engine, u16, PanelKey) {
    let fake = FakeObs::start().await.unwrap();
    let root = std::env::temp_dir().join(format!("deck-panel-{}-{}", std::process::id(), rand()));
    let shared = root.join("project-control");
    std::fs::create_dir_all(&shared).unwrap();
    let deck = Settings {
        panic: vec![Action::new("mute", &[("source", "Mic/Aux")])],
        ..Settings::default()
    };
    store::save(&shared.join("pc").join(store::DECK_FILE), &deck).unwrap();
    let engine = Engine::start(Options {
        folder: shared.join("pc"),
        obs: ObsChoice::At {
            url: fake.url(),
            password: None,
        },
        port: Some(0),
        laptop: Arc::new(FakeLaptop::new()),
        pc_name: "Streaming PC".into(),
        timing: Timing::default(),
        retry: Duration::from_millis(50),
        stats_every: Duration::from_millis(60),
        announce: false,
    })
    .await
    .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let key = PanelKey::new();
    tokio::spawn(deck_app::panel::serve(
        engine.clone(),
        listener,
        key.clone(),
    ));
    (fake, engine, port, key)
}

fn rand() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

async fn get(port: u16, target: &str, host: &str, origin: Option<&str>) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let origin = origin
        .map(|o| format!("Origin: {o}\r\n"))
        .unwrap_or_default();
    let request = format!("GET {target} HTTP/1.1\r\nHost: {host}\r\n{origin}\r\n");
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut reply = String::new();
    let _ = stream.read_to_string(&mut reply).await;
    reply
}

#[tokio::test]
async fn obs_gets_the_page_and_strangers_get_nothing() {
    let (_fake, engine, port, key) = start().await;
    let host = format!("127.0.0.1:{port}");
    let page = get(port, &format!("/panel?k={}", key.as_str()), &host, None).await;
    assert!(page.starts_with("HTTP/1.1 200"), "{page}");
    assert!(page.contains(deck_core::APP_NAME));
    assert!(page.contains("connect-src 'self'"));
    // OBS and the mic each show a coloured dot beside their words (plan 6.100)
    assert!(page.contains(r#"<span class="dot"></span><span id="obs-words">"#));
    let guessed = get(port, "/panel?k=guess", &host, None).await;
    assert!(guessed.starts_with("HTTP/1.1 403"));
    let rebound = get(
        port,
        &format!("/panel?k={}", key.as_str()),
        "evil.example",
        None,
    )
    .await;
    assert!(rebound.starts_with("HTTP/1.1 403"));
    engine.stop();
}

async fn live(
    port: u16,
    key: &PanelKey,
    origin: &str,
) -> Option<tokio_tungstenite::WebSocketStream<TcpStream>> {
    let mut request = format!("ws://127.0.0.1:{port}/panel/live?k={}", key.as_str())
        .into_client_request()
        .unwrap();
    request
        .headers_mut()
        .insert("Origin", origin.parse().unwrap());
    let stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    tokio_tungstenite::client_async(request, stream)
        .await
        .ok()
        .map(|(s, _)| s)
}

#[tokio::test]
async fn the_panel_runs_panic_and_a_hostile_page_cannot_connect() {
    let (fake, engine, port, key) = start().await;
    assert!(live(port, &key, "https://evil.example").await.is_none());
    let mut socket = live(port, &key, &format!("http://127.0.0.1:{port}"))
        .await
        .expect("the panel's own page connects");
    let first = socket.next().await.unwrap().unwrap();
    assert!(first.to_text().unwrap().contains("\"obs\""));
    // The tally: the scene OBS has on air, and whether the stream is live
    assert!(first.to_text().unwrap().contains("\"live\":false"));
    assert!(first.to_text().unwrap().contains("\"guard\":null"));
    // The panel lives inside OBS, so OBS is connected before anyone can press Panic there.
    // Wait for that here too: on a slow computer (GitHub's Windows one) Panic went out
    // before the app had reached the stand-in OBS, and the mute never happened
    let mut said = first.to_text().unwrap().to_string();
    tokio::time::timeout(Duration::from_secs(10), async {
        while !said.contains("\"obs\":true") {
            said = socket
                .next()
                .await
                .unwrap()
                .unwrap()
                .to_text()
                .unwrap()
                .to_string();
        }
    })
    .await
    .expect("the panel hears that OBS is connected");
    // Asking for anything else does nothing
    socket
        .send(Message::text(r#"{"type":"press","key":"anything"}"#))
        .await
        .unwrap();
    socket
        .send(Message::text(r#"{"type":"panic"}"#))
        .await
        .unwrap();
    let muted = tokio::time::timeout(Duration::from_secs(5), async {
        while let Some(Ok(message)) = socket.next().await {
            if message
                .to_text()
                .unwrap_or("")
                .contains("\"mic\":\"muted\"")
            {
                return true;
            }
        }
        false
    })
    .await;
    assert_eq!(muted, Ok(true), "the panel hears the mic muted, from OBS");
    assert!(fake.world().muted["Mic/Aux"]);
    engine.stop();
}

#[test]
fn the_key_is_kept_so_obs_keeps_its_dock() {
    let folder =
        std::env::temp_dir().join(format!("deck-panel-key-{}-{}", std::process::id(), rand()));
    let first = deck_app::panel::key_in(&folder).unwrap();
    let again = deck_app::panel::key_in(&folder).unwrap();
    assert_eq!(first.as_str(), again.as_str());
    std::fs::write(folder.join(deck_app::panel::KEY_FILE), "short").unwrap();
    let mended = deck_app::panel::key_in(&folder).unwrap();
    assert_ne!(mended.as_str(), "short", "a damaged key is replaced");
}

#[tokio::test]
async fn obs_gets_the_giveaway_wheel_and_it_only_listens() {
    let (fake, engine, port, key) = start().await;
    let host = format!("127.0.0.1:{port}");
    let page = get(port, &format!("/giveaway?k={}", key.as_str()), &host, None).await;
    assert!(page.starts_with("HTTP/1.1 200"), "{page}");
    assert!(
        page.contains("background:transparent"),
        "see-through for OBS"
    );
    assert!(page.contains("connect-src 'self'"));
    assert!(get(port, "/giveaway?k=guess", &host, None)
        .await
        .starts_with("HTTP/1.1 403"));

    let mut request = format!("ws://127.0.0.1:{port}/giveaway/live?k={}", key.as_str())
        .into_client_request()
        .unwrap();
    request.headers_mut().insert(
        "Origin",
        format!("http://127.0.0.1:{port}").parse().unwrap(),
    );
    let stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let (mut socket, _) = tokio_tungstenite::client_async(request, stream)
        .await
        .expect("the wheel's own page connects");
    let first = socket.next().await.unwrap().unwrap();
    assert!(
        first.to_text().unwrap().contains("\"show\":false"),
        "nothing to show before the first giveaway"
    );
    // It runs nothing: Panic sent here is ignored
    socket
        .send(Message::text(r#"{"type":"panic"}"#))
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(
        !fake.world().muted.get("Mic/Aux").copied().unwrap_or(false),
        "Panic from the wheel's page does nothing"
    );
    engine.stop();
}
