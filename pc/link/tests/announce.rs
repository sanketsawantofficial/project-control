//! Finding the PC on the home network: what it announces, and that a phone looking for
//! the service finds it with its fingerprint.

use std::time::{Duration, Instant};

use deck_link::announce::{service_info, Announcer, SERVICE};
use mdns_sd::{ServiceDaemon, ServiceEvent};

#[test]
fn the_pc_announces_its_name_port_and_fingerprint_only() {
    let info = service_info("Streaming PC", 8780, "Ab-12_cdEFghIJklMNop").unwrap();
    assert_eq!(info.get_type(), SERVICE);
    assert_eq!(info.get_fullname(), "Streaming PC._ctrldeck._tcp.local.");
    assert_eq!(info.get_port(), 8780);
    assert_eq!(info.get_property_val_str("v"), Some("2"));
    assert_eq!(info.get_property_val_str("f"), Some("Ab-12_cdEFghIJklMNop"));
    assert_eq!(info.get_property_val_str("n"), Some("Streaming PC"));
    assert_eq!(info.get_properties().len(), 3, "nothing else is announced");
    assert_eq!(info.get_hostname(), "ctrldeck-ab12cdefghij.local.");
}

#[test]
fn an_odd_pc_name_still_makes_a_good_announcement() {
    let info = service_info("  \u{7}  ", 8781, "").unwrap();
    assert_eq!(info.get_property_val_str("n"), Some("PC"));
    assert_eq!(info.get_hostname(), "ctrldeck-pc.local.");
    let long = "x".repeat(100);
    let info = service_info(&long, 8781, "f").unwrap();
    assert_eq!(info.get_property_val_str("n").unwrap().len(), 63);
}

/// A phone browsing the home network finds the PC, with the fingerprint it pins.
#[test]
fn a_phone_looking_for_pcs_finds_this_one() {
    let fingerprint = format!("test{}", std::process::id());
    let announcer = Announcer::start("Test PC", 8789, &fingerprint).unwrap();
    let phone = ServiceDaemon::new().unwrap();
    let found = phone.browse(SERVICE).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut seen = None;
    while Instant::now() < deadline && seen.is_none() {
        if let Ok(ServiceEvent::ServiceResolved(service)) =
            found.recv_timeout(Duration::from_millis(200))
        {
            if service.get_property_val_str("f") == Some(fingerprint.as_str()) {
                seen = Some((service.get_port(), service.get_fullname().to_string()));
            }
        }
    }
    let _ = phone.shutdown();
    assert_eq!(
        seen,
        Some((8789, announcer.fullname().to_string())),
        "the phone should find the PC on the home network"
    );
}
