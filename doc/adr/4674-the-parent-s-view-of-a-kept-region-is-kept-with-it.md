# 4674 — The parent's view of a kept region is kept with it

Session 2555. Status: **accepted**, built. Context: the owner's `doc/questions/A1727` ("reusable
pre-faulted `memfd`"); ADR 4503 (the kept region); ADR 4676 (the stages timed in the walk).

## Context

ADR 4503 keeps a region of up to 128 MiB for the worker's life, so that its pages are allocated once.
The parent still mapped it again for every answer, with `MAP_POPULATE`, and unmapped it after the
copy. For `issue12841_reduced.pdf`'s eighty megabytes that was 7.7 to 10.3 ms a frame inside the
turn walk's child (ADR 4676), for the same pages of the same object each time.

## Decision

`Region` keeps the parent's read-only view (`inherited_descriptors::shared_mapping::Reader`), made at
the first answer read from it. A kept region is viewed whole, at its capacity, so the view serves
every later answer it can hold. A region of one answer is viewed only as far as that answer reaches,
as before, and is dropped with its view. The copy still goes through a pointer and never a reference
(ADR 4561, decision 2). A worker writing into the region while the parent copies can therefore
change only which of its own bytes arrive, which is ADR 4503's argument unchanged.

## The readings

In the hold of ADR 4673's table, the parent's mapping went from 7.7 ms to 0.00 (median of 15 frames).
In the second hold it went from 9.7 to 0.00.

## Consequences

The parent's address space holds the kept region's capacity mapped between frames, at most 128 MiB
(`region::KEPT`). The memory is the region's and is already held, so this adds no pages, only a
mapping of them.
