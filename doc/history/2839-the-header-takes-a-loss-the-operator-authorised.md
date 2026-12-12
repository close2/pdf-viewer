# 2839 — The header takes a loss the operator authorised

2026-12-12, `pdf-viewer-lane4`, branch `round-2839` (`main` after 2836), the PDF/A converter lane.
ADR 6917. ADRs 6918 to 6924 and Q2340 are unused.

- **The header's losses** (ADR 6917, superseding ADR 6897). The header's decision already asked
  `decision::losing` with `plan.authorised`, the one place every row asks. What it could not hear was
  any loss but `unmapped-structure-type`, because the lowering answered one yes-or-no. Now
  `Lowering::losses` names the set: that loss where an element stays unmapped, and the loss of each
  key taken off where it costs one. `lib.rs`'s `lowered_losses` hands the set to the same call.
- **`/HTO`** is such a key (`Removed::HalftoneOrigin`), removed by part 4's own rewrite,
  `HalftoneOriginRemoved`, at the loss `halftone` (ADR 2034). Authorised, a 2.0 source is written at
  2b and 2u with the key gone, and veraPDF 1.30.3 passes the 2b output. Unauthorised, it is refused
  as `Unauthorised { halftone, FileHeader }`. The report's `past_iso_32000_1` line and the history
  name the key and the loss either way. `as-shown`, `no-data-loss` and `state-every-loss` take it;
  `as-if-printed` and `keep-everything` refuse it. `6-2-5-t01-fail-b` (PDF/A-4) at 2b is written
  under `as-shown`, and veraPDF passes it. With no profile it stops with exit 4, naming `halftone`.
- **The other header refusals** from rounds 2831 to 2836 name no loss in the catalogue: a structure
  destination elsewhere or alone, `/UseBlackPtComp ON`/`OFF`, an annotation blend mode other than
  `Normal`, and page intents that differ each change what a reader does. Associated files wait on
  Q2332. Nothing else is taken.
- **The magenta figure** in `tests/archive/drawn_through_the_intent.rs` holds. `pdf-colour`'s
  `the_corners_are_the_shipped_press_evaluated_at_them` evaluates process magenta to (230, 0, 126)
  through the shipped press, as `CMYK_CORNERS` states. The comment is unchanged.
- Tests: one converter test, seen failing first, replaces the refused-by-name one. Conversion limits
  §6 and the mitigations name the change. The PDF/A walk's stages 1 to 5 and *The whole walk* were
  re-read. None describes the header's decision, so they hold, and they are restamped. **Ledger:** no
  row moved. No owner audit file edited.

**Gates.** `final.sh` over round 2836's `-p` set, with fuzz, the gates worker, `archive_corpus`, the
validator's `corpus`, the pack tests and the invoice with its veraPDF. One run on the final source,
both stamps equal: fmt 0, clippy 0, bins 0, windows 0, nextest 0 (3047 of 3047), doc 0, fuzz 0,
bins_gates 0, archive_corpus 0, archive_validator_corpus 0, pack 0, invoice 0, invoice_report 0,
invoice_verapdf 0. nextest's failures equal `expected-failures-current.json`'s: none. Conformance was
100, failing 1 of 540 on this paragraph, then unwritten. Rerun on the finished record: conformance 0.

**Left, in order.** (1) Under `append-statement`, list a part 2 `/HTO` on the appended page. Today
`no-data-loss` and `state-every-loss` write it at their `discard` with no page, since the statement
is keyed by the part 4 row. (2) Q2332's answers. (3) A structure destination standing alone.
