//! Files locked with a password the user picks (plans 6.74 and 6.75): app logs and saved
//! decks. The crypto is ring's (already in the app for the phone link), never our own:
//! PBKDF2 with SHA-256 turns the password into a key, AES-256-GCM locks the file, so a
//! wrong password and a changed file are both refused.

use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM, NONCE_LEN};
use ring::pbkdf2;
use ring::rand::{SecureRandom, SystemRandom};
use std::num::NonZeroU32;

/// The first bytes of a locked file
pub const MAGIC: &[u8] = b"LOCKED-1\n";
/// OWASP's advice for PBKDF2 with SHA-256
const ROUNDS: u32 = 600_000;
const SALT_LEN: usize = 16;
/// Shorter passwords are too easy to guess
pub const SHORTEST_PASSWORD: usize = 8;

pub fn is_locked(bytes: &[u8]) -> bool {
    bytes.starts_with(MAGIC)
}

fn key(password: &str, salt: &[u8]) -> LessSafeKey {
    let mut key = [0u8; 32];
    let rounds = NonZeroU32::new(ROUNDS).unwrap_or(NonZeroU32::MIN);
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        rounds,
        salt,
        password.as_bytes(),
        &mut key,
    );
    // A 32-byte key is always the right length for AES-256
    LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &key).expect("a 32-byte key"))
}

/// The bytes, locked: MAGIC, salt, nonce, then the sealed bytes
pub fn lock(bytes: &[u8], password: &str) -> Result<Vec<u8>, String> {
    if password.chars().count() < SHORTEST_PASSWORD {
        return Err(format!(
            "Pick a password of {SHORTEST_PASSWORD} or more characters"
        ));
    }
    let random = SystemRandom::new();
    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    random
        .fill(&mut salt)
        .and_then(|_| random.fill(&mut nonce))
        .map_err(|_| "Windows didn't give random numbers".to_string())?;
    let mut sealed = bytes.to_vec();
    key(password, &salt)
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(MAGIC),
            &mut sealed,
        )
        .map_err(|_| "Couldn't lock the file".to_string())?;
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&sealed);
    Ok(out)
}

/// The bytes of a locked file, or why not: the wrong password and a changed file read alike
pub fn unlock(bytes: &[u8], password: &str) -> Result<Vec<u8>, String> {
    let rest = bytes
        .strip_prefix(MAGIC)
        .ok_or_else(|| "That file isn't locked".to_string())?;
    if rest.len() < SALT_LEN + NONCE_LEN + 16 {
        return Err("That file is cut short".into());
    }
    let (salt, rest) = rest.split_at(SALT_LEN);
    let (nonce, sealed) = rest.split_at(NONCE_LEN);
    let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| "That file is broken")?;
    let mut open = sealed.to_vec();
    let plain = key(password, salt)
        .open_in_place(nonce, Aad::from(MAGIC), &mut open)
        .map_err(|_| "Wrong password, or the file was changed".to_string())?;
    Ok(plain.to_vec())
}
