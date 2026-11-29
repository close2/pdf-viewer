//! The word *valid* binds what was signed and what was permitted after it (review 2319 G01 and
//! G02, ADR 3937), read through the public report over a genuinely signed fixture.
//!
//! The fixture is `pades_audit/pades-valid.pdf`: one `ETSI.CAdES.detached` approval signature made
//! offline under a test certificate, with that certificate supplied as the anchor. Each test
//! appends an incremental update (§7.5.6) after the signed bytes, which leaves the digest and the
//! key untouched, so whatever the report withholds it withholds for what the update did.
#![expect(clippy::expect_used, reason = "exact PDF fixture invariants")]

use viewer_core::{Command, DocumentId, Event, Viewer};

const DOCUMENT: DocumentId = DocumentId(1);
const PADES_VALID: &[u8] = include_bytes!("fixtures/pades_audit/pades-valid.pdf");
const PADES_ANCHOR: &[u8] = include_bytes!("fixtures/pades_audit/pades-test-cert.der");
/// The fixture's own `startxref`, which an update's trailer names as `/Prev`.
const PREVIOUS_XREF: usize = 16_944;

/// The report's document-level sentences for `bytes`, under the fixture's anchor.
fn report(bytes: &[u8]) -> String {
    let mut viewer = Viewer::new(800, 1000, 1.0);
    viewer
        .handle(Command::Open {
            id: DOCUMENT,
            bytes: bytes.to_vec().into(),
            password: None,
            fragment: None,
        })
        .for_each(drop);
    viewer
        .handle(Command::Trust(viewer_core::TrustPolicy {
            anchors: pdf_signature::trust::Supply::of(
                vec![("pades-test-cert.der".to_owned(), PADES_ANCHOR.to_vec())],
                "the PAdES test fixture".to_owned(),
                pdf_signature::x509::Instant::from_unix_seconds(1_800_000_000),
            ),
            acceptance: pdf_signature::verdict::Acceptance::UnknownRevocationAccepted,
            lists: pdf_signature::trusted_list::Lists::none(),
            // The clock is past 2026, when ETSI TS 119 312 Table 6 phases the fixture's 2048-bit
            // modulus out, and what these tests are about is the binding, not the suite
            // (`signature_suites.rs` is about the suite, ADR 4011).
            suites: pdf_signature::verdict::SuiteConstraint::PhasedOutAccepted,
        }))
        .for_each(drop);
    viewer
        .handle(Command::Report)
        .filter_map(|event| match event {
            Event::Reported {
                page: None, notes, ..
            } => Some(notes),
            _ => None,
        })
        .flatten()
        .collect::<Vec<_>>()
        .join("\n")
}

/// The fixture with one incremental update appended: `objects` written after the signed bytes,
/// a cross-reference section naming each, and a trailer pointing back at the fixture's.
fn updated(objects: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut bytes = PADES_VALID.to_vec();
    let mut offsets = Vec::new();
    for (number, body) in objects {
        offsets.push((*number, bytes.len()));
        bytes.extend_from_slice(format!("{number} 0 obj\n").as_bytes());
        bytes.extend_from_slice(body);
        bytes.extend_from_slice(b"\nendobj\n");
    }
    let xref = bytes.len();
    bytes.extend_from_slice(b"xref\n");
    for (number, offset) in &offsets {
        bytes.extend_from_slice(format!("{number} 1\n{offset:010} 00000 n \n").as_bytes());
    }
    let size = objects
        .iter()
        .map(|(number, _)| number.saturating_add(1))
        .max()
        .unwrap_or(6)
        .max(6);
    bytes.extend_from_slice(
        format!(
            "trailer\n<< /Size {size} /Root 1 0 R /Prev {PREVIOUS_XREF} >>\nstartxref\n{xref}\n%%EOF\n"
        )
        .as_bytes(),
    );
    bytes
}

