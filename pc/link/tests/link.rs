//! The link from both ends: the PC's server and a stand-in phone, over real TLS on this
//! computer. Pairing (a QR ticket, matching numbers), signing in, pinning, and every
//! way a stranger or a broken phone is turned away.

use std::time::Duration;

use deck_link::pairing::{b64, code, commit, proof, unb64};
use deck_link::server::{local_address, LINK_VERSION, MAX_KNOCKING, MESSAGES_PER_SECOND};
use deck_link::{Identity, Link, LinkEvent, Phones, StandInPhone, Timing};
use serde_json::{json, Value};
use tokio::sync::mpsc::UnboundedReceiver;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn vectors() -> Value {
    let text = std::fs::read_to_string(format!("{ROOT}/tests/vectors/pairing.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

async fn link_with(timing: Timing) -> (Link, UnboundedReceiver<LinkEvent>) {
    Link::start(
        Identity::in_memory().unwrap(),
        Phones::in_memory(),
        "Streaming PC",
        Some(0),
        timing,
    )
    .await
    .unwrap()
}

async fn link() -> (Link, UnboundedReceiver<LinkEvent>) {
    link_with(Timing::default()).await
}

async fn phone(link: &Link) -> StandInPhone {
    StandInPhone::connect(local_address(link.port()), link.fingerprint(), false)
        .await
        .unwrap()
}

/// Pair a phone with a fresh ticket. Gives its id and secret.
async fn paired(link: &Link) -> (String, String) {
    let mut phone = phone(link).await;
    let answer = phone
        .pair_with_ticket(&link.new_ticket(), "Asus ZenFone")
        .await
        .unwrap();
    assert_eq!(answer["type"], "paired", "{answer}");
    let id = answer["phone"].as_str().unwrap().to_string();
    let secret = answer["secret"].as_str().unwrap().to_string();
    (id, secret)
}

async fn next_event(events: &mut UnboundedReceiver<LinkEvent>) -> LinkEvent {
    tokio::time::timeout(Duration::from_secs(5), events.recv())
        .await
        .unwrap()
        .unwrap()
}

/// The next event that is wanted, skipping others (an earlier connection closing, say).
async fn wait_for(
    events: &mut UnboundedReceiver<LinkEvent>,
    wanted: impl Fn(&LinkEvent) -> bool,
) -> LinkEvent {
    loop {
        let event = next_event(events).await;
        if wanted(&event) {
            return event;
        }
    }
}

// The worked examples

#[test]
fn the_pairing_number_and_proof_are_what_the_spec_says() {
    let vectors = vectors();
    for case in vectors["pairing"].as_array().unwrap() {
        let bytes = |field: &str| unb64(case[field].as_str().unwrap()).unwrap();
        assert_eq!(commit(&bytes("phoneNonce")), case["commit"]);
        assert_eq!(
            code(
                &bytes("fingerprint"),
                &bytes("phoneNonce"),
                &bytes("pcNonce")
            ),
            case["code"]
        );
    }
    for case in vectors["signIn"].as_array().unwrap() {
        let text = |field: &str| case[field].as_str().unwrap();
        assert_eq!(
            proof(text("secret"), text("challenge"), text("fingerprint")).unwrap(),
            text("proof")
        );
    }
}

#[test]
fn a_different_certificate_gives_a_different_number() {
    // Someone in the middle shows the phone their own certificate: the numbers differ
    let (phone_nonce, pc_nonce) = ([1u8; 16], [2u8; 16]);
    assert_ne!(
        code(&[3u8; 32], &phone_nonce, &pc_nonce),
        code(&[4u8; 32], &phone_nonce, &pc_nonce)
    );
}

#[test]
fn the_pc_keeps_its_certificate_from_one_start_to_the_next() {
    let folder = std::env::temp_dir().join(format!(
        "deck-identity-{}",
        deck_link::pairing::random_text(6)
    ));
    let first = Identity::load_or_make(&folder).unwrap().fingerprint();
    let again = Identity::load_or_make(&folder).unwrap().fingerprint();
    assert_eq!(first, again);
    assert_eq!(unb64(&first).unwrap().len(), 32);
    std::fs::remove_dir_all(&folder).unwrap();
}

// Pairing with the QR code

#[tokio::test]
async fn a_phone_pairs_with_the_qr_code_then_signs_in_with_its_secret() {
    let (link, mut events) = link().await;
    let mut phone = phone(&link).await;
    assert_eq!(phone.hello["type"], "hello");
    assert_eq!(phone.hello["v"], LINK_VERSION);
    assert_eq!(phone.hello["pc"], "Streaming PC");
    let answer = phone
        .pair_with_ticket(&link.new_ticket(), "  Asus   ZenFone ")
        .await
        .unwrap();
    assert_eq!(answer["type"], "paired");
    assert_eq!(answer["name"], "Asus ZenFone");
    let (id, secret) = (
        answer["phone"].as_str().unwrap(),
        answer["secret"].as_str().unwrap(),
    );
    assert!(matches!(
        next_event(&mut events).await,
        LinkEvent::Paired { .. }
    ));
    let welcome = phone.next().await.unwrap();
    assert_eq!(
        welcome["type"], "welcome",
        "a paired phone is signed in at once"
    );
    assert!(matches!(
        next_event(&mut events).await,
        LinkEvent::Connected { .. }
    ));

    // Next time, it signs in with its secret on a new connection
    let mut again = StandInPhone::connect(local_address(link.port()), link.fingerprint(), false)
        .await
        .unwrap();
    let welcome = again.sign_in(id, secret).await.unwrap();
    assert_eq!(welcome["type"], "welcome");
    assert_eq!(welcome["phone"], id);
    assert_eq!(
        link.phones(),
        [(id.to_string(), "Asus ZenFone".to_string())]
    );
}

#[tokio::test]
async fn a_ticket_works_once() {
    let (link, _events) = link().await;
    let ticket = link.new_ticket();
    let mut first = phone(&link).await;
    assert_eq!(
        first.pair_with_ticket(&ticket, "One").await.unwrap()["type"],
        "paired"
    );
    let mut second = phone(&link).await;
    let refused = second.pair_with_ticket(&ticket, "Two").await.unwrap();
    assert_eq!(refused["kind"], "ticket");
    assert!(
        second.next().await.is_none(),
        "and the connection is closed"
    );
}

#[tokio::test]
async fn a_made_up_ticket_is_refused() {
    let (link, _events) = link().await;
    let mut phone = phone(&link).await;
    let refused = phone
        .pair_with_ticket("AAAAAAAAAAAAAAAAAAAAAA", "Guess")
        .await
        .unwrap();
    assert_eq!(refused["type"], "refused");
    assert_eq!(refused["kind"], "ticket");
    assert!(link.phones().is_empty());
}

#[tokio::test]
async fn the_qr_link_opens_the_download_page_and_carries_what_the_phone_needs() {
    let (link, _events) = link().await;
    let ticket = link.new_ticket();
    let qr = link.pair_link(&ticket, &["192.168.1.20".into(), "10.0.0.5".into()]);
    let (page, fragment) = qr.split_once('#').unwrap();
    assert_eq!(page, format!("{}/pair", deck_core::WEBSITE));
    for part in [
        format!("v={LINK_VERSION}"),
        "h=192.168.1.20,10.0.0.5".to_string(),
        format!("p={}", link.port()),
        format!("f={}", link.fingerprint()),
        format!("t={ticket}"),
        "n=Streaming%20PC".to_string(),
    ] {
        assert!(
            fragment.split('&').any(|p| p == part),
            "{part} in {fragment}"
        );
    }
    assert!(
        !qr.contains("secret"),
        "the secret never sits in the QR code"
    );
}

// Pairing by matching numbers

#[tokio::test]
async fn both_screens_show_the_same_number_and_yes_pairs() {
    let (link, mut events) = link().await;
    let mut phone = phone(&link).await;
    let shown = phone.pair_with_numbers("Asus ZenFone").await.unwrap();
    let LinkEvent::PairingAsked { name, code } = next_event(&mut events).await else {
        panic!("the PC should be asking");
    };
    assert_eq!(
        (name.as_str(), code.as_str()),
        ("Asus ZenFone", shown.as_str())
    );
    assert!(link.answer_pairing(true));
    assert_eq!(next_event(&mut events).await, LinkEvent::PairingEnded);
    let answer = phone.next().await.unwrap();
    assert_eq!(answer["type"], "paired");
}

#[tokio::test]
async fn no_on_the_pc_means_no() {
    let (link, mut events) = link().await;
    let mut phone = phone(&link).await;
    phone.pair_with_numbers("Someone").await.unwrap();
    next_event(&mut events).await;
    link.answer_pairing(false);
    let answer = phone.next().await.unwrap();
    assert_eq!(answer["kind"], "declined");
    assert!(link.phones().is_empty());
}

#[tokio::test]
async fn one_pairing_at_a_time() {
    let (link, mut events) = link().await;
    let mut first = phone(&link).await;
    first.pair_with_numbers("First").await.unwrap();
    next_event(&mut events).await;
    let mut second = phone(&link).await;
    let busy = second.pair_with_numbers("Second").await.unwrap_err();
    assert_eq!(busy["kind"], "busy");
    link.answer_pairing(false);
}

#[tokio::test]
async fn a_phone_that_breaks_its_promise_is_refused() {
    let (link, _events) = link().await;
    let mut phone = phone(&link).await;
    let promise = commit(&[7u8; 16]);
    phone
        .send(&json!({"type": "pair_start", "v": LINK_VERSION, "name": "Cheat", "commit": promise}))
        .await;
    assert_eq!(phone.next().await.unwrap()["type"], "pair_nonce");
    // It reveals a different nonce from the one it committed to
    phone
        .send(&json!({"type": "pair_reveal", "nonce": b64(&[8u8; 16])}))
        .await;
    let refused = phone.next().await.unwrap();
    assert_eq!(refused["type"], "refused");
    assert!(link.phones().is_empty());
}

#[tokio::test]
async fn a_pairing_nobody_answers_ends_by_itself() {
    let (link, mut events) = link_with(Timing {
        pairing: Duration::from_millis(300),
        ..Timing::default()
    })
    .await;
    let mut phone = phone(&link).await;
    phone.pair_with_numbers("Waiting").await.unwrap();
    next_event(&mut events).await;
    let refused = phone.next().await.unwrap();
    assert_eq!(refused["kind"], "timeout");
    assert!(!link.answer_pairing(true), "the question is over");
}

// Signing in

#[tokio::test]
async fn a_wrong_proof_is_refused_and_closed() {
    let (link, _events) = link().await;
    let (id, _) = paired(&link).await;
    let mut stranger = phone(&link).await;
    let refused = stranger
        .sign_in(&id, &deck_core::link::new_secret())
        .await
        .unwrap();
    assert_eq!(refused["kind"], "bad_proof");
    assert!(stranger.next().await.is_none());
}

#[tokio::test]
async fn a_proof_from_another_connection_is_useless() {
    let (link, _events) = link().await;
    let (id, secret) = paired(&link).await;
    let mut first = phone(&link).await;
    let recorded = proof(&secret, &first.challenge(), link.fingerprint()).unwrap();
    // Someone who saw that proof replays it on a new connection: a new challenge
    let mut replay = phone(&link).await;
    replay
        .send(&json!({"type": "auth", "v": LINK_VERSION, "phone": id, "proof": recorded}))
        .await;
    assert_eq!(replay.next().await.unwrap()["kind"], "bad_proof");
    assert_eq!(
        first.sign_in(&id, &secret).await.unwrap()["type"],
        "welcome"
    );
}

#[tokio::test]
async fn an_unknown_phone_is_told_to_pair_again() {
    let (link, _events) = link().await;
    let mut phone = phone(&link).await;
    let refused = phone
        .sign_in("not-a-phone", &deck_core::link::new_secret())
        .await
        .unwrap();
    assert_eq!(refused["kind"], "unknown_phone");
}

#[tokio::test]
async fn a_phone_from_another_version_is_asked_to_update() {
    let (link, _events) = link().await;
    let mut phone = phone(&link).await;
    phone
        .send(&json!({"type": "auth", "v": 1, "phone": "x", "proof": "y"}))
        .await;
    assert_eq!(phone.next().await.unwrap()["kind"], "version");
}

#[tokio::test]
async fn only_signing_in_or_pairing_comes_first() {
    let (link, mut events) = link().await;
    let mut phone = phone(&link).await;
    phone
        .send(&json!({"type": "press", "v": LINK_VERSION, "key": "abc"}))
        .await;
    assert_eq!(phone.next().await.unwrap()["kind"], "malformed");
    assert!(events.try_recv().is_err(), "nothing reached the app");
}

#[tokio::test]
async fn a_phone_that_says_nothing_is_closed() {
    let (link, _events) = link_with(Timing {
        first_message: Duration::from_millis(200),
        ..Timing::default()
    })
    .await;
    let mut silent = phone(&link).await;
    assert!(silent.next().await.is_none());
}

// The pinned certificate

#[tokio::test]
async fn a_phone_trusts_only_its_own_pc() {
    let (link, _events) = link().await;
    let other = Identity::in_memory().unwrap().fingerprint();
    let refused = StandInPhone::connect(local_address(link.port()), &other, false).await;
    assert!(refused.is_err(), "another certificate is never accepted");
}

#[tokio::test]
async fn android_6_speaks_tls_1_2_and_that_works() {
    let (link, _events) = link().await;
    let old = StandInPhone::connect(local_address(link.port()), link.fingerprint(), true).await;
    assert!(old.is_ok());
}

// After signing in

#[tokio::test]
async fn messages_go_both_ways_once_signed_in() {
    let (link, mut events) = link().await;
    let (id, secret) = paired(&link).await;
    let mut phone = phone(&link).await;
    phone.sign_in(&id, &secret).await.unwrap();
    phone
        .send(&json!({"type": "press", "key": "k1", "id": 7}))
        .await;
    let message = wait_for(&mut events, |e| matches!(e, LinkEvent::Message { .. })).await;
    let LinkEvent::Message {
        phone: from,
        message,
    } = message
    else {
        panic!("the press should reach the app");
    };
    assert_eq!(
        (from.as_str(), message["key"].as_str()),
        (id.as_str(), Some("k1"))
    );
    link.send(&id, &json!({"type": "ack", "id": 7, "ok": true}));
    assert_eq!(phone.next().await.unwrap()["type"], "ack");
    link.broadcast(&json!({"type": "state", "scene": "Gameplay"}));
    assert_eq!(phone.next().await.unwrap()["scene"], "Gameplay");
    assert_eq!(link.connected(), std::slice::from_ref(&id));
    drop(phone);
    let gone = LinkEvent::Disconnected { phone: id.clone() };
    wait_for(&mut events, |e| *e == gone).await;
    assert!(link.connected().is_empty());
}

#[tokio::test]
async fn faster_than_a_person_can_tap_is_turned_away() {
    let (link, mut events) = link().await;
    let (id, secret) = paired(&link).await;
    let mut phone = phone(&link).await;
    phone.sign_in(&id, &secret).await.unwrap();
    for n in 0..MESSAGES_PER_SECOND + 5 {
        phone
            .send(&json!({"type": "press", "key": "k", "id": n}))
            .await;
    }
    let mut skipped = 0;
    while let Some(message) = phone.next().await {
        if message["kind"] == "too_fast" {
            skipped += 1;
            // Said once a burst, not once a message
            phone.send(&json!({"type": "press", "key": "k"})).await;
            break;
        }
    }
    assert_eq!(skipped, 1);
    let more = tokio::time::timeout(Duration::from_millis(300), phone.next()).await;
    assert!(more.is_err(), "one answer for the whole burst: {more:?}");
    let mut reached = 0;
    while let Ok(event) = events.try_recv() {
        reached += usize::from(matches!(event, LinkEvent::Message { .. }));
    }
    assert!(reached <= MESSAGES_PER_SECOND, "{reached}");
}

#[tokio::test]
async fn junk_is_skipped_and_a_huge_message_ends_the_link() {
    let (link, mut events) = link().await;
    let (id, secret) = paired(&link).await;
    let mut phone = phone(&link).await;
    phone.sign_in(&id, &secret).await.unwrap();
    phone.send_text("not json").await;
    phone.send_text("[1, 2, 3]").await;
    phone
        .send(&json!({"type": "press", "key": "still here"}))
        .await;
    let message = wait_for(&mut events, |e| matches!(e, LinkEvent::Message { .. })).await;
    let LinkEvent::Message { message, .. } = message else {
        panic!("the good message should arrive");
    };
    assert_eq!(message["key"], "still here");
    phone.send_text(&"x".repeat(200_000)).await;
    assert!(
        phone.next().await.is_none(),
        "the PC closes a link that floods it"
    );
}

#[tokio::test]
async fn a_forgotten_phone_is_closed_and_cant_sign_in_again() {
    let (link, _events) = link().await;
    let (id, secret) = paired(&link).await;
    let mut phone = phone(&link).await;
    phone.sign_in(&id, &secret).await.unwrap();
    assert!(link.forget(&id));
    assert_eq!(phone.next().await.unwrap()["kind"], "unknown_phone");
    assert!(phone.next().await.is_none());
    let mut again = StandInPhone::connect(local_address(link.port()), link.fingerprint(), false)
        .await
        .unwrap();
    assert_eq!(
        again.sign_in(&id, &secret).await.unwrap()["kind"],
        "unknown_phone"
    );
}

/// A phone that was removed is told to leave; one that stays on the line instead must not
/// go on pressing keys.
#[tokio::test]
async fn a_forgotten_phone_that_stays_on_the_line_is_not_heard() {
    let (link, mut events) = link().await;
    let (id, secret) = paired(&link).await;
    let mut phone = phone(&link).await;
    phone.sign_in(&id, &secret).await.unwrap();
    assert!(link.forget(&id));
    for _ in 0..5 {
        phone.send(&json!({"type": "press", "key": "k"})).await;
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let mut left = false;
    while let Ok(Some(event)) =
        tokio::time::timeout(Duration::from_millis(500), events.recv()).await
    {
        assert!(
            !matches!(event, LinkEvent::Message { .. }),
            "a removed phone was heard: {event:?}"
        );
        left |= matches!(event, LinkEvent::Disconnected { .. });
    }
    assert!(left, "the app hears that it left");
}

/// Out of Wi-Fi range, or the PC slept: no goodbye ever comes, so the PC finds out itself.
#[tokio::test]
async fn a_phone_that_vanishes_is_noticed() {
    let (link, mut events) = link_with(Timing {
        beat: Duration::from_millis(50),
        quiet: Duration::from_millis(300),
        ..Timing::default()
    })
    .await;
    let (id, secret) = paired(&link).await;
    let mut phone = phone(&link).await;
    phone.sign_in(&id, &secret).await.unwrap();
    // While its end is read, it answers the PC's pings by itself and stays
    let _ = tokio::time::timeout(Duration::from_millis(700), phone.next()).await;
    assert_eq!(link.connected(), std::slice::from_ref(&id));
    while events.try_recv().is_ok() {} // the pairing connection's coming and going
                                       // Nobody reads its end any more: no answer, though the connection is still open
    wait_for(
        &mut events,
        |event| matches!(event, LinkEvent::Disconnected { phone } if *phone == id),
    )
    .await;
    assert!(link.connected().is_empty());
}

/// The phone comes back on a new connection before the PC gives up on the old one: it
/// never left, so nothing says it did (push to talk would mute the mic).
#[tokio::test]
async fn a_phone_that_came_back_already_is_not_said_to_leave() {
    let (link, mut events) = link().await;
    let (id, secret) = paired(&link).await;
    let mut old = phone(&link).await;
    old.sign_in(&id, &secret).await.unwrap();
    let mut new = phone(&link).await;
    new.sign_in(&id, &secret).await.unwrap();
    // The pairing connection's, the old one's and the new one's
    for _ in 0..3 {
        wait_for(&mut events, |e| matches!(e, LinkEvent::Connected { .. })).await;
    }
    drop(old);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(link.connected(), std::slice::from_ref(&id));
    assert!(events.try_recv().is_err(), "nothing said it left");
    drop(new);
    wait_for(&mut events, |e| matches!(e, LinkEvent::Disconnected { .. })).await;
}

/// Something on the network that opens connections and says nothing can't use up the PC.
#[tokio::test]
async fn only_so_many_strangers_may_knock_at_once() {
    let (link, _events) = link_with(Timing {
        first_message: Duration::from_millis(700),
        ..Timing::default()
    })
    .await;
    let mut strangers = Vec::new();
    for _ in 0..MAX_KNOCKING {
        strangers.push(
            tokio::net::TcpStream::connect(local_address(link.port()))
                .await
                .unwrap(),
        );
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    let late = StandInPhone::connect(local_address(link.port()), link.fingerprint(), false).await;
    assert!(late.is_err(), "the door is full");
    // The strangers are shown out after a moment, and a phone gets in again
    tokio::time::sleep(Duration::from_millis(900)).await;
    paired(&link).await;
}

#[tokio::test]
async fn a_phone_can_be_renamed_but_never_to_another_phones_name() {
    let (link, _events) = link().await;
    let (first, _) = paired(&link).await;
    let (second, _) = paired(&link).await;
    assert_eq!(
        link.rename(&first, "  Desk   phone "),
        Ok("Desk phone".into())
    );
    assert_eq!(
        link.rename(&second, "desk PHONE"),
        Err("Another phone already has that name")
    );
    assert_eq!(
        link.rename("nobody", "Tablet"),
        Err("That phone isn't paired any more")
    );
    let names: Vec<String> = link.paired().into_iter().map(|p| p.name).collect();
    assert_eq!(names, ["Desk phone", "Asus ZenFone"]);
    assert!(
        link.paired().iter().all(|p| p.secret.is_empty()),
        "the screen never gets a secret"
    );
}

#[tokio::test]
async fn paired_phones_are_remembered_across_restarts() {
    let folder = std::env::temp_dir().join(format!(
        "deck-phones-{}",
        deck_link::pairing::random_text(6)
    ));
    let file = folder.join("phones.json");
    let identity = || Identity::load_or_make(&folder).unwrap();
    let (id, secret) = {
        let (link, _events) = Link::start(
            identity(),
            Phones::load(&file),
            "PC",
            Some(0),
            Timing::default(),
        )
        .await
        .unwrap();
        paired(&link).await
    };
    let (link, _events) = Link::start(
        identity(),
        Phones::load(&file),
        "PC",
        Some(0),
        Timing::default(),
    )
    .await
    .unwrap();
    let mut phone = phone(&link).await;
    assert_eq!(
        phone.sign_in(&id, &secret).await.unwrap()["type"],
        "welcome"
    );
    std::fs::remove_dir_all(&folder).unwrap();
}

// The deck in a web browser (plan 9.19)

#[tokio::test]
async fn a_browser_gets_the_deck_page_on_the_same_port_and_nothing_else() {
    use deck_link::phone::fetch_page;
    let (link, _events) = link().await;
    let at = local_address(link.port());
    // Until the app gives its icons, there is no page
    let answer = fetch_page(at, link.fingerprint(), "/").await.unwrap();
    assert!(answer.starts_with("HTTP/1.1 404"), "{answer}");
    link.serve_web_deck(&[("mic", "M12 3L12 14")]);
    let answer = fetch_page(at, link.fingerprint(), "/").await.unwrap();
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(answer.contains("Content-Security-Policy: default-src 'none'"));
    assert!(answer.contains("connect-src 'self'"));
    assert!(
        answer.contains(r#""mic":"M12 3L12 14""#),
        "the icons are in it"
    );
    assert!(
        !answer.contains(link.fingerprint()),
        "the page holds nothing of this PC"
    );
    for path in ["/phones.json", "/../panel.key", "/favicon.ico"] {
        let answer = fetch_page(at, link.fingerprint(), path).await.unwrap();
        assert!(answer.starts_with("HTTP/1.1 404"), "{path}: {answer}");
    }
    // The phone app's link still works on the same port, after a page was served
    let phone = phone(&link).await;
    assert_eq!(phone.hello["type"], "hello");
}

#[tokio::test]
async fn the_browser_address_carries_a_ticket_that_pairs_like_a_qr_code() {
    let (link, _events) = link().await;
    let ticket = link.new_ticket();
    let address = link.web_link(&ticket, "192.168.1.20");
    let (start, fragment) = address.split_once('#').unwrap();
    assert_eq!(start, format!("https://192.168.1.20:{}/", link.port()));
    for part in [
        format!("t={ticket}"),
        format!("f={}", link.fingerprint()),
        "n=Streaming%20PC".to_string(),
    ] {
        assert!(
            fragment.split('&').any(|p| p == part),
            "{part} in {fragment}"
        );
    }
    // The page pairs with that ticket, then signs in as the page does: the challenge
    // and the fingerprint from the address, signed with the secret it got
    let mut browser = phone(&link).await;
    let answer = browser
        .pair_with_ticket(&ticket, "Browser on iPad")
        .await
        .unwrap();
    assert_eq!(answer["type"], "paired", "{answer}");
    assert_eq!(answer["name"], "Browser on iPad");
    let (id, secret) = (
        answer["phone"].as_str().unwrap().to_string(),
        answer["secret"].as_str().unwrap().to_string(),
    );
    let mut again = phone(&link).await;
    let welcome = again.sign_in(&id, &secret).await.unwrap();
    assert_eq!(welcome["type"], "welcome", "{welcome}");
}
