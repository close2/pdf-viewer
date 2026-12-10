# 2693 — The FDF reader bounded per file, and every cut said

2026-12-10, `pdf-viewer-lane6` on branch `round-2693` (94a1ccccd, `main`). The audit lane: Q011's
rest (review 2496's B03 and B04, then review 2497's D05 remainder), and two small ones other rounds
found: a type 2 function without `/N` (round 2686) and the unreported L04 lattice (with 2495-L08).

- **2496-B03** (ADR 5749). The FDF file's fields, `/Fields` walk entries, pages and templates are
  each one allowance of the outermost file's `Budget` (the walks hand the entries on through the
  new `Walk::allowance`); the first refusal is named on `owed` and recorded. Was 2^40 fields.
- **2496-B04** (ADR 5750). Partial names and `/Opt` elements are charged before they are decoded,
  qualified names twice before they are formed, to 16 MiB a file (`model/fdf-text-bytes`).
- **2497-D05**, the rest in part (ADR 5751). Page label prefixes are one `DisplayedText` read
  (ADR 4455); `pdf-archive`'s `/JavaScript` walk takes `name_entries_within` and records its cut.
  `pdf-transform`'s three bare callers are left: lane 4 held that crate.
- **Type 2 `/N`** (ADR 5752). Table 40 states no default, so a function without a numeric `/N` is
  refused by name as a malformed function.
- **L04's report, not taken** (ADR 5753). Marking at build a type 1 shading priced past 512 steps
  a cell made the owner's pi file, drawn whole, read as incomplete; the report belongs where the
  lattice is halved, in `pdf-render`'s contract.
- **Ledger**: §7.10.3's and §12.7.8.3.1's notes say what is; every touched row stays `implemented`.

**Fail first.** Plants reverting `forms_data.rs`, `page_label.rs` and the archive's cut record
failed all five new tests that can fail on them; the `/N` test asserts a refusal that did not
exist before. The B03 plant is 64 × 64 templates, not the audit's 4096 × 4096.

**Gates.** Before `final.sh`: clippy 0 over `-p pdf-syntax -p pdf-colour -p pdf-model -p
pdf-archive`, the six new tests 6 passed, and a conformance run 514 passed, 3 failed — a census
site's reason, this paragraph and a path outside the tree, all three fixed. `final.sh` then runs
fmt, clippy, bins, nextest, rustdoc, conformance, fuzz (`Walk` gained a public method), the release
worker and the corpus over the same set. Its first run failed fmt, rustdoc and the pi file's test,
all three from the L04 report, which was then withdrawn; the second run's statuses are the report's.

**Trap.** A bound per call is no bound when the file names the call's input by reference: B03 and
D05 were both one array named from many places. Bound the unit the file can repeat.

**Left, in order.** (1) D05's `pdf-transform` callers onto `*_within`. (2) 2495-L08's other half:
`Profile::parse` and the colour parsers refuse by budget with `None`, and L04's coarsened lattice
reported from `pdf-render`. (3) Q012's fourteen open
members bottom-up: pdf-syntax's 2490-N07, N08, N10, 2493-Y04, 2490-N13; pdf-colour's 2495-L05, L06,
2491-Q10, 2495-L07; pdf-font's 2492-U09, U10; pdf-model's 2497-D10, 2493-Y05, 2491-Q11.
