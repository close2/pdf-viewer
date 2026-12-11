# 6390 — A font's shown strings are hashed while the walk runs, and sorted once at its end

Session 2773. Status: **accepted**. Context: `CLAUDE.md` "an optimization must be justified by a
benchmark and explained by a comment"; ADR 6181 §2, which measured `note_shown` at a tenth of the
content survey. Code: `pdf_archive::survey`'s `Survey::shown_index` and `undefined_index`,
`Walk::settle_shown`, `note_shown`. Tests: the survey's own (`cargo test -p pdf-archive --lib
survey`), which read `SelectedFont::shown` after a walk.

## Context

`SelectedFont::shown` is a `BTreeMap<Vec<u8>, Replacement>`, and every string a text-showing
operator draws was searched in it. A census over ADR 6085's thirty dearest documents at part 4, on a
copy with counters: 531 774 calls, 2 176 091 strings of 3.4 bytes on average, 1 833 628 found and
342 463 inserted, none over the budget; the map held 3 670 strings on average at a look-up, at most
36 488, and 92 % of look-ups were into a map of 64 or more. Each such search is a few dozen byte
comparisons through `memcmp`. A frame-pointer profile charges `note_shown` 1.28 % of the report
inclusive and `memcmp` 5.42 % on its own; the unwinder charges a leaf's caller's caller, so the
comparisons `note_shown`'s search makes are not inside its 1.28 %.

## Decision

The walk keeps a `HashMap<Vec<u8>, Replacement>` per font — keyed as `Survey::fonts` is, and by
name for the fonts nothing defines — and `Walk::settle_shown` collects each into its font's empty
`shown` tree when the walk is done. A look-up is one hash of a short string and one comparison.
The hash is the standard library's keyed one, because the strings are a document's own and a
predictable hash would let a file choose its collisions.

**What is unchanged**: `SelectedFont` and its public `shown` field, so every reader in this crate and
in the converter; the order of the tree, which is the bytes'; `SHOWN_BUDGET`, spent in the order the
walk meets the strings. The maps sit on `Survey` rather than on `Walk` because an owner audit test
(`annex_q_audit_tests.rs`) builds a `Walk` by its fields; they are empty once the walk returns.

**Measured** as ADR 6181 measured: the part 4 report over the thirty, `perf stat -e instructions:u`
pinned to one core, three runs each: 80 148 630 687, 80 147 578 643 and 80 148 060 242
instructions before, 79 789 342 630, 79 789 006 147 and 79 788 950 806 after — **80.15 G to
79.79 G, −0.45 %**, some 165 instructions a look-up. Short strings compare quickly, so the census's
share overstated what a hash saves; the figure is the size of a change round 2769 also took.
Every report of the 4 385 files at all six targets is byte-identical before and after (1 188 897 lines).

## Consequences

The survey's own work per shown string no longer grows with the font's vocabulary. The tree is built
once per font from a sorted run where it was searched per string; a font with many distinct strings
costs one sort at the end.
