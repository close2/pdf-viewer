# 6309 — A mark's suspicion of overlap is found once per column span

Session 2763. Status: **accepted**. Context: ADR 1819 §5, ADR 1837, ADR 2132, ADR 5365. Clauses:
ISO 32000-2 §8.7.3 (Table 74) and §10.7.4.

## What was found

Round 2755's survey left five documents that did not finish in two minutes. Profiled on this base
(perf on a line-table build, gdb samples), `poppler-94351-0.pdf` spent its time in
`area::suspected_beyond` (ADR 1837), and the decision below lets all five finish. For each region it was asked about, it accumulated every row of the mark *outside*
the region, at the region's width, to learn whether the mark overlaps itself beyond the region.
A tiling pattern hands the clip cache one chain per cell: the painted path, cut to the cell's
`/BBox` (§8.7.3, Table 74). `poppler-94351-0.pdf` fills a 2100 × 2100 pt path with a 7.48 pt
step, which is about 75 000 cells. gdb counted 42 chain builds a second, 24 ms a build, so half
an hour for the page. Each build asked the same question of the same path again.

## The decision

`area::Suspicions` keeps what `suspected_beyond` found of a mark: the first and last device row
where the mark overlaps itself. The key is (path, transform, `region.left`, `region.width`).
`MaskCache` carries it from chain to chain (`Buffers::with_suspicions`, `take_suspicions`). An
overlapping row lies outside a region exactly where the first is above it or the last below it,
so those two numbers answer every later region of the same span.

**Exact, and not a saving with a departure in it** (ADR 5365). `Accumulator::accumulate`
evaluates each row from the edge's device coordinates and the row's own device `y`, so a row's
deposits are the same bits whichever span of rows holds it. The columns are not like that,
because a crossing past the last column folds on to it. That is why the key holds the two numbers
the columns are made of.

**Bounded**, because a page names as many marks and spans as it likes: eight marks of at most
4096 spans each, the oldest mark dropped first. A mark is kept as a copy of its path and compared
whole, so an entry answers only for its own mark. Dropping an entry costs one accumulation and
nothing else.

## Evidence

- `area::tests::a_marks_suspicion_kept_across_regions_is_the_suspicion_found_afresh`: the memo
  against the code it replaced, which the test keeps as its reference, over 172 regions of a
  star that overlaps itself.
- `mask_cache::tests::a_painted_paths_rows_are_accumulated_once_for_each_column_of_cells`.

Both failed first with the memo bypassed, at 2 448 420 and 8 328 096 cells against bounds of
135 296 and 1 632 816. Measured with a release build at four threads, each wall time against more
than 120 s (killed) on main:

| document | wall | peak | ends |
|---|---|---|---|
| `poppler-94351-0` | 19.5 s | 223 MiB | complete |
| `poppler-LINK-250-0` | 22.9 s | 297 MiB | complete |
| `poppler-95362-0` | 41.7 s | 260 MiB | `MAX_TILE_COPIES` |
| `poppler-96728-0`, `poppler-57-0` (one document) | 182.5 s, 164.5 s | 1.6 GiB | `MAX_TILE_COPIES` |

## What is left, and why it is not this decision

Every page finishes now, and the time left is linear. Where each document spends it:

- **`poppler-95362-0`**, one thread, line profile: a tiling cell costs one chain build over the
  painted path, in `MaskCache::compose` → `scan::mask_fill` → `area::fill`. About a quarter goes
  to tracing the path's every edge into the cell's accumulator. About a fifth goes to zeroing
  buffers made afresh for each chain, and a fifth to the walk of the suspect rows
  (`measure_overlapping_rows`). A tenth goes to `read_off`.
- **`poppler-96728-0`**: `scan::mask_fill` 35% and memset 14% over ninety seconds. The first forty
  are spread across groups, blending, `DisplayList::add_clip` and the interpreter, with no site
  above 9%.

So the cost is cells × (edges + cell area), and `MAX_TILE_COPIES` bounds the cells of each tiling
(65 536). Both pages reach that bound. No unbounded or quadratic site is left.

The lever is structural: build a cell's clip from the painted path's coverage of the band, made
once, instead of filling the path again for every cell. That changes how the clip cache composes
a chain whose root repeats, in `mask_cache.rs` and in `scan.rs`, and it owes ADR 5365's
exactness argument.
