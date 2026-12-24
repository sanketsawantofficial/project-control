//! Finding the PC on the home network (mDNS, `_ctrldeck._tcp`). A phone pairing without
//! the camera lists the PCs it finds, and a paired phone finds its own PC again by its
//! fingerprint when the router gives the PC a new address.
//!
//! Only the PC's name, the port and the certificate's fingerprint are announced (the
//! fingerprint is public: it identifies the certificate, it opens nothing).

use mdns_sd::{IfKind, ServiceDaemon, ServiceInfo};

use crate::server::LINK_VERSION;

/// The kind of service this app announces.
pub const SERVICE: &str = "_ctrldeck._tcp.local.";

/// The PC, announced on the home network until this is dropped.
pub struct Announcer {
    daemon: ServiceDaemon,
    fullname: String,
}

/// What this PC says about itself: its name, port and fingerprint.
pub fn service_info(pc_name: &str, port: u16, fingerprint: &str) -> Result<ServiceInfo, String> {
    let name = instance_name(pc_name);
    let host = format!("ctrldeck-{}.local.", host_label(fingerprint));
    let version = LINK_VERSION.to_string();
    let properties = [
        ("v", version.as_str()),
        ("f", fingerprint),
        ("n", name.as_str()),
    ];
    ServiceInfo::new(SERVICE, &name, &host, (), port, &properties[..])
        .map(ServiceInfo::enable_addr_auto)
        .map_err(|error| error.to_string())
}

/// The PC's name as an mDNS instance: plain, at most 63 bytes, never empty.
fn instance_name(pc_name: &str) -> String {
    let mut name: String = pc_name
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_string();
    while name.len() > 63 {
        name.pop();
    }
    if name.is_empty() {
        "PC".into()
    } else {
        name
    }
}

/// A host name label from the fingerprint: letters and digits only.
fn host_label(fingerprint: &str) -> String {
    let label: String = fingerprint
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(12)
        .collect::<String>()
        .to_ascii_lowercase();
    if label.is_empty() {
        "pc".into()
    } else {
        label
    }
}

impl Announcer {
    /// Announce the PC. An error (no network that allows it) costs only this: phones
    /// still pair with the QR code, which holds the PC's addresses.
    pub fn start(pc_name: &str, port: u16, fingerprint: &str) -> Result<Announcer, String> {
        let info = service_info(pc_name, port, fingerprint)?;
        let fullname = info.get_fullname().to_string();
        let daemon = ServiceDaemon::new().map_err(|error| error.to_string())?;
        // This PC listens on IPv4 only (server.rs): an IPv6 address would lead a phone nowhere
        daemon
            .disable_interface(IfKind::IPv6)
            .map_err(|error| error.to_string())?;
        daemon.register(info).map_err(|error| error.to_string())?;
        Ok(Announcer { daemon, fullname })
    }

    /// The service's full name, like `Streaming PC._ctrldeck._tcp.local.`.
    pub fn fullname(&self) -> &str {
        &self.fullname
    }
}

impl Drop for Announcer {
    fn drop(&mut self) {
        // Say goodbye, so phones stop listing this PC, then stop
        let _ = self.daemon.unregister(&self.fullname);
        let _ = self.daemon.shutdown();
    }
}
