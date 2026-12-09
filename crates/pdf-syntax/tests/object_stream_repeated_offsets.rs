//! An object stream member named by several header pairs is read once (review 2490-N03, ADR 5561).
//!
//! ISO 32000-2 §7.5.7: the header's byte offsets "shall be in increasing order", so two pairs at
//! one offset name one member's bytes under two numbers. A hostile header can name one member
//! millions of times from a few kilobytes of deflated pairs; reading it once per pair parsed the
//! member, and held a copy of it, once per pair. The first pair keeps the member, and every later
//! pair at that offset is an object lost to damage, recorded as such.
//!
//! The fixture is built here from bytes, with every offset computed.

#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code: a fixture that cannot be built must fail loudly"
)]

use std::fmt::Write as _;

use pdf_syntax::serialize::flate_encode;
use pdf_syntax::{Document, Object, ObjectId};

/// How many header pairs name the one member.
const PAIRS: u32 = 1000;

/// Appends one `/W [1 4 2]` record.
fn record(out: &mut Vec<u8>, kind: u8, field: u32, index: u16) {
    out.push(kind);
    out.extend_from_slice(&field.to_be_bytes());
    out.extend_from_slice(&index.to_be_bytes());
}

/// A file whose object 4 is an object stream with [`PAIRS`] header pairs, objects 5 onwards, all
/// at offset 0, over one member: an array of a thousand zeros.
fn file_with_one_member_named_many_times() -> Vec<u8> {
    let mut header = String::new();
    for index in 0..PAIRS {
        write!(header, "{} 0 ", index.saturating_add(5)).expect("String write");
    }
    let member = format!("[{}]", "0 ".repeat(1000));
    let first = header.len();
    let decoded = format!("{header}{member}");
    let data = flate_encode(decoded.as_bytes(), 9).expect("a zlib stream");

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
        format!(
            "4 0 obj\n<< /Type /ObjStm /N {PAIRS} /First {first} /Filter /FlateDecode \
             /Length {} >>\nstream\n",
            data.len()
        )
        .as_bytes(),
    );
    out.extend_from_slice(&data);
    out.extend_from_slice(b"\nendstream\nendobj\n");

    let xref_number = 5 + PAIRS;
    let xref_at = out.len();
    let mut records = Vec::new();
    record(&mut records, 0, 0, 65535);
    for offset in &offsets {
        record(&mut records, 1, u32::try_from(*offset).unwrap(), 0);
    }
    for index in 0..PAIRS {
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

#[test]
fn a_member_named_by_many_pairs_is_read_once_and_the_rest_are_lost() {
    let document = Document::open(file_with_one_member_named_many_times()).expect("the file opens");
    let Object::Array(member) = document.get(ObjectId::new(5, 0)) else {
        panic!("the first pair keeps the member");
    };
    assert_eq!(member.len(), 1000, "and the member is the whole array");
    for number in 6..5 + PAIRS {
        assert_eq!(
            document.get(ObjectId::new(number, 0)),
            Object::Null,
            "object {number} names bytes another pair already named"
        );
    }
    let lost = document.objects_lost_to_damage();
    assert_eq!(
        lost.objects.len(),
        usize::try_from(PAIRS - 1).unwrap(),
        "every later pair is an object lost to damage, and said to be"
    );
    assert_eq!(lost.streams, vec![4], "in the one stream that named them");
}
