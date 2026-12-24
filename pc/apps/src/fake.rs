//! Stand-ins for the apps, on this computer only, for the tests: each listens on a free
//! port of 127.0.0.1, answers as its app's docs say, and keeps what it was asked.

use std::sync::{Arc, Mutex};

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;

use crate::Connection;

/// One request a stand-in got: its method, path, header lines and body.
#[derive(Clone, Debug, Default)]
pub struct Asked {
    pub method: String,
    pub path: String,
    pub head: String,
    pub body: String,
}

type Handler = Box<dyn Fn(&Asked) -> (u16, String) + Send + Sync>;

/// A plain HTTP stand-in on a free port: each request is kept and answered by `answer`.
async fn serve(answer: Handler) -> (Connection, Arc<Mutex<Vec<Asked>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let keep = asked.clone();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut raw = Vec::new();
            let mut buffer = [0u8; 4096];
            // The head, then as much body as it says
            while let Ok(read) = stream.read(&mut buffer).await {
                if read == 0 {
                    break;
                }
                raw.extend_from_slice(&buffer[..read]);
                let text = String::from_utf8_lossy(&raw).to_string();
                if let Some((head, body)) = text.split_once("\r\n\r\n") {
                    let length = head
                        .lines()
                        .find_map(|l| {
                            l.to_lowercase()
                                .strip_prefix("content-length:")
                                .map(|n| n.trim().parse::<usize>().unwrap_or(0))
                        })
                        .unwrap_or(0);
                    if body.len() >= length {
                        break;
                    }
                }
            }
            let text = String::from_utf8_lossy(&raw).to_string();
            let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
            let mut words = head.split_whitespace();
            let request = Asked {
                method: words.next().unwrap_or("").into(),
                path: words.next().unwrap_or("").into(),
                head: head.into(),
                body: body.into(),
            };
            let (status, reply) = answer(&request);
            keep.lock().unwrap().push(request);
            let reply = format!(
                "HTTP/1.1 {status} X\r\nContent-Length: {}\r\n\r\n{reply}",
                reply.len()
            );
            let _ = stream.write_all(reply.as_bytes()).await;
        }
    });
    let at = Connection {
        host: "127.0.0.1".into(),
        port,
        token: String::new(),
    };
    (at, asked)
}

/// vMix's web API: 200 for a known function, 500 "Input not found" for an input it
/// hasn't got. Keeps each path it was sent.
pub struct FakeVmix {
    pub at: Connection,
    asked: Arc<Mutex<Vec<Asked>>>,
    live: Arc<Mutex<bool>>,
}

impl FakeVmix {
    pub async fn start(inputs: &[&str]) -> FakeVmix {
        let titles: String = inputs
            .iter()
            .enumerate()
            .map(|(i, title)| {
                format!(
                    r#"<input key="k{i}" number="{}" type="Capture" title="{title}">{title}</input>"#,
                    i + 1
                )
            })
            .collect();
        let inputs: Vec<String> = inputs.iter().map(|i| crate::encode(i)).collect();
        let live = Arc::new(Mutex::new(false));
        let streaming = live.clone();
        let (at, asked) = serve(Box::new(move |asked: &Asked| {
            // Its state, as XML (plan 6.69)
            if asked.path == "/api" || asked.path == "/api/" {
                let on = if *streaming.lock().unwrap() {
                    "True"
                } else {
                    "False"
                };
                return (
                    200,
                    format!(
                        "<vmix><version>27</version><inputs>{titles}</inputs><streaming>{on}</streaming></vmix>"
                    ),
                );
            }
            match asked.path.split('&').find_map(|p| p.strip_prefix("Input=")) {
                Some(input) if !inputs.iter().any(|known| known == input) => {
                    (500, "Input not found".into())
                }
                _ => (200, "Function completed successfully.".into()),
            }
        }))
        .await;
        FakeVmix { at, asked, live }
    }

    /// Streaming, as vMix would say at `/api`.
    pub fn set_live(&self, live: bool) {
        *self.live.lock().unwrap() = live;
    }

    pub fn asked(&self) -> Vec<String> {
        self.asked
            .lock()
            .unwrap()
            .iter()
            .map(|a| a.path.clone())
            .collect()
    }
}

/// An Elgato Key Light: GET gives its state, PUT changes it and answers the new state.
pub struct FakeElgato {
    pub at: Connection,
    pub state: Arc<Mutex<(bool, u8)>>,
}

