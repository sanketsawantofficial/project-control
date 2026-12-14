//! A plain HTTP request to an app on this PC or the home network: no TLS (these apps
//! answer on plain http), at most 1 MB back, within [`crate::TIMEOUT`].

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

use crate::Connection;

const MOST: u64 = 1 << 20;

/// An answer: its status code and its body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub body: String,
}

/// GET (or PUT/POST with a JSON body) `path` at the connection. `extra` header lines,
/// like "Authorization: Bearer …", go as given.
pub async fn request(
    at: &Connection,
    method: &str,
    path: &str,
    extra: &[String],
    body: Option<&str>,
) -> Result<Answer, String> {
    let address = format!("{}:{}", at.host, at.port);
    let work = async {
        let mut stream = TcpStream::connect(at.address().await?)
            .await
            .map_err(|_| "isn't open, or its control is off".to_string())?;
        let mut head =
            format!("{method} {path} HTTP/1.0\r\nHost: {address}\r\nConnection: close\r\n");
        for line in extra {
            head.push_str(line);
            head.push_str("\r\n");
        }
        if let Some(body) = body {
            head.push_str(&format!(
                "Content-Type: application/json\r\nContent-Length: {}\r\n",
                body.len()
            ));
        }
        head.push_str("\r\n");
        head.push_str(body.unwrap_or_default());
        stream
            .write_all(head.as_bytes())
            .await
            .map_err(|_| "stopped answering".to_string())?;
        let mut raw = Vec::new();
        stream
            .take(MOST)
            .read_to_end(&mut raw)
            .await
            .map_err(|_| "stopped answering".to_string())?;
        read_answer(&String::from_utf8_lossy(&raw))
    };
    timeout(crate::TIMEOUT, work)
        .await
        .map_err(|_| "didn't answer".to_string())?
}

/// "HTTP/1.1 200 OK\r\n…\r\n\r\nbody" as its status and body.
pub fn read_answer(raw: &str) -> Result<Answer, String> {
    let status = raw
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .filter(|_| raw.starts_with("HTTP/"))
        .ok_or("gave an answer that isn't HTTP")?;
    let body = raw.split_once("\r\n\r\n").map_or("", |(_, body)| body);
    Ok(Answer {
        status,
        body: body.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_and_body() {
        let answer = read_answer("HTTP/1.1 500 Error\r\nA: b\r\n\r\nNo input").unwrap();
        assert_eq!(
            answer,
            Answer {
                status: 500,
                body: "No input".into()
            }
        );
        assert!(read_answer("hello").is_err());
    }
}
