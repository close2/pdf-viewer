# 2762 — The refusals below the five, and a UTF-16 packet restated in UTF-8

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2762` (`main` after 2758).

**The ranking (ADR 6301).** Round 2721's method was rerun on this base, counted by `rank.py` and
`auth.py`. The outright classes rank as they did in ADR 6253. A source the file defeats is read
from `error.unopened.because`, per target: ten `password-required`, four `certificate-required`,
one `not-a-pdf` and one `no-cross-reference`.

**The classes below ADR 6253's five, largest first.**
- **Refused, rightly**, each to its clause: `extension-schemas-embedded`,
  `to-unicode-maps-every-shown-code`, `role-map-terminates-at-a-standard-type`,
  `cid-system-info-agrees-with-the-cmap`, `font-programs-embedded`, `cid-to-gid-map-present`,
  `embedded-cmap-states-its-own-write-mode`, `separations-of-one-name-agree` and the DeviceCMYK
  overprint row. The fence and the targets' own exclusions were not re-read.
- **Two sentences were false.** The write-mode and separations refusals said no route existed, but
  ADR 1286's `write-mode` and the `winner` answer were already built. Each now names its answer.
- **`identification-part-number`, built (ADR 6302).** Nine veraPDF sources have a UTF-16 or UTF-32
  packet behind a byte-order mark. The XMP editors take UTF-8 only, so these were refused as
  "cannot be edited in place". `producers_packet` now restates such a packet in UTF-8 before any
  editor reads it. ISO 16684-1 section 7.1 makes the three encodings one text, and §14.3.2,
  corrected by Errata Collection 3's Issue #296, asks a producer for UTF-8.

**Moved.** Every conversion a packet editor had refused was run again: 53 conversions of the nine
sources. 35 are now written, all passing veraPDF at their own flavour: nine at 2b, nine at 2u,
eight at 4 and nine at 4e. The other 18 are still refused, at 2a by the fence and at 4f by the 4f
class. **Fixture.** `tests/archive/packet_encodings.rs`: one part 1 claim in each of the four
serialisations, plus the two sentences. All three tests failed before the change. **The walk.**
Stages 1, 2, 3 and 5 were re-read whole, nothing in them was false, and all four were stamped.
**Ledger:** no row touched.

**Gates.** One `final.sh` over `-p pdf-archive-convert -p conformance`: fmt 0, clippy 0, windows 0,
bins 0, archive_corpus 0 (8 passed), doc 0. nextest 100 (1694 of 1695, 24 skipped) and conformance
100 (536 of 537) failed one test, `every_record_since_the_rule_states_its_gates`, on this paragraph
before it was written. Both stamps were equal. Rerun after it was, conformance is 0 (537 passed).

**Left, in order.** (1) `crates/pdf-archive/tests/corpus.rs` rules that a UTF-16 packet passes
part 4 (`6-7-2-1-t01-fail-e`), but ADR 1004's erratum, under ADR 3581, says it fails. That is the
validator's to overturn. A row then lets the converter restate the packet it now writes unchanged
at target 4. (2) Q2257. (3) The authorise-only classes A2229 and A448.
