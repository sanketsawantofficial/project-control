//! The numbers both sides of obs-websocket v5 agree on, and the password answer.
//! <https://github.com/obsproject/obs-websocket/blob/master/docs/generated/protocol.md>

use std::ops::BitOr;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use sha2::{Digest, Sha256};

/// The protocol version we speak.
pub const RPC_VERSION: u64 = 1;
/// OBS's WebSocket sub-protocol: JSON in text frames.
pub const SUBPROTOCOL: &str = "obswebsocket.json";

/// What each message is (its "op").
pub mod op {
    pub const HELLO: u64 = 0;
    pub const IDENTIFY: u64 = 1;
    pub const IDENTIFIED: u64 = 2;
    pub const REIDENTIFY: u64 = 3;
    pub const EVENT: u64 = 5;
    pub const REQUEST: u64 = 6;
    pub const REQUEST_RESPONSE: u64 = 7;
    pub const REQUEST_BATCH: u64 = 8;
    pub const REQUEST_BATCH_RESPONSE: u64 = 9;
}

/// Why OBS closed the connection.
pub mod close {
    pub const NOT_IDENTIFIED: u16 = 4007;
    pub const AUTHENTICATION_FAILED: u16 = 4009;
    pub const UNSUPPORTED_RPC_VERSION: u16 = 4010;
    pub const SESSION_INVALIDATED: u16 = 4011;
}

/// What OBS says about a request.
pub mod status {
    pub const SUCCESS: u64 = 100;
    pub const UNKNOWN_REQUEST_TYPE: u64 = 204;
    pub const MISSING_REQUEST_FIELD: u64 = 300;
    pub const INVALID_REQUEST_FIELD_TYPE: u64 = 400;
    pub const OUTPUT_RUNNING: u64 = 500;
    pub const OUTPUT_NOT_RUNNING: u64 = 501;
    pub const STUDIO_MODE_NOT_ACTIVE: u64 = 506;
    pub const RESOURCE_NOT_FOUND: u64 = 600;
    pub const RESOURCE_ALREADY_EXISTS: u64 = 601;
    pub const INVALID_RESOURCE_STATE: u64 = 604;
}

/// Which events OBS should send us. Ask only for what is needed: the meters, for
/// one, arrive 20 times a second.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Events(pub u32);

impl Events {
    pub const NONE: Events = Events(0);
    pub const GENERAL: Events = Events(1 << 0);
    pub const CONFIG: Events = Events(1 << 1);
    pub const SCENES: Events = Events(1 << 2);
    pub const INPUTS: Events = Events(1 << 3);
    pub const TRANSITIONS: Events = Events(1 << 4);
    pub const FILTERS: Events = Events(1 << 5);
    pub const OUTPUTS: Events = Events(1 << 6);
    pub const SCENE_ITEMS: Events = Events(1 << 7);
    pub const MEDIA_INPUTS: Events = Events(1 << 8);
    pub const VENDORS: Events = Events(1 << 9);
    pub const UI: Events = Events(1 << 10);
    /// Everything but the high-volume events: what OBS sends when not told otherwise.
    pub const ALL: Events = Events((1 << 11) - 1);
    /// High-volume events: OBS sends these only when asked for by name.
    pub const INPUT_VOLUME_METERS: Events = Events(1 << 16);
    pub const INPUT_ACTIVE_STATE_CHANGED: Events = Events(1 << 17);
    pub const INPUT_SHOW_STATE_CHANGED: Events = Events(1 << 18);
    pub const SCENE_ITEM_TRANSFORM_CHANGED: Events = Events(1 << 19);

    /// True if any of `other`'s events are among these.
    pub fn overlaps(self, other: Events) -> bool {
        self.0 & other.0 != 0
    }
}

impl BitOr for Events {
    type Output = Events;

    fn bitor(self, other: Events) -> Events {
        Events(self.0 | other.0)
    }
}

/// The answer to OBS's password challenge. The password itself is never sent.
pub fn auth(password: &str, salt: &str, challenge: &str) -> String {
    let secret = STANDARD.encode(Sha256::digest(format!("{password}{salt}").as_bytes()));
    STANDARD.encode(Sha256::digest(format!("{secret}{challenge}").as_bytes()))
}
