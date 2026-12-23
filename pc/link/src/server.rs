//! The PC's end of the link: TLS on the home Wi-Fi, then one WebSocket per phone.
//!
//! Every connection starts with the PC's `hello` (with a fresh challenge). The phone's
//! first message signs in (`auth`) or pairs (`pair` with a QR ticket, or `pair_start`
//! for matching numbers). Only then do its messages reach the app. Anything else is
//! refused and the connection closed.

use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, oneshot, Notify, OwnedSemaphorePermit, Semaphore};
use tokio::task::JoinHandle;
use tokio::time::{timeout, Instant};
use tokio_rustls::server::TlsStream;
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;
use tokio_tungstenite::tungstenite::{self, Message};
use tokio_tungstenite::WebSocketStream;

use crate::identity::Identity;
use crate::pairing::{code, commit, proof_holds, random_text, same, unb64, NONCE_BYTES};
use crate::phones::{PairedPhone, Phones};
use crate::web::{self, Asked, Replay};

/// The first port tried; the current app uses 8765 onward, so both can run at once.
pub const LINK_PORT: u16 = 8780;
/// Ports tried after it, if it is taken.
pub const PORT_TRIES: u16 = 10;
/// The link's version. A phone with another one is asked to update.
pub const LINK_VERSION: u64 = 2;
/// The biggest message a phone may send: a whole deck fits with room to spare.
pub const MAX_MESSAGE: usize = 64 * 1024;
/// Messages a phone may send in one second: far more than a person taps.
pub const MESSAGES_PER_SECOND: usize = 40;
/// Connections that may be in the middle of saying hello at once. A home has a few phones;
/// anything past this is noise from the network, and is dropped before it costs anything.
pub const MAX_KNOCKING: usize = 32;
/// How long a QR code's ticket works.
pub const TICKET_LIFE: Duration = Duration::from_secs(300);

/// How long the link waits.
#[derive(Clone, Debug)]
pub struct Timing {
    /// For the TLS handshake, and for a phone's first message.
    pub first_message: Duration,
    /// For a whole pairing by matching numbers, the person's Yes included.
    pub pairing: Duration,
    /// How often a signed-in phone is asked whether it's still there (a WebSocket ping,
    /// which every phone and browser answers by itself).
    pub beat: Duration,
    /// A phone that says nothing at all for this long is gone: out of Wi-Fi range, asleep,
    /// or this PC slept. Without it the PC would go on showing it as connected.
    pub quiet: Duration,
}

impl Default for Timing {
    fn default() -> Timing {
        Timing {
            first_message: Duration::from_secs(10),
            pairing: Duration::from_secs(120),
            beat: Duration::from_secs(10),
            quiet: Duration::from_secs(35),
        }
    }
}

/// What happened on the link, for the app.
#[derive(Clone, Debug, PartialEq)]
pub enum LinkEvent {
    /// A paired phone signed in.
    Connected {
        phone: String,
        name: String,
    },
    /// A message from a signed-in phone: a JSON object with a "type".
    Message {
        phone: String,
        message: Value,
    },
    Disconnected {
        phone: String,
    },
    /// A phone asks to pair by matching numbers: show `code` and ask Yes or No.
    PairingAsked {
        name: String,
        code: String,
    },
    /// The question is over: answered, timed out, or the phone left.
    PairingEnded,
    /// A phone was paired (and is signed in).
    Paired {
        phone: String,
        name: String,
    },
}

type Socket = WebSocketStream<Replay<TlsStream<TcpStream>>>;

struct Session {
    phone: String,
    out: mpsc::UnboundedSender<Message>,
    /// Told when the phone is unpaired or the link stops: nothing more it says is heard.
    leave: Arc<Notify>,
}