impl FakeElgato {
    pub async fn start(on: bool, brightness: u8) -> FakeElgato {
        let state = Arc::new(Mutex::new((on, brightness)));
        let light = state.clone();
        let warm = Arc::new(Mutex::new(213u64));
        let (at, _) = serve(Box::new(move |asked: &Asked| {
            if asked.path != crate::elgato::PATH {
                return (404, String::new());
            }
            let mut light = light.lock().unwrap();
            if asked.method == "PUT" {
                let body: Value = serde_json::from_str(&asked.body).unwrap_or(Value::Null);
                let change = &body["lights"][0];
                if let Some(on) = change["on"].as_u64() {
                    light.0 = on == 1;
                }
                if let Some(level) = change["brightness"].as_u64() {
                    light.1 = level as u8;
                }
                if let Some(temperature) = change["temperature"].as_u64() {
                    *warm.lock().unwrap() = temperature;
                }
            }
            let temperature = *warm.lock().unwrap();
            let state = json!({"numberOfLights": 1, "lights": [{"on": u8::from(light.0), "brightness": light.1, "temperature": temperature}]});
            (200, state.to_string())
        }))
        .await;
        FakeElgato { at, state }
    }
}

/// Home Assistant: its token, its API's own check, and one light it flips with
/// light.toggle.
pub struct FakeHomeAssistant {
    pub at: Connection,
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl FakeHomeAssistant {
    pub async fn start(token: &str) -> FakeHomeAssistant {
        let token = format!("Authorization: Bearer {token}");
        let on = Arc::new(Mutex::new(false));
        let (at, asked) = serve(Box::new(move |asked: &Asked| {
            if !asked.head.lines().any(|line| line == token) {
                return (401, "401: Unauthorized".into());
            }
            // Its API's own check (plan 9.8)
            if asked.method == "GET" && asked.path == "/api/" {
                return (200, json!({"message": "API running."}).to_string());
            }
            if let Some(thing) = asked.path.strip_prefix("/api/states/") {
                return match (asked.method.as_str(), thing) {
                    ("GET", "light.desk") => {
                        let state = if *on.lock().unwrap() { "on" } else { "off" };
                        (200, json!({"entity_id": thing, "state": state}).to_string())
                    }
                    ("GET", "scene.film") => (
                        200,
                        json!({"entity_id": thing, "state": "2026-12-23T23:15:00+00:00"})
                            .to_string(),
                    ),
                    _ => (404, json!({"message": "Entity not found."}).to_string()),
                };
            }
            let body: Value = serde_json::from_str(&asked.body).unwrap_or(Value::Null);
            let known = ["light/toggle", "light/turn_on", "scene/turn_on"];
            if !known
                .iter()
                .any(|s| asked.path == format!("/api/services/{s}"))
            {
                return (400, String::new());
            }
            // As the real one (2026.12): yes, with nothing changed, to a thing it doesn't
            // have, and to one that is so already
            if asked.path != "/api/services/light/toggle" || body["entity_id"] != "light.desk" {
                return (200, "[]".into());
            }
            let mut on = on.lock().unwrap();
            *on = !*on;
            let state = if *on { "on" } else { "off" };
            (
                200,
                json!([{"entity_id": "light.desk", "state": state}]).to_string(),
            )
        }))
        .await;
        FakeHomeAssistant { at, asked }
    }

    pub fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap().clone()
    }
}

