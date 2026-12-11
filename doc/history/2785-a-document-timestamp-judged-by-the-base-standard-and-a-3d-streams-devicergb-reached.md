# 2785 — A document timestamp judged by the base standard, and a 3D stream's DeviceRGB reached

2026-12-11, `pdf-viewer-lane5`, `round-2785` (263bcc036), the validator lane. Two rows; ADRs 6485 and 6486.

- **`signatures/timestamped-file-follows-the-base-standard`, checked** (ADR 6485). ISO 32000-2 §12.8.5.2 holds four
  sentences a file can break, each quoted in `table/interaction.rs`: the token is an RFC 3161 `TimeStampToken`
  (`pdf_signature::timestamp::token_of`); the `ByteRange` covers the whole file but the `Contents` value
  (`Signature::{coverage, excluded, signed_end}`, a revision ending at its `%%EOF` as ADR 3230 reads it); the token is
  made over that range (Table 255's `messageImprint`, `Signature::integrity`); and a timestamp is found by examining
  signature fields, so a `DocTimeStamp` no field holds (ADR 6437's *held*) departs. Trust, RFC 3161 section 2.4.1,
  RFC 5816 and §12.8.5.3's validation material are not judged: no text held, or a reader's own bound. A census of
  3 413 files with object streams expanded found no document timestamp (a plant calibrated it), so no corpus verdict
  moves. The converter answers it as the other signature rows: the value removed behind `signature-assertion`.
- **`graphics/device-rgb-needs-a-default-…-or-an-rgb-output-intent` reaches a 3D stream's `DeviceRGB`** (ADR 6486).
  Table 311's `ColorSpace` names it and erratum #18 has the page's `DefaultRGB` stand in for it, so the survey records
  it on the page its annotation is on, through one 3D reference dictionary, as `only_in_iso_32000_2`: part 2 (ISO
  32000-1's Table 300 has no such key) passes over it, part 4 judges it, and 6.2.3's page row counts it. The
  converter already answered it: the 4e witness `6-2-4-3-t02-fail-a` converts with an sRGB intent, and veraPDF 1.30.3
  passes the output and fails the source. Its `SpecAgainstUs` ruling is retired; the variant stays, unused, because the
  three rulings are the set.
- Five new unit tests; four fail with the predicates neutered (the conforming timestamp's passes either way).
  `editions.rs` gains `SHIFTS` rows for §12.8.3.3.1 (retitled) and §12.8.5.3 (absent in ISO 32000-1).
  `doc/pdfa-blocking-issues.md`'s 3D row is fixed; `doc/pdfa-remedies.md` lists the four signature rows the B.1
  removal answers. Stage 2 of `how-a-document-becomes-pdfa.md` re-read whole, its strings read off the tree again
  (149 met, 157 held, eleven not checked, the refusal at exit 4, veraPDF compliant), unchanged, and stamped. No ledger
  row moved; no owner audit file edited.

**Gates.** `final.sh` is the template's stages over `pdf-archive` and `pdf-archive-convert`, with the fuzz check (`DeviceColour`,
public, gains a field), `gates_bins` and the two corpus gates added; pdf-model's corpus, `raster_golden` and `drawn_while_read`
are not, since pdf-model does not depend on `pdf-archive`. Stamps equal: fmt, clippy, bins, the Windows lint, rustdoc, fuzz and
`gates_bins` 0; nextest 1666 of 1666; the corpus 0 (`missed` and `over` 0 in all six parts, no ruling unreached);
`archive_corpus` 0 (8 of 8); conformance 100, 539 of 540: two new blockquotes followed a §12.8.3.3.1 mention and were held to
it, and a lead-in now names §12.8.5.2. On the final source, the same script less `gates_bins` and the corpus stages, which a
comment cannot reach, stamps equal: every stage 0; nextest 1666 of 1666, failed 0 and expected 0 against
`expected-failures-current.json`; conformance 540 of 540. Before it, `cargo test -p pdf-archive editions` 7/7.

**Left, in order.** (1) Lane 4's `default_rgb::draws_in_rgb` counts the 3D use at part 2 as well. (2) A 3D stream's
`ICCBased` or `CalRGB` `ColorSpace` is not an ICC selection the 6.2.4.2 rows see. (3) The `DefaultRGB` route for a
3D-only page has no fixture. (4) B.1 and a CRL in `crls`. (5) The PAdES rows need ISO 14533-3. (6) RFC 3161 section
2.4.1 and RFC 5816, once held.
