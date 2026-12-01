//! Where a certificate says its status and its issuer can be had: RFC 5280 section 4.2.1.13's
//! `cRLDistributionPoints` and section 4.2.2.1's `authorityInfoAccess`.
//!
//! **Read only when asked**, from the encodings [`super::Extensions`] carries undecoded, so that a
//! certificate read for any other reason pays two slices for them and nothing more. Neither decides
//! anything about a path — section 4.2.2.1: "Conforming CAs MUST mark this extension as
//! non-critical", and section 4.2.1.13's extension "SHOULD be non-critical" — so a critical one
//! still lands in [`super::Extensions::unrecognised_critical`], as `extKeyUsage` does where nobody
//! stated a purpose.
//!
//! **A list of places, never a verdict**: what a server at one of them answers is verified under
//! its issuer's key like any material the document holds (`pdf_signature::revocation`), so a
//! location read wrongly costs a fetch that verifies nothing, never a status. Each list stops at
//! [`MAX_LOCATIONS`] for the same reason: the remainder are more places to ask, not a part of an
//! answer, and a certificate naming hundreds of them asks this program for nothing it owes.

use crate::der::{OBJECT_IDENTIFIER, Reader, SEQUENCE, Value};

use super::X509Error;

/// How many distribution points, and how many access descriptions, one certificate is read for.
pub const MAX_LOCATIONS: usize = 16;

/// `GeneralName`'s `uniformResourceIdentifier [6] IA5String`, implicitly tagged — RFC 5280
/// section 4.2.1.6.
const URI: u8 = 6;

/// One `DistributionPoint` of section 4.2.1.13, as far as a fetch needs it.
///
/// ```text
/// DistributionPoint ::= SEQUENCE {
///      distributionPoint       [0]     DistributionPointName OPTIONAL,
///      reasons                 [1]     ReasonFlags OPTIONAL,
///      cRLIssuer               [2]     GeneralNames OPTIONAL }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DistributionPoint<'a> {
    /// The `uniformResourceIdentifier`s of its `fullName`, in the order written: "each name
    /// describes a different mechanism to obtain the same CRL". Another `GeneralName` form, and a
    /// `nameRelativeToCRLIssuer`, names no URI and is not carried.
    pub uris: Vec<&'a str>,
    /// Whether `reasons` is written — a CRL that covers only some reasons. Section 4.2.1.13: "If
    /// the `DistributionPoint` omits the reasons field, the CRL MUST include revocation information
    /// for all reasons."
    pub reasons: bool,
    /// Whether `cRLIssuer` is written — a CRL signed by somebody other than the certificate's
    /// issuer: "If the certificate issuer is not the CRL issuer, then the `cRLIssuer` field MUST be
    /// present and contain the Name of the CRL issuer."
    pub crl_issuer: bool,
}

/// Which service an `AccessDescription` of section 4.2.2.1 locates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessMethod {
    /// `id-ad-ocsp`: the issuer's RFC 6960 responder.
    Ocsp,
    /// `id-ad-caIssuers`: "certificates that were issued to the CA that issued the certificate
    /// containing this extension".
    CaIssuers,
    /// An access method this profile does not define.
    Other,
}

/// One `AccessDescription` of section 4.2.2.1.
///
/// ```text
/// AccessDescription  ::=  SEQUENCE {
///         accessMethod          OBJECT IDENTIFIER,
///         accessLocation        GeneralName  }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccessDescription<'a> {
    /// What the location offers.
    pub method: AccessMethod,
    /// The location where it is a `uniformResourceIdentifier`; `None` for any other
    /// `GeneralName` form, of which section 4.2.2.1 says "\[t]he semantics of other id-ad-caIssuers
    /// accessLocation name forms are not defined" and which no fetch can use.
    pub uri: Option<&'a str>,
}

