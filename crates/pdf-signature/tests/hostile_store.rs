//! ISO 32000-2 §12.8.4.3's document security store over a stranger's file (review 2499's G02 and
//! G03).
//!
//! Table 261 makes each `/Certs`, `/CRLs` and `/OCSPs` entry "an indirect reference to streams"
//! holding one DER value, and Table 262 makes a VRI's arrays a selection of the same streams. So
//! a store may name one stream many times, and a stream may decode to far more than any DER value
//! this program reads. The suite holds that each stream object is decoded once and that no decode
//! runs past the bounds.

#![expect(clippy::expect_used, clippy::arithmetic_side_effects)]

use std::fmt::Write as _;
use std::sync::Arc;

use pdf_signature::der;
use pdf_signature::signature::{
    MAX_STORE_BYTES, MAX_STORE_ENTRIES, MAX_STORE_REFERENCES, StoreRefusal, security_store,
};
use pdf_syntax::Document;
use pdf_syntax::serialize::flate_encode;

/// A file of `objects`, numbered from 1, the first of them the catalog.
fn document(objects: &[Vec<u8>]) -> Document {
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref_at = out.len();
    let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for offset in &offsets {
        let _ = writeln!(table, "{offset:010} 00000 n ");
    }
    let _ = write!(
        table,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n",
        objects.len() + 1
    );
    out.extend_from_slice(table.as_bytes());
    Document::open(out).expect("a valid file")
}

/// A `/FlateDecode` stream object whose data decodes to `data`.
fn flate(data: &[u8]) -> Vec<u8> {
    let encoded = flate_encode(data, 9).expect("the encoder takes a vector");
    let mut body = format!(
        "<< /Length {} /Filter /FlateDecode >>\nstream\n",
        encoded.len()
    )
    .into_bytes();
    body.extend_from_slice(&encoded);
    body.extend_from_slice(b"\nendstream");
    body
}

/// References to objects `first` onwards, `count` of them, as an array's contents.
fn references(first: usize, count: usize) -> String {
    (first..first + count)
        .map(|number| format!("{number} 0 R"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A catalog with `/DSS` as object 2, then `streams`, numbered from 3.
fn store_of(dss: &str, streams: Vec<Vec<u8>>) -> Document {
    let mut objects = vec![
        b"<< /Type /Catalog /DSS 2 0 R >>".to_vec(),
        dss.as_bytes().to_vec(),
    ];
    objects.extend(streams);
    document(&objects)
}

/// G02: a hundred and twenty-eight streams of 64 KiB, eight megabytes together and so past the
/// document's own four-megabyte memo, named by `/Certs` and again by each of eight VRIs. Each
/// stream object is decoded once, and every VRI holds the store's own decode of it rather than
/// one more copy.
#[test]
fn a_stream_named_by_every_vri_is_decoded_once() {
    const STREAMS: usize = 128;
    let streams: Vec<Vec<u8>> = (0..STREAMS)
        .map(|index| {
            let mut data = vec![0u8; 64 * 1024];
            data[0] = u8::try_from(index).expect("fewer than 256 streams");
            flate(&data)
        })
        .collect();
    let named = references(3, STREAMS);
    let mut vri = String::new();
    for signature in 0..8 {
        let _ = write!(vri, "/{signature:040X} << /Cert [{named}] >> ");
    }
    let dss = format!("<< /Type /DSS /Certs [{named}] /VRI << {vri}>> >>");
    let store = security_store(&store_of(&dss, streams));
    assert_eq!(store.certificates.len(), STREAMS);
    assert_eq!(store.validation_information.len(), 8);
    for entry in &store.validation_information {
        assert_eq!(entry.certificates.len(), STREAMS);
        for (held, stored) in entry.certificates.iter().zip(&store.certificates) {
            assert!(
                Arc::ptr_eq(held, stored),
                "a VRI's entry is the store's decode of the same object, not a second one"
            );
        }
    }
}

/// G03: one certificate stream that decodes to 64 MiB of zeros, a few kilobytes in the file. No
/// DER value this reader takes is longer than `der::MAX_VALUE`, so the store takes none of it and
/// says why.
#[test]
fn a_stream_past_one_der_value_is_refused_by_name() {
    let streams = vec![flate(&vec![0u8; 64 * 1024 * 1024])];
    let store = security_store(&store_of("<< /Type /DSS /Certs [3 0 R] >>", streams));
    assert!(
        store
            .certificates
            .iter()
            .all(|held| held.len() <= der::MAX_VALUE),
        "nothing past one DER value is held"
    );
    assert_eq!(store.certificates, Vec::<Arc<[u8]>>::new());
    assert!(
        store
            .refused
            .iter()
            .any(|refusal| refusal.to_string().contains("one DER value")),
        "the refusal names the bound: {:?}",
        store.refused
    );
    assert_eq!(
        store.refused,
        [StoreRefusal::PastTheValueBound {
            key: "Certs",
            index: 0
        }]
    );
}

/// G03's total: streams at the value bound each, more of them than the store's total holds. The
/// store decodes up to its total and names the array it stopped in.
#[test]
fn the_store_stops_decoding_at_its_total() {
    let at_the_bound = flate(&vec![0u8; der::MAX_VALUE]);
    let count = MAX_STORE_BYTES / der::MAX_VALUE + 2;
    let streams = vec![at_the_bound; count];
    let dss = format!("<< /Type /DSS /Certs [{}] >>", references(3, count));
    let store = security_store(&store_of(&dss, streams));
    assert_eq!(store.certificates.len(), MAX_STORE_BYTES / der::MAX_VALUE);
    assert_eq!(
        store.refused,
        [StoreRefusal::PastTheStoreBound { key: "Certs" }]
    );
}

/// G02's other half: VRIs that each name the store's one stream a thousand times. Each array is
/// within [`MAX_STORE_ENTRIES`], and the store as a whole stops at [`MAX_STORE_REFERENCES`] and
/// names the array it stopped in.
#[test]
fn the_store_stops_reading_at_its_references() {
    let named = vec!["3 0 R"; MAX_STORE_ENTRIES].join(" ");
    let vris = MAX_STORE_REFERENCES / MAX_STORE_ENTRIES;
    let mut vri = String::new();
    for signature in 0..vris {
        let _ = write!(vri, "/{signature:040X} << /Cert [{named}] >> ");
    }
    let dss = format!("<< /Type /DSS /Certs [3 0 R] /VRI << {vri}>> >>");
    let store = security_store(&store_of(&dss, vec![flate(b"one value")]));
    let read: usize = store
        .validation_information
        .iter()
        .map(|entry| entry.certificates.len())
        .sum();
    assert_eq!(read + store.certificates.len(), MAX_STORE_REFERENCES);
    assert_eq!(
        store.refused,
        [StoreRefusal::MoreEntriesThanRead { key: "Cert" }]
    );
}
