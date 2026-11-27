//! The link between the phone and the PC: the signing that proves a phone is paired.
//!
//! At pairing, the PC gives the phone a secret over the encrypted link
//! (docs/rebuild-architecture.md, "The link"). Each time the phone connects, it proves
//! it holds that secret by signing the PC's fresh challenge: HMAC-SHA256 of the exact
//! text (UTF-8), in base64url without padding. The worked examples in
//! tests/vectors/signing.json must hold in Python, Rust and Kotlin alike.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// How many random bytes a pairing secret holds.
pub const SECRET_BYTES: usize = 32;

/// A secret that isn't base64url text: it can't sign or check anything.
#[derive(Debug, PartialEq, Eq)]
pub struct BadSecret;

fn mac(secret: &str) -> Result<Hmac<Sha256>, BadSecret> {
    let key = URL_SAFE_NO_PAD
        .decode(secret.trim_end_matches('='))
        .map_err(|_| BadSecret)?;
    if key.is_empty() {
        return Err(BadSecret);
    }
    <Hmac<Sha256> as KeyInit>::new_from_slice(&key).map_err(|_| BadSecret)
}

/// The signature on a text, under a pairing secret.
pub fn sign(secret: &str, text: &str) -> Result<String, BadSecret> {
    let mut mac = mac(secret)?;
    mac.update(text.as_bytes());
    Ok(URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes()))
}

/// True only if `signature` is this text's, under this secret. Compares in constant
/// time, so the time taken says nothing about how close a guess was.
pub fn verify(secret: &str, text: &str, signature: &str) -> bool {
    let Ok(mut mac) = mac(secret) else {
        return false;
    };
    let Ok(expected) = URL_SAFE_NO_PAD.decode(signature.trim_end_matches('=')) else {
        return false;
    };
    mac.update(text.as_bytes());
    mac.verify_slice(&expected).is_ok()
}

/// A new pairing secret: 32 random bytes as base64url text. It reaches the phone only
/// over the encrypted link, never in a QR code.
pub fn new_secret() -> String {
    let mut bytes = [0u8; SECRET_BYTES];
    getrandom::fill(&mut bytes).expect("the computer gives random bytes");
    URL_SAFE_NO_PAD.encode(bytes)
}
