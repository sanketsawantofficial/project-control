//! A small client for OBS's remote control: connect, sign in, send requests and
//! batches, and hear events. Nothing else, so nothing we don't understand.

use std::collections::HashMap;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Map, Value};
use tokio::net::TcpStream;
use tokio::sync::{broadcast, mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use crate::protocol::{self, close, op, Events, RPC_VERSION, SUBPROTOCOL};

/// How long to wait for OBS to answer the door.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// How long a request may take before we stop waiting for it.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
/// Events kept for a listener that falls behind, before it is told it missed some.
const EVENT_BACKLOG: usize = 1024;

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Something OBS told us happened.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// Its name, as OBS calls it: `CurrentProgramSceneChanged`.
    pub kind: String,
    /// Which subscription it came under.
    pub intent: u32,
    /// What it says; an empty object when it says nothing more.
    pub data: Value,
}

/// Why we couldn't connect to OBS, in words a streamer can act on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectError {
    /// Nothing answered: OBS is closed, or its WebSocket server is off.
    NotReachable(String),
    /// OBS asks for a password and we don't have one.
    NeedsPassword,
    /// OBS refused the password we sent.
    WrongPassword,
    /// This OBS speaks another version of the remote control.
    UnsupportedVersion,
    /// OBS answered in a way we didn't expect.
    Protocol(String),
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnectError::NotReachable(address) => write!(
                f,
                "OBS isn't answering at {address}. Is OBS open, with Tools > WebSocket Server Settings > Enable on?"
            ),
            ConnectError::NeedsPassword => write!(
                f,
                "OBS asks for a password and we don't have one. It is in OBS, under Tools > WebSocket Server Settings > Show Connect Info."
            ),
            ConnectError::WrongPassword => write!(
                f,
                "OBS said no to that password. Copy it again from Tools > WebSocket Server Settings > Show Connect Info."
            ),
            ConnectError::UnsupportedVersion => {
                write!(f, "This OBS is too old or too new for us. OBS 28 or newer works.")
            }
            ConnectError::Protocol(detail) => {
                write!(f, "OBS answered in a way we didn't expect: {detail}")
            }
        }
    }
}

impl std::error::Error for ConnectError {}

/// How a connection ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Closed {
    /// OBS's close code, if it sent one.
    pub code: Option<u16>,
    pub reason: String,
}

/// Why a request didn't do what it asked.
#[derive(Clone, Debug, PartialEq)]
pub enum RequestError {
    /// OBS understood the request and said no.
    Refused {
        request_type: String,
        code: u64,
        comment: Option<String>,
    },
    /// The connection ended before OBS answered.
    Closed(Closed),
    /// No answer in time. The connection is still fine.
    TimedOut,
}

impl RequestError {
    /// OBS's status code, if OBS said no.
    pub fn code(&self) -> Option<u64> {
        match self {
            RequestError::Refused { code, .. } => Some(*code),
            _ => None,
        }
    }
}

impl fmt::Display for RequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RequestError::Refused {
                request_type,
                code,
                comment,
            } => {
                write!(f, "OBS refused {request_type} (code {code})")?;
                if let Some(comment) = comment {
                    write!(f, ": {comment}")?;
                }
                Ok(())
            }
            RequestError::Closed(_) => write!(f, "The connection to OBS has ended."),
            RequestError::TimedOut => write!(f, "OBS didn't answer in time."),
        }
    }
}

impl std::error::Error for RequestError {}

/// Answers we are waiting for, and whether the connection has ended. One lock, so a
/// request can never start waiting after the end was announced.
#[derive(Default)]
struct Waiting {
    answers: HashMap<String, oneshot::Sender<Result<Value, Closed>>>,
    closed: Option<Closed>,
}

/// One connection to OBS. Dropping it closes the connection.
pub struct Client {
    outgoing: mpsc::UnboundedSender<Message>,
    waiting: Arc<Mutex<Waiting>>,
    events: broadcast::Sender<Event>,
    ended: watch::Receiver<Option<Closed>>,
    next_id: AtomicU64,
    obs_version: String,
    websocket_version: String,
    tasks: [JoinHandle<()>; 2],
}

