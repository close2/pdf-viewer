//! A `/Filter` chain spends one budget: [`Limits::max_stream_len`] bounds the bytes every stage
//! of the chain decodes, summed, rather than each stage's output alone (review 2307 S05, ADR
//! 3949).
//!
//! ISO 32000-2 §7.3.8.2's Table 5 has a stream's filters "specified in the order in which they
//! are to be applied", each stage's output the next stage's input, so a chain of n expanding
//! stages is n decodes; a bound charged per stage lets the chain cost n times the bound. Each
//! fixture is built here from bytes, the stored-block layers written by `flate_encode` at level 0
//! so that each stage emits the size the test names.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot be built must fail loudly"
)]

use pdf_syntax::filter::FilterRefusal;
use pdf_syntax::serialize::flate_encode;
use pdf_syntax::{Document, Limits, ObjectId, StreamRefusal};

/// What each stage of the three-stage chain emits.
const STAGE: usize = 4 * 1024 * 1024;

/// A file whose object 4 is `stream` under `dict`, with a classic table over its four objects.
fn file_with_stream(dict: &str, stream: &[u8]) -> Vec<u8> {
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for chunk in [
        "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
        "2 0 obj\n<< /Type /Pages /Count 1 /Kids [3 0 R] >>\nendobj\n",
        "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] >>\nendobj\n",
    ] {
        offsets.push(out.len());
        out.extend_from_slice(chunk.as_bytes());
    }
    offsets.push(out.len());
    out.extend_from_slice(
        format!("4 0 obj\n<< {dict} /Length {} >>\nstream\n", stream.len()).as_bytes(),
    );
    out.extend_from_slice(stream);
    out.extend_from_slice(b"\nendstream\nendobj\n");
    let table = out.len();
    out.extend_from_slice(b"xref\n0 5\n0000000000 65535 f \n");
    for offset in offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!("trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n").as_bytes(),
    );
    out
}

/// Three `FlateDecode` stages, each emitting about [`STAGE`] bytes: the innermost decodes to
/// zeros, and the two around it are stored-block zlib streams of what they hold.
fn three_stage_chain() -> Vec<u8> {
    let innermost = vec![0u8; STAGE];
    let middle = flate_encode(&innermost, 0).expect("a stored zlib stream of zeros");
    let outer = flate_encode(&middle, 0).expect("a stored zlib stream of a stored one");
    flate_encode(&outer, 9).expect("a compressed zlib stream of stored blocks")
}

/// The refusal, or the decoded length, of object 4 under `max_stream_len`.
fn decode_under(max_stream_len: usize) -> Result<usize, StreamRefusal> {
    let bytes = file_with_stream(
        "/Filter [/FlateDecode /FlateDecode /FlateDecode]",
        &three_stage_chain(),
    );
    let limits = Limits {
        max_stream_len,
        ..Limits::default()
    };
    let document = Document::open_with_limits(bytes, limits).expect("the file is well formed");
    let object = document.get(ObjectId::new(4, 0));
    let stream = object.as_stream().expect("object 4 is the stream");
    document
        .decoded_stream_data_reported(stream)
        .map(|decoded| decoded.data.len())
}

/// **The chain's three stages together decode about three times [`STAGE`], and a bound of two
/// and a half times it refuses the chain, though each stage alone is under it.** The refusal
/// names the bound the document was opened with, because that is the budget the chain spent.
///
/// Calibrated per trap 13: with each stage charged against the whole bound again, every stage
/// fits and the decode returns the innermost stage's [`STAGE`] bytes.
#[test]
fn a_chain_whose_stages_together_pass_the_bound_is_refused_though_each_fits() {
    let bound = STAGE * 5 / 2;
    assert_eq!(
        decode_under(bound),
        Err(StreamRefusal::Filter {
            name: "FlateDecode".to_owned(),
            why: FilterRefusal::TooLarge { limit: bound },
        }),
        "the chain decoded past one budget"
    );
}

/// The control: the same chain under a bound that holds all three stages decodes whole.
#[test]
fn a_chain_whose_stages_together_fit_decodes_whole() {
    assert_eq!(decode_under(STAGE * 4), Ok(STAGE));
}
