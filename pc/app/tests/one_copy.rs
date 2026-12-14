//! Opening the app while it runs brings the running copy forward, never a second copy.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use deck_app::one_copy::{answer, claim, Claim};

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn until(what: &str, done: impl Fn() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < Duration::from_secs(5), "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_second_start_opens_the_running_copy_and_ends() {
    let port = free_port();
    let Claim::First(listener) = claim(port) else {
        panic!("The first start should be the running copy");
    };
    let opened = Arc::new(AtomicUsize::new(0));
    let count = opened.clone();
    answer(listener, move || {
        count.fetch_add(1, Ordering::SeqCst);
    });
    // The person opens the app again, twice
    for times in 1..=2 {
        assert!(
            matches!(claim(port), Claim::Other),
            "start {times} should end"
        );
        until("the running copy shows its window", || {
            opened.load(Ordering::SeqCst) == times
        });
    }
}

#[test]
fn another_program_on_the_port_never_stops_the_app() {
    let port = free_port();
    // Something else holds the port and answers in its own words
    let stranger = TcpListener::bind(("127.0.0.1", port)).unwrap();
    std::thread::spawn(move || {
        for mut stream in stranger.incoming().flatten() {
            let mut buf = [0u8; 16];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n");
        }
    });
    assert!(matches!(claim(port), Claim::Unknown));
}

#[test]
fn a_stranger_cannot_open_the_window() {
    let port = free_port();
    let Claim::First(listener) = claim(port) else {
        panic!("first");
    };
    let opened = Arc::new(AtomicUsize::new(0));
    let count = opened.clone();
    answer(listener, move || {
        count.fetch_add(1, Ordering::SeqCst);
    });
    let mut stranger = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    stranger.write_all(b"GET / HTTP/1.1\r\n\r\n").unwrap();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(opened.load(Ordering::SeqCst), 0);
    // and the real ask still works after it
    assert!(matches!(claim(port), Claim::Other));
}
