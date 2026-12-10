# 6173 — One `/JBIG2Globals` stream is decoded once a document

Session 2746. Status: **accepted** and **built**. Context: ISO 32000-2 §7.4.7, Table 12; CLAUDE.md
principle 3; review 2493 finding Y07, review 2498 R06; ADR 2448 (`Document::derived`), ADR 0317
(the document's decoded memo). Code: `crates/pdf-model/src/image/jbig2.rs` (`GLOBALS_HELD`,
`GlobalsHeld`, `globals`). Test: `pdf-model` `image::jbig2::tests::one_globals_stream_named_by_two_images_is_decoded_once`.

## Context

Table 12's `/JBIG2Globals` carries the page-0 segments a scanned book's every page names.
`jbig2_bilevel` ran its filter chain once per image through `decoded_stream_data`, whose memo
keeps nothing past `DECODED_BUDGET` (4 MiB): a globals stream inflating past that was inflated
again for every image naming it. The bound was the image's; the unit an attacker repeats is the
image. Plant on the old code: one run-length stream of 8 MiB named by two images ran the filter
twice (`decoded_streams().misses` 2, where 1 was asked).

## Decision

1. **The decoded globals are kept per document, keyed by the object that holds them**, in
   `Document::derived::<GlobalsHeld>()`: a decode of an object's bytes is a function of the bytes.
   Every image naming the object is handed the same `Arc<[u8]>`.
2. **Held under `GLOBALS_HELD`, 64 MiB**, least recently used dropped first; a decode past the
   whole of it is not held. The figure is a choice of this program's (sixteen times the decoded
   memo); past it the answer is the same and only its cost differs, so no cut is recorded.
3. **The JBIG2 segments are still decoded only in the confined worker.** What is held is §7.4's
   filter output, never a parsed symbol dictionary.

## Consequences

- Left: each image still copies its globals to the worker, and the worker decodes the global
  segments again for each image. `hayro-jbig2` 0.3 decodes the globals with the page's segments
  in one `Image`, with no dictionary object to keep between requests; holding one in the worker
  needs that API and a request that names its globals. Each request stays bounded by `MAX_PIXELS`
  and the request deadline.
- A document's memory high-water may rise by what it holds here, at most 64 MiB, and only for a
  document whose images name globals.
