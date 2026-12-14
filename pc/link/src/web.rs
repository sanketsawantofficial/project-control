//! The deck in a web browser (plan 9.19): a tablet, an iPhone or a second computer
//! opens the PC's own address in its browser and gets the deck there.
//!
//! It is the same link the phone app uses, on the same port: TLS, then one WebSocket.
//! A browser's first request on a connection is a plain page request, so the link reads
//! the request head first. A WebSocket asks to upgrade and goes on as a phone would; a
//! request for `/` gets the deck page; anything else gets "not found". The page is the
//! same for everyone and holds nothing of the deck: the deck only comes over the
//! WebSocket, after the browser has paired with a one-time ticket like a phone's QR
//! code, or signed in with the secret it got then.
//!
//! A browser can't pin the PC's certificate the way the phone app does, so it shows its
//! own warning the first time; the ticket and the PC's fingerprint come in the address
//! the PC shows, after the `#`, which the browser never sends anywhere.

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};

/// The longest request head read; anything longer is turned away.
pub const MOST_HEAD: usize = 8 * 1024;

/// The page itself; `/*ICONS*/` becomes the icon list the app gives.
const PAGE: &str = include_str!("web_deck.html");

/// A stream that gives back the bytes already read before the rest, so the
/// WebSocket handshake still finds the request head the link read first.
pub struct Replay<S> {
    head: Vec<u8>,
    at: usize,
    inner: S,
}

impl<S> Replay<S> {
    pub fn new(head: Vec<u8>, inner: S) -> Replay<S> {
        Replay { head, at: 0, inner }
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for Replay<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if self.at < self.head.len() {
            let left = &self.head[self.at..];
            let take = left.len().min(buffer.remaining());
            buffer.put_slice(&left[..take]);
            self.at += take;
            return Poll::Ready(Ok(()));
        }
        Pin::new(&mut self.inner).poll_read(context, buffer)
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Replay<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write(context, bytes)
    }

    fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(context)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(context)
    }
}

/// What a connection's first request asks for.
#[derive(Debug, PartialEq, Eq)]
pub enum Asked {
    /// A WebSocket: the phone app, or the deck page once it has loaded.
    Link,
    /// The deck page.
    Page,
    /// Anything else.
    Nothing,
}

/// Read the request head: everything up to the empty line, or `None` when it never
/// comes, runs past [`MOST_HEAD`] or the connection ends.
pub async fn read_head<S: AsyncRead + Unpin>(stream: &mut S) -> Option<Vec<u8>> {
    let mut head = Vec::with_capacity(1024);
    let mut buffer = [0u8; 1024];
    loop {
        let read = stream.read(&mut buffer).await.ok()?;
        if read == 0 {
            return None;
        }
        head.extend_from_slice(&buffer[..read]);
        if head.windows(4).any(|w| w == b"\r\n\r\n") {
            return Some(head);
        }
        if head.len() > MOST_HEAD {
            return None;
        }
    }
}

/// What the request head asks for.
pub fn asked(head: &[u8]) -> Asked {
    let text = String::from_utf8_lossy(head);
    let mut lines = text.lines();
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (method, target) = (first.next().unwrap_or(""), first.next().unwrap_or(""));
    if method != "GET" {
        return Asked::Nothing;
    }
    let upgrade = lines.take_while(|line| !line.is_empty()).any(|line| {
        line.split_once(':').is_some_and(|(name, value)| {
            name.trim().eq_ignore_ascii_case("upgrade")
                && value.trim().eq_ignore_ascii_case("websocket")
        })
    });
    if upgrade {
        return Asked::Link;
    }
    let path = target.split(['?', '#']).next().unwrap_or_default();
    if path == "/" {
        Asked::Page
    } else {
        Asked::Nothing
    }
}

/// The deck page, with the app's icons in it: a JSON object of name to path.
pub fn page(icons: &str) -> String {
    PAGE.replace("/*ICONS*/", icons)
}

/// Answer a page request and close: the page, or "not found".
pub async fn answer<S: AsyncWrite + Unpin>(stream: &mut S, page: Option<&str>) {
    let reply = match page {
        Some(body) => format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n\
             Content-Length: {}\r\nCache-Control: no-store\r\n\
             Content-Security-Policy: default-src 'none'; script-src 'unsafe-inline'; \
             style-src 'unsafe-inline'; img-src data: blob:; connect-src 'self'; \
             frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\n\
             Referrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\n\
             X-Frame-Options: DENY\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
        None => "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(),
    };
    let _ = stream.write_all(reply.as_bytes()).await;
    let _ = stream.flush().await;
    let _ = stream.shutdown().await;
}

/// The icon list as the page reads it: `{"mic": "M12 …", …}`.
pub fn icons_json(icons: &[(&str, &str)]) -> String {
    let map: serde_json::Map<String, serde_json::Value> = icons
        .iter()
        .map(|(name, path)| (name.to_string(), serde_json::Value::from(*path)))
        .collect();
    // Never closes the script it sits in
    serde_json::Value::Object(map)
        .to_string()
        .replace("</", "<\\/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_websocket_goes_on_and_only_the_top_page_is_served() {
        let socket = b"GET / HTTP/1.1\r\nHost: 192.168.1.5:8780\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\n";
        assert_eq!(asked(socket), Asked::Link);
        let page = b"GET /?x=1 HTTP/1.1\r\nHost: 192.168.1.5:8780\r\n\r\n";
        assert_eq!(asked(page), Asked::Page);
        assert_eq!(asked(b"GET /favicon.ico HTTP/1.1\r\n\r\n"), Asked::Nothing);
        assert_eq!(asked(b"POST / HTTP/1.1\r\n\r\n"), Asked::Nothing);
        assert_eq!(
            asked(b"GET /../phones.json HTTP/1.1\r\n\r\n"),
            Asked::Nothing
        );
    }

    #[test]
    fn the_page_carries_the_icons_and_nothing_can_close_its_script() {
        let icons = icons_json(&[("mic", "M1 2"), ("odd", "</script><script>")]);
        let page = page(&icons);
        assert!(page.contains(r#""mic":"M1 2""#));
        assert!(!page.contains("</script><script>"));
        assert!(!page.contains("/*ICONS*/"));
    }
}