/// A Hue Bridge: pairs once its button is pressed, has two rooms and a scene, and
/// answers as the real one does, with its no inside a 200.
pub struct FakeHue {
    pub at: Connection,
    /// Whether the round button was pressed (pairing works for 30 seconds after).
    pub button: Arc<Mutex<bool>>,
    /// Each room's lights: on, and brightness out of 254.
    pub rooms: Arc<Mutex<Vec<(String, bool, i64)>>>,
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl FakeHue {
    pub const USER: &'static str = "paired-pc-user";

    pub async fn start() -> FakeHue {
        let button = Arc::new(Mutex::new(false));
        let rooms = Arc::new(Mutex::new(vec![
            ("Desk".to_string(), true, 100),
            ("Living room".to_string(), false, 200),
        ]));
        let (pressed, lights) = (button.clone(), rooms.clone());
        let (at, asked) = serve(Box::new(move |asked: &Asked| {
            let no = |kind: u64, what: &str| {
                json!([{"error": {"type": kind, "address": "/", "description": what}}]).to_string()
            };
            if asked.method == "POST" && asked.path == "/api" {
                return if *pressed.lock().unwrap() {
                    (200, json!([{"success": {"username": FakeHue::USER}}]).to_string())
                } else {
                    (200, no(101, "link button not pressed"))
                };
            }
            let Some(rest) = asked.path.strip_prefix(&format!("/api/{}", FakeHue::USER)) else {
                return (200, no(1, "unauthorized user"));
            };
            let mut rooms = lights.lock().unwrap();
            let group = |at: usize, room: &(String, bool, i64)| {
                (
                    (at + 1).to_string(),
                    json!({"name": room.0, "type": "Room", "state": {"any_on": room.1, "all_on": room.1}, "action": {"on": room.1, "bri": room.2}}),
                )
            };
            match (asked.method.as_str(), rest) {
                ("GET", "/groups") => {
                    let all: serde_json::Map<String, Value> =
                        rooms.iter().enumerate().map(|(at, room)| group(at, room)).collect();
                    (200, Value::Object(all).to_string())
                }
                ("GET", "/groups/0") => {
                    let any = rooms.iter().any(|room| room.1);
                    (200, json!({"name": "Group 0", "state": {"any_on": any}}).to_string())
                }
                ("GET", "/scenes") => (
                    200,
                    json!({"s1": {"name": "Relax", "group": "2"}, "s2": {"name": "Relax", "group": "1"}})
                        .to_string(),
                ),
                ("PUT", path) if path.starts_with("/groups/") && path.ends_with("/action") => {
                    let id = &path["/groups/".len()..path.len() - "/action".len()];
                    let body: Value = serde_json::from_str(&asked.body).unwrap_or(Value::Null);
                    let picked: Vec<usize> = match id {
                        "0" => (0..rooms.len()).collect(),
                        id => match id.parse::<usize>() {
                            Ok(n) if (1..=rooms.len()).contains(&n) => vec![n - 1],
                            _ => return (200, no(3, "resource not available")),
                        },
                    };
                    for at in picked {
                        let room = &mut rooms[at];
                        if let Some(on) = body["on"].as_bool() {
                            room.1 = on;
                        }
                        if let Some(bri) = body["bri"].as_i64() {
                            room.2 = bri.clamp(1, 254);
                        }
                        if let Some(step) = body["bri_inc"].as_i64() {
                            if !room.1 {
                                return (200, no(201, "device is set to off"));
                            }
                            room.2 = (room.2 + step).clamp(1, 254);
                        }
                        if body["scene"].is_string() {
                            room.1 = true;
                            room.2 = 144;
                        }
                    }
                    (200, json!([{"success": {path: true}}]).to_string())
                }
                _ => (200, no(3, "resource not available")),
            }
        }))
        .await;
        FakeHue {
            at,
            button,
            rooms,
            asked,
        }
    }

    /// Where it is, with the user name pairing gives.
    pub fn paired(&self) -> Connection {
        Connection {
            token: FakeHue::USER.into(),
            ..self.at.clone()
        }
    }

    pub fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap().clone()
    }
}

/// Streamlabs Desktop's remote control: JSON-RPC over a websocket, the token first.
pub struct FakeStreamlabs {
    pub at: Connection,
    calls: Arc<Mutex<Vec<String>>>,
    live: Arc<Mutex<bool>>,
}

