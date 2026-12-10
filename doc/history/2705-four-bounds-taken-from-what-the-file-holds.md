# 2705 — Four bounds taken from what the file holds, and sixteen records read against the code

2026-12-10, `pdf-viewer-lane6` on branch `round-2705` (25ec9c61d, `main`). The audit lane: round
2700's handover list for Q012 (review 2498's R03, R05, R06), then the members counted fixed on a
record alone.

- **2493-Y04** (ADR 5845). Behind no codec an image's chain is read through `decoded_prefix`'s
  window to its grid's own bytes (§7.3.8.2, Table 87), `Document::image_stream_within` asked by
  pdf-model's `grid_bytes`. Excess data is left undecoded, not refused: the standard says nothing
  of it, and refusing would lose a picture. A predicted chain and a codec's input keep the
  document's bound. Test: a 1 × 1 image over 512 MiB of zeros peaks at 3.6 MB in a 64 MiB child.
- **2492-U09** (ADR 5846). The worker's memo of broker offers is a map of at most 4096 requests,
  programs held once by the broker's name; past the bound a request is asked again, never kept.
- **2497-D10** (ADR 5847, superseding ADR 1953's fallback). `Pages::every` answers the walk's
  leaves, sized by the pages found: Table 30 makes the `/Kids` arrays what "definitively
  determines" the pages. `a_false_count_beneath_the_root_is_answered_by_the_lookups` encoded the
  old reading and is renamed `…_answered_by_the_kids`, expecting the `/Kids` order.
- **2491-Q11** (ADR 5848). The list counts each stroke's dash as it is given it, and is charged that.

The sixteen record-only members of the census (review 2498's R01, R03, R05, R06; the brief said
seventeen, the census lists sixteen) each point at a named test in today's tree, by a Sonnet read;
none reopened. Two caveats stand in the queue: Y03's running sum of region bitmaps is left to the
fork by ADR 4322 and no such bound is there, and D04's `/Parent` climb is bounded by depth alone.

No new bound class (`CUTS` unchanged), no ledger row changed, no owner audit file edited.

**Gates.** `final.sh` over `-p pdf-syntax -p pdf-font -p pdf-render -p pdf-model -p pdf-archive`:
fmt 0, clippy 0, bins 0, nextest 0 (5309 passed, 28 skipped; audit-diff failed 0, expected 0),
rustdoc 0, conformance 100, fuzz 0 (two new public items), release worker 0, corpus 0. Conformance's
two failures were this round's: this paragraph's shape, and `grid_bytes`' declines unmarked for
ADR 3477's census (now marked); the rerun of conformance is the report's.

**Trap.** A test fixture past a reader's own bound measures the bound, not the change: a
65 536-element dash array is past the operand reading, so the strokes carried no dash and the
assertion read 11 516 bytes; 4096 elements, with `unsupported` asserted empty, is the fixture.

**Left, in order.** (1) 2493-Y05: the raster built over the rows the data carries and placed in
the top of the unit square, which changes `Parts` and the mask and matte pairing by grid.
(2) 2492-U10: one program budget through every writer walk, in `PROGRAM_SEAC_OPERATIONS`'s shape.
(3) 2495-L08. (4) D05's three `pdf-transform` call sites once lane 4's round 2703 has merged.
