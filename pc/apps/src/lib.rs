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
pub mod streamlabs;
pub mod vmix;
pub mod ws;

use std::time::Duration;

/// How long an app has to answer.
pub const TIMEOUT: Duration = Duration::from_secs(3);

/// The apps there are, by the name they have in the settings file, with their usual
/// port and whether they need a token. The editor's group for each is its `pack`.
pub const APPS: [App; 4] = [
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
    pub fn read(app: &App, at: &str, token: &str) -> Result<Connection, String> {
        let at = at.trim();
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
            return Err("Only this PC or your home network: like 127.0.0.1 or 192.168.1.20".into());
        }
        let token = token.trim();
        if token.len() > 500 || token.chars().any(|c| c.is_control() || c.is_whitespace()) {
            return Err("That isn't a token".into());
        }
        if app.token && token.is_empty() {
            return Err(format!("{} needs its token", app.name));
        }
        Ok(Connection {
            host: host.to_lowercase(),
            port,
            token: token.to_string(),
        })
    }
}

/// This PC (localhost, 127.x) or a private home network address (10.x, 172.16-31.x,
/// 192.168.x). Never a name on the internet.
pub fn home_host(host: &str) -> bool {
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    let Ok(ip) = host.parse::<std::net::Ipv4Addr>() else {
        return false;
    };
    ip.is_loopback() || ip.is_private()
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
            "evil.local:80",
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

    #[test]
    fn query_text_is_encoded() {
        assert_eq!(encode("Camera 1&x=2"), "Camera%201%26x%3D2");
    }
}
