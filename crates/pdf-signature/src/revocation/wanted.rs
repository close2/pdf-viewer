//! Where more of a certificate's status can be had, for a host that may fetch it (ADR 4197).
//!
//! RFC 5280 section 4.2.1.13's `cRLDistributionPoints` names where a CRL covering the certificate
//! is published, and section 4.2.2.1's `authorityInfoAccess` names its issuer's RFC 6960 responder.
//! This module reads both off a certificate on a validated path whose status the material did not
//! answer as good, and composes the responder's request, so a host can put each URL to the reader
//! and fetch it. **Nothing here opens a socket**: the fetch is the host's, at the reader's level,
//! and what comes back is read by [`super::Material::read`] and verified under the issuer's key
//! exactly as material the document stores is.
//!
//! # Which locations, and why only those
//!
//! - **Every distribution point is named**, an indirect one (`cRLIssuer`) and a partitioned one
//!   (`reasons`) as well as one that covers every reason from the certificate's issuer: [`super`]
//!   reads each of them under section 6.3.3 whole, so what such a point publishes is read when it
//!   comes back (ADR 4223). A partitioned point is one of several the certificate needs, and an
//!   indirect point's list is verified only under an issuer certificate validated to the same
//!   anchor, which the document or the host must also supply.
//! - **Only `http` and `https` URIs** are named, the two schemes the host's one client speaks.
//!   Section 4.2.1.13 allows LDAP and FTP beside them and says a point "SHOULD include at least one
//!   LDAP or HTTP URI"; one naming LDAP alone is a point this program cannot reach.
//! - **An OCSP request is composed for each `id-ad-ocsp` location** as RFC 6960 Appendix A.1's
//!   GET, which needs no method the host does not already send.
//! - **An indirect list's signer is named where nothing validated it** ([`crl_signers`]): section
//!   6.3.3 (f) verifies such a list only under a certificate of its issuer validated to the
//!   certificate's own anchor, and section 5.2.7 lets the list say where that certificate is
//!   published — its `authorityInfoAccess`' `id-ad-caIssuers`, which section 4.2.2.1 says "MUST
//!   point to either a single DER encoded certificate as specified in \[RFC2585] or a collection of
//!   certificates in a BER or DER encoded "certs-only" CMS message". What comes back is one more
//!   candidate for that validation and decides nothing by itself (ADR 4247).

use crate::x509::{
    AccessMethod, Certificate, GeneralName, access_descriptions, distribution_points,
};

use super::{Material, Subject};
use crate::cms::Digest;

/// RFC 6960 Appendix A.1: "small requests (that after encoding are less than 255 bytes) MAY be
/// submitted using GET". A request at or past it "SHOULD be submitted using POST", which this
/// module does not compose, so such a request names no location.
pub const GET_LIMIT: usize = 255;

/// `id-sha1`, `1.3.14.3.2.26` — the hash of the `CertID` this module composes.
const ID_SHA1: &[u8] = &[0x2B, 0x0E, 0x03, 0x02, 0x1A];

/// One certificate on a validated path whose status is not good, and where more of it can be had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    /// How far down the path the certificate is, the target being 0, as [`Subject::position`].
    pub position: usize,
    /// The certificate's serial number as the file encodes the integer, so a question can name it.
    pub serial_number: Vec<u8>,
    /// The `http` and `https` URIs of the distribution points that cover it, each once, in the
    /// order the certificate writes them.
    pub crls: Vec<String>,
    /// RFC 6960 Appendix A.1's GET URL for each `id-ad-ocsp` responder it names, each once.
    pub ocsp: Vec<String>,
    /// The `http` and `https` `id-ad-caIssuers` locations of the indirect lists the material holds
    /// for it whose signer nothing validated, each once ([`crl_signers`]).
    pub certificates: Vec<String>,
}

impl Wanted {
    /// Whether the certificate names nowhere this program can fetch from.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.crls.is_empty() && self.ocsp.is_empty() && self.certificates.is_empty()
    }

    /// Every URL, the CRLs first and the certificates last.
    pub fn urls(&self) -> impl Iterator<Item = &str> {
        self.crls
            .iter()
            .chain(&self.ocsp)
            .chain(&self.certificates)
            .map(String::as_str)
    }
}

