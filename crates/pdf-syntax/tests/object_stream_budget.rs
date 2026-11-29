//! A failed object stream fails once (review 2307 S06, ADR 3950).
//!
//! ISO 32000-2 §7.5.7 places a compressed object by its object stream's number, and Table 16
//! requires the stream's `/N` and `/First`. A stream that decodes but states no `/First`, or that
//! does not decode at all, holds no object any entry can reach; reading it again for the next
//! entry that names it is the same refusal at the same cost. The decoded-data cache does not
//! hold a stream past its own budget (`DECODED_BUDGET`, 4 MiB), so without a record of the
//! failure every one of up to `MAX_XREF_ENTRIES` type 2 entries would decode the stream anew.
//!
//! The fixture is built here from bytes, with every offset computed.

#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code: a fixture that cannot be built must fail loudly"
)]

use pdf_syntax::document::DECODED_BUDGET;
use pdf_syntax::serialize::flate_encode;
use pdf_syntax::{Document, Object, ObjectId};

/// How many type 2 entries name the broken object stream.
const MEMBERS: u32 = 200;

/// Appends one `/W [1 4 2]` record.
fn record(out: &mut Vec<u8>, kind: u8, field: u32, index: u16) {
    out.push(kind);
    out.extend_from_slice(&field.to_be_bytes());
    out.extend_from_slice(&index.to_be_bytes());
}

/// A file whose object 4 is an object stream with `dict` that inflates to past the decoded-data
/// cache's budget, and whose cross-reference stream places [`MEMBERS`] objects in it.
fn file_with_broken_object_stream(dict: &str, data: &[u8]) -> Vec<u8> {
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
        format!("4 0 obj\n<< {dict} /Length {} >>\nstream\n", data.len()).as_bytes(),
    );
    out.extend_from_slice(data);
    out.extend_from_slice(b"\nendstream\nendobj\n");

    let xref_number = 5 + MEMBERS;
    let xref_at = out.len();
    let mut records = Vec::new();
    record(&mut records, 0, 0, 65535);
    for offset in &offsets {
        record(&mut records, 1, u32::try_from(*offset).unwrap(), 0);
    }
    for index in 0..MEMBERS {
        record(&mut records, 2, 4, u16::try_from(index).unwrap());
    }
    record(&mut records, 1, u32::try_from(xref_at).unwrap(), 0);
    out.extend_from_slice(
        format!(
            "{xref_number} 0 obj\n<< /Type /XRef /Size {} /W [1 4 2] /Root 1 0 R /Length {} >>\n\
             stream\n",
            xref_number + 1,
            records.len()
        )
        .as_bytes(),
    );
    out.extend_from_slice(&records);
    out.extend_from_slice(format!("\nendstream\nendobj\nstartxref\n{xref_at}\n%%EOF\n").as_bytes());
    out
}

/// Resolves every member, and answers how many times a filter ran.
fn decodes_after_resolving_every_member(dict: &str) -> u64 {
    let decoded = vec![b' '; DECODED_BUDGET + 1024 * 1024];
    let data = flate_encode(&decoded, 9).expect("a zlib stream of spaces");
    let document = Document::open(file_with_broken_object_stream(dict, &data))
        .expect("the file is well formed but for object 4");
    for number in 5..5 + MEMBERS {
        assert_eq!(
            document.get(ObjectId::new(number, 0)),
            Object::Null,
            "no member of a stream without `/First` is reachable"
        );
    }
    document.decoded_streams().misses
}

/// **An object stream that decodes but states no `/First` is decoded once, however many entries
/// name it.**
///
/// Calibrated per trap 13: with the failed expansion not remembered, every member's lookup runs
/// the filter again and the count is [`MEMBERS`].
#[test]
fn an_object_stream_without_first_is_decoded_once_for_every_member() {
    assert_eq!(
        decodes_after_resolving_every_member("/Type /ObjStm /N 200 /Filter /FlateDecode"),
        1
    );
}

/// The same for a header the reader refuses outright: an `/N` past the entry budget.
#[test]
fn an_object_stream_whose_header_is_refused_is_decoded_once_for_every_member() {
    assert_eq!(
        decodes_after_resolving_every_member(
            "/Type /ObjStm /N 99999999999 /First 0 /Filter /FlateDecode"
        ),
        1
    );
}
