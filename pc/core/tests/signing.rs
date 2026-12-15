//! The phone's signatures, as tests/vectors/signing.json says Python makes them.

use deck_core::link::{new_secret, sign, verify, BadSecret, SECRET_BYTES};
use serde_json::Value;

fn cases() -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/vectors/signing.json"
    );
    let text = std::fs::read_to_string(path).expect("the worked examples are in tests/vectors");
    let doc: Value = serde_json::from_str(&text).expect("the examples are JSON");
    doc["cases"].as_array().expect("a list of cases").clone()
}

fn fields(case: &Value) -> (&str, &str, &str) {
    (
        case["secret"].as_str().unwrap(),
        case["text"].as_str().unwrap(),
        case["sig"].as_str().unwrap(),
    )
}

#[test]
fn every_worked_example_signs_as_python_does() {
    let cases = cases();
    assert!(cases.len() >= 10);
    for case in &cases {
        let (secret, text, sig) = fields(case);
        assert_eq!(sign(secret, text).unwrap(), sig, "{text:?}");
    }
}

#[test]
fn a_signature_checks_out_and_a_changed_text_does_not() {
    for case in &cases() {
        let (secret, text, sig) = fields(case);
        assert!(verify(secret, text, sig));
        assert!(!verify(secret, &format!("{text} "), sig));
        assert!(!verify(secret, text, "AAAA"));
        assert!(!verify(secret, text, "not base64 !"));
    }
}

#[test]
fn a_secret_with_its_padding_signs_the_same() {
    let cases = cases();
    let (secret, text, sig) = fields(&cases[0]);
    assert_eq!(sign(&format!("{secret}="), text).unwrap(), sig);
}

#[test]
fn a_new_secret_is_32_random_bytes() {
    let one = new_secret();
    let two = new_secret();
    assert_ne!(one, two);
    assert_eq!(one.len(), (SECRET_BYTES * 4).div_ceil(3)); // base64url, no padding
    assert!(one
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
}

#[test]
fn a_secret_that_isnt_base64url_is_refused() {
    assert_eq!(sign("not a secret!", "hi"), Err(BadSecret));
    assert_eq!(sign("", "hi"), Err(BadSecret));
    assert!(!verify("not a secret!", "hi", "AAAA"));
}

#[test]
fn the_name_and_version_come_from_the_one_place() {
    assert!(!deck_core::APP_NAME.is_empty());
    // Semantic Versioning (docs/versions.md): three numbers, then maybe a test label like -beta.1
    let (numbers, label) = deck_core::VERSION
        .split_once('-')
        .unwrap_or((deck_core::VERSION, ""));
    assert_eq!(numbers.split('.').count(), 3, "{}", deck_core::VERSION);
    assert!(numbers.split('.').all(|n| n.parse::<u64>().is_ok()));
    assert!(
        label.is_empty()
            || ["alpha.", "beta.", "rc."]
                .iter()
                .any(|kind| label.starts_with(kind)),
        "{label}"
    );
}
