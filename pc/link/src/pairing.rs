//! The arithmetic of pairing and signing in, with no network in sight. The worked
//! examples in tests/vectors/pairing.json (made from the spec by scripts/link-vectors.mjs) must hold.
//!
//! - **The pairing number.** The phone picks a nonce and sends only its hash (the
//!   commit). The PC then sends its own nonce, and only then does the phone reveal
//!   its nonce. Both screens show six digits made from the PC certificate the phone
//!   saw and both nonces. Someone in the middle of the Wi-Fi would have to fix their
//!   nonce before seeing the other side's, so they can't make the two screens agree,
//!   except by a 1-in-a-million chance.
//! - **Signing in.** The phone signs the PC's fresh challenge, and the PC certificate
//!   it saw, with the secret it got at pairing.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use sha2::{Digest, Sha256};

const COMMIT_LABEL: &[u8] = b"deck-pair-commit/1";
const CODE_LABEL: &[u8] = b"deck-pair-code/1";
const AUTH_LABEL: &str = "deck-auth/1";
/// How many random bytes a nonce, a challenge or a pairing ticket holds.
pub const NONCE_BYTES: usize = 16;

/// Text as base64url without padding.
pub fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Bytes from base64url text, with or without padding.
pub fn unb64(text: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(text.trim_end_matches('=')).ok()
}

/// Fresh random bytes, as base64url text.
pub fn random_text(bytes: usize) -> String {
    let mut buffer = vec![0u8; bytes];
    getrandom::fill(&mut buffer).expect("the computer gives random bytes");
    b64(&buffer)
}

/// What the phone sends before it sees the PC's nonce.
pub fn commit(phone_nonce: &[u8]) -> String {
    let mut hash = Sha256::new();
    hash.update(COMMIT_LABEL);
    hash.update(phone_nonce);
    b64(&hash.finalize())
}

/// The six digits both screens show.
pub fn code(fingerprint: &[u8], phone_nonce: &[u8], pc_nonce: &[u8]) -> String {
    let mut hash = Sha256::new();
    hash.update(CODE_LABEL);
    hash.update(fingerprint);
    hash.update(phone_nonce);
    hash.update(pc_nonce);
    let digest = hash.finalize();
    let number = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]) % 1_000_000;
    format!("{number:06}")
}

/// The text a paired phone signs to sign in.
pub fn sign_in_text(challenge: &str, fingerprint: &str) -> String {
    format!("{AUTH_LABEL}\n{challenge}\n{fingerprint}")
}

/// The proof a paired phone sends: the challenge signed with its secret.
pub fn proof(secret: &str, challenge: &str, fingerprint: &str) -> Option<String> {
    deck_core::link::sign(secret, &sign_in_text(challenge, fingerprint)).ok()
}

/// True only if `proof` is this phone's, for this challenge. Constant time.
pub fn proof_holds(secret: &str, challenge: &str, fingerprint: &str, proof: &str) -> bool {
    deck_core::link::verify(secret, &sign_in_text(challenge, fingerprint), proof)
}

/// Compare two texts in constant time, so the time taken says nothing.
pub fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}
