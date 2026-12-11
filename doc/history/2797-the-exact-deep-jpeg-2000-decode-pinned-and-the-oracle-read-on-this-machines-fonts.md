# 2797 — The exact deep JPEG 2000 decode pinned, and the oracle read on this machine's fonts

2026-12-11, `pdf-viewer-lane7`, branch `round-2797` (96e5393b3), in two parts with a handover.
Two items: A2246's pin with ADR 6165's stage 3, and the oracle re-measured on the shipped press.

- **The pin** (ADR 6581): the three `close2/hayro` pins moved together to `5184ea7b`, whose one
  change is `hayro-jpeg2000`'s, equal to `doc/patches/hayro-jpeg2000-exact-reversible-decode.patch`
  on the old pin and offered upstream as LaurenzV/hayro#1970.
- **Stage 3**: a redacted 38-bit sample is cleared to 1, which the removal report says; a 38-bit
  0 outside the region refuses the page by name (`first_unwritable_zero`, four unit tests, since
  no writer here encodes one). Failing first:
  `a_32_and_a_38_bit_jpx_component_are_cleared_exactly_and_written_back`, red at the merge base
  by its refusal past 24 bits.
- **The oracle**: before, the merge base on a cold reference cache, exit 101 with six pages off
  their lists. `issue9534_reduced` p1 moved by the corners (with the swatch planted it agrees):
  its sets now divide, so `AMBIGUOUS_DIVIDED_CONSENSUS`, the reading in
  `AMBIGUOUS_DEVICE_CMYK_CONVERSION`. Five moved by this machine's fonts: `fonts-liberation`,
  installed on 2026-12-09, changed `poppler`'s fontconfig substitute; with the cache off and
  Liberation rejected each takes its held verdict again, and only `poppler`'s raster moves (§9.5
  NOTE 5). ICC.1-2022-05 p1 to `CONTRADICTED_SUBSTITUTED_FONT`, PDFBOX-5792-240045 p6 to
  `AMBIGUOUS_TEXT_AT_DOCUMENT_SIZE`, issue2840 p1 to `AMBIGUOUS_SUBSTITUTED_FACE`, bug1050040 p1
  and issue20453 p1 to `AMBIGUOUS_ON_A_PAGE_WE_REPORT`. After: exit 0, every page as held.
- The corner figures `oracle.rs` quotes are derived again from the shipped table (ADR 6581 §4).
Trap: `pdfref`'s cache key reads no font set, so a font install leaves a warm cache answering
with the old `poppler` raster; clear it after one.

No owner audit file edited; `expected-failures-current.json` unchanged. Ledger: §12.5.6.23
departed → departed (note and tests).

**Gates.** `final.sh` over 26 crates (the five edited, conformance, `pdf-sandbox`'s direct reverse
dependencies) with `audit-diff`, fuzz, `cargo deny`, the oracle walk and, at the gates profile,
`corpus`, `raster_golden`, `drawn_while_read` and `archive_corpus`; its third run, on the final
source, stamps equal: fmt, clippy, bins, windows 0; nextest 100 (8965 passed, 83 skipped; failed 2,
expected 0); audit-diff, doc, fuzz, deny, oracle and the four corpora 0; conf 100 on the same two,
this line's placeholder and the text walk's Stage 1, re-read and stamped again after a field-order
fix in `redact.rs`; conformance alone 0 since. Two earlier runs' findings fixed.

**Left, in order.** (1) `pdfref`'s cache key reading the font set. (2) The three tables measured
on the swatch taken again on the shipped press: `type4psfunc.pdf`'s 125 points, `cmykjpeg.pdf`'s
pairs, `visibility_expressions.pdf`'s variants. (3) ADR 6165's stage 4.
