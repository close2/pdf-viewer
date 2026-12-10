# 6263 — A reservation in the reader crates is length arithmetic or read with its bound

Session 2757. Status: **accepted** and **built**. Context: CLAUDE.md principle 3 (explicit memory
budgets); review 2498 R03 (construction C7); ADR 3574 (`repair_census`, the shape this follows);
ADRs 4394 (one allowance type), 5605, 5687, 5806, 5809 and 5810 (the R03 sites fixed one by one).
Code: `tools/conformance/tests/reservation_census.rs` (`READ`, `length_arithmetic`, `census`).
Tests: `every_reservation_is_length_arithmetic_or_read_with_its_bound`,
`the_census_finds_a_planted_reservation_and_passes_a_length`.

## Context

R03's fourteen findings each reserved, copied or decoded up to what a file declares and asked the
bound afterwards. Every site it named is fixed (the queue's line lists them); C7's second half, a
gate that keeps a new one from arriving, was unbuilt. The question the brief put: can a source
scan be exact enough to hold at zero?

## Decision

1. **A site** is `with_capacity(<size>)` or `vec![<value>; <size>]` in `repair_census`'s
   population (`pdf-syntax`, `pdf-model`, `pdf-font`, `xfa-form`, without test code or writers).
2. **Accounted for by syntax** where the size is length arithmetic: `.len()` of something in
   memory, constants and literals, under `saturating_*`, `min`, `max`, `from`, `div_ceil` and
   `+ - * /`. A reservation the size of what was already read is no larger than what was read.
3. **Otherwise by a reading, in a list**: `READ` keys each remaining site by its file and its size
   as written, beside what its reading found — a constant, a length one or two hops away, a
   declared count and the bound asked before (with where), a field whose width is the bound, or
   an output this program writes. Keyed by text, not by line, so an edit elsewhere does not move
   it; an entry no site answers fails as stale.
4. **Held at zero**: a declared count reserved before its bound is not entered, it is fixed. A
   syntax rule cannot tell `count` read from a header from `count` taken from `objects.len()`, so
   the scan alone cannot be exact; with the reading beside each site that is not plainly a length,
   it is exact in the one direction a gate needs — no unread site passes.
5. **A list rather than markers** (where `repair_census` takes markers): a reservation's
   provenance is most often a hop away, so its reading is a sentence about the function rather
   than the line, and the review proposed this gate in the shape of A979's allowlist.

## The reading

The census of this base read 105 sites that are not plainly lengths (the 77 the gate lists, and
writer files the population leaves out): 47 lengths, 42 bounded, 11 written, 5 constants, **no
declared count reserved before a bound**. About 25 of the bounded are a `u16` the file states (a
glyph count, a CFF INDEX count), whose width is the bound: 65 536 elements at most.

## Consequences

- A reservation in another shape (`reserve`, `resize`, `repeat(_).take(n)`) is outside the rule,
  as `repair_census`'s other shapes are outside its own; widening it is the next step if one is
  found.
- An entry is what a person read: a function whose size expression did not change keeps its entry
  whatever else changed in it.
