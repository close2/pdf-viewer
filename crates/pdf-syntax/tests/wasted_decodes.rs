//! A document's refused decodes share one allowance: the bytes its filter chains inflated before
//! they were refused are counted per document, and past the figure a chain not yet decoded is
//! refused by name without being run (review 2490 N06, the owner's `doc/questions/A1711`, ADR
//! 4463).
//!
//! `CLAUDE.md` principle 3: "Explicit memory and time budgets guard against decompression bombs".
//! [`Limits::max_stream_len`] bounds one chain, and the memo stops one stream costing twice; what
//! this file holds is the third axis, k distinct streams each inflating to the bound and then
//! refused. The control is the owner's condition on the answer: a successful decode is never
//! charged, so a document of many large valid streams decodes every one of them.
//!
//! Each body runs in a child under C8's harness (ADR 4325), so the counts are the body's alone and
//! a run that holds more than it should fails by name.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that does not open is a test fault, and saying so loudly is the \
              only answer"
)]

#[path = "../../../tools/conformance/test-support/counting_allocator.rs"]
mod counting_allocator;
#[path = "../../../tools/conformance/test-support/hostile_shapes.rs"]
mod hostile_shapes;

use std::time::Duration;

use hostile_shapes::Bounds;
use pdf_syntax::serialize::flate_encode;
use pdf_syntax::{Document, Limits, ObjectId, StreamRefusal};

/// The per-chain bound every fixture is opened under: a mebibyte, so that k bombs are k
/// mebibytes of inflation rather than k gibibytes.
const BOUND: usize = 1 << 20;

/// How many streams each fixture names: far past any allowance a few times [`BOUND`] admits.
const STREAMS: u32 = 64;

/// The most chains that may run to a refusal once the allowance is a few times [`BOUND`]: the
/// figure's worth, the one whose charge crossed it, and room for the figure's own argument to
/// move without this test moving with it. On a reader with no document allowance, all
/// [`STREAMS`] run.
const RUN_AT_MOST: usize = 8;

/// Thirty seconds of processor time and half a gibibyte, counted.
fn bounds() -> Bounds {
    Bounds::new(Duration::from_secs(30), 1 << 29).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    )
}

/// A file whose objects 4 onwards are [`STREAMS`] streams, each `/Filter filter` over `data`.
fn document_of(filter: &str, data: &[u8]) -> Document {
    let mut objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] >>".to_vec(),
    ];
    for _ in 0..STREAMS {
        objects.push(hostile_shapes::stream(&format!("/Filter {filter}"), data));
    }
    let bytes = hostile_shapes::file(&objects, 1, "");
    let limits = Limits {
        max_stream_len: BOUND,
        ..Limits::default()
    };
    Document::open_with_limits(bytes, limits).expect("the file is well formed")
}

/// Every stream's answer, in object order.
fn decode_all(document: &Document) -> Vec<Result<usize, StreamRefusal>> {
    (4..4 + STREAMS)
        .map(|number| {
            let object = document.get(ObjectId::new(number, 0));
            let stream = object.as_stream().expect("each object from 4 is a stream");
            document
                .decoded_stream_data_reported(stream)
                .map(|decoded| decoded.data.len())
        })
        .collect()
}

/// How many of the answers are a filter's own refusal, each of which ran its chain to the end.
fn ran_to_a_refusal(answers: &[Result<usize, StreamRefusal>]) -> usize {
    answers
        .iter()
        .filter(|answer| matches!(answer, Err(StreamRefusal::Filter { .. })))
        .count()
}

/// Whether the document's channel holds a cut of the document's refused-decode allowance.
fn cut_recorded(document: &Document) -> bool {
    document
        .cuts()
        .iter()
        .any(|cut| cut.bound.name == "syntax/refused-decode-bytes")
}

/// **k streams that each inflate past the bound and are refused `TooLarge` cost a few bounds, not
/// k.** Each is a kilobyte of Flate over zeros one byte longer than [`BOUND`], so each is refused
/// only after inflating to it (ADR 0306); past the allowance the rest are refused by name and
/// never run, and the cut is on the document's channel (ADR 4393).
#[test]
fn many_streams_refused_past_the_bound_cost_a_few_bounds_not_k() {
    let outcome = hostile_shapes::in_a_child(bounds(), || {
        let zeros = vec![0u8; BOUND + 1];
        let bomb = flate_encode(&zeros, 9).expect("zeros compress");
        let document = document_of("/FlateDecode", &bomb);
        let answers = decode_all(&document);
        let ran = ran_to_a_refusal(&answers);
        assert!(
            ran <= RUN_AT_MOST,
            "{ran} of {STREAMS} chains inflated to the bound and were refused; at most \
             {RUN_AT_MOST} may"
        );
        assert!(
            answers.iter().all(Result::is_err),
            "no stream past the bound decodes"
        );
        assert!(cut_recorded(&document), "the cut is on the channel");
    });
    outcome.assert_within_bounds();
}

/// **The same for a chain whose second stage finds the first stage's output corrupt.** The first
/// `FlateDecode` inflates to most of [`BOUND`] of `0xFF`, which no RFC 1950 or RFC 1951 stream
/// begins with, so the second is refused `Corrupt` with nothing decoded: every byte the first
/// emitted was work thrown away.
#[test]
fn many_chains_refused_corrupt_after_inflating_cost_a_few_bounds_not_k() {
    let outcome = hostile_shapes::in_a_child(bounds(), || {
        let garbage = vec![0xFFu8; BOUND - (64 << 10)];
        let bomb = flate_encode(&garbage, 9).expect("a run of one byte compresses");
        let document = document_of("[/FlateDecode /FlateDecode]", &bomb);
        let answers = decode_all(&document);
        let ran = ran_to_a_refusal(&answers);
        assert!(
            ran <= RUN_AT_MOST,
            "{ran} of {STREAMS} chains inflated most of the bound and were refused; at most \
             {RUN_AT_MOST} may"
        );
        assert!(cut_recorded(&document), "the cut is on the channel");
    });
    outcome.assert_within_bounds();
}

/// **The control: a successful decode is never charged.** [`STREAMS`] streams each decoding to one
/// byte under [`BOUND`], sixty-four bounds in all, every one decoded whole and no cut recorded —
/// the owner's condition on A1711, that a large valid document is unaffected.
#[test]
fn many_large_valid_streams_are_never_refused() {
    let outcome = hostile_shapes::in_a_child(bounds(), || {
        let zeros = vec![0u8; BOUND - 1];
        let valid = flate_encode(&zeros, 9).expect("zeros compress");
        let document = document_of("/FlateDecode", &valid);
        let answers = decode_all(&document);
        assert!(
            answers.iter().all(|answer| *answer == Ok(BOUND - 1)),
            "every valid stream decodes whole: {:?}",
            answers.iter().find(|answer| **answer != Ok(BOUND - 1))
        );
        assert!(!cut_recorded(&document), "nothing was refused");
    });
    outcome.assert_within_bounds();
}
