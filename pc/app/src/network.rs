//! This PC on the home network: its addresses for the QR code, and its name.

use std::net::{IpAddr, Ipv4Addr, UdpSocket};

/// This PC's addresses that a phone on the same home network can reach: private IPv4
/// only, the one the PC itself sends by first. Nothing is sent to find it.
pub fn home_addresses() -> Vec<String> {
    let mut found: Vec<Ipv4Addr> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|interface| !interface.is_loopback())
        .filter_map(|interface| match interface.ip() {
            IpAddr::V4(ip) if ip.is_private() => Some(ip),
            _ => None,
        })
        .collect();
    found.dedup();
    if let Some(first) = outgoing_address() {
        if let Some(at) = found.iter().position(|ip| *ip == first) {
            found.remove(at);
            found.insert(0, first);
        }
    }
    found.iter().map(Ipv4Addr::to_string).collect()
}

/// The address this PC would send from: "connecting" a UDP socket only picks the
/// route, it sends nothing.
fn outgoing_address() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?; // TEST-NET-1: never routed anywhere real
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_unspecified() => Some(ip),
        _ => None,
    }
}

/// The PC's own name, as Windows (or this computer) calls it.
pub fn pc_name() -> String {
    let from_env = std::env::var("COMPUTERNAME").ok();
    let from_file = || {
        std::fs::read_to_string("/etc/hostname")
            .ok()
            .map(|text| text.trim().to_string())
    };
    from_env
        .or_else(from_file)
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "This PC".into())
}
