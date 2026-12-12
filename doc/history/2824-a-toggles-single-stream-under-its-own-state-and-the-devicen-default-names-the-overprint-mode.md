# 2824 — A toggle's single stream under its own state, and the DeviceN default names the overprint mode

2026-12-12, `pdf-viewer-lane4`, branch `round-2824` (`main` after 2821), the PDF/A converter lane.
ADRs 6797 and 6798; ADRs 6799 to 6804 and Q2325 unused.

- **The button widget** (ADR 6797). A check box's or a radio button's single `N` stream was
  refused (ADR 2319), because the one state name would be the field's value. §12.5.5 draws a
  single stream whatever the state, §12.7.5.2.3 makes the off appearance optional and `/AS` the
  selector, so where the widget states its state the stream moves under that name: its own `/AS`,
  or else the `/V` of a field that is the widget alone, with the `/AS` written. A `/V` inherited
  from a parent stays refused (§12.7.5.2.4), and so does a widget stating neither. Five new tests
  (`toggle_streams.rs`), held by our validator at 4 and 2b; the old refusal test is superseded.
  **Census:** of round 2817's four sources refused on the row, one reached this half. Isartor
  `6-3-4-t01-fail-f` is now written at 2b and 4, and veraPDF 1.30.3 passes both, and a copy written
  through the `/V` route. The other three stay refused for a subdictionary with no `/AS`.
- **Part 2's CMYK row** (ADR 6798). §8.6.5.6 paints a mark in the `DeviceN` default's space, and
  §8.6.7 applies mode 1 only to `DeviceCMYK`, so the `DeviceN` route loses `overprint-mode` as the
  `ICCBased` route does. The row now names both losses where a mark it answers overprints under
  mode 1. It is refused inside a four-component group (§11.7.4.3: the window would move) and past
  a stopped walk, which withdraws that part of ADR 4065. The loss sentence names both routes. Two
  new tests; the DeviceN fixture now authorises both. **Census:** of eight 2b sources unauthorised on
  `cmyk-by-formula` alone, six now name both flags and two are refused for the blend. One of the six,
  under both flags, takes the `ICCBased` default and veraPDF passes it.
- Stages 2 and 3 of the PDF/A walk gained a sentence each and were stamped. Stage 5 and the whole
  walk were re-read and stamped unchanged. `doc/pdf-a-mitigations.md`: two entries rewritten.
  **Ledger:** no row moved (§8.6.5.6, §8.6.7, §12.5.5, §12.7.5.2.3, §12.7.5.2.4 stay
  `implemented`). No owner audit file edited.

**Gates.** `final.sh` over `-p pdf-archive -p pdf-archive-convert -p pdf-transform -p
quorra-transform -p viewer-ffi -p viewer-host`, with fuzz, the gates worker, `archive_corpus`, the
validator's `corpus`, the pack tests and the invoice with its veraPDF. One run on the final source,
both stamps equal: fmt 0, clippy 0, bins 0, windows 0, nextest 0 (3023 of 3023), doc 0, fuzz 0,
bins_gates 0, archive_corpus 0, archive_validator_corpus 0, pack 0, invoice 0, invoice_report 0,
invoice_verapdf 0; nextest's failures equal `expected-failures-current.json`'s (none). Conformance
was 100, two of 540: this record's unwritten Gates paragraph, and `hostile_shapes`' processor-time
test under four lanes' load. Rerun on the finished record, conformance 0 (540 of 540).

**Left, in order.** (1) The two blended 2b sources: whether a photograph answers the `DeviceN`
route at part 2 as ADR 3358 does at part 4. (2) The three sources refused for a subdictionary with
no `/AS`, which is `doc/questions/A48`'s forbidden half: no route without an owner's answer.
