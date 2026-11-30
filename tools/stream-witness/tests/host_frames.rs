//! `confined_transport::Host`'s frame reading against a worker that lies: a frame header claiming
//! more than it sends, and an answer preceded by more resource requests than any honest worker
//! makes (review 2307, S02 and S03; ADR 3931).
//!
//! The worker is the confined side, and a length or a count it states is a claim: these hold the
//! host to spending memory in proportion to the bytes that arrived, and its broker's work in
//! proportion to a bound this side states.

#![expect(
    clippy::expect_used,
    reason = "test code: a worker that cannot be started has not found a defect in the host"
)]

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use confined_transport::{Canceller, Host, Provided, TransportError, frame};

const PROGRAM: &str = env!("CARGO_BIN_EXE_stream-witness");
/// The witness's protocol: its own magic, and a fixed build stamp, since its two ends are one
/// program and its tests, built together (ADR 4123).
const IDENTITY: confined_transport::greeting::Identity =
    confined_transport::greeting::Identity::new(b"STRMWIT1", "0000000000000001");
const PING: u8 = 1;
const CLAIM: u8 = 3;
const ASK: u8 = 4;

fn start() -> Host {
    Host::start(Path::new(PROGRAM), &IDENTITY, &Canceller::new()).expect("the witness starts")
}

/// One of this process's `proc(5)` memory figures, in kibibytes.
fn status_kib(field: &str) -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").expect("proc(5) is mounted");
    status
        .lines()
        .find_map(|line| line.strip_prefix(field))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|value| value.parse().ok())
        .expect("the field is there")
}

/// A header claiming `MAX_MESSAGE` bytes, sixteen of them, and the worker's exit: the host says the
/// worker died, and its peak resident set grew by far less than the claim — by what arrived, not by the
/// two gibibytes the header states (review 2307, S02). Sixteen mebibytes is the allowance for
/// whatever else the test harness's threads touch meanwhile.
#[test]
fn a_frame_claiming_more_than_it_sends_costs_what_arrived() {
    let mut host = start();
    // The peak, not the resident set after: a refused frame's buffer is freed before the exchange
    // returns. `clear_refs` 5 resets `VmHWM` to the resident set now (`proc(5)`).
    std::fs::write("/proc/self/clear_refs", "5").expect("the peak can be reset");
    let before = status_kib("VmRSS:");
    let answer = host.exchange(CLAIM, &[], None);
    let grown = status_kib("VmHWM:").saturating_sub(before);
    assert!(
        matches!(answer, Err(TransportError::WorkerDied { .. })),
        "the host says the worker ended mid-frame: {answer:?}"
    );
    assert!(
        grown < 16 * 1024,
        "the host's resident set grew by {grown} KiB for a frame of sixteen bytes"
    );
}

/// Ten thousand resource requests before an answer: the host answers every one, calls its broker
/// for at most `MAX_RESOURCE_REQUESTS` of them and offers nothing to the rest, and the answer that
/// follows still arrives (review 2307, S03).
#[test]
fn resource_requests_past_the_bound_reach_no_broker() {
    const ASKED: u32 = 10_000;
    let mut host = start();
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&calls);
    host.offer(Box::new(move |_request: &[u8]| {
        counted.fetch_add(1, Ordering::Relaxed);
        Some(Provided {
            identity: b"face".to_vec(),
            content: b"program".to_vec(),
        })
    }));
    let (kind, payload) = host
        .exchange(ASK, &ASKED.to_be_bytes(), None)
        .expect("the answer arrives after the requests");
    assert_eq!(kind, PING);
    let offered = u32::from_be_bytes(payload.try_into().expect("a four-byte count"));
    let called = calls.load(Ordering::Relaxed);
    assert_eq!(
        called,
        frame::MAX_RESOURCE_REQUESTS,
        "the broker is called for the bound's worth of requests and no more"
    );
    assert_eq!(
        usize::try_from(offered).expect("a small count"),
        called,
        "every request the broker answered was offered something, and none past it"
    );
}

/// Two exchanges on one host, each preceded by `MAX_RESOURCE_REQUESTS` requests: the count is the
/// worker's whole life's and not one wait's, so the broker is called for the bound's worth of
/// requests in all, and the second exchange's requests are each answered with nothing offered
/// (review 2391, Y11; ADR 4088).
#[test]
fn resource_requests_are_counted_over_the_worker_s_life() {
    let asked = u32::try_from(frame::MAX_RESOURCE_REQUESTS).expect("a small count");
    let mut host = start();
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&calls);
    host.offer(Box::new(move |_request: &[u8]| {
        counted.fetch_add(1, Ordering::Relaxed);
        Some(Provided {
            identity: b"face".to_vec(),
            content: b"program".to_vec(),
        })
    }));
    let mut offered = Vec::new();
    for _ in 0..2 {
        let (kind, payload) = host
            .exchange(ASK, &asked.to_be_bytes(), None)
            .expect("the answer arrives after the requests");
        assert_eq!(kind, PING);
        offered.push(u32::from_be_bytes(
            payload.try_into().expect("a four-byte count"),
        ));
    }
    assert_eq!(
        calls.load(Ordering::Relaxed),
        frame::MAX_RESOURCE_REQUESTS,
        "the broker is called for the bound's worth of requests over the worker's life"
    );
    assert_eq!(
        offered,
        vec![asked, 0],
        "the second wait is offered nothing"
    );
}
