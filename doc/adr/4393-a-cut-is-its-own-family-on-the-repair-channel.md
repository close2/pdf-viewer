# 4393 — A cut is its own family on the repair channel

Session 2515. Status: **accepted**. Context: review 2498's construction C5 and entry R10, the
owner's `doc/questions/A1746` (option 1), ADR 3477, `CLAUDE.md` principles 1 and 3.

**The decision.** `pdf_syntax::repair` holds two families on one channel. A `RepairClass` says what
the file broke; a `BoundClass` says where this reader stopped:

- `BoundClass { name, counts, not_read }`: a stable `crate/what-is-bounded` name, the unit and
  scope it counts, and one sentence of what is not read past it.
- `Cut { bound: &'static BoundClass, at: Site, spent, limit }`, `#[must_use]`: one reading that
  ran out, where, how far it asked and the figure.
- `pdf_syntax::bound_classes!` declares a crate's classes as `pub static` items and lists them in
  that crate's `BOUNDS` slice, in a one-line grammar the closing gate reads.
- `Document::record_cut` and `Document::cuts` keep them in the same log as the repairs, keyed by
  bound and site and capped per bound as repairs are (`SITES_KEPT_PER_CLASS`).

**Why one channel and two types.** A validator must hear of a cut, because a verdict over a reading
that stopped early is not a verdict over the file; that is the owner's answer to Q1746. But a cut
is not a departure from ISO 32000-2, and the file may be valid, so it is never a `Repair`. Its
type cannot be given a breach, and ADR 4397 is the validator's side.

**What it replaces, as sites are touched.** The `truncated: bool` fields, the forms `owed`
sentences and fonts' "past a bound" repair classes stay until their sites are touched for their
own reasons; a ported site's cut is recorded and its `not_read` sentence is what its report says.

**Costs.** One log write per cut, on the path a hostile file takes; none on a valid one.
