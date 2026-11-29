//! ETSI TS 119 312's assessment beside every anchored signature, and the default that a suite it
//! no longer admits at the best signature time is not called valid (`doc/questions/A1172`, ADR
//! 4011), read through the public report over a genuinely signed fixture.
//!
//! The fixture is `pades_audit/pades-valid.pdf`: one approval signature made with SHA-256 under a
//! 2048-bit RSA key, whose certificate is valid from 16 November 2026 and is supplied as a local
//! anchor — no trusted list, so no EU level and no REQ-4.5-01 report. TS 119 312 Table 6 lists a
//! modulus of at least 1 900 and below 3 000 bits as `L[2026]`, phased out no later than 31
//! December 2026, so the same signature is admitted at a best signature time in December 2026 and
//! phased out at one in January 2027. No timestamp is in the file, so the best signature time is
//! the clock supplied (ETSI EN 319 102-1 clause 5.5.4).

use pdf_signature::verdict::SuiteConstraint;
use viewer_core::{Command, DocumentId, Event, Viewer};

const DOCUMENT: DocumentId = DocumentId(1);
const PADES_VALID: &[u8] = include_bytes!("fixtures/pades_audit/pades-valid.pdf");
const PADES_ANCHOR: &[u8] = include_bytes!("fixtures/pades_audit/pades-test-cert.der");
/// 2026-12-01T00:00:00Z: inside the certificate's validity, before Table 6's phase-out.
const DECEMBER_2026: i64 = 1_796_083_200;
/// 2027-01-15T08:00:00Z: past Table 6's phase-out of a 2048-bit modulus.
const JANUARY_2027: i64 = 1_800_000_000;

/// The report's document-level sentences, under the fixture's anchor, at `at`, under `suites`.
fn report(at: i64, suites: SuiteConstraint) -> String {
    let mut viewer = Viewer::new(800, 1000, 1.0);
    viewer
        .handle(Command::Open {
            id: DOCUMENT,
            bytes: PADES_VALID.to_vec().into(),
            password: None,
            fragment: None,
        })
        .for_each(drop);
    viewer
        .handle(Command::Trust(viewer_core::TrustPolicy {
            anchors: pdf_signature::trust::Supply::of(
                vec![("pades-test-cert.der".to_owned(), PADES_ANCHOR.to_vec())],
                "the PAdES test fixture".to_owned(),
                pdf_signature::x509::Instant::from_unix_seconds(at),
            ),
            acceptance: pdf_signature::verdict::Acceptance::UnknownRevocationAccepted,
            lists: pdf_signature::trusted_list::Lists::none(),
            suites,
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

/// The sentence Table 6 gives the fixture's modulus.
const LEGACY_MODULUS: &str = "Table 6, clause 8.4 lists its modulus's size at least 1 900 and \
                              below 3 000 bits as legacy, phased out no later than 31 December \
                              2026";

/// A locally anchored signature is assessed too: before the phase-out the word is said, and the
/// suite and its legacy modulus are said beside it.
#[test]
fn a_locally_valid_signature_has_its_suite_assessed() {
    let notes = report(DECEMBER_2026, SuiteConstraint::default());
    assert!(notes.contains("signature is locally valid"), "{notes}");
    assert!(
        notes.contains("It was made with SHA256 under") && notes.contains("(ETSI TS 119 312)"),
        "{notes}"
    );
    assert!(notes.contains(LEGACY_MODULUS), "{notes}");
}

/// Past the phase-out the default withholds the word, naming the table; the assessment is still
/// said, now with the phase-out passed by the best signature time.
#[test]
fn a_suite_phased_out_by_the_best_signature_time_is_not_called_valid() {
    let notes = report(JANUARY_2027, SuiteConstraint::default());
    assert!(!notes.contains("signature is locally valid"), "{notes}");
    assert!(
        notes.contains(
            "this is the first thing that stopped it: ETSI TS 119 312 V2.1.1 (2026-06) does not \
             admit this signature's cryptographic suite at its best signature time: Table 6, \
             clause 8.4 lists at least 1 900 and below 3 000 bits as legacy"
        ),
        "{notes}"
    );
    assert!(
        notes.contains(&format!(
            "{LEGACY_MODULUS}, which had passed by the best signature time"
        )),
        "{notes}"
    );
}

/// The host's relaxation gives the word back, says that it was given by instruction, and keeps
/// the assessment.
#[test]
fn a_host_that_accepts_phased_out_suites_has_the_word_said_with_the_assessment() {
    let notes = report(JANUARY_2027, SuiteConstraint::PhasedOutAccepted);
    assert!(notes.contains("signature is locally valid"), "{notes}");
    assert!(
        notes.contains("no longer admits its cryptographic suite"),
        "{notes}"
    );
    assert!(
        notes.contains(&format!(
            "{LEGACY_MODULUS}, which had passed by the best signature time"
        )),
        "{notes}"
    );
}
