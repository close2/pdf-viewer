# 6008 — The store's certificates are parsed once per document and offered in linear time

Session 2725. Status: **accepted** and **built**. Context: ISO 32000-2 §12.8.4.2; RFC 5280
section 6.1; CLAUDE.md principle 3; review 2499 finding G04; ADRs 4160, 4196. Code:
`crates/pdf-signature/src/signature.rs` (`StoredCertificates`, `with_stored`), its callers in
`trusted_list.rs`, `trusted_list/determination.rs`, `verdict/level.rs`, and
`crates/viewer-core/src/notes.rs`. Test: `pdf-signature`
`signature::tests::a_thousand_stored_certificates_are_read_once_and_offered_in_linear_time`.

## Context

`with_stored` re-parsed every `/DSS` certificate for each path validation and removed duplicates
with `others.iter().all(|seen| seen.tbs != candidate.tbs)`, comparing each candidate to every one
kept, to the end of its bytes. It runs at least four times per signature, for up to 1 024
signatures. The plant, 1 024 certificates of 64 KiB whose `tbsCertificate`s differ in their last
two octets, took 56.6 s for four calls of the old function.

## Decision

1. **`StoredCertificates`**: the store's `/Certs` and what a host fetched, parsed once per
   document, distinct by a set of `tbsCertificate` encodings (section 6.1's identity throughout
   `trust`), each first one kept. The `stored` parameter of `Signature::trust_beside`,
   `revocation_wanted`, `trusted_list::listed_anchors`, `determination::qualification` and
   `level::Asked` takes it in place of `&[&[u8]]`, and `viewer-core` builds it once per report.
2. **`with_stored` is linear**: each carried certificate is looked up in the stored set once,
   and the stored ones are copied past those the signature carries and the target. The plant's
   read and four offers take under 0.3 s.

## Consequences

- A public signature change in `pdf-signature`, reaching `viewer-core` alone.
