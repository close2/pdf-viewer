//! Fuzzes `pdf_script::wire` itself: the request a host sends a script worker, the outcome and
//! the question it answers with, and the answer and finished run that come back (review 2307,
//! S12).
//!
//! **Both ends are a parser over the other's bytes**, and this is the layer under `script_wire`.
//! That target frames these encodings inside `pdf_script_worker`'s run and reply and so reaches
//! `decode_request`, `decode_outcome` and `decode_question` only behind a frame whose own fields
//! the mutator must keep valid; it never reaches `decode_answer`, which the worker reads from the
//! host, or `decode_resumed`, which the host reads from a worker for a run that waited on a person.
//! Here the bytes go straight in. The host's decoders read bytes a subverted worker chose, in the
//! sense `confined_wire` argues; the worker's read whatever reached its standard input.
//!
//! The input is decoded whole by each of the five decoders, since each begins with the same
//! version byte and a decoder that does not recognise a layout refuses at its first field. Beyond
//! never panicking — overflow checks stay on in this profile — two properties:
//!
//! - **What decodes once decodes again to the same.**
//! - **What decodes re-encodes to what decodes the same.** Compared as they print, because a
//!   colour and a rectangle cross as `f64`, and a `NaN` that is the same bits is not `==` itself.
//!
//! The wire's own bound on a count (`MAX_ITEMS`) is private to it, and is held by the decoder
//! reading a count only against the bytes that remain: a hostile count asks for nothing, which is
//! what this target's memory limit checks.

#![no_main]
#![expect(
    clippy::expect_used,
    reason = "a fuzz target states its properties by failing: `expect` is how a violated one reaches libFuzzer, and each message names the property"
)]

use libfuzzer_sys::fuzz_target;
use pdf_script::wire::{
    WireError, decode_answer, decode_outcome, decode_question, decode_request, decode_resumed,
    encode_answer, encode_outcome, encode_question, encode_request, encode_resumed,
};

/// Checks one decoder: read twice the same, and the same after its encoder's trip.
fn check<T: std::fmt::Debug>(
    data: &[u8],
    decode: fn(&[u8]) -> Result<T, WireError>,
    encode: fn(&T) -> Vec<u8>,
    what: &str,
) {
    if let Ok(value) = decode(data) {
        let again = decode(data).expect("bytes that decoded once decode again");
        assert_eq!(
            format!("{value:?}"),
            format!("{again:?}"),
            "the same {what} decoded twice gave two answers"
        );
        let trip = decode(&encode(&value)).expect("a decoded value re-encodes to one");
        assert_eq!(
            format!("{value:?}"),
            format!("{trip:?}"),
            "a {what} changed on its way through the encoder"
        );
    }
}

fuzz_target!(|data: &[u8]| {
    check(data, decode_request, encode_request, "request");
    check(data, decode_outcome, encode_outcome, "outcome");
    check(data, decode_question, encode_question, "question");
    check(data, decode_answer, encode_answer, "answer");
    check(data, decode_resumed, encode_resumed, "finished run");
});
