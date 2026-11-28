//! A stand-in for OBS's remote-control server.
//!
//! It speaks enough of obs-websocket v5 for every test to run on any computer, and
//! lets anyone try the app without OBS. It shows no video and makes no sound: it
//! only remembers scenes, mutes and levels, and answers and announces as OBS does.

mod picture;
mod world;

use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Map, Value};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::Instant;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::Message;

pub use world::{id, Item, World, DEFAULT_INPUTS, DEFAULT_SCENES, VERTICAL_VENDOR};
use world::{Emit, Later};

use crate::protocol::{self, close, op, status, Events, RPC_VERSION, SUBPROTOCOL};

/// How a stand-in OBS starts.
#[derive(Clone, Debug)]
pub struct FakeOptions {
    /// The WebSocket password; empty for none.
    pub password: String,
    pub scenes: Vec<String>,
    /// Name and kind of each source.
    pub inputs: Vec<(String, String)>,
    /// Which input is the mic.
    pub mic: String,
    /// How long OBS "thinks" before each answer.
    pub delay: Duration,
    /// The Aitum Vertical plugin's scenes; empty when the plugin isn't there.
    pub vertical: Vec<String>,
}

impl Default for FakeOptions {
    fn default() -> FakeOptions {
        FakeOptions {
            password: String::new(),
            scenes: DEFAULT_SCENES.iter().map(|s| s.to_string()).collect(),
            inputs: DEFAULT_INPUTS
                .iter()
                .map(|(name, kind)| (name.to_string(), kind.to_string()))
                .collect(),
            mic: "Mic/Aux".into(),
            delay: Duration::ZERO,
            vertical: Vec::new(),
        }
    }
}

struct Peer {
    id: u64,
    out: mpsc::UnboundedSender<Message>,
    subscriptions: Events,
}

struct Shared {
    world: Mutex<World>,
    peers: Mutex<Vec<Peer>>,
    requests: Mutex<Vec<(String, Value)>>,
    password: String,
    delay: Mutex<Duration>,
    /// The meters, and the work OBS finishes a moment later.
    tasks: Mutex<Vec<JoinHandle<()>>>,
    meters: Mutex<Option<JoinHandle<()>>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // A test that panicked while holding a lock must not hide its own failure
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Shared {
    fn emit(&self, event: Emit) {
        let message = json!({
            "op": op::EVENT,
            "d": {"eventType": event.kind, "eventIntent": event.intent.0, "eventData": event.data},
        });
        let text = message.to_string();
        let mut peers = lock(&self.peers);
        peers.retain(|peer| {
            !peer.subscriptions.overlaps(event.intent)
                || peer.out.send(Message::text(text.clone())).is_ok()
        });
    }

    fn emit_all(&self, events: Vec<Emit>) {
        for event in events {
            self.emit(event);
        }
    }

    fn later(self: &Arc<Self>, after: Duration, work: Later) {
        let shared = self.clone();
        let task = tokio::spawn(async move {
            tokio::time::sleep(after).await;
            let events = lock(&shared.world).finish(work, Instant::now());
            shared.emit_all(events);
        });
        let mut tasks = lock(&self.tasks);
        tasks.retain(|task| !task.is_finished());
        tasks.push(task);
    }
}

/// A stand-in OBS, listening on 127.0.0.1 at a free port. Dropping it stops it.
///
/// `world()` gives OBS's memory to read or change; never hold it across an
/// `.await`, or the stand-in can't answer.
pub struct FakeObs {
    shared: Arc<Shared>,
    address: SocketAddr,
    accept: JoinHandle<()>,
}

impl FakeObs {
    /// Start one with the default scenes and sources.
    pub async fn start() -> std::io::Result<FakeObs> {
        FakeObs::with(FakeOptions::default()).await
    }

    /// Start one as `options` say.
    pub async fn with(options: FakeOptions) -> std::io::Result<FakeObs> {
        FakeObs::with_port(options, 0).await
    }

