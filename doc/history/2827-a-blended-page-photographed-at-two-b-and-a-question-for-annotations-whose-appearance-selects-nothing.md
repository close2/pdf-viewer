# 2827 — A blended page photographed at 2b, and a question for annotations whose appearance selects nothing

2026-12-12, `pdf-viewer-lane4`, branch `round-2827` (`main` after 2824), the PDF/A converter lane.
ADR 6821 and Q2328; ADRs 6822 to 6828 unused.

- **The blended route at 2b** (ADR 6821). Inside a group blending in four components, §11.7.4.3
  composites a `DeviceCMYK` mark by the mode and a `DeviceN` mark with every component it names, so
  neither part 2 default leaves the window where it was. The photograph does. The amendment's text
  names the unreadable-text case. A694 item 1 widened it under `as-if-printed` at 2b and part 4
  alike, and ADR 3358's part-2 exclusion dates from before ADR 4065 gave part 2 the `ICCBased`
  stand-in. So `photographs_blended` loses its `part_four` gate, and `fenced::BLENDED` holds both
  parts' rows, so a page is photographed under its own part's row. The history entry for states
  written 0 beside the default now cites the part written; at 2b it had cited ISO 19005-4. Two new
  tests, and a citation assertion added to the part 2 supply test. They were written before the
  build but not run against the old tree.
  **Census:** both 2b sources refused for the blend (`363_Risk…`, `response-to-fiber-concerns[1]`)
  are now written at 2b. Page 1 of each is photographed, and veraPDF 1.30.3 passes both. Both still
  convert at part 4, where veraPDF also passes them.
- **Q2328 filed.** Round 2824's "three toggles" are none: two Isartor `6-5-3-t04` Stamps (`fail-d`
  has `N` = {`Off`, `On`} and no `/AS`; `fail-b` has only `/D` and `/R`) and a PDF/UA-2
  FileAttachment whose `/AS` names an absent state. Not one is a widget, so the `/V` option reaches
  none. This reader draws nothing for any of the three: page 1 is byte-identical with and without
  annotations. The question sets refuse, choose a state (A48's forbidden half) and bake the nothing
  the window draws (A694 item 3, beyond ADR 3359) side by side, and suggests the last. Nothing built.
- Teaching walk stage 3's photograph sentence now names the fault and blended cases. Stages 2 and 5
  and the whole walk were re-read and are unchanged. All four are stamped. `doc/pdf-a-mitigations.md`
  and `doc/pdfa-blocking-issues.md` name ADR 6821. **Ledger:** no row moved (§8.6.5.6, §8.6.7,
  §11.7.4.3 stay `implemented`). No owner audit file was edited.

**Gates.** `final.sh` over `-p pdf-archive -p pdf-archive-convert -p pdf-transform -p
quorra-transform -p viewer-ffi -p viewer-host`, with fuzz, the gates worker, `archive_corpus`, the
validator's `corpus`, the pack tests and the invoice with its veraPDF. One run on the final source,
both stamps equal: fmt 0, clippy 0, bins 0, windows 0, nextest 0 (3027 of 3027), doc 0, fuzz 0,
bins_gates 0, archive_corpus 0, archive_validator_corpus 0, pack 0, invoice 0, invoice_report 0,
invoice_verapdf 0. nextest's failures equal `expected-failures-current.json`'s, which is none.
Conformance was 100, one of 540: this record's Gates paragraph, which was not yet written. Rerun on
the finished record: conformance 0 (540 of 540). The run before that one stopped at clippy 101
(`assert_is_empty` in a new test).

**Left, in order.** (1) Q2328's answer, then what it builds for the three sources.