impl Client {
    /// Connect to OBS at `url` (`ws://127.0.0.1:4455`) and sign in. `password` is the
    /// one in OBS's WebSocket Server Settings, if it has one.
    pub async fn connect(
        url: &str,
        password: Option<&str>,
        events: Events,
    ) -> Result<Client, ConnectError> {
        let mut request = url
            .into_client_request()
            .map_err(|error| ConnectError::Protocol(error.to_string()))?;
        request.headers_mut().insert(
            "Sec-WebSocket-Protocol",
            HeaderValue::from_static(SUBPROTOCOL),
        );
        let (mut socket, _) =
            match tokio::time::timeout(CONNECT_TIMEOUT, tokio_tungstenite::connect_async(request))
                .await
            {
                Ok(Ok(connected)) => connected,
                Ok(Err(_)) | Err(_) => return Err(ConnectError::NotReachable(url.to_string())),
            };

        let hello = read_op(&mut socket, op::HELLO).await?;
        let text = |field: &str| hello[field].as_str().unwrap_or_default().to_string();
        let (obs_version, websocket_version) =
            (text("obsStudioVersion"), text("obsWebSocketVersion"));
        let mut identify = json!({"rpcVersion": RPC_VERSION, "eventSubscriptions": events.0});
        if let Some(challenge) = hello.get("authentication") {
            let password = password.filter(|p| !p.is_empty());
            let Some(password) = password else {
                let _ = socket.close(None).await;
                return Err(ConnectError::NeedsPassword);
            };
            let salt = challenge["salt"].as_str().unwrap_or_default();
            let challenge = challenge["challenge"].as_str().unwrap_or_default();
            identify["authentication"] = Value::from(protocol::auth(password, salt, challenge));
        }
        send_op(&mut socket, op::IDENTIFY, identify).await?;
        read_op(&mut socket, op::IDENTIFIED).await?;

        let (sink, stream) = socket.split();
        let (outgoing, to_send) = mpsc::unbounded_channel();
        let waiting = Arc::new(Mutex::new(Waiting::default()));
        let (events_tx, _) = broadcast::channel(EVENT_BACKLOG);
        let (end_tx, ended) = watch::channel(None);
        let writer = tokio::spawn(write_all(sink, to_send));
        let reader = tokio::spawn(read_all(stream, waiting.clone(), events_tx.clone(), end_tx));
        let mut client = Client {
            outgoing,
            waiting,
            events: events_tx,
            ended,
            next_id: AtomicU64::new(1),
            obs_version,
            websocket_version,
            tasks: [writer, reader],
        };
        // OBS 30 and 31 don't say their version when they greet: ask (plan 8.15, found
        // against real OBS 30: "Connected to OBS" showed no number)
        if client.obs_version.is_empty() {
            if let Ok(version) = client.call("GetVersion", Value::Null).await {
                client.obs_version = version["obsVersion"].as_str().unwrap_or_default().into();
            }
        }
        Ok(client)
    }

    /// OBS's own version, like "32.0.0" (empty if this OBS doesn't say).
    pub fn obs_version(&self) -> &str {
        &self.obs_version
    }

    /// The version of OBS's remote control, like "5.6.3".
    pub fn websocket_version(&self) -> &str {
        &self.websocket_version
    }

    /// True until the connection ends.
    pub fn is_connected(&self) -> bool {
        self.ended.borrow().is_none()
    }

    /// Ask OBS to do or tell something. Gives `responseData`, or an empty object.
    pub async fn call(&self, request_type: &str, data: Value) -> Result<Value, RequestError> {
        self.call_within(request_type, data, REQUEST_TIMEOUT).await
    }

    /// As [`Client::call`], waiting at most `timeout`.
    pub async fn call_within(
        &self,
        request_type: &str,
        data: Value,
        timeout: Duration,
    ) -> Result<Value, RequestError> {
        let mut request = json!({"requestType": request_type});
        if !data.is_null() {
            request["requestData"] = data;
        }
        let answer = self.ask(op::REQUEST, request, timeout).await?;
        let status = &answer["requestStatus"];
        if status["result"].as_bool() == Some(true) {
            Ok(match answer.get("responseData") {
                Some(Value::Object(data)) => Value::Object(data.clone()),
                _ => Value::Object(Map::new()),
            })
        } else {
            Err(RequestError::Refused {
                request_type: request_type.to_string(),
                code: status["code"].as_u64().unwrap_or(0),
                comment: status["comment"].as_str().map(str::to_string),
            })
        }
    }