    /// Start one on this port of 127.0.0.1 (0: any free one), as OBS opening again on
    /// its usual port.
    pub async fn with_port(options: FakeOptions, port: u16) -> std::io::Result<FakeObs> {
        let listener = TcpListener::bind(("127.0.0.1", port)).await?;
        let address = listener.local_addr()?;
        let shared = Arc::new(Shared {
            world: Mutex::new(World::new(
                &options.scenes,
                &options.inputs,
                &options.mic,
                &options.vertical,
            )),
            peers: Mutex::new(Vec::new()),
            requests: Mutex::new(Vec::new()),
            password: options.password,
            delay: Mutex::new(options.delay),
            tasks: Mutex::new(Vec::new()),
            meters: Mutex::new(None),
        });
        let accepting = shared.clone();
        let accept = tokio::spawn(async move {
            let mut next_id = 0;
            while let Ok((stream, _)) = listener.accept().await {
                next_id += 1;
                tokio::spawn(serve(accepting.clone(), stream, next_id));
            }
        });
        Ok(FakeObs {
            shared,
            address,
            accept,
        })
    }

    /// Where to connect: `ws://127.0.0.1:<port>`.
    pub fn url(&self) -> String {
        format!("ws://{}", self.address)
    }

    pub fn port(&self) -> u16 {
        self.address.port()
    }

    /// OBS's memory. Don't hold it across an `.await`.
    pub fn world(&self) -> MutexGuard<'_, World> {
        lock(&self.shared.world)
    }

    /// Every request so far: its type and data.
    pub fn requests(&self) -> Vec<(String, Value)> {
        lock(&self.shared.requests).clone()
    }

    pub fn clear_requests(&self) {
        lock(&self.shared.requests).clear();
    }

    /// How many clients are connected and signed in.
    pub fn clients(&self) -> usize {
        lock(&self.shared.peers).len()
    }

    /// How long OBS "thinks" before each answer from now on.
    pub fn set_delay(&self, delay: Duration) {
        *lock(&self.shared.delay) = delay;
    }

    /// Send an event to every client that asked for its kind.
    pub fn emit(&self, kind: &'static str, data: Value, intent: Events) {
        self.shared.emit(Emit { kind, data, intent });
    }

    fn change(&self, change: impl FnOnce(&mut World) -> Vec<Emit>) {
        let events = change(&mut lock(&self.shared.world));
        self.shared.emit_all(events);
    }

    // What a person at the OBS window could do, announced as OBS does

    pub fn set_scene(&self, name: &str) {
        self.change(|world| world.set_scene(name));
    }

    pub fn set_studio_mode(&self, enabled: bool) {
        self.change(|world| world.set_studio_mode(enabled));
    }

    pub fn set_preview(&self, name: &str) {
        self.change(|world| world.set_preview(name));
    }

    pub fn set_transition(&self, name: &str) {
        self.change(|world| world.set_transition(name));
    }

    /// A transition the streamer added in OBS (Swipe, Slide, Stinger...).
    pub fn add_transition(&self, name: &str, kind: &str) {
        self.world()
            .transitions
            .push((name.to_string(), kind.to_string()));
    }

    pub fn add_scene(&self, name: &str) {
        self.change(|world| world.add_scene(name));
    }

    pub fn set_muted(&self, name: &str, muted: bool) {
        self.change(|world| world.set_muted(name, muted));
    }

    pub fn set_item_enabled(&self, scene: &str, source: &str, enabled: bool) {
        self.change(|world| world.set_item_enabled(scene, source, enabled));
    }

    /// Start or stop "stream" or "record".
    pub fn set_output(&self, output: &str, active: bool) {
        self.change(|world| world.set_output(output, active, Instant::now()));
    }

    pub fn set_replay_buffer(&self, active: bool) {
        self.change(|world| world.set_replay_buffer(active));
    }

    pub fn rename_input(&self, old: &str, new: &str) {
        self.change(|world| world.rename_input(old, new));
    }

    /// Settings > Stream: "rtmp_common" with a service name, or "rtmp_custom".
    pub fn set_stream_service(&self, kind: &str, settings: Value) {
        let mut world = self.world();
        world.stream_service = kind.to_string();
        world.stream_settings = settings;
    }

    /// A media source started playing its file.
    pub fn start_media(&self, name: &str) {
        self.change(|world| world.start_media(name, Instant::now()));
    }

    /// A media source reached the end of its file.
    pub fn end_media(&self, name: &str) {
        self.change(|world| world.end_media(name));
    }

