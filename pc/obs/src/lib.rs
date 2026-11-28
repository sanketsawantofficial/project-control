//! OBS Studio's remote control (obs-websocket v5): our own small client, and a
//! stand-in OBS that behaves like the real one, for tests and for trying the app
//! without OBS. We only ever send commands: if this app stops, OBS carries on.

pub mod client;
pub mod fake;
pub mod find;
pub mod protocol;

pub use client::{Client, Closed, ConnectError, Event, RequestError};
pub use fake::{FakeObs, FakeOptions};
pub use find::ObsRemoteSettings;
pub use protocol::Events;