struct Shared {
    pc_name: String,
    fingerprint: String,
    fingerprint_bytes: Vec<u8>,
    phones: Mutex<Phones>,
    tickets: Mutex<Vec<(String, Instant)>>,
    sessions: Mutex<HashMap<u64, Session>>,
    /// One pairing by matching numbers at a time: the way to give it its answer.
    pending: Mutex<Option<oneshot::Sender<bool>>>,
    events: mpsc::UnboundedSender<LinkEvent>,
    timing: Timing,
    /// The deck page for web browsers (plan 9.19), once the app gives its icons.
    page: Mutex<Option<Arc<String>>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The link, listening on every network of this PC.
pub struct Link {
    shared: Arc<Shared>,
    port: u16,
    accept: JoinHandle<()>,
}

impl Link {
    /// Start listening: on `port`, or on the first free one from [`LINK_PORT`].
    pub async fn start(
        identity: Identity,
        phones: Phones,
        pc_name: &str,
        port: Option<u16>,
        timing: Timing,
    ) -> std::io::Result<(Link, mpsc::UnboundedReceiver<LinkEvent>)> {
        let listener = match port {
            Some(port) => TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await?,
            None => bind_first_free().await?,
        };
        let port = listener.local_addr()?.port();
        let config = rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_protocol_versions(&[&rustls::version::TLS13, &rustls::version::TLS12])
        .map_err(std::io::Error::other)?
        .with_no_client_auth()
        .with_single_cert(vec![identity.certificate.clone()], identity.key.clone_key())
        .map_err(std::io::Error::other)?;
        let acceptor = TlsAcceptor::from(Arc::new(config));
        let (events, receiver) = mpsc::unbounded_channel();
        let shared = Arc::new(Shared {
            pc_name: pc_name.to_string(),
            fingerprint: identity.fingerprint(),
            fingerprint_bytes: identity.fingerprint_bytes(),
            phones: Mutex::new(phones),
            tickets: Mutex::new(Vec::new()),
            sessions: Mutex::new(HashMap::new()),
            pending: Mutex::new(None),
            events,
            timing,
            page: Mutex::new(None),
        });
        let accepting = shared.clone();
        let accept = tokio::spawn(async move {
            let mut next = 0u64;
            let knocking = Arc::new(Semaphore::new(MAX_KNOCKING));
            loop {
                // A failed accept is one caller's trouble (it hung up, or the network went
                // away while the PC slept), never the end of listening: phones could then
                // not come back until the app was started again
                let Ok((tcp, _)) = listener.accept().await else {
                    tokio::time::sleep(Duration::from_millis(200)).await;
                    continue;
                };
                let Ok(place) = knocking.clone().try_acquire_owned() else {
                    continue;
                };
                next += 1;
                let _ = tcp.set_nodelay(true); // a tap should never wait for a full packet
                tokio::spawn(serve(accepting.clone(), acceptor.clone(), tcp, next, place));
            }
        });
        Ok((
            Link {
                shared,
                port,
                accept,
            },
            receiver,
        ))
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// The PC certificate's fingerprint, as the phone checks it.
    pub fn fingerprint(&self) -> &str {
        &self.shared.fingerprint
    }

    /// A one-time pairing ticket for a QR code, good for [`TICKET_LIFE`].
    pub fn new_ticket(&self) -> String {
        let ticket = random_text(NONCE_BYTES);
        let mut tickets = lock(&self.shared.tickets);
        tickets.retain(|(_, made)| made.elapsed() < TICKET_LIFE);
        tickets.push((ticket.clone(), Instant::now()));
        ticket
    }

    /// What the QR code holds: a link to the download page, so a phone without the
    /// app lands there. Everything after `#` stays on the phone.
    pub fn pair_link(&self, ticket: &str, addresses: &[String]) -> String {
        let fragment = [
            format!("v={LINK_VERSION}"),
            format!("h={}", addresses.join(",")),
            format!("p={}", self.port),
            format!("f={}", self.shared.fingerprint),
            format!("t={ticket}"),
            format!("n={}", encode_component(&self.shared.pc_name)),
        ];
        format!("{}/pair#{}", deck_core::WEBSITE, fragment.join("&"))
    }

    /// Serve the deck page to web browsers from now on (plan 9.19), drawing keys with
    /// these icons. Until then a browser gets "not found".
    pub fn serve_web_deck(&self, icons: &[(&str, &str)]) {
        let page = web::page(&web::icons_json(icons));
        *lock(&self.shared.page) = Some(Arc::new(page));
    }

    /// The address a web browser opens to pair (plan 9.19): this PC on the home
    /// network, with the ticket, the certificate's fingerprint and the PC's name after
    /// the `#`, which the browser keeps to itself.
    pub fn web_link(&self, ticket: &str, address: &str) -> String {
        let fragment = [
            format!("t={ticket}"),
            format!("f={}", self.shared.fingerprint),
            format!("n={}", encode_component(&self.shared.pc_name)),
        ];
        format!("https://{address}:{}/#{}", self.port, fragment.join("&"))
    }

    /// Send a message to every signed-in session of one phone.
    pub fn send(&self, phone: &str, message: &Value) {
        let text = message.to_string();
        for session in lock(&self.shared.sessions)
            .values()
            .filter(|s| s.phone == phone)
        {
            let _ = session.out.send(Message::text(text.clone()));
        }
    }

    /// Send a message to every signed-in phone.
    pub fn broadcast(&self, message: &Value) {
        let text = message.to_string();
        for session in lock(&self.shared.sessions).values() {
            let _ = session.out.send(Message::text(text.clone()));
        }
    }

    /// The person's answer to "pair this phone?". False if nobody is asking.
    pub fn answer_pairing(&self, yes: bool) -> bool {
        match lock(&self.shared.pending).take() {
            Some(answer) => answer.send(yes).is_ok(),
            None => false,
        }
    }

    /// The paired phones: id and name (never their secrets).
    pub fn phones(&self) -> Vec<(String, String)> {
        lock(&self.shared.phones)
            .all()
            .iter()
            .map(|phone| (phone.id.clone(), phone.name.clone()))
            .collect()
    }

    /// The paired phones in full, for the PC's Phones screen; their secrets left out.
    pub fn paired(&self) -> Vec<crate::PairedPhone> {
        lock(&self.shared.phones)
            .all()
            .iter()
            .map(|phone| crate::PairedPhone {
                secret: String::new(),
                ..phone.clone()
            })
            .collect()
    }

    /// Give a paired phone a new name (see [`crate::Phones::rename`]).
    pub fn rename(&self, phone: &str, name: &str) -> Result<String, &'static str> {
        lock(&self.shared.phones).rename(phone, name)
    }

