//! RFC 5280 section 6.3.3's two name comparisons that section 4.2.1.7's `issuerAltName` reaches,
//! on the hierarchy `tests/fixtures/alternative_names/generate.py` issued: each expected value is
//! the clause's answer for what the fixture's README says each certificate and list states.

use super::wanted::Wanted;
use super::{Evidence, Material, Revocation, RevocationReason};
use crate::trust::{PathInputs, Purpose, Trust, TrustAnchors, validate_constrained};
use crate::x509::{self, Certificate, Instant};

/// 2026-10-01T00:00:00Z, inside every certificate's validity and every list's window.
const AT: Instant = Instant::from_unix_seconds(1_790_812_800);

/// The fixture's one revocation date, 2026-09-01T00:00:00Z.
const REVOKED_AT: Instant = Instant::from_unix_seconds(1_788_220_800);

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!("../../tests/fixtures/alternative_names/", $name)).as_slice()
    };
}

const ROOT: &[u8] = fixture!("root.der");
const CA: &[u8] = fixture!("ca.der");
const SIGNER: &[u8] = fixture!("signer.der");
const LEAF_ALIAS_LISTED: &[u8] = fixture!("leaf-alias-listed.der");
const LEAF_ALIAS_KEPT: &[u8] = fixture!("leaf-alias-kept.der");
const LEAF_PLAIN: &[u8] = fixture!("leaf-plain.der");
const LEAF_INDIRECT: &[u8] = fixture!("leaf-indirect.der");
const LEAF_INDIRECT_PLAIN: &[u8] = fixture!("leaf-indirect-plain.der");
const ROOT_CRL: &[u8] = fixture!("root.crl");
const ALIAS_CRL: &[u8] = fixture!("alias.crl");
const INDIRECT_CRL: &[u8] = fixture!("indirect.crl");

/// Where `indirect.crl`'s `authorityInfoAccess` says its signer's certificate is published.
const SIGNER_LOCATION: &str = "http://ca.example.test/signer.der";

fn parse(bytes: &[u8]) -> Certificate<'_> {
    x509::parse(bytes).expect("a fixture certificate parses")
}

/// The revocation answer for `leaf`'s path to the root, the document carrying `others` and
/// `lists`, as [`crate::trust`] composes it over every certificate on the path, and the locations
/// it names where more can be had.
fn answer(leaf: &[u8], others: &[&[u8]], lists: &[&[u8]]) -> (Revocation, Vec<Wanted>) {
    let leaf = parse(leaf);
    let anchors = [parse(ROOT)];
    let anchors = TrustAnchors::of(&anchors);
    let others: Vec<Certificate<'_>> = others.iter().map(|bytes| parse(bytes)).collect();
    let material = Material::read(lists, &[]);
    let validation = validate_constrained(
        &leaf,
        &others,
        &anchors,
        &material,
        AT,
        Purpose::Unstated,
        &PathInputs::default(),
    );
    match validation.trust {
        Trust::Anchored {
            length: 2,
            revocation,
            ..
        } => (revocation, validation.wanted),
        other => panic!("the leaf's path is leaf, CA, root: {other:?}"),
    }
}

fn path_status(leaf: &[u8], others: &[&[u8]], lists: &[&[u8]]) -> Revocation {
    answer(leaf, others, lists).0
}

const KEY_COMPROMISE: Revocation = Revocation::Revoked {
    at: REVOKED_AT,
    invalid_from: None,
    reason: Some(RevocationReason::KeyCompromise),
    from: Evidence::CertificateRevocationList,
    position: 0,
};

const GOOD: Revocation = Revocation::Good {
    from: Evidence::CertificateRevocationList,
    covered: 2,
};

/// **The assumed distribution point is named by every name of the issuer** — section 6.3.3's last
/// paragraph: "the sequence of names in fullName is generated from the certificate issuer field as
/// well as the certificate issuerAltName extension". The CA's list names its issuing distribution
/// point by the CA's alternative name alone, so step (b)(2)(i) takes it for a certificate whose
/// `issuerAltName` states that name, listed or not, and for no certificate that states none.
#[test]
fn the_assumed_point_is_named_by_the_issuers_alternative_names_too() {
    let lists = [ROOT_CRL, ALIAS_CRL];
    assert_eq!(
        path_status(LEAF_ALIAS_LISTED, &[CA], &lists),
        KEY_COMPROMISE
    );
    assert_eq!(path_status(LEAF_ALIAS_KEPT, &[CA], &lists), GOOD);
    assert!(matches!(
        path_status(LEAF_PLAIN, &[CA], &lists),
        Revocation::Unknown { position: 0, .. }
    ));
}

/// **An indirect list's entry is the certificate issuer's where it names that issuer by an
/// alternative name** — section 5.3.3: a `certificateIssuer` "includes one or more names from the
/// issuer field and/or issuer alternative name extension of the certificate that corresponds to
/// the CRL entry". Both entries name the CA by its alias alone: the certificate that states the
/// alias is revoked, and the one that does not is not that entry's.
#[test]
fn an_indirect_entry_names_its_certificate_issuer_by_an_alternative_name() {
    let others = [CA, SIGNER];
    let lists = [ROOT_CRL, INDIRECT_CRL];
    assert_eq!(path_status(LEAF_INDIRECT, &others, &lists), KEY_COMPROMISE);
    assert_eq!(path_status(LEAF_INDIRECT_PLAIN, &others, &lists), GOOD);
}

/// **An indirect list whose signer nothing validated names where its signer's certificate is
/// published** — section 6.3.3 (f) verifies the list only under a certificate of its issuer
/// validated to the same anchor, and section 5.2.7's `authorityInfoAccess` on the list says where
/// "certificates for the CRL issuer" are. Supplied (as a host's fetch would supply it), the
/// signer's certificate validates under the root and the list answers; nothing is named then.
#[test]
fn an_unvalidated_indirect_lists_signer_is_named_by_the_lists_ca_issuers() {
    let lists = [ROOT_CRL, INDIRECT_CRL];
    let (status, wanted) = answer(LEAF_INDIRECT, &[CA], &lists);
    assert_eq!(
        status,
        Revocation::Unknown {
            why: super::Undetermined::CrlIssuerNotValidated,
            position: 0,
        }
    );
    let target = wanted
        .iter()
        .find(|certificate| certificate.position == 0)
        .expect("the target's status is wanted");
    assert_eq!(target.certificates, [SIGNER_LOCATION]);
    assert!(target.urls().any(|url| url == SIGNER_LOCATION));

    let (status, wanted) = answer(LEAF_INDIRECT, &[CA, SIGNER], &lists);
    assert_eq!(status, KEY_COMPROMISE);
    assert!(
        wanted
            .iter()
            .all(|certificate| certificate.certificates.is_empty())
    );
}

/// **A `caIssuers` location answers in either of section 4.2.2.1's two forms** — "either a single
/// DER encoded certificate as specified in \[RFC2585] or a collection of certificates in a BER or
/// DER encoded "certs-only" CMS message" — and in neither, with nothing.
#[test]
fn a_ca_issuers_answer_is_a_certificate_or_a_certs_only_message() {
    use super::wanted::published_certificates;
    assert_eq!(published_certificates(SIGNER), [SIGNER]);
    assert_eq!(published_certificates(fixture!("signer.p7c")), [SIGNER]);
    assert_eq!(published_certificates(INDIRECT_CRL), Vec::<&[u8]>::new());
}
