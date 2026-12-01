use super::{GET_LIMIT, base64, get_url, request};
use crate::der::{OCTET_STRING, Reader, Value};
use crate::revocation::Material;
use crate::trust::{PathInputs, Purpose, Trust, TrustAnchors, validate_constrained};
use crate::x509::{self, Instant};

const ROOT: &[u8] = include_bytes!("../../../tests/fixtures/fetched_revocation/root.der");
const LEAF: &[u8] = include_bytes!("../../../tests/fixtures/fetched_revocation/leaf.der");
const CRL: &[u8] = include_bytes!("../../../tests/fixtures/fetched_revocation/crl.der");
const OPENSSL_REQUEST: &[u8] =
    include_bytes!("../../../tests/fixtures/fetched_revocation/ocsp-request.der");
const HOST_TIME: &str =
    include_str!("../../../tests/fixtures/fetched_revocation/host-time-unix.txt");

fn at() -> Instant {
    Instant::from_unix_seconds(HOST_TIME.trim().parse().expect("a Unix instant"))
}

/// The one `CertID` inside an `OCSPRequest`, as its four members' values.
fn cert_id(request: &[u8]) -> Vec<Value<'_>> {
    let mut value = Reader::new(request)
        .and_then(|mut reader| reader.next_value())
        .expect("DER")
        .expect("an OCSPRequest");
    // OCSPRequest > TBSRequest > requestList > Request > CertID.
    for _ in 0..4 {
        value = value
            .children()
            .and_then(|mut children| children.next_value())
            .expect("DER")
            .expect("the first member");
    }
    let mut members = value.children().expect("DER");
    std::iter::from_fn(|| members.next_value().expect("DER")).collect()
}

/// A signer whose status nothing answered names its issuer's CRL and responder, and the responder's
/// URL carries RFC 6960 Appendix A.1's request.
#[test]
fn a_signer_nothing_answered_names_its_distribution_point_and_its_responder() {
    let root = x509::parse(ROOT).expect("the root");
    let leaf = x509::parse(LEAF).expect("the signer");
    let anchors = TrustAnchors::of(&[root]);
    let material = Material::default();
    let validation = validate_constrained(
        &leaf,
        &[],
        &anchors,
        &material,
        at(),
        Purpose::Unstated,
        &PathInputs::default(),
    );
    assert!(
        matches!(validation.trust, Trust::Anchored { length: 1, .. }),
        "{:?}",
        validation.trust
    );
    let [wanted] = validation.wanted.as_slice() else {
        panic!("one certificate on the path: {:?}", validation.wanted);
    };
    assert_eq!(wanted.position, 0);
    assert_eq!(wanted.serial_number, leaf.serial_number);
    assert_eq!(wanted.crls, ["http://crl.example.test/root.crl"]);
    let [ocsp] = wanted.ocsp.as_slice() else {
        panic!("one responder: {:?}", wanted.ocsp);
    };
    let encoded = ocsp
        .strip_prefix("http://ocsp.example.test/responder/")
        .expect("Appendix A.1's {url}/");
    assert!(
        !encoded.contains(['+', '/', '=']),
        "base 64's three reserved characters are percent-encoded: {encoded}"
    );
    let subject = crate::revocation::Subject {
        issuer: leaf.issuer,
        serial_number: leaf.serial_number,
        issuer_name: root.subject_encoding,
        issuer_key_bits: root.public_key_bits,
        issuer_key: root.public_key,
        issuer_key_usage: root.extensions.key_usage,
        position: 0,
        scope: crate::revocation::Scope::of(&leaf),
    };
    let composed = request(&subject);
    assert!(composed.len() < GET_LIMIT, "small enough for a GET");
    assert_eq!(
        get_url("http://ocsp.example.test/responder", &composed).as_deref(),
        Some(ocsp.as_str())
    );
    // RFC 6960 section 4.1.1's three CertID values, against the request OpenSSL composes for the
    // same certificate and issuer: the two SHA-1 hashes and the serial number. The algorithm
    // identifiers differ by RFC 3370 section 2.1's NULL, which OpenSSL writes and this omits.
    let ours = cert_id(&composed);
    let theirs = cert_id(OPENSSL_REQUEST);
    assert_eq!(ours.len(), 4);
    for member in 1..4 {
        assert_eq!(ours[member].identifier, theirs[member].identifier);
        assert_eq!(
            ours[member].contents, theirs[member].contents,
            "member {member}"
        );
    }
    assert_eq!(ours[1].identifier, OCTET_STRING);
}

/// A signer the material answers as good is wanted nowhere.
#[test]
fn a_signer_a_current_crl_answers_is_wanted_nowhere() {
    let root = x509::parse(ROOT).expect("the root");
    let leaf = x509::parse(LEAF).expect("the signer");
    let anchors = TrustAnchors::of(&[root]);
    let material = Material::read(&[CRL], &[]);
    let validation = validate_constrained(
        &leaf,
        &[],
        &anchors,
        &material,
        at(),
        Purpose::Unstated,
        &PathInputs::default(),
    );
    assert!(
        matches!(
            validation.trust,
            Trust::Anchored {
                revocation: crate::revocation::Revocation::Good { .. },
                ..
            }
        ),
        "{:?}",
        validation.trust
    );
    assert!(validation.wanted.is_empty(), "{:?}", validation.wanted);
}

/// RFC 4648 section 10's test vectors.
#[test]
fn base_64_is_rfc_4648s() {
    for (input, output) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ] {
        assert_eq!(base64(input.as_bytes()), output);
    }
}

/// A request at Appendix A.1's 255 bytes is not sent as a GET.
#[test]
fn a_request_past_the_get_bound_names_no_url() {
    assert_eq!(get_url("http://r/", &[0; GET_LIMIT]), None);
    assert_eq!(
        get_url("http://r/", &[0xFB]).as_deref(),
        Some("http://r/%2Bw%3D%3D")
    );
}
