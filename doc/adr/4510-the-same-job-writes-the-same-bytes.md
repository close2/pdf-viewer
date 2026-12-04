# 4510 — The same job writes the same bytes

Session 2531. Status: **accepted**. ADR 4428 (check 3), record 2529's finding.

## Context

Record 2529 saw one sample's package at 197 013 to 197 016 bytes over runs of one build. Two
causes. A page's shared outlines were keyed in order of their command count, and outlines of one
count kept the order of the `HashMap` they were collected in, whose keys `RandomState` seeds afresh
for every map, so the resource keys `P0`, `P1`, … fell differently. And each rebuilt font's
obfuscation GUID (section 9.1.7.3) was salted with `GlyphMark::font`, which the interpretation takes
from the font program's address — different in every process, so the obfuscated, then deflated,
font parts differed in size. The first is seen by two writes in one process; only the second
explained the run-to-run sizes once the first was fixed.

## Decision

1. Every order the writer emits is total and a function of the job: the shared outlines are sorted
   by command count and then by their digest (`DefaultHasher::new`, fixed keys); a font's GUID is
   salted with its place in the job, never with an address. No other iteration of a hash map
   reaches the bytes; the ZIP carries 1980-01-01 and no time of its own.
2. `tests/gradients.rs` writes one busy job nine times in one process and asserts the bytes equal
   (with the tiebreak removed it fails); `tests/glyph_runs.rs` writes one line of glyphs under two
   font keys and asserts the bytes equal. The four samples are written twice each, in two processes.

## Consequences

A package can be compared, cached or signed by its bytes, and a change in its size between two
runs of one build is a defect.
