//! The link between the phone and the PC (docs/rebuild-architecture.md, "The link"):
//! encrypted both ways with TLS, the phone trusting only its own PC's certificate,
//! pairing by a one-time QR ticket or by matching numbers, and sign-in by a signed
//! challenge.

pub mod announce;
pub mod glue;
pub mod identity;
pub mod pairing;
pub mod panel;
pub mod phone;
pub mod phones;
pub mod server;
pub mod web;

pub use announce::Announcer;
pub use identity::Identity;
pub use phone::StandInPhone;
pub use phones::{PairedPhone, Phones};
pub use server::{Link, LinkEvent, Timing};
