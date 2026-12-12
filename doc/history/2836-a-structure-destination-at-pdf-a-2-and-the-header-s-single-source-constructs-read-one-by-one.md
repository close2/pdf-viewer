# 2836 — A structure destination at PDF/A-2, and the header's single-source constructs read one by one

2026-12-12, `pdf-viewer-lane4`, branch `round-2836` (`main` after 2833), the PDF/A converter lane.
ADRs 6893 to 6897. ADRs 6898 to 6900 and Q2337 are unused.

- **Structure destinations** (ADR 6893), 4 sources. §12.3.2.3 gives a structure destination no
  behaviour but its page and Table 149's view. So a go-to action's `/SD` beside a `/D` naming the
  same page and view is taken off, with nothing lost (`Rewrite::StructureDestinationRemoved`). One
  beside another place stays refused, named. So does a destination whose own first element is a
  structure element, with no `/D` beside it. `8.2.5.20-t02-pass-a` and `-fail-a` are written at
  2b. `-pass-b` and `-fail-b` keep the refusal, now with its reason.
- **`/UseBlackPtComp`** (ADR 6894). `Default` is Table 51's initial value, and §8.6.5.9 leaves it to
  the processor, so it is taken off. `ON` and `OFF` stay refused, named. `PDF 2.0 image with BPC`
  states `ON`.
- **A `Navigation` requirement** (ADR 6895). ISO 19005-2 section 6.11 keeps `/Requirements` out of
  every PDF/A-2 file, so the survey leaves it to that row, as it leaves `/Encrypt`.
  `6-12-t01-fail-a` is written at 2b.
- **`/DestOutputProfileRef`** (ADR 6896) is taken off an intent that embeds its profile, by ADR
  2083's argument, under a rewrite of its own. `6-2-3-t04-fail-a` is written at 2b.
- **`/HTO`** (ADR 6897) stays refused by name: taking it off is the loss `halftone`, unread here.
- **Annotation `/BM` other than `Normal`**: `6-2-9-t02-fail-c`'s `/Multiply` keeps ADR 6870's named
  refusal (a PDF 1.7 reader paints it `Normal`).
- Tests: one survey and six converter tests, each seen failing with the source stashed. veraPDF
  1.30.3 passes the four test and four corpus outputs at 2b. No existing test leaned on a lifted
  refusal. Conversion limits §6 names the change. The PDF/A walk's stages 1 to 5 and *The whole
  walk* were re-read and hold: the lowering decides, `rewrite/` applies. Restamped. **Ledger:** no
  row moved. No owner audit file edited.

**Gates.** `final.sh` over round 2831's `-p` set, with fuzz (three `Rewrite` variants), the gates
worker, `archive_corpus`, the validator's `corpus`, the pack tests and the invoice with its veraPDF. A
first run failed nextest 1 and conformance 2: a `§` after ISO 32000-1 in a test comment, written as a
section, and this paragraph, unwritten. The run on the final source, both stamps equal: fmt 0, clippy
0, bins 0, windows 0, nextest 0 (3047 of 3047), doc 0, fuzz 0, bins_gates 0, archive_corpus 0,
archive_validator_corpus 0, pack 0, invoice 0, invoice_report 0, invoice_verapdf 0. nextest's failures
equal `expected-failures-current.json`'s, none. Conformance was 100, one of 540: this paragraph,
unwritten. Reruns on the finished record: one over the 40-line budget, trimmed; then conformance 0 (540 of 540).

**Left, in order.** (1) Q2332's answers. (2) The header taking a loss the operator authorised, so
that `/HTO` can go as `halftone` does at part 4. (3) A structure destination standing alone:
§12.3.2.3's algorithm finds the page a `/D` would name, and writing it is a decision still to argue.
