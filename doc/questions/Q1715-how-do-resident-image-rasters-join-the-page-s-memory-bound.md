# Q1715 — How do resident image rasters join the page's memory bound?

Source: review 2491, finding `2491-Q04`; CLAUDE.md principle 3; ADRs 1810, 2532 and 2546.
Status: **open**. It is answered when
`A1715-how-do-resident-image-rasters-join-the-page-s-memory-bound.md` exists beside this file.

## Why it needs the owner

`MAX_LIST_BYTES` (2 GiB, half the confined worker) is the one memory bound on an interpretation.
It charges the list, the readback, the presses and the meshes. It leaves image rasters out, and
that exclusion is a written decision (`content/list_budget.rs`). Copies of one image share one
`Arc`, and `MAX_SAMPLES` bounds one image. But a page may draw many distinct images, each up to
2^28 samples ("a gigabyte of RGBA"), and the list keeps every one after the 64 MiB raster cache
evicts it. Four such images from about a megabyte of Flate exceed the worker, which is killed
rather than refusing by name. Undoing a written exclusion is a choice between costs, so it is the
owner's.

## Options

1. **Charge each distinct raster to `MAX_LIST_BYTES` once**, by its `Arc`'s identity, when its
   first `Image` command is made. One bound, as with presses and meshes. A page heavy with
   photographs now shares 2 GiB between its rasters and its list.
2. **A separate resident-raster bound** beside the list's, for example 1 GiB, refused by name as
   its own `Unsupported`. The list keeps its whole 2 GiB, but the worker's 4 GiB must still hold
   both, so the two figures have to be argued together.
3. **Rasters at device resolution only.** Keep no raster larger than the page's pixels, so a
   distinct image costs at most one frame. This is a larger change to the decoder's contract, and
   it does not bound a page of many page-sized images.

## Recommendation

Option 1. It is the shape ADRs 2532 and 2546 already gave presses and meshes. The bound stays
derived from the worker, and a refusal stays one report.

Meanwhile the tree keeps today's behaviour, and review 2491 Q04 stays open.
