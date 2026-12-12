//! A web request key (plan 6.52): one plain HTTP request to a device on your own
//! network (a smart light, a home server), made only on the PC. Addresses on the
//! internet are refused, so nothing leaves the home network (CLAUDE.md: privacy).

use std::io::{Read, Write};
use std::net::{IpAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

/// How long a request may take, all of it.
pub const WAIT: Duration = Duration::from_secs(3);

/// Where a request goes: host, port and path, from an `http://` address.
#[derive(Debug, PartialEq, Eq)]
pub struct Target {
    pub host: String,
    pub port: u16,
    pub path: String,
}

/// Reads an address, or says in plain words why it can't be used.
pub fn target(url: &str) -> Result<Target, String> {
    let url = url.trim();
    if url.starts_with("https://") {
        return Err("Use http:// for a device at home: https isn't supported yet".into());
    }
    let Some(rest) = url.strip_prefix("http://") else {
        return Err("The address must start with http://".into());
    };
    let (place, path) = match rest.find('/') {
        Some(at) => (&rest[..at], &rest[at..]),
        None => (rest, "/"),
    };
    if place.contains('@') || path.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("That address isn't one a key can call".into());
    }
    let (host, port) = match place.rsplit_once(':') {
        Some((host, port)) if !host.contains(']') || host.ends_with(']') => {
            let port = port
                .parse()
                .map_err(|_| "That port isn't a number".to_string())?;
            (host, port)
        }
        _ => (place, 80),
    };
    let host = host.trim_start_matches('[').trim_end_matches(']');
    if host.is_empty() {
        return Err("The address has no device name".into());
    }
    if !at_home(host) {
        return Err(
            "Only devices on your own network: an address like 192.168.1.20 or light.local".into(),
        );
    }
    Ok(Target {
        host: host.to_string(),
        port,
        path: path.to_string(),
    })
}

/// This PC, the home network's own ranges, or a `.local` name.
pub fn at_home(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    if host == "localhost" || host.ends_with(".local") {
        return true;
    }
    match host.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        Ok(IpAddr::V6(ip)) => {
            ip.is_loopback() || (ip.segments()[0] & 0xfe00) == 0xfc00 // unique local
        }
        Err(_) => false,
    }
}

/// Sends the request: GET with no data, POST with it. The answer's status code, or why
/// it failed. A name that turns out to point outside the home network is refused.
pub fn send(url: &str, data: &str) -> Result<u16, String> {
    let target = target(url)?;
    let addresses: Vec<_> = (target.host.as_str(), target.port)
        .to_socket_addrs()
        .map_err(|_| format!("{} wasn't found on your network", target.host))?
        .collect();
    let Some(address) = addresses.into_iter().find(|a| at_home(&a.ip().to_string())) else {
        return Err(format!("{} isn't on your own network", target.host));
    };
    let mut stream = TcpStream::connect_timeout(&address, WAIT)
        .map_err(|_| format!("{} didn't answer", target.host))?;
    let _ = stream.set_read_timeout(Some(WAIT));
    let _ = stream.set_write_timeout(Some(WAIT));
    let request = request_text(&target, data);
    stream
        .write_all(request.as_bytes())
        .map_err(|_| format!("{} didn't answer", target.host))?;
    let mut answer = [0u8; 64];
    let read = stream
        .read(&mut answer)
        .map_err(|_| format!("{} didn't answer", target.host))?;
    status(&answer[..read])
        .ok_or_else(|| format!("{} answered in a way we can't read", target.host))
}

/// The request as sent.
pub fn request_text(target: &Target, data: &str) -> String {
    let host = if target.port == 80 {
        target.host.clone()
    } else {
        format!("{}:{}", target.host, target.port)
    };
    if data.is_empty() {
        format!(
            "GET {} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n",
            target.path
        )
    } else {
        let kind = if data.trim_start().starts_with('{') || data.trim_start().starts_with('[') {
            "application/json"
        } else {
            "text/plain; charset=utf-8"
        };
        format!(
            "POST {} HTTP/1.1\r\nHost: {host}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{data}",
            target.path,
            data.len()
        )
    }
}

/// The status code from an answer's first line.
fn status(answer: &[u8]) -> Option<u16> {
    let line = std::str::from_utf8(answer).ok()?.lines().next()?;
    let mut parts = line.split_whitespace();
    parts.next().filter(|p| p.starts_with("HTTP/"))?;
    parts.next()?.parse().ok()
}

/// What the key says after a request.
pub fn words(result: &Result<u16, String>) -> (bool, String) {
    match result {
        Ok(code) if (200..300).contains(code) => (true, "Sent".into()),
        Ok(code) => (false, format!("The device said no ({code})")),
        Err(why) => (false, why.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn only_devices_on_your_own_network() {
        for home in [
            "http://192.168.1.20/light/on",
            "http://10.0.0.5:8123/api",
            "http://172.20.1.1",
            "http://light.local/toggle",
            "http://localhost:8080/x",
            "http://[::1]:9000/",
        ] {
            assert!(target(home).is_ok(), "{home}");
        }
        for away in [
            "http://example.com/hook",
            "http://8.8.8.8/",
            "http://172.32.0.1/",
            "https://192.168.1.20/",
            "ftp://192.168.1.20/",
            "http://user@192.168.1.20/",
            "http://192.168.1.20/a b",
        ] {
            assert!(target(away).is_err(), "{away}");
        }
        let t = target("http://192.168.1.20:8123/api/x?y=1").unwrap();
        assert_eq!(
            (t.host.as_str(), t.port, t.path.as_str()),
            ("192.168.1.20", 8123, "/api/x?y=1")
        );
    }

    #[test]
    fn a_request_is_get_or_post_with_its_data() {
        let t = target("http://light.local/on").unwrap();
        assert_eq!(
            request_text(&t, ""),
            "GET /on HTTP/1.1\r\nHost: light.local\r\nConnection: close\r\n\r\n"
        );
        let post = request_text(&t, r#"{"on":true}"#);
        assert!(post.starts_with("POST /on HTTP/1.1\r\n"));
        assert!(post.contains("Content-Type: application/json\r\nContent-Length: 11\r\n"));
        assert!(post.ends_with("\r\n\r\n{\"on\":true}"));
    }

    #[test]
    fn it_sends_and_reads_the_devices_answer() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let device = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut got = [0u8; 256];
            let n = stream.read(&mut got).unwrap();
            stream
                .write_all(b"HTTP/1.1 204 No Content\r\n\r\n")
                .unwrap();
            String::from_utf8_lossy(&got[..n]).to_string()
        });
        let sent = send(&format!("http://127.0.0.1:{port}/scene/2"), "go");
        assert_eq!(sent, Ok(204));
        assert_eq!(words(&sent), (true, "Sent".to_string()));
        assert!(device.join().unwrap().starts_with("POST /scene/2 HTTP/1.1"));
        assert_eq!(words(&Ok(404)).1, "The device said no (404)");
    }
}
