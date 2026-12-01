# 4200 — An OCSP request is RFC 6960's with a SHA-1 `CertID`, sent as Appendix A.1's GET

Session 2441. Status: **accepted**. Context: ADR 4197 (no new method), RFC 6960 section 4.1.1 and
Appendix A.1, RFC 5019 section 2.1.1, RFC 3370 section 2.1, RFC 4648 section 4.

## Decision

`revocation::wanted::request` composes section 4.1.1's `OCSPRequest` for one certificate: one
`Request` whose `CertID` hashes the issuer's encoded name and the issuer's `subjectPublicKey` octets,
"excluding tag and length", with the certificate's serial number as the file encodes it; `version`
is its default and absent under DER; no `requestorName`, no signature, no extensions.

- **SHA-1 is a choice.** RFC 6960 lets the requester pick `hashAlgorithm` and names none. RFC 5019,
  the profile for the GET this request travels as, says clients "MUST use SHA1 as the hashing
  algorithm for the CertID.issuerNameHash and CertID.issuerKeyHash values". The identifier is
  written with absent parameters, RFC 3370 section 2.1's "SHOULD generate". A response is matched
  back under whatever hash it states, as a stored one is.
- **No nonce** (section 4.4.1 is optional): a response's freshness is its `thisUpdate` and
  `nextUpdate`, judged as a stored response's are.
- **GET only, under 255 bytes.** Appendix A.1: "small requests (that after encoding are less than
  255 bytes) MAY be submitted using GET"; past that a request "SHOULD be submitted using POST",
  which this program does not send for revocation, so such a request names no location. A SHA-1
  request for a twenty-octet serial is about 80 bytes.
- **The URL** is `{url}/` and the request's RFC 4648 base 64 with `+`, `/` and `=` percent-encoded
  (RFC 3986 section 2.2 reserves them in a path segment); a responder URL already ending in `/` is
  not given a second.

## Evidence

The test fixture's request carries the same `issuerNameHash`, `issuerKeyHash` and `serialNumber` as
the request `openssl ocsp -no_nonce` composes for the same certificate; agreement is evidence about
our reading of section 4.1.1, not its definition.