    /// News from the Aitum Vertical plugin.
    pub fn vertical_event(&self, kind: &str, extra: Value) {
        self.shared.emit(World::vertical_event(kind, extra));
    }

    /// What one level reading for every input says: the data of the
    /// InputVolumeMeters event OBS would send now.
    pub fn meter_reading(&self) -> Value {
        self.world().meters().data
    }

    /// One level reading for every input.
    pub fn send_meters(&self) {
        let meters = self.world().meters();
        self.shared.emit(meters);
    }

    /// Send the meters every `period`, as OBS does every 50 ms.
    pub fn start_meters(&self, period: Duration) {
        self.stop_meters();
        let shared = self.shared.clone();
        let task = tokio::spawn(async move {
            loop {
                let meters = lock(&shared.world).meters();
                shared.emit(meters);
                tokio::time::sleep(period).await;
            }
        });
        *lock(&self.shared.meters) = Some(task);
    }

    pub fn stop_meters(&self) {
        if let Some(task) = lock(&self.shared.meters).take() {
            task.abort();
        }
    }

    /// Close every connection, as OBS does when it shuts down.
    pub fn drop_clients(&self) {
        let peers = std::mem::take(&mut *lock(&self.shared.peers));
        for peer in peers {
            let frame = CloseFrame {
                code: CloseCode::Away,
                reason: "Server stopping".into(),
            };
            let _ = peer.out.send(Message::Close(Some(frame)));
        }
    }

    /// Stop listening and close every connection.
    pub fn stop(&self) {
        self.accept.abort();
        self.stop_meters();
        for task in lock(&self.shared.tasks).drain(..) {
            task.abort();
        }
        self.drop_clients();
    }
}

impl Drop for FakeObs {
    fn drop(&mut self) {
        self.stop();
    }
}

// The protocol

async fn serve(shared: Arc<Shared>, stream: TcpStream, peer_id: u64) {
    let Ok(socket) = tokio_tungstenite::accept_hdr_async(stream, agree_subprotocol).await else {
        return;
    };
    let (mut sink, mut incoming) = socket.split();

    let mut hello = json!({
        "obsStudioVersion": "32.0.0",
        "obsWebSocketVersion": "5.6.3",
        "rpcVersion": RPC_VERSION,
    });
    let (salt, challenge) = (random_text(), random_text());
    if !shared.password.is_empty() {
        hello["authentication"] = json!({"challenge": challenge, "salt": salt});
    }
    if send(&mut sink, op::HELLO, hello).await.is_err() {
        return;
    }

    let identify = match incoming.next().await {
        Some(Ok(Message::Text(text))) => {
            serde_json::from_str::<Value>(text.as_str()).unwrap_or(Value::Null)
        }
        _ => return,
    };
    let data = &identify["d"];
    let refusal = if identify["op"].as_u64() != Some(op::IDENTIFY) {
        Some((close::NOT_IDENTIFIED, "Not identified"))
    } else if data["rpcVersion"].as_u64() != Some(RPC_VERSION) {
        Some((close::UNSUPPORTED_RPC_VERSION, "Unsupported RPC version"))
    } else if !shared.password.is_empty()
        && data["authentication"].as_str()
            != Some(&protocol::auth(&shared.password, &salt, &challenge))
    {
        Some((close::AUTHENTICATION_FAILED, "Authentication failed."))
    } else {
        None
    };
    if let Some((code, reason)) = refusal {
        let frame = CloseFrame {
            code: CloseCode::from(code),
            reason: reason.into(),
        };
        let _ = sink.send(Message::Close(Some(frame))).await;
        return;
    }
    let subscriptions = Events(
        data["eventSubscriptions"]
            .as_u64()
            .map_or(Events::ALL.0, |bits| bits as u32),
    );

    let (out, mut to_send) = mpsc::unbounded_channel::<Message>();
    let identified = json!({"op": op::IDENTIFIED, "d": {"negotiatedRpcVersion": RPC_VERSION}});
    let _ = out.send(Message::text(identified.to_string()));
    lock(&shared.peers).push(Peer {
        id: peer_id,
        out: out.clone(),
        subscriptions,
    });
    let writer = tokio::spawn(async move {
        while let Some(message) = to_send.recv().await {
            let closing = matches!(message, Message::Close(_));
            if sink.send(message).await.is_err() || closing {
                break;
            }
        }
    });

    while let Some(Ok(message)) = incoming.next().await {
        let text = match message {
            Message::Text(text) => text,
            Message::Close(_) => break,
            _ => continue,
        };
        let Ok(message) = serde_json::from_str::<Value>(text.as_str()) else {
            continue;
        };
        let data = &message["d"];
        match message["op"].as_u64() {
            Some(op::REQUEST) => {
                let mut answer = answer(&shared, data).await;
                answer["requestId"] = data["requestId"].clone();
                let reply = json!({"op": op::REQUEST_RESPONSE, "d": answer});
                let _ = out.send(Message::text(reply.to_string()));
            }
            Some(op::REQUEST_BATCH) => {
                let halt = data["haltOnFailure"].as_bool().unwrap_or(false);
                let mut results = Vec::new();
                for request in data["requests"].as_array().cloned().unwrap_or_default() {
                    let answer = answer(&shared, &request).await;
                    let failed = answer["requestStatus"]["result"].as_bool() != Some(true);
                    results.push(answer);
                    if halt && failed {
                        break;
                    }
                }
                let reply = json!({
                    "op": op::REQUEST_BATCH_RESPONSE,
                    "d": {"requestId": data["requestId"], "results": results},
                });
                let _ = out.send(Message::text(reply.to_string()));
            }
            Some(op::REIDENTIFY) => {
                if let Some(bits) = data["eventSubscriptions"].as_u64() {
                    if let Some(peer) = lock(&shared.peers)
                        .iter_mut()
                        .find(|peer| peer.id == peer_id)
                    {
                        peer.subscriptions = Events(bits as u32);
                    }
                }
                let _ = out.send(Message::text(identified.to_string()));
            }
            _ => {}
        }
    }
    lock(&shared.peers).retain(|peer| peer.id != peer_id);
    drop(out);
    let _ = writer.await;
}

