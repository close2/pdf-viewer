//! A request from a thread of a worker that marks its exchanges waits for the next one (review
//! 2466 B01, ADR 4300).
//!
//! Its own test binary, because the port is the process's: an exchange marked here leaves the
//! process's port closed between exchanges, which no other test of the crate expects.

#![cfg(unix)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use confined_transport::link::{tell_the_host, waiting_for_an_exchange, while_the_host_waits};

/// How long the test lets a step that is certain to happen take before it calls the step lost:
/// a bound on a hang, never a margin the property depends on.
const LOST: Duration = Duration::from_secs(60);

/// A thread that would write to the host while the host waits on nothing passes only once the
/// next exchange opens, and that exchange closes only once the thread has passed.
///
/// The port is not armed here, so what the thread does once through is answer `false`; what is
/// asserted is *when* it gets through. Every step is ordered by the gate's own state, never by a
/// sleep (review 2488's X01, ADR 4387): the test waits until the gate counts the thread as
/// waiting, and it then holds two facts that no scheduling can change — a thread the gate counts
/// is not through, and once the exchange that let it through has closed, the gate counts nobody.
#[test]
fn a_request_between_exchanges_waits_for_the_next_one() {
    // One exchange, so the process's exchanges are marked and the port is closed after it.
    while_the_host_waits(|| ());

    let through = Arc::new(AtomicBool::new(false));
    let marked = Arc::clone(&through);
    let (ended, told) = mpsc::channel();
    let asking = std::thread::spawn(move || {
        let answer = tell_the_host(b"a figure");
        marked.store(true, Ordering::SeqCst);
        let _ = ended.send(answer);
    });

    let since = Instant::now();
    while waiting_for_an_exchange() == 0 {
        assert!(
            since.elapsed() < LOST,
            "the asking thread never reached the gate"
        );
        std::thread::yield_now();
    }
    assert!(
        !through.load(Ordering::SeqCst),
        "a request between exchanges waits for the next one"
    );

    while_the_host_waits(|| ());
    assert_eq!(
        waiting_for_an_exchange(),
        0,
        "the exchange closed before the thread that waited for it had passed"
    );
    let told = told
        .recv_timeout(LOST)
        .expect("the thread let through by the exchange ends");
    asking.join().expect("the asking thread ends");
    assert!(!told, "nothing is armed, so nothing is told");
}
