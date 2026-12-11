# 2794 — The validator read against veraPDF on files that claim PDF/A

2026-12-11, `pdf-viewer-lane5`, `round-2794`, the validator lane. One census, three readings taken to the clause;
ADRs 6557 to 6560; no question filed.

- **The census** (ADR 6557). `python3 -I -B tools/pdfa-claims-census.py <work>` reads every PDF under `doc/corpora`,
  `doc/pdf.js` and the veraPDF corpus's non-suite folders for the part its catalog's packet claims (`judge --claimed`),
  holds each file claiming one of the six targets to it, runs veraPDF at the same flavour, and prints the table by
  target and by rule; no count of it is written here. Parts 1 and 3 are counted, not judged. A planted file hiding its
  claim in a Flate object stream is read by both readers; the one file whose qpdf expansion states a part not read here
  is `balloon_a1b_jp2k.pdf`, part 1, a NUL in its packet header. Dropping one file's failed rows from a copy of the work
  puts veraPDF's rules for it in the veraPDF-only column, so that column's emptiness is a finding.
- **Four rows of ours veraPDF passes, largest first.**
  1. `metadata/extension-schemas-embedded`, two `format-corpus` files both validators fail: the same undescribed
     properties, reported here under section 6.6.2.3.2 and by veraPDF under 6.6.2.3.1. Neither misreads (ADR 6558);
     the census pairs them through `SAME_FAULT` and prints each pairing.
  2. `metadata/properties-use-known-schemas` on the TWG's `A029-pdfa2-pass-d`: **ours was wrong** (ADR 6559). A custom
     value type describing no `pdfaType:field` fixes no form, and `item_form` had held it to a structure.
  3. `fonts/embedded-programs-define-every-glyph-shown` on pdf.js's `issue19532`: **ours was wrong** (ADR 6560).
     `pdf_archive::type3_encoding` read `/Differences` alone; §9.6.4's step a) reads the encoding through its base,
     as `pdf-model` already draws it. The width row, section 6.2.11.7.2's exemption and the converter move with it.
  4. `fonts/cmap-uses-only-predefined-cmaps` on the TWG's `A025-pdfa2-pass-a`: read, not changed; left (1).
- Each correction's unit test failed before it; `editions::SHIFTS` gains §9.6.5.3. No row became `Implemented`, so no
  converter answer is owed beyond what moves with the shared functions. No ledger row moved (9.6.4, 9.6.5.1 and 9.6.5.3
  stay `implemented`); no owner audit file edited.

**Gates.** `final.sh`: the template's stages over `pdf-archive` and `pdf-archive-convert`, `gates_bins` and the brief's
two corpus gates; no fuzz check (no public type or signature changes). Before it, `cargo test -p pdf-archive editions` 0.
Stamps equal: fmt, clippy, bins, the Windows lint, rustdoc, conformance and `gates_bins` 0; the corpus 0; `archive_corpus`
0, 8 of 8; nextest 100, 1677 of 1678 (`type3_glyphs` expected `type3_encoding` in `/Differences` order, now code order).
On the final source, the same script less `gates_bins` and the corpus stages, which a test file cannot reach: stamps
equal, every stage 0; nextest 1678 of 1678, failed 0 and expected 0 against `expected-failures-current.json`;
conformance 540 of 540, and rerun alone on this paragraph after it was written: 540 of 540.

**Left, in order.** (1) A025: `pdf_font::stated::use_cmap` reads any `/UseCMap` stream as another embedded CMap, but
the file's stream is `KSCms-UHC-H`, which ISO 32000-1's Table 118 predefines, and its program's `usecmap` names it;
TechNote 0010's A025 resolution limits the operator to predefined CMaps and §9.7.5.3 a) makes the entry identify the
CMap the operator does, so read the referenced stream's `/CMapName`. The function is shared with ISO 14289-1 section
7.21.3.3's check, so `pdf-model`'s gates run. (2) `pdf-font`'s own `type3_encoding` and `unlisted_glyph_name` read
`/Differences` alone (ADR 6560). (3) The owner's answer to Q2291. (4) Parts 1 and 3 are claimed and not judged.
