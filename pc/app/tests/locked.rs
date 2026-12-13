use deck_app::locked::{is_locked, lock, unlock};

#[test]
fn a_locked_file_opens_only_with_its_password() {
    let words = b"{\"decks\":[]}";
    let locked = lock(words, "correct horse").unwrap();
    assert!(is_locked(&locked));
    assert!(
        !locked.windows(words.len()).any(|w| w == words),
        "the words aren't readable"
    );
    assert_eq!(unlock(&locked, "correct horse").unwrap(), words);
    assert!(unlock(&locked, "wrong horse!").is_err());
}

#[test]
fn a_changed_or_short_file_is_refused() {
    let mut locked = lock(b"hello there", "a long password").unwrap();
    let last = locked.len() - 1;
    locked[last] ^= 1;
    assert!(unlock(&locked, "a long password").is_err());
    assert!(unlock(b"LOCKED-1\nshort", "a long password").is_err());
    assert!(unlock(b"not locked", "a long password").is_err());
}

#[test]
fn a_short_password_is_refused() {
    assert!(lock(b"x", "short").is_err());
}

#[test]
fn the_same_file_locks_differently_each_time() {
    assert_ne!(
        lock(b"x", "a long password").unwrap(),
        lock(b"x", "a long password").unwrap()
    );
}