/// Where `certificate`'s status can be had, `subject` being its status question on the path.
///
/// A malformed extension names nothing rather than refusing anything: it decides no status, and
/// a location missed is a fetch not offered.
#[must_use]
pub fn of(subject: &Subject<'_>, certificate: &Certificate<'_>) -> Wanted {
    let mut crls = Vec::new();
    if let Some(points) = certificate
        .extensions
        .crl_distribution_points
        .and_then(|encoded| distribution_points(encoded).ok())
    {
        for point in &points {
            for uri in point.uris.iter().filter(|uri| is_http(uri)) {
                push_once(&mut crls, (*uri).to_owned());
            }
        }
    }
    let mut ocsp = Vec::new();
    if let Some(access) = certificate
        .extensions
        .authority_info_access
        .and_then(|encoded| access_descriptions(encoded).ok())
    {
        let request = request(subject);
        for responder in access
            .iter()
            .filter(|entry| entry.method == AccessMethod::Ocsp)
            .filter_map(|entry| entry.uri)
            .filter(|uri| is_http(uri))
        {
            if let Some(url) = get_url(responder, &request) {
                push_once(&mut ocsp, url);
            }
        }
    }
    Wanted {
        position: subject.position,
        serial_number: subject.serial_number.to_vec(),
        crls,
        ocsp,
        certificates: Vec::new(),
    }
}

/// Where the signer of each indirect list in `material` that could answer for `subject` publishes
/// its certificate, where nothing validated that signer.
///
/// A list counts where section 6.3.3 (b)(1) would take it for one of the certificate's
/// distribution points — "If the DP includes cRLIssuer, then verify that the issuer field in the
/// complete CRL matches cRLIssuer in the DP and that the complete CRL contains an issuing
/// distribution point extension with the indirectCRL boolean asserted" — and its issuer is none of
/// [`super::Scope::crl_signers`]. Its `authorityInfoAccess` (section 5.2.7) names the locations;
/// an extension that will not read names none.
#[must_use]
pub fn crl_signers(subject: &Subject<'_>, material: &Material<'_>) -> Vec<String> {
    let points = subject
        .scope
        .distribution_points
        .and_then(|encoded| distribution_points(encoded).ok())
        .unwrap_or_default();
    let mut found = Vec::new();
    for list in &material.lists {
        let indirect = list
            .scope()
            .ok()
            .flatten()
            .is_some_and(|scope| scope.indirect);
        let named = points.iter().any(|point| {
            point
                .crl_issuer
                .as_ref()
                .is_some_and(|names| names.contains(&GeneralName::Directory(list.issuer)))
        });
        let validated = subject
            .scope
            .crl_signers
            .iter()
            .any(|signer| signer.name == list.issuer);
        if !indirect || !named || validated {
            continue;
        }
        let Some(access) = list
            .authority_info_access
            .and_then(|encoded| access_descriptions(encoded).ok())
        else {
            continue;
        };
        for uri in access
            .iter()
            .filter(|entry| entry.method == AccessMethod::CaIssuers)
            .filter_map(|entry| entry.uri)
            .filter(|uri| is_http(uri))
        {
            push_once(&mut found, uri.to_owned());
        }
    }
    found
}

/// The certificates an `id-ad-caIssuers` location answered with, each as its DER encoding, or none
/// where the answer is neither form section 4.2.2.1 gives it: "either a single DER encoded
/// certificate as specified in \[RFC2585] or a collection of certificates in a BER or DER encoded
/// "certs-only" CMS message".
///
/// Nothing here is trusted: each is one more candidate for the validation section 6.3.3 (f) asks
/// of an indirect list's issuer, under the same anchor as the certificate whose status is asked,
/// exactly as a certificate the document stores is (ADR 4247).
#[must_use]
pub fn published_certificates(octets: &[u8]) -> Vec<&[u8]> {
    if crate::x509::parse(octets).is_ok() {
        return vec![octets];
    }
    let Ok(certificates) = crate::cms::certificates_only(octets) else {
        return Vec::new();
    };
    certificates
        .iter()
        .map(crate::der::Value::encoding)
        .collect()
}

