# 4321 — The decoder worker cuts every frame at its rows

Session 2494. Status: **accepted**. Context: the owner's `doc/questions/A1614`; ADRs 1433 (bands at
restart intervals), 1481 and 1513 (bands at rows, for a frame decoded alone), 4303 (the worker's pool).

## Context

In place, a frame is cut at its rows only when it is decoded alone. Several images decoding at once
already fill the caller's pool, and a second level of bands only queues behind them (ADR 1481). The
request carries that as `alone`, and the worker kept to it. The worker's pool, though, serves one
request at a time. Every frame it decodes is decoded alone. `22060_A1_01_Plans.pdf` draws four
photographs and four `DCTDecode` masks with no restart interval. Each was sent "among others", and so
each was decoded whole on one thread of an idle pool.

## Decision

1. The worker decodes every `DCTDecode` request at its restart intervals, and at the rows an entropy
   pass finds where it has none. It reads nothing more of `alone`. The in-place route still honours
   `alone`, because its pool is shared.
2. A luminance plane, the output a soft mask reads, is cut at its rows on the same terms as a raster.
   The `cut` module's band decode is generic in its channel count, and it already took one channel
   at restart intervals.
