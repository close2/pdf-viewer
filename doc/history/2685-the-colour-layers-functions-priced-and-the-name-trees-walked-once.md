# 2685 — The colour layer's functions priced, and the name trees walked once

2026-12-10, `pdf-viewer-lane6` on branch `round-2685` (020ac42ef, `main`). The audit lane: the
queue's Q010 whole (review 2495, read with 2498), then Q011's lowest-layer finding, 2497-D05.

- **2495-L01** (ADR 5685). A type 0 evaluation walks only the inputs whose fraction is not zero, in
  the old order and to the same bits; a function interpolating along more than 16 inputs (ICC's
  CLUT grid-point field) is refused by name. Forty inputs of `/Size` 1 were 2^40 corners a call.
- **2495-L02** (ADR 5686). A function tree is charged in held values (2^23, the largest single
  function under `/Order 3`) before each table is reserved, and a member named by reference is
  built once a root and shared (`Arc<Sampled>`, `Arc<[Function]>`); `Function` is now 120 bytes.
- **2495-L03** (ADR 5687). pdf-syntax gains `decoded_within` and `decoded_prefix`. A type 0 table
  is decoded to the bytes its array fills (§7.10.2 sets a floor, not a ceiling), a profile within
  `MAX_PROFILE`, a type 4 program within 1 MiB.
- **2495-L04** (ADR 5688). A Type 1 shading's lattice is priced at cells × each function's
  `evaluation_cost` and the space's, and halved under 2^31 steps (§10.7.3's internal limits).
  No deadline: the lattice stays a function of the file and the request.
- **2497-D05** (ADR 5689), in part. `tree::collect` reads each leaf array once, and collects at
  most 2^20 pairs and 64 MiB of keys, returning the `Cut` through `*_within`; `PageLabels::read`
  and `NamedPages::read` pass their caps in and record it.
- **Ledger**: no row edited; §7.9.6, §7.9.7, §7.10.2, §7.10.5, §8.7.4.5.2 stay `implemented`.

**Fail first.** One combined plant reverting each fix failed 8 of the 11 new tests: 7 of 8 in
`hostile_functions` (the shading killed at 50 s) and the shared-leaf tree test. Not planted: the
forty-input walk (2^40 corners by construction) and the two tree bounds (10 GiB and 64 GiB asked).

**Gates.** `final.sh` over `-p pdf-syntax -p pdf-colour -p pdf-model -p pdf-archive`, second run:
fmt 0, clippy 0, bins 0, nextest 0 (4644 passed, 30 skipped; `audit-diff.py` failed 0,
expected 0), rustdoc 0, conformance 0, fuzz 0, release worker 0, corpus 0. The first run (without `pdf-archive`): fmt 0, clippy 0, bins 0, nextest 0 (4194 passed,
`audit-diff.py` failed 0, expected 0), fuzz 0, release worker 0, corpus 0; rustdoc 101 (two links
to private items) and conformance 100 (the three new bound classes absent from
`pdf_archive::repairs::CUTS`, and three census sites unmarked), both fixed.

**Trap.** A bound on what a value holds is blind to what it costs: 2^22 samples left 2^40 corners,
and `MAX_FUNCTION_CELLS` left each cell unpriced. Bound the product the loop runs.

**Left, in order.** (1) Q011's 2496-B03 and B04 (the FDF reader's per-call bounds and owned
strings). (2) D05's rest: `PageLabels::read` decodes each range's `/P` per range; the `pdf-transform`
and `pdf-archive` callers take the bare walk. (3) A cut lattice under L04 is unreported, as the cell
bound's was (2495-L08's reports).
