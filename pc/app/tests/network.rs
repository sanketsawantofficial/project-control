use std::net::Ipv4Addr;

use deck_app::network::{in_order, is_cable};

#[test]
fn the_usb_cable_comes_first_in_the_qr_code() {
    let wifi = Ipv4Addr::new(192, 168, 1, 20);
    let cable = Ipv4Addr::new(192, 168, 42, 129);
    let other = Ipv4Addr::new(10, 0, 0, 5);
    let found = vec![
        ("Wi-Fi".to_string(), wifi),
        ("vEthernet".to_string(), other),
        ("Ethernet 3".to_string(), cable),
        ("Wi-Fi".to_string(), wifi),
    ];
    assert_eq!(
        in_order(found.clone(), Some(wifi)),
        ["192.168.42.129", "192.168.1.20", "10.0.0.5"]
    );
    // No cable: the way out first, as before
    assert_eq!(
        in_order(found[..2].to_vec(), Some(other)),
        ["10.0.0.5", "192.168.1.20"]
    );
    assert!(is_cable(
        "Remote NDIS based Internet Sharing Device",
        Ipv4Addr::new(192, 168, 7, 3)
    ));
    assert!(!is_cable("Wi-Fi", wifi));
}
