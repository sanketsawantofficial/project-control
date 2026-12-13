//! This PC on the home network: its addresses for the QR code, and its name.

use std::net::{IpAddr, Ipv4Addr, UdpSocket};

/// This PC's addresses that a phone on the same home network can reach: private IPv4
/// only, the one the PC itself sends by first. Nothing is sent to find it.
pub fn home_addresses() -> Vec<String> {
    let found: Vec<(String, Ipv4Addr)> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|interface| !interface.is_loopback())
        .filter_map(|interface| match interface.ip() {
            IpAddr::V4(ip) if ip.is_private() => Some((interface.name, ip)),
            _ => None,
        })
        .collect();
    in_order(found, outgoing_address())
}

/// The order the QR code lists them (plan 6.91): a phone's USB tethering cable first (it
/// only exists while the phone is plugged in with tethering on, and it's the direct
/// way), then the one the PC sends by, then the rest. The phone tries every one.
pub fn in_order(found: Vec<(String, Ipv4Addr)>, outgoing: Option<Ipv4Addr>) -> Vec<String> {
    let mut list: Vec<(bool, bool, Ipv4Addr)> = Vec::new();
    for (name, ip) in found {
        if list.iter().any(|(_, _, seen)| *seen == ip) {
            continue;
        }
        list.push((is_cable(&name, ip), Some(ip) == outgoing, ip));
    }
    // Stable: the cable first, then the way out, each keeping the order found
    list.sort_by_key(|(cable, out, _)| (!cable, !out));
    list.iter().map(|(_, _, ip)| ip.to_string()).collect()
}

/// A phone's USB tethering network: Windows names it a Remote NDIS adapter, and Android
/// gives it 192.168.42.x unless it picks its own.
pub fn is_cable(name: &str, ip: Ipv4Addr) -> bool {
    let name = name.to_lowercase();
    name.contains("ndis") || name.contains("usb") || ip.octets()[..3] == [192, 168, 42]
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
