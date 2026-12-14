//! Other apps a key can control, each through its own local API, never an account or a
//! cloud (plan 9.6 and 9.7). One shape for all of them:
//!
//! - [`Connection`]: where the app is (a host on this PC or the home network, a port,
//!   and a token if it needs one). Kept in the PC's settings only: never in a key, a
//!   deck file or a phone, so a shared deck can't point anywhere or carry a token.
//! - One module per app: its requests and its answers, as plain functions with tests.
//! - [`http`] and [`ws`]: the two ways in, each with a time limit.
//! - [`fake`]: a stand-in for each app on this computer, for the tests.

pub mod check;
pub mod elgato;
pub mod fake;
pub mod homeassistant;
pub mod http;
pub mod hue;
pub mod streamlabs;
pub mod vmix;
pub mod ws;

use std::time::Duration;

/// How long an app has to answer.
pub const TIMEOUT: Duration = Duration::from_secs(3);

/// The apps there are, by the name they have in the settings file, with their usual
/// port and whether they need a token. The editor's group for each is its `pack`.
pub const APPS: [App; 5] = [
    App {
        id: "vmix",
        name: "vMix",
        port: 8088,
        token: false,
    },
    App {
        id: "streamlabs",
        name: "Streamlabs Desktop",
        port: 59650,
        token: true,
    },
    App {
        id: "elgato",
        name: "The Elgato light",
        port: 9123,
        token: false,
    },
    App {
        id: "homeassistant",
        name: "Home Assistant",
        port: 8123,
        token: true,
    },
    // The Hue Bridge's local API; its "token" is the user name pairing gives (plan 9.17)
    App {
        id: "hue",
        name: "Philips Hue",
        port: 80,
        token: true,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct App {
    pub id: &'static str,
    pub name: &'static str,
    pub port: u16,
    pub token: bool,
}

pub fn app(id: &str) -> Option<&'static App> {
    APPS.iter().find(|app| app.id == id)
}

/// Where one app is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Connection {
    pub host: String,
    pub port: u16,
    pub token: String,
}

impl Connection {
    /// Read "host:port" (or "host" for the app's usual port) and a token, refusing any
    /// host that isn't this PC or the home network.
    /// An address pasted from a browser ("http://192.168.1.20:8123/") reads the same as
    /// the bare one.
    pub fn read(app: &App, at: &str, token: &str) -> Result<Connection, String> {
        let at = at.trim();
        let lower = at.to_ascii_lowercase();
        let at = ["http://", "https://", "ws://", "wss://"]
            .iter()
            .find(|scheme| lower.starts_with(*scheme))
            .map_or(at, |scheme| &at[scheme.len()..]);
        let at = at.split(['/', '?', '#']).next().unwrap_or_default();
        let (host, port) = match at.rsplit_once(':') {
            Some((host, port)) => (
                host,
                port.parse::<u16>()
                    .ok()
                    .filter(|p| *p > 0)
                    .ok_or("The port must be a number")?,
            ),
            None => (at, app.port),
        };
        let host = if host.is_empty() { "127.0.0.1" } else { host };
        if !home_host(host) {
            return Err(
                "Only this PC or your home network: like 127.0.0.1, 192.168.1.20 or homeassistant.local"
                    .into(),
            );
        }
        let token = token.trim();
        if token.len() > 500 || token.chars().any(|c| c.is_control() || c.is_whitespace()) {
            return Err("That isn't a token".into());
        }
        if app.token && token.is_empty() {
            if app.id == "hue" {
                return Err("Pair the Hue Bridge first: press its round button, then Pair".into());
            }
            return Err(format!("{} needs its token", app.name));
        }
        Ok(Connection {
            host: host.to_lowercase(),
            port,
            token: token.to_string(),
        })
    }

