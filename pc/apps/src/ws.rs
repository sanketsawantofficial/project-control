//! A JSON websocket to an app on this PC or the home network (plain ws://), one
//! request at a time: each waits for the answer with its own id, within the time limit.

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use crate::Connection;

pub struct Session {
    socket: WebSocketStream<MaybeTlsStream<TcpStream>>,
}

impl Session {
    pub async fn open(at: &Connection, path: &str) -> Result<Session, String> {
        let url = format!("ws://{}:{}{path}", at.host, at.port);
        let (socket, _) = timeout(crate::TIMEOUT, tokio_tungstenite::connect_async(url))
            .await
            .map_err(|_| "didn't answer".to_string())?
            .map_err(|_| "isn't open, or its control is off".to_string())?;
        Ok(Session { socket })
    }

    /// Send one request and wait for the answer whose "id" matches; other messages
    /// (the app's own news) are passed over.
    pub async fn call(&mut self, request: Value) -> Result<Value, String> {
        let id = request["id"].clone();
        let work = async {
            self.socket
                .send(Message::text(request.to_string()))
                .await
                .map_err(|_| "stopped answering".to_string())?;
            while let Some(message) = self.socket.next().await {
                let Ok(Message::Text(text)) = message else {
                    continue;
                };
                let Ok(answer) = serde_json::from_str::<Value>(text.as_str()) else {
                    continue;
                };
                if answer["id"] == id {
                    return Ok(answer);
                }
            }
            Err("stopped answering".to_string())
        };
        timeout(crate::TIMEOUT, work)
            .await
            .map_err(|_| "didn't answer".to_string())?
    }
}