    /// Several requests in one go, run in order. Each result is OBS's own: its
    /// `requestType`, `requestStatus` and `responseData`. With `halt_on_failure`, OBS
    /// stops at the first that fails and the list ends there.
    pub async fn batch(
        &self,
        requests: &[(&str, Value)],
        halt_on_failure: bool,
    ) -> Result<Vec<Value>, RequestError> {
        self.batch_within(requests, halt_on_failure, REQUEST_TIMEOUT)
            .await
    }

    /// As [`Client::batch`], waiting at most `timeout`.
    pub async fn batch_within(
        &self,
        requests: &[(&str, Value)],
        halt_on_failure: bool,
        timeout: Duration,
    ) -> Result<Vec<Value>, RequestError> {
        let requests: Vec<Value> = requests
            .iter()
            .map(|(kind, data)| {
                let mut request = json!({"requestType": kind});
                if !data.is_null() {
                    request["requestData"] = data.clone();
                }
                request
            })
            .collect();
        let batch = json!({"haltOnFailure": halt_on_failure, "requests": requests});
        let answer = self.ask(op::REQUEST_BATCH, batch, timeout).await?;
        Ok(answer["results"].as_array().cloned().unwrap_or_default())
    }

    /// Hear every event from now on. A listener that falls far behind is told how
    /// many it missed (`RecvError::Lagged`) and should ask OBS for the state again.
    pub fn events(&self) -> broadcast::Receiver<Event> {
        self.events.subscribe()
    }

    /// Wait for the next event of this kind.
    pub async fn wait_for_event(&self, kind: &str, timeout: Duration) -> Option<Value> {
        let mut events = self.events();
        tokio::time::timeout(timeout, async {
            loop {
                match events.recv().await {
                    Ok(event) if event.kind == kind => return Some(event.data),
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => return None,
                }
            }
        })
        .await
        .ok()
        .flatten()
    }

    /// Ask OBS for other events from now on.
    pub async fn reidentify(&self, events: Events) -> Result<(), RequestError> {
        let message = json!({"op": op::REIDENTIFY, "d": {"eventSubscriptions": events.0}});
        self.outgoing
            .send(Message::text(message.to_string()))
            .map_err(|_| RequestError::Closed(self.end_reason()))
    }

    /// Wait until the connection ends, and say how.
    pub async fn closed(&self) -> Closed {
        let mut ended = self.ended.clone();
        let reason = match ended.wait_for(Option::is_some).await {
            Ok(reason) => reason.clone(),
            Err(_) => None,
        };
        reason.unwrap_or_else(|| self.end_reason())
    }

    /// Close the connection. Requests still waiting fail with `Closed`.
    pub async fn close(&self) {
        let _ = self.outgoing.send(Message::Close(None));
        let _ = tokio::time::timeout(Duration::from_secs(2), self.closed()).await;
    }

    fn end_reason(&self) -> Closed {
        self.ended.borrow().clone().unwrap_or_default()
    }

    async fn ask(
        &self,
        kind: u64,
        mut body: Value,
        timeout: Duration,
    ) -> Result<Value, RequestError> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed).to_string();
        body["requestId"] = Value::from(id.clone());
        let (answer_tx, answer) = oneshot::channel();
        {
            let mut waiting = self
                .waiting
                .lock()
                .expect("the waiting list is never poisoned");
            if let Some(closed) = &waiting.closed {
                return Err(RequestError::Closed(closed.clone()));
            }
            waiting.answers.insert(id.clone(), answer_tx);
        }
        let message = json!({"op": kind, "d": body});
        if self
            .outgoing
            .send(Message::text(message.to_string()))
            .is_err()
        {
            self.forget(&id);
            return Err(RequestError::Closed(self.end_reason()));
        }
        match tokio::time::timeout(timeout, answer).await {
            Ok(Ok(Ok(answer))) => Ok(answer),
            Ok(Ok(Err(closed))) => Err(RequestError::Closed(closed)),
            Ok(Err(_)) => Err(RequestError::Closed(self.end_reason())),
            Err(_) => {
                self.forget(&id);
                Err(RequestError::TimedOut)
            }
        }
    }

    fn forget(&self, id: &str) {
        let mut waiting = self
            .waiting
            .lock()
            .expect("the waiting list is never poisoned");
        waiting.answers.remove(id);
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // The writer sends the close and ends; the reader ends when OBS answers it.
        // If OBS never does, stop the reader a moment later rather than leave it.
        let _ = self.outgoing.send(Message::Close(None));
        let reader = self.tasks[1].abort_handle();
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => {
                runtime.spawn(async move {
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    reader.abort();
                });
            }
            Err(_) => reader.abort(),
        }
    }
}

