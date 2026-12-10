# 6006 — A security store's stream is decoded once per object, and the store's references are bounded

Session 2725. Status: **accepted** and **built**. Context: ISO 32000-2 §12.8.4.3 Tables 261 and
262; CLAUDE.md principle 3; review 2499 finding G02. Code:
`crates/pdf-signature/src/signature/security_store.rs` (`Reading`, `Reading::decode`,
`MAX_STORE_REFERENCES`). Tests: `pdf-signature` `tests/hostile_store.rs`
`a_stream_named_by_every_vri_is_decoded_once`, `the_store_stops_reading_at_its_references`.

## Context

`security_store` decoded every stream each `/VRI` array named, per reference. Table 262 makes a
VRI's `/Cert`, `/CRL` and `/OCSP` entries the streams the DSS's own arrays hold, so naming one
stream many times is the shape the clause describes. The document's decode memo holds 4 MiB, so
cycling over more than that missed at every reference and each miss made one more `Arc` the store
kept: 1 024 VRIs naming the same 1 024 streams of 64 KiB is 3 × 2^20 decodes and about 192 GiB.
The plant — 128 streams of 64 KiB named by `/Certs` and by eight VRIs — held a fresh decode per
VRI entry on the old code.

## Decision

1. **One decode per stream object per store read**, remembered by object identifier with its
   refusal where it had one; every reference shares that `Arc`. A direct stream has no identity
   to remember and is decoded where it stands, charged as G03's total charges every decode.
2. **The store's references are bounded as a whole**: `MAX_STORE_REFERENCES` (64 × 1 024) across
   the three arrays and every VRI's arrays and `/TS`; past it the rest is
   `StoreRefusal::MoreEntriesThanRead` by the key it stopped in.

## Consequences

- A VRI's `/TS` that does not decode is named in `refused` now, where it was dropped in silence.
