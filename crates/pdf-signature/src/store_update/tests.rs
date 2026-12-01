//! The store extended: what was there stays, only what is new is added, and the producer's bytes
//! come first unchanged (§7.5.6, §12.8.4.3).
use pdf_syntax::Document;

use super::{Added, Refusal, Supplied, extended};
use crate::signature::security_store;

/// A file of `objects`, numbered from one, with a classic cross-reference table; object 1 is the
/// catalog.
fn file(objects: &[&str]) -> Vec<u8> {
    use std::fmt::Write as _;
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index.saturating_add(1));
    }
    let xref_at = out.len();
    let _ = write!(
        out,
        "xref\n0 {}\n0000000000 65535 f \n",
        objects.len().saturating_add(1)
    );
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n",
        objects.len().saturating_add(1)
    );
    out.into_bytes()
}

fn open(bytes: &[u8]) -> Document {
    Document::open(bytes.to_vec()).expect("the file reads")
}

const CRL: &[u8] = b"\x30\x03\x02\x01\x01";
const OTHER_CRL: &[u8] = b"\x30\x03\x02\x01\x02";
const RESPONSE: &[u8] = b"\x30\x03\x0a\x01\x00";

/// A document with no store gains one, with `/Type /DSS` and only the arrays it was given.
#[test]
fn a_document_with_no_store_gains_one() {
    let source = file(&[
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [] /Count 0 >>",
    ]);
    let written = extended(
        &open(&source),
        &Supplied {
            revocation_lists: &[CRL],
            ..Supplied::default()
        },
    )
    .expect("written");
    assert!(written.bytes.starts_with(&source), "§7.5.6: appended");
    assert_eq!(
        written.added,
        Added {
            revocation_lists: 1,
            ..Added::default()
        }
    );
    let document = open(&written.bytes);
    let store = security_store(&document);
    assert_eq!(store.revocation_lists.len(), 1);
    assert_eq!(&*store.revocation_lists[0], CRL);
    assert!(store.certificates.is_empty() && store.ocsp_responses.is_empty());
    let catalog = document.catalog().expect("a catalog");
    let dss = document.get_key(&catalog, "DSS");
    let dss = dss.as_dict().expect("a store");
    assert_eq!(
        dss.get("Type")
            .and_then(|kind| kind.as_name())
            .map(|name| name.as_bytes().to_vec()),
        Some(b"DSS".to_vec())
    );
    assert!(
        dss.get("Certs").is_none(),
        "no array that was given nothing"
    );
}

/// A store already written keeps every entry and its `/VRI`, gains only what it did not hold, in
/// its own object rather than in a new one, and an update that would add nothing is refused.
#[test]
fn a_store_is_extended_and_what_it_held_stays() {
    let source = file(&[
        "<< /Type /Catalog /Pages 2 0 R /DSS 3 0 R >>",
        "<< /Type /Pages /Kids [] /Count 0 >>",
        "<< /CRLs [4 0 R] /VRI << /ABCD << /CRL [4 0 R] >> >> >>",
        "<< /Length 5 >>\nstream\n\x30\x03\x02\x01\x01\nendstream",
    ]);
    let document = open(&source);
    assert_eq!(security_store(&document).revocation_lists.len(), 1);
    assert_eq!(
        extended(
            &document,
            &Supplied {
                revocation_lists: &[CRL],
                ..Supplied::default()
            }
        ),
        Err(Refusal::NothingNew),
        "the store holds that CRL byte for byte"
    );

    let written = extended(
        &document,
        &Supplied {
            revocation_lists: &[CRL, OTHER_CRL, OTHER_CRL],
            ocsp_responses: &[RESPONSE],
            ..Supplied::default()
        },
    )
    .expect("written");
    assert!(written.bytes.starts_with(&source), "§7.5.6: appended");
    assert_eq!(
        written.added,
        Added {
            revocation_lists: 1,
            ocsp_responses: 1,
            ..Added::default()
        }
    );
    let reread = open(&written.bytes);
    let store = security_store(&reread);
    let lists: Vec<&[u8]> = store.revocation_lists.iter().map(AsRef::as_ref).collect();
    assert_eq!(
        lists,
        [CRL, OTHER_CRL],
        "the store's own entry first, then the new one"
    );
    assert_eq!(store.ocsp_responses.len(), 1);
    assert_eq!(
        store.validation_information.len(),
        1,
        "the producer's VRI stays"
    );
    let catalog = reread.catalog().expect("a catalog");
    assert!(
        matches!(catalog.get("DSS"), Some(pdf_syntax::Object::Reference(id)) if id.number == 3),
        "the store is replaced in its own object, so the catalog is unchanged"
    );
}

/// A `/DSS` that is not a dictionary is not overwritten.
#[test]
fn a_store_that_is_not_a_dictionary_is_left_alone() {
    let source = file(&[
        "<< /Type /Catalog /Pages 2 0 R /DSS 7 >>",
        "<< /Type /Pages /Kids [] /Count 0 >>",
    ]);
    assert_eq!(
        extended(
            &open(&source),
            &Supplied {
                revocation_lists: &[CRL],
                ..Supplied::default()
            }
        ),
        Err(Refusal::NotADictionary)
    );
}
