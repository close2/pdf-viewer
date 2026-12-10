# 2719 — The last bare walks cut, and the colour layer's refusals named

2026-12-10, `pdf-viewer-lane6` on branch `round-2719` (b17b0028b, `main`). The audit lane:
review 2497's D05 remainder and review 2495's L08.

- **2497-D05** (ADR 5957): the four callers that wrote a tree out from the bare walk take
  `_within` and record the cut on the document's channel. `merge` and `split` carry the entries
  before the cut and warn by tree and bound; the structure update refuses a graft whose `/IDTree`
  or `/ParentTree` is cut, reading the holder's identifiers once; the converter reads a cut
  `/JavaScript` tree as a cut reach. One fixture serves all four: 1 025 keys naming one 64 KiB
  string pass the 64 MiB key-byte bound from a 70 KiB file.
- **2495-L08** (ADR 5958): one reason type, `pdf_colour::refusal::Refusal` (what was refused, the
  bound by name or none, what stood in), from the colour layer to `Unsupported::ColourSpace`,
  which replaces the `Unsupported::Shading` a refused space was noted as. The profile's four bounds
  are cut classes (`colour/icc-*`, listed in `pdf-archive`'s `CUTS`), threaded as an `Overrun`
  beside the parse's `Option`; the function budget's up-front refusal of a wide `/Functions` is a
  cut now, and `FunctionError::Cut` carries it. The reason travels on `Reading` as a sink the
  interpreter drains after a `cs` parse. Only a profile a bound refused is reported: Table 65 makes
  `/Alternate` the space for one this reader does not support, and the owner's
  `icc_alternate_range_spec_audit` holds that page complete (the first run broke it).
- **Q014** (2499-G01 to G04) not reached.
Two tests in `hostile_functions.rs` (round 2685's, not an owner audit file) asserted the old
`Malformed` wording of the function budget; they now assert the bound by name. No owner audit
file edited. No ledger row changed (§7.9.6, §7.9.7, §8.6.5.5, §8.6.6.4 stay `implemented`).

**Plants.** Each D05 test ran against the old call site and failed; both L08 tests ran with
`Reading::reporting_to` dropping its sink and failed (`[]` for the profile, a reason-less note for
the tint transform).

**Gates.** `final.sh` over `-p pdf-colour -p pdf-model -p pdf-archive -p pdf-archive-convert
-p pdf-transform -p viewer-core`, with fuzz, the Windows lint and the corpus gate added: fmt 0, clippy 0, bins 0, nextest 0 (6579 passed, 62 skipped; audit-diff failed 0,
expected 0), rustdoc 0, fuzz 0, Windows lint 0, release worker 0, corpus 0, conformance 100: this
paragraph, then without its figures; filled, and the rerun passes.

**Trap.** A budget can refuse before it charges: the stitching function's width check refused
past `MAX_FUNCTIONS` as `Malformed`, so the cut channel never heard of the finding's own fixture.
Look for the pre-check beside the allowance, not only the allowance.

**Left, in order.** (1) Q014, base layers first. (2) An image's and a shading's colour space parse
without a sink. (3) L05's instruction bound has no bound class. (4) U15's shared Local Subrs.
