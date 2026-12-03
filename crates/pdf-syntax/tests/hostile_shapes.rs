//! What a hostile file's shape can make this crate do, each case run alone in a child process
//! under a stack, a processor-time and a memory bound (review 2498's harness C8, ADR 4325).
//!
//! The findings are review 2490's: N01, a chain of loads deeper than the stack, and N11, a
//! cross-reference stream whose `/W` sum overflows. Each was a crash from a file of kilobytes —
//! an abort or a panic where `CLAUDE.md` principle 1 asks for a typed answer — and each test here
//! runs the finding's own input, failing on the tree before its fix.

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
use pdf_syntax::{Document, Object, ObjectId};

/// Ten seconds of processor time and a gibibyte, counted: far above what either case needs once
/// it is bounded, and far below what an unbounded one takes.
fn bounds() -> Bounds {
    Bounds::new(Duration::from_secs(10), 1 << 30).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    )
}

/// 2490-N01: twenty thousand streams, each `/Length` naming the next, loaded from the first on a
/// thread of one mebibyte.
///
/// ISO 32000-2 §7.3.8.2 lets `/Length` be "an indirect reference", so loading a stream may load
/// another, and nothing in a file stops that other from being a stream with an indirect
/// `/Length` of its own. The reader follows a bounded number of such loads — the per-thread set of
/// objects being loaded is the chain, and its length is the depth — and reads the one past the
/// bound as §7.3.10's null, recording the repair, rather than recursing until the stack is gone.
#[test]
fn a_chain_of_indirect_lengths_ends_in_a_repair_not_an_overflow() {
    const STREAMS: u32 = 20_000;
    let mut objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [] /Count 0 >>".to_vec(),
    ];
    objects.extend(hostile_shapes::chain(3, STREAMS, |_, next| match next {
        Some(next) => format!("<< /Length {next} 0 R >>\nstream\nab\nendstream").into_bytes(),
        None => b"2".to_vec(),
    }));
    let bytes = hostile_shapes::file(&objects, 1, "");

    let outcome = hostile_shapes::in_a_child(bounds().with_stack(1 << 20), move || {
        let document = Document::open(bytes).expect("the table is exact, so the file opens");
        let first = document.get(ObjectId::new(3, 0));
        assert!(
            matches!(first, Object::Stream(_)),
            "the first stream is still read, its length found by its `endstream`"
        );
        assert!(
            document
                .repairs()
                .iter()
                .any(|repair| repair.class.name == "syntax/reference-chain-too-deep"),
            "the load past the bound is recorded by name"
        );
    });
    outcome.assert_within_bounds();
}

/// A file whose only cross-reference section is a stream stating `fields` beside `/Type /XRef
/// /Size 4 /Root 1 0 R`, over eight bytes of data.
fn under_a_stream_section(fields: &str) -> Vec<u8> {
    let mut bytes = b"%PDF-1.7\n".to_vec();
    bytes.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
    bytes.extend_from_slice(b"2 0 obj\n<< /Type /Pages /Kids [] /Count 0 >>\nendobj\n");
    let xref_at = bytes.len();
    bytes.extend_from_slice(
        format!("3 0 obj\n<< /Type /XRef /Size 4 /Root 1 0 R {fields} /Length 8 >>\nstream\n")
            .as_bytes(),
    );
    bytes.extend_from_slice(b"\x01\x00\x09\x00\x01\x00\x3a\x00\nendstream\nendobj\n");
    bytes.extend_from_slice(format!("startxref\n{xref_at}\n%%EOF\n").as_bytes());
    bytes
}

/// Opens `bytes` in a child and asserts that the catalog is found and a repair recorded.
fn opens_by_its_headers(bytes: Vec<u8>) {
    let outcome = hostile_shapes::in_a_child(bounds(), move || {
        let document = Document::open(bytes).expect("a refused section leaves a scan");
        assert!(
            document.catalog().is_ok(),
            "the catalog is found by its header"
        );
        assert!(
            !document.repairs().is_empty(),
            "reading the file by its headers is a repair, recorded"
        );
    });
    outcome.assert_within_bounds();
}

/// 2490-N11: a cross-reference stream whose `/W` widths sum past the largest integer.
///
/// ISO 32000-2 §7.5.8.2 Table 17 makes the sum of `/W` "the total length of each entry", and a
/// sum no integer can hold describes no entry, so the section is refused and the file is read the
/// way a damaged table is: its objects are found by their headers.
#[test]
fn a_w_sum_past_the_largest_integer_refuses_the_section_without_a_panic() {
    opens_by_its_headers(under_a_stream_section(
        "/W [9223372036854775807 9223372036854775807 2]",
    ));
}

/// N11's shape one sum later: Table 17's `/Index` pairs, whose counts the reader totals to ask how
/// many records the data should carry. Three counts of the largest integer pass what the total
/// can hold, and the total is a bound on what is read, so it saturates rather than panicking.
#[test]
fn an_index_total_past_the_largest_integer_does_not_panic() {
    opens_by_its_headers(under_a_stream_section(
        "/W [1 2 1] /Index [0 9223372036854775807 0 9223372036854775807 \
         0 9223372036854775807]",
    ));
}
