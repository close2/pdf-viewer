//! An indirect CRL's signer fetched from where the list says it is published, read as one more
//! candidate for RFC 5280 section 6.3.3 (f)'s validation, and saved into §12.8.4.3's store
//! (ADR 4247).
//!
//! The fixture (`fixtures/fetched_crl_signer/`, made by its `generate.sh`) is a `PAdES` document
//! with no DSS whose signer's one distribution point is an indirect list; its README says what
//! each file states.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that does not read must fail loudly"
)]

use pdf_signature::revocation::wanted::Wanted;
use viewer_core::{Answer, Command, DocumentId, Event, Query, Viewer};

const DOCUMENT: DocumentId = DocumentId(1);
const SIGNED: &[u8] = include_bytes!("fixtures/fetched_crl_signer/signed.pdf");
const ROOT: &[u8] = include_bytes!("fixtures/fetched_crl_signer/root.der");
const SIGNER: &[u8] = include_bytes!("fixtures/fetched_crl_signer/signer.der");
const SIGNER_P7C: &[u8] = include_bytes!("fixtures/fetched_crl_signer/signer.p7c");
const ROOT_CRL: &[u8] = include_bytes!("fixtures/fetched_crl_signer/root.crl");
const INDIRECT_CRL: &[u8] = include_bytes!("fixtures/fetched_crl_signer/indirect.crl");
const ROOT_LIST: &str = "http://crl.example.test/root.crl";
const INDIRECT_LIST: &str = "http://crl.example.test/indirect.crl";
const SIGNER_LOCATION: &str = "http://ca.example.test/signer.p7c";
/// 2026-10-01T00:00:00Z, inside every certificate's and every list's window.
const AT: i64 = 1_790_812_800;

/// A viewer with `bytes` open and the fixture's root named as the anchor at [`AT`].
fn viewer_of(bytes: &[u8]) -> Viewer {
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
                vec![("fetched-crl-signer-root.der".to_owned(), ROOT.to_vec())],
                "offline fetched CRL signer fixture".to_owned(),
                pdf_signature::x509::Instant::from_unix_seconds(AT),
            ),
            acceptance: pdf_signature::verdict::Acceptance::RevocationMustBeGood,
            lists: pdf_signature::trusted_list::Lists::none(),
            suites: pdf_signature::verdict::SuiteConstraint::default(),
        }))
        .for_each(drop);
    viewer
}

fn locations(viewer: &Viewer) -> Vec<Wanted> {
    match viewer.query(Query::RevocationLocations) {
        Answer::RevocationLocations(wanted) => Some(wanted.to_vec()),
        _ => None,
    }
    .expect("a focused document answers with its locations")
}

fn hand_in(viewer: &mut Viewer, url: &str, material: &[u8]) {
    viewer
        .handle(Command::RevocationMaterial {
            document: DOCUMENT,
            url: url.to_owned(),
            material: material.to_vec(),
        })
        .for_each(drop);
}

/// Both lists fetched, the signer's status is still not good: the indirect list's signer is
/// validated by nothing the document carries, and the list names where its certificate is. That
/// certificate fetched as a certs-only message, the list verifies under it and nothing is wanted;
/// saved, the store holds the certificate beside both lists and the file reopened needs nothing
/// fetched.
#[test]
fn an_indirect_lists_signer_is_fetched_from_where_the_list_says_and_saved() {
    let mut viewer = viewer_of(SIGNED);
    let wanted = locations(&viewer);
    let urls: Vec<&str> = wanted.iter().flat_map(Wanted::urls).collect();
    assert!(
        urls.contains(&INDIRECT_LIST) && urls.contains(&ROOT_LIST),
        "{wanted:?}"
    );
    assert!(
        wanted
            .iter()
            .all(|certificate| certificate.certificates.is_empty())
    );

    hand_in(&mut viewer, ROOT_LIST, ROOT_CRL);
    hand_in(&mut viewer, INDIRECT_LIST, INDIRECT_CRL);
    let wanted = locations(&viewer);
    let [target] = wanted.as_slice() else {
        panic!("the signer alone is still not good: {wanted:?}");
    };
    assert_eq!(target.position, 0);
    assert_eq!(target.certificates, [SIGNER_LOCATION]);

    hand_in(&mut viewer, SIGNER_LOCATION, SIGNER_P7C);
    assert!(
        locations(&viewer).is_empty(),
        "section 6.3.3 (f): the fetched signer validates to the same root, so the list answers"
    );

    let mut saved = None;
    for event in viewer.handle(Command::SaveRevocation) {
        if let Event::Saved { bytes, .. } = event {
            saved = Some(bytes);
        }
    }
    let saved = saved.expect("the store's update is written");
    assert!(
        saved.starts_with(SIGNED),
        "§7.5.6: the producer's bytes are left intact"
    );
    let store = pdf_signature::signature::security_store(
        &pdf_syntax::Document::open(saved.clone()).expect("the saved file reads"),
    );
    assert_eq!(store.certificates.len(), 1);
    assert_eq!(
        &*store.certificates[0], SIGNER,
        "Table 261's /Certs holds DER certificates"
    );
    assert_eq!(store.revocation_lists.len(), 2);
    assert!(
        locations(&viewer_of(&saved)).is_empty(),
        "the store answers the status with nothing fetched"
    );
}
