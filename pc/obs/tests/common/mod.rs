//! Helpers the OBS tests share.

#![allow(dead_code)]

use deck_obs::{Client, Event, Events, FakeObs, RequestError};
use serde_json::{json, Value};
use tokio::sync::broadcast;

/// Every event but the meters.
pub const EVERYTHING: Events = Events::ALL;

/// A stand-in OBS and a client signed in to it.
pub async fn connected() -> (FakeObs, Client) {
    let fake = FakeObs::start()
        .await
        .expect("a free port on this computer");
    let client = Client::connect(&fake.url(), None, EVERYTHING)
        .await
        .expect("the stand-in answers");
    (fake, client)
}

/// Every event already sent has arrived: OBS answers in order on one socket, so the
/// answer to one more request comes after them.
pub async fn quiet(client: &Client) {
    client
        .call("GetVersion", Value::Null)
        .await
        .expect("OBS answers");
}

/// The code OBS refused a request with.
pub async fn refused(client: &Client, request: &str, data: Value) -> u64 {
    match client.call(request, data).await {
        Err(RequestError::Refused { code, .. }) => code,
        other => panic!("{request} should be refused, got {other:?}"),
    }
}

/// Every event of the given kinds, in the order OBS sent them.
pub struct Heard {
    events: broadcast::Receiver<Event>,
    kinds: Vec<&'static str>,
    seen: Vec<(String, Value)>,
}

impl Heard {
    pub fn new(client: &Client, kinds: &[&'static str]) -> Heard {
        Heard {
            events: client.events(),
            kinds: kinds.to_vec(),
            seen: Vec::new(),
        }
    }

    pub async fn settle(&mut self, client: &Client) -> Vec<(String, Value)> {
        quiet(client).await;
        while let Ok(event) = self.events.try_recv() {
            if self.kinds.contains(&event.kind.as_str()) {
                self.seen.push((event.kind, event.data));
            }
        }
        self.seen.clone()
    }
}

pub fn scene(name: &str) -> Value {
    json!({"sceneName": name})
}
