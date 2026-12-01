# 4196 — Clause 4.2's validation builds its path over the document security store

Session 2440, a fix round. Status: **implemented**. Context: ADR 4160 (the store's certificates are
candidates in the reader's own run), ADR 4059; ISO 32000-2 §12.8.4.2 and §12.8.4.3 (Table 261);
ETSI TS 119 172-4 clauses 4.2 and 4.3.

## Context

§12.8.4.2 stores certificates "when not already present in the signature" in the DSS, and Table
261's `/Certs` holds "certificates that may be used in the validation of any signatures in the
document". The reader's own run offered them (ADR 4160); `level::determine` did not, and neither
did clause 4.3's matching of the signer to a listed service (`trusted_list::qualified_issuers`,
`listed_anchors`, `determination::qualification`), whose pool was the signature's certificates
alone. A signer whose authority is in the store only was therefore never matched to its listed
root, and its level's validation never passed.

## Decision

The three clause 4.3 functions take `stored`, the store's `/Certs` as DER, and build their pool as
`signature::with_stored` does: the signature's certificates first, then the store's, each once and
none the target. `level::Asked` gains `stored`, and `determine` hands it to clause 4.3 and to
`Signature::trust_beside`. `viewer_core::notes` passes the store it already reads to both.

## Consequences

A public signature changes (`listed_anchors`, `qualified_issuers`, `qualification` take one more
argument; `level::Asked` one more field). Test: `level/tests.rs`'s
`the_stores_certificates_build_the_path_clause_4_2_validates`, over a root, an authority and a
signer generated for it whose `SignedData` carries the signer alone (failed with `determine`'s path
built without the store: `total_passed: false`), with the no-store control.
