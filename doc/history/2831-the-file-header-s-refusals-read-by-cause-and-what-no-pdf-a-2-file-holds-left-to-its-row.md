# 2831 — The file header's refusals read by cause, and what no PDF/A-2 file holds left to its row

2026-12-12, `pdf-viewer-lane4`, branch `round-2831` (`main` after 2827), the PDF/A converter lane.
ADRs 6853 and 6854, and Q2332. ADRs 6855 to 6860 are unused.

- **`file-structure/file-header`** (ADR 6853), 59 sources at 2b, grouped by the kept reports.
  **(1) A 2.0 source holding constructs ISO 32000-1 lacks: 50**, all but two of them fixtures. Ten
  hold only what sections 6.3.1 and 6.1.3 keep out of every PDF/A-2 file: six annotations of types
  ISO 32000-1 lacks, three 3D streams and one `/AESV3` filter. **Built:**
  `VersionSurvey::of_what_part_two_admits` skips `/Encrypt`, and reads only the `/AP` of an
  annotation section 6.3.1 keeps out. The lowering asks it. The ten now stop on their own rows.
  With `forbidden-annotation` and `encryption` authorised, five are written, and veraPDF 1.30.3
  passes them at 2b. Three stop on `embedded-file-is-itself-pdfa`, two on `flags-entry-present`.
  Associated files (`/AF`, `/AFRelationship`, `/Thumb`: 22) are Q2332 item 1. Page output intents
  (8), structure destinations (4), annotation `/BM` (2) and four singletons stay refused, each
  read. **(2) `%PDF-3.8`: 9**, refused rightly. **(3) Unmapped 2.0 structure types: 3**, unchanged.
- **`metadata/extension-schemas-embedded`** (ADR 6854). 22 of the 23 refused hold a
  structure-valued property no schema describes: `xmpTPg:SwatchGroups` (15 real files), FontSense,
  IPTC, `xmpMM:Manifest` (2), `photoshop:History` and two custom fixtures. No 2005 type fits any of
  them. The fields are in the file, and only the type's name is not, which is A48's line. This is
  Q2332 item 2, and nothing is built.
- Tests, each seen failing first: two survey tests and two conversions (`RichMedia`, encrypted 2.0).
  A stale test comment is corrected. Conversion limits §6 and the mitigations name the change.
  **Ledger:** no row moved. No owner audit file edited; no teaching stage depends on a touched file.

**Gates.** `final.sh` over `-p pdf-archive -p pdf-archive-convert -p pdf-transform -p
quorra-transform -p viewer-ffi -p viewer-host`, with fuzz (a new public function), the gates worker,
`archive_corpus`, the validator's `corpus`, the pack tests and the invoice with its veraPDF. One run
on the final source, both stamps equal: fmt 0, clippy 0, bins 0, windows 0, nextest 0 (3031 of
3031), doc 0, fuzz 0, bins_gates 0, archive_corpus 0, archive_validator_corpus 0, pack 0, invoice 0,
invoice_report 0, invoice_verapdf 0. nextest's failures equal `expected-failures-current.json`'s,
which is none. Conformance was 100, one of 540: this record's Gates paragraph, which was unwritten.
Rerun on the finished record: conformance 0 (540 of 540).

**Left, in order.** (1) Q2332's answers. (2) Lift a page output intent that every page states into
a catalog that states none. (3) Drop an annotation `/BM` of `/Normal`. (4) Why `PageContentStream`'s
`/XXXDecode` is reported under section 5.1 and not under `stream-filters-are-standard`.