    /// The phones signed in now, by id.
    pub fn connected(&self) -> Vec<String> {
        let mut phones: Vec<String> = lock(&self.shared.sessions)
            .values()
            .map(|s| s.phone.clone())
            .collect();
        phones.sort();
        phones.dedup();
        phones
    }

    /// Unpair a phone and close its connections.
    pub fn forget(&self, phone: &str) -> bool {
        let gone = lock(&self.shared.phones).forget(phone);
        let refusal = refused(
            "unknown_phone",
            "This phone isn't paired with this PC any more. Pair it again.",
        );
        for session in lock(&self.shared.sessions)
            .values()
            .filter(|s| s.phone == phone)
        {
            let _ = session.out.send(Message::text(refusal.to_string()));
            let _ = session.out.send(Message::Close(None));
            session.leave.notify_one();
        }
        gone
    }

    /// Stop listening and close every connection.
    pub fn stop(&self) {
        self.accept.abort();
        for session in lock(&self.shared.sessions).values() {
            let _ = session.out.send(Message::Close(None));
            session.leave.notify_one();
        }
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.stop();
    }
}

async fn bind_first_free() -> std::io::Result<TcpListener> {
    let mut last = None;
    for port in LINK_PORT..LINK_PORT + PORT_TRIES {
        match TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await {
            Ok(listener) => return Ok(listener),
            Err(error) => last = Some(error),
        }
    }
    Err(last.unwrap_or_else(|| std::io::Error::other("no free port")))
}

/// Percent-encode a name for the QR link.
fn encode_component(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect()
}

fn refused(kind: &str, text: &str) -> Value {
    json!({"type": "refused", "kind": kind, "text": text})
}

/// Why a connection ends before signing in.
struct Refusal(Value);

impl Refusal {
    fn new(kind: &str, text: &str) -> Refusal {
        Refusal(refused(kind, text))
    }
}

async fn serve(
    shared: Arc<Shared>,
    acceptor: TlsAcceptor,
    tcp: TcpStream,
    session_id: u64,
    knocking: OwnedSemaphorePermit,
) {
    let wait = shared.timing.first_message;
    let Ok(Ok(mut tls)) = timeout(wait, acceptor.accept(tcp)).await else {
        return; // not TLS, or not ours: nothing to say
    };
    // A web browser asks for the deck page first (plan 9.19); a phone goes straight on
    let Ok(Some(head)) = timeout(wait, web::read_head(&mut tls)).await else {
        return;
    };
    match web::asked(&head) {
        Asked::Link => {}
        Asked::Page => {
            let page = lock(&shared.page).clone();
            web::answer(&mut tls, page.as_deref().map(String::as_str)).await;
            return;
        }
        Asked::Nothing => {
            web::answer(&mut tls, None).await;
            return;
        }
    }
    let config = WebSocketConfig::default()
        .max_message_size(Some(MAX_MESSAGE))
        .max_frame_size(Some(MAX_MESSAGE));
    let Ok(Ok(socket)) = timeout(
        wait,
        tokio_tungstenite::accept_async_with_config(Replay::new(head, tls), Some(config)),
    )
    .await
    else {
        return;
    };
    let (mut sink, mut stream) = socket.split();
    let challenge = random_text(NONCE_BYTES);
    let hello =
        json!({"type": "hello", "v": LINK_VERSION, "pc": shared.pc_name, "challenge": challenge});
    if sink.send(Message::text(hello.to_string())).await.is_err() {
        return;
    }
    let first = match timeout(wait, next_message(&mut stream)).await {
        Ok(Some(message)) => message,
        _ => return,
    };
    let phone = match sign_in_or_pair(&shared, &first, &challenge, &mut sink, &mut stream).await {
        Ok(phone) => phone,
        Err(Refusal(message)) => {
            let _ = sink.send(Message::text(message.to_string())).await;
            let _ = sink.send(Message::Close(None)).await;
            let _ = timeout(LAST_WORDS, heard_out(&mut stream)).await;
            return;
        }
    };

    drop(knocking); // in: its place at the door is free
    let (out, mut to_send) = mpsc::unbounded_channel::<Message>();
    let welcome =
        json!({"type": "welcome", "v": LINK_VERSION, "phone": phone.id, "name": phone.name});
    let _ = out.send(Message::text(welcome.to_string()));
    let leave = Arc::new(Notify::new());
    {
        // Told under the lock, here and at the end: the app hears of coming and going in the
        // order it happened, also when one phone's connections overlap
        let mut sessions = lock(&shared.sessions);
        sessions.insert(
            session_id,
            Session {
                phone: phone.id.clone(),
                out: out.clone(),
                leave: leave.clone(),
            },
        );
        let _ = shared.events.send(LinkEvent::Connected {
            phone: phone.id.clone(),
            name: phone.name.clone(),
        });
    }
    let mut writer = tokio::spawn(async move {
        while let Some(message) = to_send.recv().await {
            let closing = matches!(message, Message::Close(_));
            if sink.send(message).await.is_err() || closing {
                break;
            }
        }
        let _ = sink.close().await;
    });

    let mut recent: Vec<Instant> = Vec::new();
    let mut warned = false;
    let mut beat = tokio::time::interval(shared.timing.beat);
    let mut heard = Instant::now();
    let mut told_to_go = false;
    loop {
        let frame = tokio::select! {
            frame = stream.next() => frame,
            _ = leave.notified() => {
                told_to_go = true;
                break;
            }
            _ = beat.tick() => {
                if heard.elapsed() >= shared.timing.quiet {
                    break;
                }
                let _ = out.send(Message::Ping(Default::default()));
                continue;
            }
        };
        let now = Instant::now();
        heard = now;
        let message = match read_frame(frame) {
            Frame::Said(message) => message,
            Frame::Nothing => continue,
            Frame::Gone => break,
        };
        recent.retain(|moment| now.duration_since(*moment) < Duration::from_secs(1));
        if recent.len() >= MESSAGES_PER_SECOND {
            // Said once a burst: an answer to each would only add to the flood
            if !std::mem::replace(&mut warned, true) {
                let skipped = refused("too_fast", "Too many taps at once; that one was skipped.");
                let _ = out.send(Message::text(skipped.to_string()));
            }
            continue;
        }
        warned = false;
        recent.push(now);
        let _ = shared.events.send(LinkEvent::Message {
            phone: phone.id.clone(),
            message,
        });
    }
    {
        let mut sessions = lock(&shared.sessions);
        sessions.remove(&session_id);
        // It came back on a new connection before this old one was given up: it never left
        if !sessions.values().any(|session| session.phone == phone.id) {
            let _ = shared
                .events
                .send(LinkEvent::Disconnected { phone: phone.id });
        }
    }
    drop(out);
    // What was waiting goes out, but a phone that vanished never takes it
    if timeout(LAST_WORDS, &mut writer).await.is_err() {
        writer.abort();
    } else if told_to_go {
        let _ = timeout(LAST_WORDS, heard_out(&mut stream)).await;
    }
}

/// Reads until the phone has closed its end too. A connection dropped with something still
/// unread is reset, and a reset takes back the last words sent ("isn't paired any more").
async fn heard_out(stream: &mut (impl StreamExt<Item = tungstenite::Result<Message>> + Unpin)) {
    while let Some(Ok(_)) = stream.next().await {}
}

/// How long the last messages to a phone may take once its connection is over.
const LAST_WORDS: Duration = Duration::from_secs(2);

/// One frame from a phone.
enum Frame {
    /// A JSON object with a "type".
    Said(Value),
    /// Something that isn't: a ping, a pong, or not one of our messages. Skipped.
    Nothing,
    /// The connection is over.
    Gone,
}

fn read_frame(frame: Option<tungstenite::Result<Message>>) -> Frame {
    match frame {
        Some(Ok(Message::Text(text))) => match serde_json::from_str::<Value>(text.as_str()) {
            Ok(message) if message["type"].is_string() => Frame::Said(message),
            _ => Frame::Nothing,
        },
        Some(Ok(Message::Close(_)) | Err(_)) | None => Frame::Gone,
        Some(Ok(_)) => Frame::Nothing,
    }
}

/// The next message from a phone that isn't signed in yet; `None` when the link ends.
async fn next_message(stream: &mut SplitStream<Socket>) -> Option<Value> {
    loop {
        match read_frame(stream.next().await) {
            Frame::Said(message) => return Some(message),
            Frame::Nothing => continue,
            Frame::Gone => return None,
        }
    }
}

async fn sign_in_or_pair(
    shared: &Arc<Shared>,
    first: &Value,
    challenge: &str,
    sink: &mut SplitSink<Socket, Message>,
    stream: &mut SplitStream<Socket>,
) -> Result<PairedPhone, Refusal> {
    if first["v"].as_u64() != Some(LINK_VERSION) {
        return Err(Refusal::new(
            "version",
            "Update the app on this phone to use it with this PC.",
        ));
    }
    match first["type"].as_str().unwrap_or_default() {
        "auth" => {
            let id = first["phone"].as_str().unwrap_or_default();
            let proof = first["proof"].as_str().unwrap_or_default();
            let mut phones = lock(&shared.phones);
            let Some(phone) = phones.find(id).cloned() else {
                return Err(Refusal::new(
                    "unknown_phone",
                    "This phone isn't paired with this PC any more. Pair it again.",
                ));
            };
            if !proof_holds(&phone.secret, challenge, &shared.fingerprint, proof) {
                return Err(Refusal::new(
                    "bad_proof",
                    "This phone couldn't prove it is paired. Pair it again.",
                ));
            }
            phones.seen(&phone.id);
            Ok(phone)
        }
        "pair" => {
            let ticket = first["ticket"].as_str().unwrap_or_default();
            let valid = {
                let mut tickets = lock(&shared.tickets);
                tickets.retain(|(_, made)| made.elapsed() < TICKET_LIFE);
                match tickets.iter().position(|(known, _)| same(known, ticket)) {
                    Some(index) => {
                        tickets.remove(index); // one phone per ticket
                        true
                    }
                    None => false,
                }
            };
            if !valid {
                return Err(Refusal::new(
                    "ticket",
                    "That QR code has been used or is too old. Show a new one on the PC.",
                ));
            }
            Ok(pair(shared, first["name"].as_str().unwrap_or_default(), sink).await)
        }
        "pair_start" => timeout(
            shared.timing.pairing,
            pair_by_numbers(shared, first, sink, stream),
        )
        .await
        .unwrap_or_else(|_| {
            lock(&shared.pending).take();
            let _ = shared.events.send(LinkEvent::PairingEnded);
            Err(Refusal::new(
                "timeout",
                "No answer on the PC. Try pairing again.",
            ))
        }),
        _ => Err(Refusal::new("malformed", "Sign in or pair first.")),
    }
}

/// Make the phone known, and tell it its id and secret over this encrypted link.
async fn pair(
    shared: &Arc<Shared>,
    name: &str,
    sink: &mut SplitSink<Socket, Message>,
) -> PairedPhone {
    let phone = lock(&shared.phones).add(name);
    let paired =
        json!({"type": "paired", "phone": phone.id, "secret": phone.secret, "name": phone.name});
    let _ = sink.send(Message::text(paired.to_string())).await;
    let _ = shared.events.send(LinkEvent::Paired {
        phone: phone.id.clone(),
        name: phone.name.clone(),
    });
    phone
}

/// Pairing by matching numbers: the phone commits to its nonce, the PC sends its own,
/// the phone reveals, and the person says Yes on the PC if both screens match.
async fn pair_by_numbers(
    shared: &Arc<Shared>,
    first: &Value,
    sink: &mut SplitSink<Socket, Message>,
    stream: &mut SplitStream<Socket>,
) -> Result<PairedPhone, Refusal> {
    let name = first["name"].as_str().unwrap_or_default().to_string();
    let promised = first["commit"].as_str().unwrap_or_default().to_string();
    let (answer_tx, answer) = oneshot::channel();
    {
        let mut pending = lock(&shared.pending);
        if pending.is_some() {
            return Err(Refusal::new(
                "busy",
                "The PC is pairing another phone. Try again in a moment.",
            ));
        }
        *pending = Some(answer_tx);
    }
    let ended = |shared: &Arc<Shared>| {
        lock(&shared.pending).take();
        let _ = shared.events.send(LinkEvent::PairingEnded);
    };
    let pc_nonce = random_text(NONCE_BYTES);
    let nonce = json!({"type": "pair_nonce", "nonce": pc_nonce});
    if sink.send(Message::text(nonce.to_string())).await.is_err() {
        ended(shared);
        return Err(Refusal::new("malformed", "The phone left."));
    }
    let reveal = next_message(stream).await;
    let phone_nonce = reveal
        .as_ref()
        .filter(|reveal| reveal["type"] == "pair_reveal")
        .and_then(|reveal| unb64(reveal["nonce"].as_str()?))
        .filter(|nonce| nonce.len() == NONCE_BYTES);
    let Some(phone_nonce) = phone_nonce.filter(|nonce| same(&commit(nonce), &promised)) else {
        ended(shared);
        return Err(Refusal::new(
            "malformed",
            "The phone's numbers didn't add up. Try pairing again.",
        ));
    };
    let pc_bytes = unb64(&pc_nonce).unwrap_or_default();
    let digits = code(&shared.fingerprint_bytes, &phone_nonce, &pc_bytes);
    let _ = shared.events.send(LinkEvent::PairingAsked {
        name: crate::phones::clean_name(&name),
        code: digits,
    });
    let _ = sink
        .send(Message::text(json!({"type": "pair_wait"}).to_string()))
        .await;
    // The answer, unless the phone gives up first
    let yes = tokio::select! {
        answer = answer => answer.unwrap_or(false),
        _ = next_message(stream) => false,
    };
    lock(&shared.pending).take();
    let _ = shared.events.send(LinkEvent::PairingEnded);
    if !yes {
        return Err(Refusal::new("declined", "The PC said no."));
    }
    Ok(pair(shared, &name, sink).await)
}

/// The address a stand-in phone on this PC uses.
pub fn local_address(port: u16) -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, port))
}
