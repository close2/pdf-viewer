# 6421 — A four-component page's second half reads back the walks its first half made

Session 2777. Status: **accepted**. ISO 32000-2 §10.7.4 (the area a pixel is covered by, which the
walk measures) and §11.4.7 (a page composited in its blending space, here of four components);
`CLAUDE.md` principles 2 and 4; ADRs 1341 and 1347 (the walk), 6309 (a mark's suspicion kept and
compared whole, the precedent), 6382 (the same page's layers); traps 73 and 13.

## The finding, and the premise that did not hold

The brief's lead was `Accumulator::measure_overlapping_rows`, about a fifth of
`GHOSTSCRIPT-692627-0.pdf`'s draw under its strokes, re-measuring a stroke's rows per band, per dash
or per join. A census of the walk (temporary counters in a release probe, one rayon thread, the page
drawn to completion; not in the tree) found none of the three: 89 618 walked measurements, 89 536 of
them stroke outlines, each in one run of rows (`Region::runs`), a dashed stroke's dashes one outline
and one fill. What repeats is the page: 46 413 of the 89 618 walks had the same outline bits, the same
transform and the same region as one made before. The page composites in four components, so
`draw_shown` draws its chromatic list and then `DisplayList::black`, which `set_blending` states is
the same page with identical geometry, and every mark is measured once in each half. Walking was 12.1 s
of that census run's 30.1 s draw.

## Decision

- **`area::Kept`** holds a walked mark's levels for the other half. `draw_shown` makes one where the
  list has a black half and hands it to both encodes (`encode_in_strips_watched`, `encode_in_strips`),
  each strip's `MaskCache::with_kept` handing it to its `Scratch` and so to `area::Buffers`. `fill` of a
  mark it will walk reads the levels back where they are held, and otherwise measures and keeps them.
- **Exact by construction.** An entry is found by the measurement's whole input — path, transform,
  region, rule and the outline flag, compared bit for bit after a digest narrows the search — and
  `fill` is a function of that input alone. The levels are written as `read_off` writes them, by
  `max` with what the surface holds. To keep them, the region's bytes are set aside and cleared, the
  mark is measured, its levels copied, and what was there put back under them by `max`; a measurement
  that declines leaves the region as it was. One function now names a region's rows on the surface,
  `Region::surface_rows`, and `clear` reads it as the capture does.
- **Only that page** (trap 73): a page drawn once asks for each mark once, and a copy kept there would
  never be read. Groups' and soft masks' own caches are not handed it, and a folding stroke's union
  (`fill_union`) is not kept: their marks are measured in both halves, as before.
- **Bounded**: `KEPT_BUDGET`, 64 MiB, a bound on memory and not a condition — past it a mark is
  measured by both halves.

## Measured

Release probe (the workspace's fat LTO, line tables), one rayon thread, the page drawn to completion,
base (`main` at `09edbfeb4`) and after interleaved run by run:

| run | base draw | after draw | digest | peak RSS base → after |
|---|---|---|---|---|
| 1 | 20.85 s | 17.05 s | `b3634de9b20f1784` both | 500 → 569 MiB |
| 2 | 20.16 s | 17.20 s | `b3634de9b20f1784` both | 498 → 571 MiB |

`a_kept_walk_reads_back_what_measuring_the_mark_writes` holds the read-back to the measurement over a
surface that held levels before, with the walk not made again, and a transform one bit apart measured.

## What this leaves

- The peak's 70 MiB says the budget was spent on this page, so part of the second half still walks;
  a larger bound reads more back for more memory, and the turn and launch gates' memory high-water is
  where a gated four-component page would show either.
- The walk itself stays superlinear in a row's pieces: the census's heaviest mark, 2 660 edges over 9
  rows of 53 columns, walked in 18.7 ms.
- The second half repeats other work over the same geometry — the stroker's outline, the integral of
  every mark not walked — which this does not keep.