/// Section 4.2.1.13's `CRLDistributionPoints`, from the encoding [`super::Extensions::crl_distribution_points`]
/// carries, at most [`MAX_LOCATIONS`] of them.
///
/// # Errors
///
/// [`X509Error::MalformedLocations`] where the value is not a `SEQUENCE OF DistributionPoint`, and
/// [`X509Error::Encoding`] where it is not DER at all.
pub fn distribution_points(encoded: &[u8]) -> Result<Vec<DistributionPoint<'_>>, X509Error> {
    let list = outer_sequence(encoded)?;
    let mut entries = list.children()?;
    let mut points = Vec::new();
    while let Some(entry) = entries.next_value()? {
        if points.len() == MAX_LOCATIONS {
            break;
        }
        if entry.identifier != SEQUENCE {
            return Err(X509Error::MalformedLocations);
        }
        let mut point = DistributionPoint::default();
        let mut fields = entry.children()?;
        while let Some(field) = fields.next_value()? {
            if field.is_context(0) {
                // `DistributionPointName` is a CHOICE, so its `[0]` is explicit: inside it sits
                // `fullName [0] GeneralNames` or `nameRelativeToCRLIssuer [1]`.
                let mut names = field.children()?;
                if let Some(name) = names.next_value()?.filter(|name| name.is_context(0)) {
                    point.uris = uris(&name)?;
                }
            } else if field.is_context(1) {
                point.reasons = true;
            } else if field.is_context(2) {
                point.crl_issuer = true;
            } else {
                return Err(X509Error::MalformedLocations);
            }
        }
        points.push(point);
    }
    Ok(points)
}

/// Section 4.2.2.1's `AuthorityInfoAccessSyntax`, from the encoding
/// [`super::Extensions::authority_info_access`] carries, at most [`MAX_LOCATIONS`] of them.
///
/// # Errors
///
/// [`X509Error::MalformedLocations`] where the value is not a `SEQUENCE OF AccessDescription`, and
/// [`X509Error::Encoding`] where it is not DER at all.
pub fn access_descriptions(encoded: &[u8]) -> Result<Vec<AccessDescription<'_>>, X509Error> {
    let list = outer_sequence(encoded)?;
    let mut entries = list.children()?;
    let mut descriptions = Vec::new();
    while let Some(entry) = entries.next_value()? {
        if descriptions.len() == MAX_LOCATIONS {
            break;
        }
        if entry.identifier != SEQUENCE {
            return Err(X509Error::MalformedLocations);
        }
        let mut parts = entry.children()?;
        let method = parts
            .next_value()?
            .filter(|value| value.identifier == OBJECT_IDENTIFIER)
            .ok_or(X509Error::MalformedLocations)?;
        let location = parts.next_value()?.ok_or(X509Error::MalformedLocations)?;
        let method = if method.contents == const_oid::db::rfc5280::ID_AD_OCSP.as_bytes() {
            AccessMethod::Ocsp
        } else if method.contents == const_oid::db::rfc5280::ID_AD_CA_ISSUERS.as_bytes() {
            AccessMethod::CaIssuers
        } else {
            AccessMethod::Other
        };
        descriptions.push(AccessDescription {
            method,
            uri: uri(&location),
        });
    }
    Ok(descriptions)
}

/// The one `SEQUENCE` an extension's value is, with nothing after it.
fn outer_sequence(encoded: &[u8]) -> Result<Value<'_>, X509Error> {
    let mut reader = Reader::new(encoded)?;
    let list = reader
        .next_value()?
        .filter(|value| value.identifier == SEQUENCE)
        .ok_or(X509Error::MalformedLocations)?;
    if reader.next_value()?.is_some() {
        return Err(X509Error::MalformedLocations);
    }
    Ok(list)
}

/// The URIs among a `GeneralNames`, at most [`MAX_LOCATIONS`].
fn uris<'a>(names: &Value<'a>) -> Result<Vec<&'a str>, X509Error> {
    let mut reader = names.children()?;
    let mut found = Vec::new();
    while let Some(name) = reader.next_value()? {
        if found.len() == MAX_LOCATIONS {
            break;
        }
        found.extend(uri(&name));
    }
    Ok(found)
}

/// A `GeneralName`'s `uniformResourceIdentifier`, where it is one and is the `IA5String` (ASCII)
/// section 4.2.1.6 types it as.
fn uri<'a>(name: &Value<'a>) -> Option<&'a str> {
    if !name.is_context(URI) || name.is_constructed() {
        return None;
    }
    std::str::from_utf8(name.contents)
        .ok()
        .filter(|text| text.is_ascii())
}

#[cfg(test)]
mod tests;