    /// Where to connect: the host's address, and only one on this PC or the home
    /// network. A `.local` name (Home Assistant's, an Elgato light's) is looked up on the
    /// network first; one that turns out to point outside is refused.
    pub async fn address(&self) -> Result<std::net::SocketAddr, String> {
        let found: Vec<_> = tokio::net::lookup_host((self.host.as_str(), self.port))
            .await
            .map_err(|_| "wasn't found on your network".to_string())?
            .collect();
        found
            .into_iter()
            .find(|address| home_ip(address.ip()))
            .ok_or_else(|| "isn't on your own network".to_string())
    }
}

/// This PC (localhost, 127.x), a private home network address (10.x, 172.16-31.x,
/// 192.168.x), or a `.local` name of a device at home. Never a name on the internet.
pub fn home_host(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    if host == "localhost" {
        return true;
    }
    if let Some(name) = host.strip_suffix(".local") {
        return !name.is_empty()
            && name.split('.').all(|label| {
                !label.is_empty()
                    && !label.starts_with('-')
                    && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            });
    }
    host.parse::<std::net::Ipv4Addr>()
        .is_ok_and(|ip| home_ip(std::net::IpAddr::V4(ip)))
}

/// An address on this PC or the home network.
pub fn home_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(ip) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        std::net::IpAddr::V6(ip) => ip.is_loopback() || (ip.segments()[0] & 0xfe00) == 0xfc00,
    }
}

/// Letters, digits and -._~ as they are; everything else as %XX, for a query string.
pub fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_pc_or_the_home_network() {
        let vmix = app("vmix").unwrap();
        let at = Connection::read(vmix, "", "").unwrap();
        assert_eq!((at.host.as_str(), at.port), ("127.0.0.1", 8088));
        assert_eq!(
            Connection::read(vmix, "192.168.1.20:9000", "")
                .unwrap()
                .port,
            9000
        );
        for bad in [
            "example.com",
            "8.8.8.8",
            "http://8.8.8.8/",
            "evil.local.example.com",
            ".local",
            "a b.local",
            "127.0.0.1:x",
            "127.0.0.1:0",
        ] {
            assert!(Connection::read(vmix, bad, "").is_err(), "{bad}");
        }
        let streamlabs = app("streamlabs").unwrap();
        assert!(Connection::read(streamlabs, "", "").is_err());
        assert!(Connection::read(streamlabs, "", "a b").is_err());
        assert_eq!(Connection::read(streamlabs, "", "abc").unwrap().port, 59650);
    }

    /// Addresses as people paste them from a browser or the app's own help page
    #[test]
    fn addresses_as_people_type_them() {
        let home = app("homeassistant").unwrap();
        for (typed, host, port) in [
            ("http://192.168.1.20:8123/", "192.168.1.20", 8123),
            (
                "HTTP://192.168.1.20:8123/lovelace/0?edit=1",
                "192.168.1.20",
                8123,
            ),
            ("homeassistant.local", "homeassistant.local", 8123),
            (
                "http://homeassistant.local:8123",
                "homeassistant.local",
                8123,
            ),
            (" 10.0.0.5 ", "10.0.0.5", 8123),
        ] {
            let at = Connection::read(home, typed, "token").unwrap();
            assert_eq!((at.host.as_str(), at.port), (host, port), "{typed}");
        }
        let light = app("elgato").unwrap();
        let at = Connection::read(light, "elgato-key-light-air-ab12.local", "").unwrap();
        assert_eq!(at.port, 9123);
    }

    /// A name is only used when it points at the home network, at the moment of use
    #[tokio::test]
    async fn only_home_addresses_are_connected_to() {
        let vmix = app("vmix").unwrap();
        let here = Connection::read(vmix, "localhost:8088", "").unwrap();
        assert!(here.address().await.unwrap().ip().is_loopback());
        let away = Connection {
            host: "8.8.8.8".into(),
            port: 80,
            token: String::new(),
        };
        assert_eq!(
            away.address().await.unwrap_err(),
            "isn't on your own network"
        );
    }

    #[test]
    fn query_text_is_encoded() {
        assert_eq!(encode("Camera 1&x=2"), "Camera%201%26x%3D2");
    }
}
