# 3941 — An interpretation runs on a thread of its own, never as an item of rayon's pool

Session 2328. Status: **accepted**. Context: review 2317's C01; ADRs 0793 (the depth bound is a
bound on stack), 3912 (the read-corpus walk's overflow); CLAUDE.md principles 2 and 3.

## The finding, settled

`MAX_FORM_DEPTH`'s argument (`content.rs`) counts one interpretation, and the rasterisation after
it, per 2 MiB stack. A rayon pool thread that waits on nested work runs queued jobs on top of the
waiting frame; where pages or documents were the items of a pool's `par_iter`, the next item's
whole interpretation could stack on the first. `pdf-transform/tests/nested_pools.rs` settles it:
64 pages, each 60 forms deep ending in a transparency group drawing a JPEG of its own, on a
two-thread global pool. On main, at 256 MiB the outputs of one thread were opened **18 485 648
bytes** apart (pages stacked on pages), and at 2 MiB the child died of `stack overflow`. The JPEG
is the trigger: the DCT decode runs `rayon::yield_now` from a pool thread while its bands decode.
That is ADR 3912's chain, and its hypothesis holds.

## Decision

`pdf_model::own_threads::map` runs items on scoped threads of a stated `STACK` (2 MiB), each taking
the next untaken item, answers in order. A nested region entered from a thread that is not the
pool's blocks (rayon injects and waits on a latch; `hear` and the DCT decode ask
`current_thread_index`), so each such thread holds one item and the depth argument holds as written.
`pdf-transform`'s render plan, `pdf-vfs`'s `read_corpus` walk and `safedocs survey` use it; the
transform worker's address-space reservation counts the page threads' stacks.

A caller that is itself a pool thread does not block in `map`: it runs the pool's queued work until
its threads end. Blocking there deadlocks a pool every thread of which is in `map` (an outer
`par_iter` over documents, each applying a render plan), because the items' nested work is queued
on that pool. What the helping thread can find is nested work or another caller's wait, never an
item, so what stacks on it is small frames, not interpretations.

## Cost

One thread started per item thread per call — tens of microseconds against a page. The viewer's
render thread and the confined viewer worker are not pool threads and do not change; turn and
launch were measured (the record).

## Not done here

ADR 3942: a divided page's pieces still run on the pool. The corpus tests in `pdf-model`,
`viewer-core` and `pdf-transform` that interpret inside a `par_iter` (2317's census) keep it; each
is a test whose depth is bounded by its own population, and each is converted when its walk is next
touched.
