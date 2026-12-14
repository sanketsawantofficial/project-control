//! Streamlabs Desktop, through its remote control API (Streamlabs Desktop API docs):
//! JSON-RPC 2.0 over a websocket (SockJS, whose plain websocket is at /api/websocket,
//! on port 59650), where the first request of each connection is `auth` to
//! `TcpServerService` with the token from Settings › Remote Control › show details.
//! Untested against the real app so far: tested against the stand-in in [`crate::fake`].

use serde_json::{json, Value};

use crate::ws::Session;
use crate::Connection;

pub const PATH: &str = "/api/websocket";

/// What a Streamlabs key does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Job {
    Scene(String),
    Stream,
    Record,
    Replay,
}

/// One JSON-RPC request to a service of Streamlabs.
pub fn request(id: u64, resource: &str, method: &str, args: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": {"resource": resource, "args": args}})
}

/// The result of an answer, or the error it gives.
pub fn result(answer: &Value) -> Result<Value, String> {
    if let Some(error) = answer.get("error") {
        let words = error["message"].as_str().unwrap_or("an error");
        return Err(format!(
            "Streamlabs said no: {}",
            words.chars().take(120).collect::<String>()
        ));
    }
    Ok(answer.get("result").cloned().unwrap_or(Value::Null))
}

/// The id of the scene with this name, from `ScenesService.getScenes`.
pub fn scene_id(scenes: &Value, name: &str) -> Option<String> {
    scenes
        .as_array()?
        .iter()
        .find(|scene| scene["name"] == name)
        .and_then(|scene| scene["id"].as_str())
        .map(str::to_string)
}

/// Whether Streamlabs is streaming (plan 6.69), from `StreamingService.getModel`'s
/// `streamingStatus`: "live" and "reconnecting" are live. None when it doesn't say.
pub async fn live(at: &Connection) -> Result<Option<bool>, String> {
    let mut session = Session::open(at, PATH).await?;
    let signed_in = result(
        &session
            .call(request(1, "TcpServerService", "auth", json!([at.token])))
            .await?,
    );
    if signed_in.is_err() {
        return Err("Streamlabs didn't take the token".into());
    }
    let model = result(
        &session
            .call(request(2, "StreamingService", "getModel", json!([])))
            .await?,
    )?;
    Ok(model["streamingStatus"]
        .as_str()
        .map(|status| matches!(status, "live" | "reconnecting")))
}

/// What a stream or recording key did, from Streamlabs' status before the switch:
/// "offline" starts it; anything else stops it.
pub fn toggle_words(thing: &str, before: Option<&str>) -> String {
    match (thing, before) {
        (_, Some("offline")) => format!("Streamlabs {thing} starting"),
        ("stream", Some(_)) => "Streamlabs stream ending".into(),
        (_, Some(_)) => format!("Streamlabs {thing} stopping"),
        (_, None) => format!("Streamlabs {thing} switched"),
    }
}

/// Run one job, and say what Streamlabs confirmed.
pub async fn run(at: &Connection, job: &Job) -> Result<String, String> {
    let mut session = Session::open(at, PATH).await?;
    let mut id = 0;
    let mut ask = |resource: &str, method: &str, args: Value| {
        id += 1;
        request(id, resource, method, args)
    };
    let signed_in = result(
        &session
            .call(ask("TcpServerService", "auth", json!([at.token])))
            .await?,
    );
    if signed_in.is_err() {
        return Err(
            "Streamlabs didn't take the token: copy it again from its Remote Control settings"
                .into(),
        );
    }
    match job {
        Job::Scene(name) => {
            let scenes = result(
                &session
                    .call(ask("ScenesService", "getScenes", json!([])))
                    .await?,
            )?;
            let Some(scene) = scene_id(&scenes, name) else {
                return Err(format!("Streamlabs has no scene named {name}"));
            };
            result(
                &session
                    .call(ask("ScenesService", "makeSceneActive", json!([scene])))
                    .await?,
            )?;
            Ok(format!("{name} on air in Streamlabs"))
        }
        Job::Stream | Job::Record => {
            // Which way the switch goes, read first: the key says what happened
            let model = result(
                &session
                    .call(ask("StreamingService", "getModel", json!([])))
                    .await?,
            )?;
            let (method, status, thing) = if *job == Job::Stream {
                ("toggleStreaming", "streamingStatus", "stream")
            } else {
                ("toggleRecording", "recordingStatus", "recording")
            };
            result(
                &session
                    .call(ask("StreamingService", method, json!([])))
                    .await?,
            )?;
            Ok(toggle_words(thing, model[status].as_str()))
        }
        Job::Replay => {
            result(
                &session
                    .call(ask("StreamingService", "saveReplay", json!([])))
                    .await?,
            )?;
            Ok("Streamlabs saved a replay".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_and_answers() {
        assert_eq!(
            request(1, "TcpServerService", "auth", json!(["t"])),
            json!({"jsonrpc": "2.0", "id": 1, "method": "auth", "params": {"resource": "TcpServerService", "args": ["t"]}})
        );
        assert_eq!(result(&json!({"id": 1, "result": true})), Ok(json!(true)));
        assert!(result(&json!({"id": 1, "error": {"message": "Invalid token"}})).is_err());
        let scenes = json!([{"id": "a1", "name": "Game"}, {"id": "b2", "name": "BRB"}]);
        assert_eq!(scene_id(&scenes, "BRB").as_deref(), Some("b2"));
        assert_eq!(scene_id(&scenes, "Nope"), None);
    }
}
