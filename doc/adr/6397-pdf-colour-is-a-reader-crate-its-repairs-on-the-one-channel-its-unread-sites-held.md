# 6397 — `pdf-colour` is a reader crate: its repairs on the one channel, its unread sites held

Session 2774. Status: **accepted**. Context: CLAUDE.md principle 1; ADR 3477 (one channel), ADR
3565 (`pdf-font` records its own classes), ADR 3574 and ADR 3792 (the census and its ratchet), ADR
4393 (bounds on the channel); review 2315 finding E02. Code: `pdf_colour::repair`;
`tools/conformance/tests/repair_census.rs` (`CRATES`, `CENSUSED`, `HELD`) and `repair_classes.rs`
(`DECLARERS`); `pdf_archive::repairs::MAPPING`.

## Context

ADR 3477 named three reader crates — `pdf-syntax`, `pdf-model`, `pdf-font` — and the census and the
closing gate read those three. `pdf-colour` reads document objects itself through the
`pdf_syntax::Document` it is handed: shading dictionaries and their `/Coords`, `/Domain` and
`/Matrix`, functions (§7.10), colour spaces (§8.6), ICC profiles, transfer and black-generation
functions. Its 293 sites of the census's three shapes, in 27 files, were read by no gate, and E03 —
a shading `/Matrix` filtered to its numbers — was a repair among them that no log heard of. The
crate is on the channel already for its bounds: `bound_classes!` in `function.rs` and `icc.rs`
record cuts on the document (ADR 4393).

## Decision

1. **`pdf-colour` is a reader crate of ADR 3477.** It declares its classes in `pdf_colour::repair`,
   in the `colour/` family its bounds carry, and lists them in `CLASSES`; the closing gate's
   `DECLARERS`, `pdf-archive`'s `MAPPING` and the census's `CRATES` read the slice as they read the
   other three.
2. **Who records.** A reader of the crate that repairs an object it reads on its own account — a
   shading's dictionary, a function, a colour space — records the class on the document it was
   handed, at that object, where it makes the repair: the viewer, the validator and the print path
   all build shadings and parse spaces, and a repair that only a return value carried would reach
   the log from those callers that remembered it (ADR 3565's argument for fonts). A function that
   parses one entry *for a caller that owns the dictionary* returns a typed refusal instead, and the
   caller records its own class at its own site, as `pdf_syntax`'s lexer hands its repairs to whoever
   placed the bytes. ADR 6398 is the first of each: `colour/shading-matrix-malformed` recorded by
   the shading's reader, `matrix_of`'s `MatrixNotSixNumbers` recorded by `pdf-model`'s interpreter.
   A channel of the crate's own was not taken: one channel is ADR 3477's whole point, and the crate
   holds the document already.
3. **The census reads the crate, and holds its unread sites.** `CENSUSED` gains `pdf-colour`; its
   293 sites, in 27 files, enter `HELD` at their counts — a file above its count fails (a new
   default arrived silent), one below it fails until the count is lowered with the change that read
   them (ADR 3574's ratchet). A test keeps `HELD` to the files that entered the census unread (this
   crate's, and ADR 6399's), each a file of the tree and none at zero; at zero the table is deleted,
   as ADR 3792 deleted the first.

## Consequences

- Re-entering a table is the cost ADR 3777 named — a line a round could add. It is bounded by the
  test that names which files may stand in it, and by review; reading 293 sites in the round that
  placed the crate would have been that round's whole work.
- The reading rounds that follow take `HELD`'s files in turn — `function.rs` (100) and `icc.rs` (61)
  the largest — marking or classing each site, and lowering the count with the change.
- A class this crate logs while a page is drawn reaches the validator on the terms of the
  interpreter's own tolerances (ADR 3575): the survey does not draw (ADR 3542), so a check finds it
  where the page was drawn from the same document first.
- A default in another shape — a `filter_map`, a `match` arm, an `if let … else` — stays outside
  the census's grep here as in the other crates; E03 was one.
