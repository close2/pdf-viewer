# 4004 — A signature whose signed attributes do not reference its certificate is not TOTAL-PASSED

Session 2359, a clause round. Status: implemented. Rows: §12.8.3.4.5. Context: ADR 4003;
`doc/questions/A1171`; ETSI TS 119 172-4 V1.2.1 REQ-4.2-03 h); RFC 5035 sections 5.4.1, 5.4.2.

## Context

V1.2.1 adds REQ-4.2-03 h): the signature elements constraints of clause 4.2's validation enforce a
signed reference to the signing certificate or a signed copy of it. Before it, a signature that
committed to no certificate — an `adbe.pkcs7.detached` value made by `openssl cms -sign` without
`-cades`, whose `SignerInfo.sid` RFC 5035 section 5.4.1.1 notes is not signed — could be called EU
qualified.

## Decision

`determine`'s `TOTAL-PASSED` also requires that the signer's signed attributes carry RFC 5035's
`signing-certificate` or `signing-certificate-v2`; `cms::SignedData` already reads those from the
signed attributes alone. A CMS value has no place for a signed *copy* — its `certificates` field is
outside what the signer signs — so the reference is the only route, and an `adbe.x509.rsa_sha1`
value, which has no signed attributes, never meets h). Whether the reference names this
certificate is §12.8.3.4.5 (a)'s comparison, which a `Valid` signature's authenticity has passed.

## Consequences

The level's fixture of ADR 2866 states no such attribute, so it is now the h) case; a new fixture
signed with `-cades` (a generated root and signer, keys kept out of the tree) carries the passing
case. The verdict's own word *valid* is unchanged: h) is a constraint of the EU validation only.
