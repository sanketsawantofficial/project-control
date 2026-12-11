//! Stand-ins for the apps, on this computer only, for the tests: each listens on a free
//! port of 127.0.0.1, answers as its app's docs say, and keeps what it was asked.

use std::sync::{Arc, Mutex};

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;

use crate::Connection;

/// vMix's web API: 200 for a known function, 500 "Input not found" for an input it
/// hasn't got. Keeps each path it was sent.
pub struct FakeVmix {
    pub at: Connection,
    asked: Arc<Mutex<Vec<String>>>,
}

impl FakeVmix {
    pub async fn start(inputs: &[&str]) -> FakeVmix {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let asked = Arc::new(Mutex::new(Vec::new()));
        let inputs: Vec<String> = inputs.iter().map(|i| crate::encode(i)).collect();
        let keep = asked.clone();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let mut buffer = vec![0u8; 4096];
                let read = stream.read(&mut buffer).await.unwrap_or(0);
                let text = String::from_utf8_lossy(&buffer[..read]).to_string();
                let path = text.split_whitespace().nth(1).unwrap_or("").to_string();
                keep.lock().unwrap().push(path.clone());
                let input = path.split('&').find_map(|p| p.strip_prefix("Input="));
                let reply = match input {
                    Some(input) if !inputs.iter().any(|known| known == input) => {
                        "HTTP/1.1 500 Internal Server Error\r\n\r\nInput not found".to_string()
                    }
                    _ => "HTTP/1.1 200 OK\r\n\r\nFunction completed successfully.".to_string(),
                };
                let _ = stream.write_all(reply.as_bytes()).await;
            }
        });
        let at = Connection {
            host: "127.0.0.1".into(),
            port,
            token: String::new(),
        };
        FakeVmix { at, asked }
    }

    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

/// Streamlabs Desktop's remote control: JSON-RPC over a websocket, the token first.
pub struct FakeStreamlabs {
    pub at: Connection,
    calls: Arc<Mutex<Vec<String>>>,
}

impl FakeStreamlabs {
    pub async fn start(token: &str, scenes: &[&str]) -> FakeStreamlabs {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let calls = Arc::new(Mutex::new(Vec::new()));
        let keep = calls.clone();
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
        FakeStreamlabs { at, calls }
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
}