impl FakeStreamlabs {
    pub async fn start(token: &str, scenes: &[&str]) -> FakeStreamlabs {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let calls = Arc::new(Mutex::new(Vec::new()));
        let keep = calls.clone();
        let live = Arc::new(Mutex::new(false));
        let streaming = live.clone();
        let recording = Arc::new(Mutex::new(false));
        let token = token.to_string();
        let scenes: Vec<Value> = scenes
            .iter()
            .enumerate()
            .map(|(i, name)| json!({"id": format!("scene{i}"), "name": name}))
            .collect();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let Ok(mut socket) = tokio_tungstenite::accept_async(stream).await else {
                    continue;
                };
                let mut signed_in = false;
                while let Some(Ok(Message::Text(text))) = socket.next().await {
                    let ask: Value = serde_json::from_str(text.as_str()).unwrap_or(Value::Null);
                    let method = ask["method"].as_str().unwrap_or("").to_string();
                    let resource = ask["params"]["resource"].as_str().unwrap_or("").to_string();
                    let args = ask["params"]["args"].clone();
                    keep.lock()
                        .unwrap()
                        .push(format!("{resource}.{method} {args}"));
                    let reply = if method == "auth" {
                        signed_in = args[0] == json!(token);
                        if signed_in {
                            json!({"jsonrpc": "2.0", "id": ask["id"], "result": true})
                        } else {
                            json!({"jsonrpc": "2.0", "id": ask["id"], "error": {"code": -32600, "message": "Invalid token"}})
                        }
                    } else if !signed_in {
                        json!({"jsonrpc": "2.0", "id": ask["id"], "error": {"code": -32600, "message": "Authorization required"}})
                    } else if method == "getScenes" {
                        json!({"jsonrpc": "2.0", "id": ask["id"], "result": scenes})
                    } else if method == "getModel" {
                        let status = if *streaming.lock().unwrap() {
                            "live"
                        } else {
                            "offline"
                        };
                        let record = if *recording.lock().unwrap() {
                            "recording"
                        } else {
                            "offline"
                        };
                        json!({"jsonrpc": "2.0", "id": ask["id"], "result": {"streamingStatus": status, "recordingStatus": record}})
                    } else if method == "toggleStreaming" || method == "toggleRecording" {
                        let flag = if method == "toggleStreaming" {
                            &streaming
                        } else {
                            &recording
                        };
                        let mut on = flag.lock().unwrap();
                        *on = !*on;
                        json!({"jsonrpc": "2.0", "id": ask["id"], "result": null})
                    } else {
                        json!({"jsonrpc": "2.0", "id": ask["id"], "result": null})
                    };
                    // Its own news comes between answers; a client must pass over it
                    let news = json!({"jsonrpc": "2.0", "result": {"_type": "EVENT"}});
                    let _ = socket.send(Message::text(news.to_string())).await;
                    let _ = socket.send(Message::text(reply.to_string())).await;
                }
            }
        });
        let at = Connection {
            host: "127.0.0.1".into(),
            port,
            token: String::new(),
        };
        FakeStreamlabs { at, calls, live }
    }

    /// Streaming, as Streamlabs would say in `getModel`.
    pub fn set_live(&self, live: bool) {
        *self.live.lock().unwrap() = live;
    }

    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::streamlabs::{run, Job};

    #[tokio::test]
    async fn vmix_runs_a_function_and_says_why_not() {
        let vmix = FakeVmix::start(&["Camera 1"]).await;
        let path = crate::vmix::path("Fade", "Camera 1", "").unwrap();
        let answer = crate::http::request(&vmix.at, "GET", &path, &[], None)
            .await
            .unwrap();
        assert_eq!(crate::vmix::answer(&answer), Ok(()));
        let path = crate::vmix::path("Cut", "Nope", "").unwrap();
        let answer = crate::http::request(&vmix.at, "GET", &path, &[], None)
            .await
            .unwrap();
        assert_eq!(
            crate::vmix::answer(&answer),
            Err("vMix said no: Input not found".into())
        );
        assert_eq!(vmix.asked()[0], "/api/?Function=Fade&Input=Camera%201");
    }

    #[tokio::test]
    async fn an_elgato_light_flips_and_brightens() {
        let light = FakeElgato::start(false, 40).await;
        assert_eq!(
            crate::elgato::run(&light.at, crate::elgato::Job::Toggle).await,
            Ok("Light on, 40%".into())
        );
        assert_eq!(
            crate::elgato::run(&light.at, crate::elgato::Job::Brighter).await,
            Ok("Light on, 50%".into())
        );
        assert_eq!(*light.state.lock().unwrap(), (true, 50));
    }

    #[tokio::test]
    async fn home_assistant_needs_its_token() {
        let home = FakeHomeAssistant::start("t0k").await;
        let mut at = home.at.clone();
        at.token = "t0k".into();
        let run = crate::homeassistant::run;
        assert_eq!(
            run(&at, "light.toggle", "light.desk").await,
            Ok("light.desk is on".into())
        );
        for (service, thing, said) in [
            (
                "light.toggle",
                "light.attic",
                Err("Home Assistant has no light.attic"),
            ),
            ("light.turn_on", "light.desk", Ok("light.desk is on")),
            (
                "scene.turn_on",
                "scene.film",
                Ok("Home Assistant ran scene.turn_on"),
            ),
            (
                "light.dance",
                "light.desk",
                Err("Home Assistant has no light.dance for light.desk"),
            ),
        ] {
            let said = said.map(String::from).map_err(String::from);
            assert_eq!(run(&at, service, thing).await, said);
        }
        assert_eq!(home.asked()[0].body, r#"{"entity_id":"light.desk"}"#);
        at.token = "bad".into();
        assert!(run(&at, "light.toggle", "light.desk")
            .await
            .unwrap_err()
            .contains("token"));
    }

    #[tokio::test]
    async fn hue_pairs_after_its_button_and_switches_rooms_and_scenes() {
        use crate::hue::{pair, run, Job};
        let bridge = FakeHue::start().await;
        assert!(pair(&bridge.at).await.unwrap_err().contains("round button"));
        *bridge.button.lock().unwrap() = true;
        assert_eq!(pair(&bridge.at).await, Ok(FakeHue::USER.into()));
        assert!(bridge.asked()[0].body.contains("devicetype"));
        let at = bridge.paired();
        assert_eq!(run(&at, &Job::Toggle, "desk").await, Ok("Desk off".into()));
        assert_eq!(
            run(&at, &Job::Brighter, "Living room").await,
            Ok("Living room brighter".into())
        );
        assert_eq!(
            bridge.rooms.lock().unwrap()[1],
            ("Living room".into(), true, 240)
        );
        // Dimmer on lights that are off: the bridge's own reason
        assert!(run(&at, &Job::Dimmer, "Desk")
            .await
            .unwrap_err()
            .contains("off"));
        assert_eq!(run(&at, &Job::On, "").await, Ok("All lights on".into()));
        assert!(bridge.rooms.lock().unwrap().iter().all(|room| room.1));
        assert_eq!(
            run(&at, &Job::Scene("relax".into()), "Desk").await,
            Ok("relax in Desk".into())
        );
        let sent = bridge.asked().last().unwrap().clone();
        assert_eq!(
            (sent.path.as_str(), sent.body.as_str()),
            ("/api/paired-pc-user/groups/1/action", r#"{"scene":"s2"}"#)
        );
        assert!(run(&at, &Job::On, "Attic")
            .await
            .unwrap_err()
            .contains("no room"));
        let mut stranger = at.clone();
        stranger.token = "someone".into();
        assert!(run(&stranger, &Job::On, "Desk")
            .await
            .unwrap_err()
            .contains("pair it again"));
    }

    #[tokio::test]
    async fn a_closed_app_says_so() {
        let at = Connection {
            host: "127.0.0.1".into(),
            port: 9,
            token: String::new(),
        };
        let error = crate::http::request(&at, "GET", "/", &[], None)
            .await
            .unwrap_err();
        assert!(error.contains("isn't open"), "{error}");
    }

    #[tokio::test]
    async fn streamlabs_signs_in_then_switches_scene() {
        let fake = FakeStreamlabs::start("secret", &["Game", "BRB"]).await;
        let mut at = fake.at.clone();
        at.token = "secret".into();
        assert_eq!(
            run(&at, &Job::Scene("BRB".into())).await,
            Ok("BRB on air in Streamlabs".into())
        );
        assert_eq!(
            fake.calls(),
            [
                "TcpServerService.auth [\"secret\"]",
                "ScenesService.getScenes []",
                "ScenesService.makeSceneActive [\"scene1\"]"
            ]
        );
        assert!(run(&at, &Job::Scene("Nope".into()))
            .await
            .unwrap_err()
            .contains("no scene named"));
        at.token = "wrong".into();
        assert!(run(&at, &Job::Stream).await.unwrap_err().contains("token"));
    }

    /// A stream or recording key says which way it went, as Streamlabs had it before
    #[tokio::test]
    async fn streamlabs_says_whether_it_starts_or_stops() {
        let fake = FakeStreamlabs::start("secret", &["Game"]).await;
        let mut at = fake.at.clone();
        at.token = "secret".into();
        for (job, words) in [
            (Job::Stream, "Streamlabs stream starting"),
            (Job::Stream, "Streamlabs stream ending"),
            (Job::Record, "Streamlabs recording starting"),
            (Job::Record, "Streamlabs recording stopping"),
        ] {
            assert_eq!(run(&at, &job).await, Ok(words.to_string()));
        }
        fake.set_live(true);
        assert_eq!(
            run(&at, &Job::Stream).await,
            Ok("Streamlabs stream ending".into())
        );
    }
}
