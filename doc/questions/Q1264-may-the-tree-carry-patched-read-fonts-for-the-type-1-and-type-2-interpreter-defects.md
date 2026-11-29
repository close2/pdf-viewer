# Q1264 — May the tree carry a patched `read-fonts` for the charstring interpreter's defects?

Source: round 2345, review `doc/reviews/2345-type1-cff-and-font-writing-audit.md`, findings
2345-T01, T02, T04 and T08.

## What is being asked

The tree hands every Type 1 and Type 2 charstring to `read-fonts` 0.44.0. ADR 0006 made that choice,
and the dependency is pinned in step with `skrifa`. Review 2345 found four defects in that
interpreter. Each one changes a glyph's outline, and each has a small reproducer:

- T01: a flex in a seac accent loses the accent's offset.
- T02: Technical Note #5177's arithmetic, storage and conditional operators are not implemented.
- T04: an `endchar` inside a subroutine does not end the glyph.
- T08: the OtherSubrs `pop` protocol is not modelled.

The tree cannot fix any of them in its own code. It can refuse a glyph that reaches one, or carry a
patched interpreter. The tree already has both a precedent and an upstream path:

- A227 carries `zune-jpeg` as a fork under the owner's control, pinned by `rev` with its patches in
  `doc/patches/`. The `hayro` fork is wired the same way.
- ADR 2573 already reported one `read-fonts` issue upstream.

## Options

1. **Report upstream and refuse meanwhile.**
   - Each defect goes to fontations with its reproducer.
   - Until a release carries a fix, the tree refuses a glyph whose charstring reaches the defect,
     naming it. T02's operators and T04's trailing bytes can be detected before evaluation. T01 and
     T08 can be detected only by a walk of the tree's own.
   - The glyph is then drawn as `.notdef`, which is said, rather than drawn wrong.
2. **A fork of `read-fonts` (and `skrifa`, which depends on it) under the owner's control, on
   A227's precedent.**
   - The fork carries the four patches with the tests that need them. It is reported upstream
     first, and retired when a release carries the fixes.
   - It costs more, because `skrifa` and `read-fonts` move together and every upgrade then rebases
     the patches.
   - Recommended only if upstream is slow. Option 1 is recommended first.

## What the tree does meanwhile

It draws the defective outlines silently. A fix round can write the four failing tests and the
upstream reports under either option. Only the carrying of patches waits for this answer.
