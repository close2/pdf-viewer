//! A request from a thread of a worker that marks its exchanges waits for the next one (review
//! 2466 B01, ADR 4300).
//!
//! Its own test binary, because the port is the process's: an exchange marked here leaves the
//! process's port closed between exchanges, which no other test of the crate expects.

#![cfg(unix)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use confined_transport::link::{tell_the_host, while_the_host_waits};

/// A thread that would write to the host while the host waits on nothing passes only once the
/// next exchange opens, and that exchange closes only once the thread has passed.
///
/// The port is not armed here, so what the thread does once through is answer `false`; what is
/// asserted is *when* it gets through. The two sleeps are margins for a scheduler, not the
/// property: the thread is asserted still waiting after one, and through inside the other.
#[test]
fn a_request_between_exchanges_waits_for_the_next_one() {
    // One exchange, so the process's exchanges are marked and the port is closed after it.
    while_the_host_waits(|| ());

    let inside = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&inside);
    let asking = std::thread::spawn(move || {
        let told = tell_the_host(b"a figure");
        (told, seen.load(Ordering::SeqCst))
    });
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        !asking.is_finished(),
        "a request between exchanges waits for the next one"
    );

    while_the_host_waits(|| {
        inside.store(true, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(200));
    });
    inside.store(false, Ordering::SeqCst);
    let (told, inside_when_through) = asking.join().expect("the asking thread ends");
    assert!(!told, "nothing is armed, so nothing is told");
    assert!(
        inside_when_through,
        "the request went through inside the exchange that opened"
    );
}