/// Answer with OBS's sub-protocol when the client asks for it, as OBS does.
#[allow(clippy::result_large_err)] // the shape tungstenite's handshake asks for
fn agree_subprotocol(request: &Request, mut response: Response) -> Result<Response, ErrorResponse> {
    let asked = request
        .headers()
        .get("Sec-WebSocket-Protocol")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.split(',').any(|p| p.trim() == SUBPROTOCOL));
    if asked {
        response.headers_mut().insert(
            "Sec-WebSocket-Protocol",
            HeaderValue::from_static(SUBPROTOCOL),
        );
    }
    Ok(response)
}

async fn answer(shared: &Arc<Shared>, request: &Value) -> Value {
    let request_type = request["requestType"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let data = match &request["requestData"] {
        Value::Object(fields) => Value::Object(fields.clone()),
        _ => Value::Object(Map::new()),
    };
    lock(&shared.requests).push((request_type.clone(), data.clone()));
    let delay = *lock(&shared.delay);
    if !delay.is_zero() {
        tokio::time::sleep(delay).await;
    }
    let reply = lock(&shared.world).answer(&request_type, &data, Instant::now());
    // Events go out before the answer, as OBS sends them
    shared.emit_all(reply.events);
    for (after, work) in reply.later {
        shared.later(after, work);
    }
    let mut status_field = json!({"result": reply.code == status::SUCCESS, "code": reply.code});
    if let Some(comment) = reply.comment {
        status_field["comment"] = Value::from(comment);
    }
    let mut answer = json!({"requestType": request_type, "requestStatus": status_field});
    if let Some(response) = reply.response {
        answer["responseData"] = response;
    }
    answer
}

async fn send(
    sink: &mut futures_util::stream::SplitSink<
        tokio_tungstenite::WebSocketStream<TcpStream>,
        Message,
    >,
    kind: u64,
    data: Value,
) -> Result<(), ()> {
    let message = json!({"op": kind, "d": data});
    sink.send(Message::text(message.to_string()))
        .await
        .map_err(|_| ())
}

fn random_text() -> String {
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("the computer gives random bytes");
    STANDARD.encode(bytes)
}
