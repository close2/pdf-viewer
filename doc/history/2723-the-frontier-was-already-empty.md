# 2723 — The frontier was already empty

2026-12-10, `pdf-viewer-lane5` on branch `round-2723` (aa23ab53c, `main` after round 2718).
ADRs 5989 to 5996 unused; Q2224 unused.

**The premise did not hold.** The brief asked for the subclauses of ISO 19005-2 and ISO 19005-4 that
have no sentence-level reading, read bottom-up. `cargo run -p pdf-archive --example frontier` printed
none: every subclause with text in it has a reading. That is 176 subclauses and 572 normative
sentences: 403 carried by a row, 3 on a clarification, a NOTE or the base standard, 32 restated
elsewhere, 39 scoping, and 95 stating no requirement. `coverage.rs`'s module doc already says the
frontier is empty, and `every_subclause_with_text_in_it_has_a_reading` holds it there.

**The denominator was checked instead.** The frontier can only be as complete as `SUBCLAUSES`, so
every numbered heading in `doc/pdfa/`'s two parts was compared with the list in both directions. Each
heading of clause 5, clause 6 and the normative annexes is listed: part 2's A and B, and part 4's A
and B with all their subsections. The only unlisted headings are part 2's C.1 to C.4, which belong to
Annex C. Annex C says *informative* on its title line, and so does Annex D. Part 4 has only those two
annexes. The list is right as it stands, so nothing was added.

**Lane 4 owes nothing.** No row was added or tightened, so the converter's contract did not move.

**Gates.** No crate was touched, so the core gates for touched crates, the `pdf-archive` corpus and
`pdf-archive-convert`'s tests are not owed. This record is the only file added.
Exits: the frontier example 0, before and after. `cargo test -p conformance --no-fail-fast`, run
after `git add -N`, exited 101 on one test, `records`, because this paragraph had no exits yet. After
this edit, the rerun of `records` exited 0.

**Left, in order.** (1) Lane 4's three lines from ADR 5887 (5853, 5854's merge, 5855), carried over
from round 2718. (2) The 13 ruled veraPDF-only rules still wait on veraPDF upstream. (3) A lane-5
round could test the readings' 95 "no rule" sentences against `doc/pdfa/`. The frontier cannot see
them, because a reading counts them as read.