/// RFC 6960 section 4.1.1's `OCSPRequest` for one certificate, unsigned and without extensions.
///
/// ```text
/// OCSPRequest ::= SEQUENCE { tbsRequest TBSRequest, optionalSignature [0] EXPLICIT Signature OPTIONAL }
/// TBSRequest  ::= SEQUENCE { version [0] EXPLICIT Version DEFAULT v1, requestorName [1] ... OPTIONAL,
///                            requestList SEQUENCE OF Request, requestExtensions [2] ... OPTIONAL }
/// Request     ::= SEQUENCE { reqCert CertID, singleRequestExtensions [0] ... OPTIONAL }
/// CertID      ::= SEQUENCE { hashAlgorithm AlgorithmIdentifier, issuerNameHash OCTET STRING,
///                            issuerKeyHash OCTET STRING, serialNumber CertificateSerialNumber }
/// ```
///
/// `version` is its default and so absent under DER. The hashes are section 4.1.1's: "the hash of
/// the issuer's distinguished name (DN) … calculated over the DER encoding of the issuer's name
/// field in the certificate being checked", and of "the value (excluding tag and length) of the
/// subject public key field in the issuer's certificate" — [`Subject::issuer_name`] and
/// [`Subject::issuer_key_bits`].
///
/// **SHA-1, and that is a choice**: RFC 6960 lets the requester pick `hashAlgorithm` and names
/// none, and RFC 5019 section 2.1.1's profile for the GET this request travels as says clients
/// "MUST use SHA1 as the hashing algorithm for the CertID.issuerNameHash and
/// CertID.issuerKeyHash values"; a responder answers about the certificate, and its answer is
/// matched back by [`super`] under whichever hash the answer states. The identifier is written
/// with absent parameters, RFC 3370 section 2.1's "SHOULD generate".
///
/// **No nonce** (section 4.4.1 makes it optional): an answer's freshness is judged by its own
/// `thisUpdate` and `nextUpdate`, as a stored one's is.
#[must_use]
pub fn request(subject: &Subject<'_>) -> Vec<u8> {
    let algorithm = tlv(0x30, &tlv(0x06, ID_SHA1));
    let name_hash = tlv(0x04, &Digest::Sha1.compute(&[subject.issuer_name]));
    let key_hash = tlv(0x04, &Digest::Sha1.compute(&[subject.issuer_key_bits]));
    let serial = tlv(0x02, subject.serial_number);
    let cert_id = tlv(0x30, &[algorithm, name_hash, key_hash, serial].concat());
    let request = tlv(0x30, &cert_id);
    let request_list = tlv(0x30, &request);
    let tbs_request = tlv(0x30, &request_list);
    tlv(0x30, &tbs_request)
}

/// RFC 6960 Appendix A.1's GET: "GET {url}/{url-encoding of base-64 encoding of the DER encoding
/// of the `OCSPRequest`}". `None` where the request is at or past [`GET_LIMIT`].
///
/// A `{url}` that already ends in `/` is not given a second one: the appendix's `/` separates the
/// responder's path from the request, and a responder written as `http://host/` has a path whose
/// separator is already there.
#[must_use]
pub fn get_url(responder: &str, request: &[u8]) -> Option<String> {
    if request.len() >= GET_LIMIT {
        return None;
    }
    let mut url = responder.to_owned();
    if !url.ends_with('/') {
        url.push('/');
    }
    for character in base64(request).chars() {
        // RFC 4648 section 4's alphabet is letters, digits and these three; RFC 3986 section 2.2
        // reserves all three in a path segment, so each is written as its percent-encoding.
        match character {
            '+' => url.push_str("%2B"),
            '/' => url.push_str("%2F"),
            '=' => url.push_str("%3D"),
            other => url.push(other),
        }
    }
    Some(url)
}

/// RFC 4648 section 4's base 64, padded: each group of three octets is four sextets, and a group
/// short of three is padded with `=` for each sextet no input bit reaches.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let first = chunk.first().copied().unwrap_or(0);
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);
        let sextets = [
            first >> 2,
            ((first & 0x03) << 4) | (second >> 4),
            ((second & 0x0F) << 2) | (third >> 6),
            third & 0x3F,
        ];
        // One input octet reaches two sextets, two reach three, three reach all four.
        for (index, sextet) in sextets.into_iter().enumerate() {
            if index <= chunk.len() {
                out.push(char::from(ALPHABET[usize::from(sextet)]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Whether a URI's scheme is one the host's client speaks, compared without case (RFC 3986
/// section 3.1: "schemes are case-insensitive").
fn is_http(uri: &str) -> bool {
    uri.split_once(':').is_some_and(|(scheme, _)| {
        scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
    })
}

/// Appends `value` unless it is already there.
fn push_once(list: &mut Vec<String>, value: String) {
    if !list.contains(&value) {
        list.push(value);
    }
}

/// One DER value: `identifier`, X.690 clause 10.1's definite length in the fewest octets, and
/// `contents`.
pub(super) fn tlv(identifier: u8, contents: &[u8]) -> Vec<u8> {
    let mut out = vec![identifier];
    let length = contents.len();
    if let Ok(short) = u8::try_from(length).map(|short| short & 0x7F)
        && usize::from(short) == length
    {
        out.push(short);
    } else {
        let octets = length.to_be_bytes();
        let skip = octets.iter().take_while(|&&octet| octet == 0).count();
        let significant = &octets[skip..];
        // At most eight octets follow, so the count fits in the initial octet's seven bits.
        out.push(0x80 | u8::try_from(significant.len()).unwrap_or(0));
        out.extend_from_slice(significant);
    }
    out.extend_from_slice(contents);
    out
}

#[cfg(test)]
mod tests;