async fn read_op(socket: &mut Socket, expected: u64) -> Result<Value, ConnectError> {
    let message = tokio::time::timeout(CONNECT_TIMEOUT, socket.next())
        .await
        .map_err(|_| ConnectError::Protocol("OBS went quiet while connecting".into()))?;
    match message {
        Some(Ok(Message::Text(text))) => {
            let message: Value = serde_json::from_str(text.as_str())
                .map_err(|_| ConnectError::Protocol("not JSON".into()))?;
            if message["op"].as_u64() != Some(expected) {
                return Err(ConnectError::Protocol(format!(
                    "expected op {expected}, got {}",
                    message["op"]
                )));
            }
            Ok(message["d"].clone())
        }
        Some(Ok(Message::Close(Some(frame)))) => Err(match u16::from(frame.code) {
            close::AUTHENTICATION_FAILED => ConnectError::WrongPassword,
            close::UNSUPPORTED_RPC_VERSION => ConnectError::UnsupportedVersion,
            code => ConnectError::Protocol(format!("closed with {code}: {}", frame.reason)),
        }),
        Some(Ok(_)) => Err(ConnectError::Protocol("unexpected message".into())),
        Some(Err(error)) => Err(ConnectError::Protocol(error.to_string())),
        None => Err(ConnectError::Protocol("closed while connecting".into())),
    }
}

async fn send_op(socket: &mut Socket, kind: u64, data: Value) -> Result<(), ConnectError> {
    let message = json!({"op": kind, "d": data});
    socket
        .send(Message::text(message.to_string()))
        .await
        .map_err(|error| ConnectError::Protocol(error.to_string()))
}

async fn write_all(
    mut sink: futures_util::stream::SplitSink<Socket, Message>,
    mut to_send: mpsc::UnboundedReceiver<Message>,
) {
    while let Some(message) = to_send.recv().await {
        let closing = matches!(message, Message::Close(_));
        if sink.send(message).await.is_err() || closing {
            break;
        }
    }
    let _ = sink.close().await;
}

async fn read_all(
    mut stream: futures_util::stream::SplitStream<Socket>,
    waiting: Arc<Mutex<Waiting>>,
    events: broadcast::Sender<Event>,
    ended: watch::Sender<Option<Closed>>,
) {
    let mut how = Closed {
        code: None,
        reason: "The connection to OBS was lost.".into(),
    };
    while let Some(message) = stream.next().await {
        match message {
            Ok(Message::Text(text)) => {
                let Ok(message) = serde_json::from_str::<Value>(text.as_str()) else {
                    continue;
                };
                let data = message["d"].clone();
                match message["op"].as_u64() {
                    Some(op::EVENT) => {
                        let kind = data["eventType"].as_str().unwrap_or_default().to_string();
                        let intent = data["eventIntent"].as_u64().unwrap_or(0) as u32;
                        let data = match data.get("eventData") {
                            Some(Value::Object(fields)) => Value::Object(fields.clone()),
                            _ => Value::Object(Map::new()),
                        };
                        // Nobody listening is fine: events are news, not orders
                        let _ = events.send(Event { kind, intent, data });
                    }
                    Some(op::REQUEST_RESPONSE) | Some(op::REQUEST_BATCH_RESPONSE) => {
                        let id = data["requestId"].as_str().unwrap_or_default().to_string();
                        let answer = waiting
                            .lock()
                            .expect("the waiting list is never poisoned")
                            .answers
                            .remove(&id);
                        if let Some(answer) = answer {
                            let _ = answer.send(Ok(data));
                        }
                    }
                    _ => {}
                }
            }
            Ok(Message::Close(frame)) => {
                if let Some(frame) = frame {
                    how = Closed {
                        code: Some(u16::from(frame.code)),
                        reason: frame.reason.to_string(),
                    };
                } else {
                    how.reason = "OBS closed the connection.".into();
                }
                break;
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    if how.code == Some(close::SESSION_INVALIDATED) {
        how.reason = "OBS ended this session.".into();
    }
    let answers = {
        let mut waiting = waiting.lock().expect("the waiting list is never poisoned");
        waiting.closed = Some(how.clone());
        std::mem::take(&mut waiting.answers)
    };
    for (_, answer) in answers {
        let _ = answer.send(Err(how.clone()));
    }
    let _ = ended.send(Some(how));
}
