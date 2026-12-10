# 6007 — A security store's stream is read under one DER value, and the store under a total

Session 2725. Status: **accepted** and **built**. Context: ISO 32000-2 §12.8.4.3 Table 261; RFC
5280 section 4.1, RFC 6960 section 4.2.1; CLAUDE.md principle 3; review 2499 finding G03; ADR
5687 (`Document::decoded_within`). Code: `crates/pdf-signature/src/signature/security_store.rs`
(`Reading::decode`, `MAX_STORE_BYTES`, `StoreRefusal::PastTheValueBound`,
`StoreRefusal::PastTheStoreBound`). Tests: `pdf-signature` `tests/hostile_store.rs`
`a_stream_past_one_der_value_is_refused_by_name`, `the_store_stops_decoding_at_its_total`.

## Context

Every `/DSS` stream was decoded under the document's `max_stream_len` of 1 GiB, though Table 261
makes each "one DER-encoded" value and `der::Reader::new` refuses any input past
`der::MAX_VALUE` (2 MiB). A few kilobytes of Flate in the file cost 1 GiB held, up to 3 072
times. The plant, one certificate stream inflating to 64 MiB of zeros, was held whole by the old
store.

## Decision

1. **Each stream is decoded through `decoded_within(stream, der::MAX_VALUE)`**: past it, nothing
   more is inflated and the entry is `StoreRefusal::PastTheValueBound` by key and index. A decode
   the document's memo already held is checked against the same figure.
2. **The store's decoded bytes have a total, `MAX_STORE_BYTES` (256 MiB)**, a hundred and
   twenty-eight values at the reader's own ceiling, where a store in practice holds tens of
   kilobytes a value. Once it is spent no further stream is decoded and the array is
   `StoreRefusal::PastTheStoreBound`. A remembered decode (ADR 6006) costs nothing more.

## Consequences

- `StoreRefusal` gains two variants (it was `#[non_exhaustive]` already).
- Neither figure is the standard's: §12.8.4.3 states none, and both are bounds on work over a
  stranger's file, as `MAX_STORE_ENTRIES` is.
