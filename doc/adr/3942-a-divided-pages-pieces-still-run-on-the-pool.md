# 3942 — A divided page's pieces still run on the pool, and why that waits

Session 2328. Status: **accepted**. Context: ADR 3941; ADRs 1888 and 1894 (the divided read).

## The remaining case

ADR 3941 takes every *page* off rayon's pool. The divided read (`content/divide/pipeline.rs`) still
reads a page's later pieces on the pool, and a piece interprets: forms inside it nest to the depth
bound. A pool thread reading piece *k* that waits on nested work (a JPEG's bands) can run another
queued piece — of this page or of another page drawn at the same time — on top of its frame. The
number is bounded by the pieces queued (`PIECES_PER_THREAD` times the pool), not by one.

## Decision

Not changed in this round. A piece exists only for a page whose stream is at least `DIVIDE_FROM`
(1 MiB) encoded, and the pipeline's whole gain is that pieces run on the pool; moving them to
threads of their own is a change to the launch path's divided read that is measured against
ADR 1894's numbers, not folded into a fix of the outer loops. The instrument for it is
`tests/nested_pools.rs`'s: a page stream past `DIVIDE_FROM` whose pieces each end in a JPEG.

## Reopened when

A round owns the divided read, or a stack overflow is reported from a piece.
