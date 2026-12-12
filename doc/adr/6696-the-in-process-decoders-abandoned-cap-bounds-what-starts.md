# 6696 — The in-process decoder's abandoned cap bounds what starts, not what is already running

Session 2811. Status: **accepted**, as a deliberate decision with its cost. Context: CLAUDE.md
principles 2 and 3; review 2317 finding C07; ADRs 1447, 3289. Code:
`crates/pdf-sandbox/src/in_process.rs` (`MAX_ABANDONED`, `on_a_kept_thread`, `abandon`).

## Context

`on_a_kept_thread` checks `ABANDONED >= MAX_ABANDONED` as a decode starts and counts an abandoned one
only when it overruns. Decodes started together all pass the check, so as many as were waiting at once
can be abandoned: the most left running is `MAX_ABANDONED - 1` plus the callers waiting together. The
premise held. The finding's change is to reserve a slot with `fetch_update` before the work starts and
release it on completion.

## Decision

**The reservation is not made**, because of who calls this path. `run_here_within` decodes every
page's `DCTDecode` image on `rayon`'s pool (ADR 3289), so a slot held from start to finish would cap
every in-process decode — a page's ordinary JPEGs — at two at a time and refuse the third with
`TooManyOverran` though nothing overran: a page drawn wrong to bound a cost no ordinary page pays.
The two other places the check could become exact are worse: a caller that finds no slot free when its
decode overruns could only keep waiting, and a decode that never ends (ADR 1447's T.88 loop) would
hold its page for ever.

What the cap does is stated where it is defined: it bounds what **starts**. After the decodes that
were already running, every later decode is refused, so a document of hostile images costs at most
`MAX_ABANDONED - 1` plus the pool's width of cores, rather than one per image.

## Consequences

- 2317-C07 stays open on its own terms: the excess is real and bounded by the pool's width. Making it
  exact without refusing ordinary images needs a decoder that can be asked to stop, which neither
  `hayro_jbig2` nor `hayro_jpeg2000` offers.
- No test was added: no behaviour changed; the constant's comment states the bound.
