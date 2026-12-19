//! The panel inside OBS: a small page on 127.0.0.1 that OBS shows as a dock. Any web
//! page in the person's browser can try to reach 127.0.0.1, so every request must:
//! come to 127.0.0.1 or localhost on the panel's port (no other name: that stops DNS
//! rebinding), carry the panel's random key, and, for the live connection, come from the
//! panel's own page (its Origin). This is the check; the server comes next.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use sha2::{Digest, Sha256};

/// The panel's secret, made once and kept on this PC (OBS saves the dock's address), and
/// put in that address only.
#[derive(Clone)]
pub struct PanelKey(String);

impl PanelKey {
    pub fn new() -> PanelKey {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).expect("the system's random numbers");
        PanelKey(URL_SAFE_NO_PAD.encode(bytes))
    }

    /// For tests, and for a key read back from the dock's saved address.
    pub fn from(text: &str) -> PanelKey {
        PanelKey(text.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The address to give OBS as a custom browser dock.
    pub fn address(&self, port: u16) -> String {
        format!("http://127.0.0.1:{port}/panel?k={}", self.0)
    }

    /// The giveaway wheel's address, for a browser source in OBS.
    pub fn wheel_address(&self, port: u16) -> String {
        format!("http://127.0.0.1:{port}/giveaway?k={}", self.0)
    }

    /// Same key, compared without leaking how much matched.
    fn matches(&self, given: &str) -> bool {
        Sha256::digest(self.0.as_bytes()) == Sha256::digest(given.as_bytes())
    }
}

impl Default for PanelKey {
    fn default() -> Self {
        PanelKey::new()
    }
}

/// Why a request was turned away. Never shown to the page: it gets a bare refusal.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    WrongHost,
    WrongKey,
    WrongOrigin,
    WrongPath,
}

/// A request to the panel: its path with query, and its Host and Origin headers.
pub struct Request<'a> {
    pub target: &'a str,
    pub host: Option<&'a str>,
    pub origin: Option<&'a str>,
}

/// What the request is for, once it passed.
#[derive(Debug, PartialEq, Eq)]
pub enum Wanted {
    /// The panel's page.
    Page,
    /// The live connection (a WebSocket from the page).
    Live,
    /// The giveaway wheel's page, for a browser source in OBS.
    Wheel,
    /// The wheel's live connection: it only listens.
    WheelLive,
}

/// Check one request. The page may be opened with no Origin (OBS loading the dock); the
/// live connection must come from the panel's own page.
pub fn check(request: &Request, key: &PanelKey, port: u16) -> Result<Wanted, Refusal> {
    let host = request.host.unwrap_or("");
    if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") {
        return Err(Refusal::WrongHost);
    }
    let (path, query) = request
        .target
        .split_once('?')
        .unwrap_or((request.target, ""));
    let wanted = match path {
        "/panel" => Wanted::Page,
        "/panel/live" => Wanted::Live,
        "/giveaway" => Wanted::Wheel,
        "/giveaway/live" => Wanted::WheelLive,
        _ => return Err(Refusal::WrongPath),
    };
    let given = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("k="))
        .unwrap_or("");
    if !key.matches(given) {
        return Err(Refusal::WrongKey);
    }
    let own = [
        format!("http://127.0.0.1:{port}"),
        format!("http://localhost:{port}"),
    ];
    match (wanted, request.origin) {
        (Wanted::Page, None) => Ok(Wanted::Page),
        (Wanted::Wheel, None) => Ok(Wanted::Wheel),
        (wanted, Some(origin)) if own.iter().any(|o| o == origin) => Ok(wanted),
        _ => Err(Refusal::WrongOrigin),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PORT: u16 = 47821;

    fn ask(target: &str, host: Option<&str>, origin: Option<&str>) -> Result<Wanted, Refusal> {
        check(
            &Request {
                target,
                host,
                origin,
            },
            &PanelKey::from("secret"),
            PORT,
        )
    }

    #[test]
    fn obs_opens_the_page_and_the_page_connects() {
        let host = Some("127.0.0.1:47821");
        assert_eq!(ask("/panel?k=secret", host, None), Ok(Wanted::Page));
        assert_eq!(
            ask("/panel/live?k=secret", host, Some("http://127.0.0.1:47821")),
            Ok(Wanted::Live)
        );
        assert_eq!(
            ask(
                "/panel/live?k=secret",
                Some("localhost:47821"),
                Some("http://localhost:47821")
            ),
            Ok(Wanted::Live)
        );
    }

    #[test]
    fn obs_opens_the_wheel_and_it_listens() {
        let host = Some("127.0.0.1:47821");
        assert_eq!(ask("/giveaway?k=secret", host, None), Ok(Wanted::Wheel));
        assert_eq!(
            ask(
                "/giveaway/live?k=secret",
                host,
                Some("http://127.0.0.1:47821")
            ),
            Ok(Wanted::WheelLive)
        );
        assert_eq!(ask("/giveaway?k=guess", host, None), Err(Refusal::WrongKey));
        assert_eq!(
            ask(
                "/giveaway/live?k=secret",
                host,
                Some("https://evil.example")
            ),
            Err(Refusal::WrongOrigin)
        );
        assert_eq!(
            ask("/giveaway/live?k=secret", host, None),
            Err(Refusal::WrongOrigin)
        );
        assert_eq!(
            PanelKey::from("secret").wheel_address(PORT),
            "http://127.0.0.1:47821/giveaway?k=secret"
        );
    }

    #[test]
    fn another_web_page_is_turned_away() {
        let host = Some("127.0.0.1:47821");
        assert_eq!(
            ask("/panel/live?k=secret", host, Some("https://evil.example")),
            Err(Refusal::WrongOrigin)
        );
        assert_eq!(
            ask("/panel/live?k=secret", host, None),
            Err(Refusal::WrongOrigin)
        );
        assert_eq!(
            ask("/panel?k=secret", host, Some("https://evil.example")),
            Err(Refusal::WrongOrigin)
        );
    }

    #[test]
    fn a_wrong_or_missing_key_is_turned_away() {
        let host = Some("127.0.0.1:47821");
        assert_eq!(ask("/panel?k=guess", host, None), Err(Refusal::WrongKey));
        assert_eq!(ask("/panel", host, None), Err(Refusal::WrongKey));
        assert_eq!(ask("/panel?k=", host, None), Err(Refusal::WrongKey));
    }

    #[test]
    fn dns_rebinding_and_other_paths_are_turned_away() {
        assert_eq!(
            ask("/panel?k=secret", Some("evil.example:47821"), None),
            Err(Refusal::WrongHost)
        );
        assert_eq!(
            ask("/panel?k=secret", Some("127.0.0.1:80"), None),
            Err(Refusal::WrongHost)
        );
        assert_eq!(ask("/panel?k=secret", None, None), Err(Refusal::WrongHost));
        assert_eq!(
            ask("/admin?k=secret", Some("127.0.0.1:47821"), None),
            Err(Refusal::WrongPath)
        );
    }

    #[test]
    fn each_start_has_its_own_long_key() {
        let (a, b) = (PanelKey::new(), PanelKey::new());
        assert_ne!(a.as_str(), b.as_str());
        assert_eq!(a.as_str().len(), 43, "32 random bytes");
        assert_eq!(
            a.address(PORT),
            format!("http://127.0.0.1:47821/panel?k={}", a.as_str())
        );
    }
}