/// The fixture's signature dictionary, object 4, restated with `entries` added after `/Type /Sig`.
fn signature_with(entries: &str) -> Vec<u8> {
    let start = PADES_VALID
        .windows(8)
        .position(|window| window == b"4 0 obj\n")
        .expect("the fixture's signature dictionary")
        .saturating_add(8);
    let end = start.saturating_add(
        PADES_VALID[start..]
            .windows(7)
            .position(|window| window == b"\nendobj")
            .expect("its end"),
    );
    let body = String::from_utf8(PADES_VALID[start..end].to_vec()).expect("ASCII");
    body.replacen("/Type /Sig", &format!("/Type /Sig {entries}"), 1)
        .into_bytes()
}

/// **A certification signature whose `/P 1` a later update breaks is not called valid** (§12.8.2.2.2's
/// Table 257: "No changes to the document shall be permitted; any change to the document shall
/// invalidate the signature"). The update makes the signature the document's certification
/// signature and gives page 1 a content stream; the report names §12.8.2.2 as what stopped the
/// word, and no longer says the signature is valid two sentences before saying the standard makes
/// it invalid.
#[test]
fn a_change_a_certification_does_not_permit_withholds_the_word() {
    let bytes = updated(&[
        (
            1,
            b"<< /Type /Catalog /Pages 2 0 R /Perms << /DocMDP 4 0 R >> \
              /AcroForm << /Fields [5 0 R] /SigFlags 3 >> >>"
                .to_vec(),
        ),
        (
            3,
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << >> \
              /Annots [5 0 R] /Contents 6 0 R >>"
                .to_vec(),
        ),
        (
            4,
            signature_with(
                "/Reference [<< /Type /SigRef /TransformMethod /DocMDP \
                 /TransformParams << /Type /TransformParams /P 1 /V /1.2 >> >>]",
            ),
        ),
        (6, b"<< /Length 9 >>\nstream\n0 0 10 10\nendstream".to_vec()),
    ]);
    let notes = report(&bytes);
    assert!(
        notes.contains("so nothing changed after signing"),
        "{notes}"
    );
    assert!(!notes.contains("that signature is valid"), "{notes}");
    assert!(!notes.contains("is locally valid"), "{notes}");
    assert!(
        notes.contains("that signature is not called valid here")
            && notes.contains("§12.8.2.2's Table 257 does not permit"),
        "{notes}"
    );
}

/// The control: an approval signature with an update appended after it, and no transform to rank
/// the update against, is still the word. §12.8.1's NOTE 1 makes such an update the ordinary
/// mechanism, and nothing here states a restriction on it.
#[test]
fn an_update_after_an_approval_signature_with_no_transform_leaves_the_word() {
    let bytes = updated(&[(6, b"<< /Type /Metadata /Note (an update) >>".to_vec())]);
    let notes = report(&bytes);
    assert!(notes.contains("signature is locally valid"), "{notes}");
}

/// **A field a `FieldMDP` transform locks, changed after signing, withholds the word and is named**
/// (§12.8.2.4: "any modifications to specific form fields shall invalidate that recipient's
/// signature", review 2319 G02). The fixture's one field is its signature field, so the update
/// gives the signature a transform locking that field and gives the field a tooltip; the control
/// locks a field the update does not touch.
#[test]
fn a_locked_field_changed_after_signing_withholds_the_word_and_is_named() {
    let locking = |field: &str| {
        updated(&[
            (
                4,
                signature_with(&format!(
                    "/Reference [<< /Type /SigRef /TransformMethod /FieldMDP /Data 5 0 R \
                     /TransformParams << /Type /TransformParams /Action /Include \
                     /Fields [({field})] /V /1.2 >> >>]"
                )),
            ),
            (
                5,
                b"<< /FT /Sig /T (PadesFixture) /TU (a tooltip) /V 4 0 R /Subtype /Widget \
                  /Rect [20 20 180 60] /P 3 0 R >>"
                    .to_vec(),
            ),
        ])
    };
    let notes = report(&locking("PadesFixture"));
    assert!(
        notes.contains("FieldMDP transform locks (PadesFixture)"),
        "{notes}"
    );
    assert!(
        notes.contains("that signature is not called valid here"),
        "{notes}"
    );
    assert!(!notes.contains("is locally valid"), "{notes}");
    let notes = report(&locking("Other"));
    assert!(!notes.contains("FieldMDP transform locks ("), "{notes}");
}
