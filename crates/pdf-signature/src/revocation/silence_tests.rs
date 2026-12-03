//! A list's or a response's silence after the certificate it is asked about expired (review
//! 2468-S01, ADR 4364), on the hierarchy `tests/fixtures/silence_in_scope/generate.py` issued:
//! a leaf whose `notAfter` is 2027-01-01, asked about on 2026-12-31, against material issued on
//! either side of its expiry.
//!
//! Each expected value is the clauses': RFC 5280 section 3.3 lets an issuer drop an entry once one
//! regularly scheduled list issued past the certificate's validity has carried it, so a later
//! list's silence is no evidence of "not revoked"; ETSI EN 319 102-1 clause 5.6.2.2.4 NOTE 3 puts
//! such material out of scope "unless the issuing CA states that it provides revocation status
//! information for expired certificates", which X.509's `expiredCertsOnCRL` and RFC 6960 section
//! 4.4.4's archive cutoff are the statements of.

use super::{Evidence, Material, Revocation, Subject, Undetermined, issued_after_expiry, status};
use crate::x509::{self, Certificate, Instant};

/// 2026-12-31T00:00:00Z, the day before the leaf expires.
const ASKED: Instant = Instant::from_unix_seconds(1_798_675_200);

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!("../../tests/fixtures/silence_in_scope/", $name)).as_slice()
    };
}

const CA: &[u8] = fixture!("ca.der");
const LEAF: &[u8] = fixture!("leaf.der");

fn parse(bytes: &[u8]) -> Certificate<'_> {
    x509::parse(bytes).expect("a fixture certificate parses")
}

/// The leaf as its path asks about it, its validity carried in its scope.
fn subject<'a>(leaf: &'a Certificate<'a>, ca: &'a Certificate<'a>) -> Subject<'a> {
    Subject {
        issuer: leaf.issuer,
        serial_number: leaf.serial_number,
        issuer_name: ca.subject_encoding,
        issuer_key_bits: ca.public_key_bits,
        issuer_key: ca.public_key,
        issuer_key_usage: ca.extensions.key_usage,
        position: 0,
        scope: super::Scope::of(leaf),
    }
}

/// What the leaf's status is on [`ASKED`] under `crls` and `responses`.
fn asked(crls: &[&[u8]], responses: &[&[u8]]) -> Revocation {
    let (ca, leaf) = (parse(CA), parse(LEAF));
    status(
        &subject(&leaf, &ca),
        &Material::read(crls, responses),
        ASKED,
    )
}

const AFTER_EXPIRY: Revocation = Revocation::Unknown {
    why: Undetermined::IssuedAfterExpiry,
    position: 0,
};

/// A list issued after the certificate expired that does not list it is no evidence; the same
/// list issued before is, and so is one whose issuer states `expiredCertsOnCRL` at or before the
/// expiry. A statement that begins after the expiry keeps nothing for this certificate.
#[test]
fn a_list_issued_after_the_certificate_expired_speaks_only_if_it_keeps_expired_entries() {
    assert_eq!(
        asked(&[fixture!("after-expiry.crl")], &[]),
        AFTER_EXPIRY,
        "an issuer may have dropped the entry (RFC 5280 section 3.3)"
    );
    let good = Revocation::Good {
        from: Evidence::CertificateRevocationList,
        covered: 1,
    };
    assert_eq!(asked(&[fixture!("before-expiry.crl")], &[]), good);
    assert_eq!(
        asked(&[fixture!("after-expiry-kept.crl")], &[]),
        good,
        "expiredCertsOnCRL from before the expiry keeps its entry"
    );
    assert_eq!(
        asked(&[fixture!("after-expiry-kept-too-late.crl")], &[]),
        AFTER_EXPIRY,
        "expiredCertsOnCRL from after the expiry keeps nothing of it"
    );
}

/// The OCSP twin: a "good" produced after the certificate expired, with no archive cutoff, is
/// no evidence; one produced before is.
#[test]
fn an_ocsp_good_produced_after_the_certificate_expired_speaks_only_with_an_archive_cutoff() {
    assert_eq!(
        asked(&[], &[fixture!("good-after-expiry.ocsp")]),
        AFTER_EXPIRY
    );
    assert_eq!(
        asked(&[], &[fixture!("good-before-expiry.ocsp")]),
        Revocation::Good {
            from: Evidence::OcspResponse,
            covered: 1,
        }
    );
}

/// RFC 6960 section 4.4.4's archive cutoff, which no fixture's single response carries: at or
/// before the expiry the responder kept the notice, after it it did not; and a certificate whose
/// validity is not known is not judged by it.
#[test]
fn an_archive_cutoff_at_or_before_the_expiry_keeps_the_notice() {
    let (ca, leaf) = (parse(CA), parse(LEAF));
    let mut asked = subject(&leaf, &ca);
    let expiry = asked.scope.not_after.expect("the leaf states its validity");
    let after = Instant::from_unix_seconds(expiry.unix_seconds().saturating_add(86_400));
    let before = Instant::from_unix_seconds(expiry.unix_seconds().saturating_sub(86_400));
    assert!(issued_after_expiry(&asked, after, None));
    assert!(!issued_after_expiry(&asked, after, Some(expiry)));
    assert!(!issued_after_expiry(&asked, after, Some(before)));
    assert!(issued_after_expiry(&asked, after, Some(after)));
    assert!(!issued_after_expiry(&asked, before, None));
    asked.scope.not_after = None;
    assert!(!issued_after_expiry(&asked, after, None));
}

/// RFC 5280 section 5.3: "If a CRL contains a critical CRL entry extension that the application
/// cannot process, then the application MUST NOT use that CRL to determine the status of any
/// certificates" (review 2468-S02, ADR 4365). The list's one entry is another serial's, so its
/// silence about the leaf is what is judged; the same extension marked non-critical leaves the
/// list usable, and a list that names the leaf still names it.
#[test]
fn a_critical_entry_extension_this_reader_does_not_process_makes_the_list_silent() {
    assert_eq!(
        asked(&[fixture!("entry-critical.crl")], &[]),
        Revocation::Unknown {
            why: Undetermined::UnrecognisedCriticalExtension("1.3.6.1.4.1.55555.1".to_owned()),
            position: 0,
        }
    );
    assert_eq!(
        asked(&[fixture!("entry-non-critical.crl")], &[]),
        Revocation::Good {
            from: Evidence::CertificateRevocationList,
            covered: 1,
        }
    );
    assert!(
        matches!(
            asked(&[fixture!("leaf-listed-critical.crl")], &[]),
            Revocation::Revoked { .. }
        ),
        "a certificate the list does name is named"
    );
}
