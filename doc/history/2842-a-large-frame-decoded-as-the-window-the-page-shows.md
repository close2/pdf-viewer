# 2842 — A large frame decoded as the window the page shows

Lane 3, `round-2842` (`main` at `4a9b71d59`). ADR 6941.

**The question (ADR 6758).** `GHOSTSCRIPT-696257-0`'s heap peaked at the decode: `Region::take` copied the
photograph's whole 451 MB frame out of the worker's shared memory before ADR 6757's window replaced it.

**The construction.** The copy takes only the window's rows and columns. Releasing the mapping band by band
would still put the whole frame in the heap, only not twice. The window is the parent's own: at the `Do`
the interpreter hands the decode what the page shows; `visible::asked` places the window with the cut's own
arithmetic and rules; `dispatch::frame_window` asks it only where every paired raster is cut alike (a
`DCTDecode` frame on the dictionary's grid; no `/SMask`; a `/Mask` that is absent, a colour key, or a stencil
on the image's grid, whose plane is cut to the same window). `pdf_sandbox::decode_keeping` never sends it:
`Window::within` places it in the grid the answer was held to, on the parent's side, and `Region::take_rows`
copies those rows. A region made for one answer is mapped without populating it. The picture carries its
place (`Parts::within`) and stays out of the raster cache and the memo.

**Tests first.** `tests/visible_frame.rs`: a 4 608 × 4 096 frame (75.5 MB) under a 16-point crop box,
interpreted in a child under half a frame of heap: it passes, and fails with the window planted out at the
`Do`. With a stencil, the 76 × 68 samples kept equal the whole frame's window decoded and masked, placed where
they lay. `region.rs`: the copy in a kept and a one-answer region, a window past the answer refused.

**Numbers** (`safedocs composited --scale 1`, gates profile, ABBA ×2, cold, load 60–62). Parent `VmHWM`
996–997 → 323–325 MiB, worker 509–512 unchanged; taken 2.02–3.72 against 1.88–2.48 s, drawn 0.29–0.52
against 0.33–0.47 s (not separated from the load); composited pixels equal. Massif: heap peak 583 079 628 →
224 380 112 bytes, now during the draw (two strips' 42 MB premultiplied copies of the window).

**Ledger.** 14.11.2.1 implemented → implemented (code, tests and note name the decode's window).

**Gates.** `final.sh`, 39 packages: fmt 0, clippy 0, bins 0, Windows lint 0 (101 on the first run: two
region-only items unused off Linux, then gated), nextest 0 (9 522 of 9 522; `audit-diff` 0 of an empty
manifest), doc 101 then 0 (`decode()`), conformance 100 then 0 (this paragraph, two census readings, the
walk's stages 1 and 3 re-read and stamped), fuzz 0. Not run: the corpus, `raster_golden`, `drawn_while_read`, `turn_path`, `launch_path`, queued
25 minutes behind round 2841's `launch_path` on the heavy-walk lock and stopped at the wall budget.

**Left, in order.** (1) The strip's premultiplied copy of a command's whole raster (ADR 6941, ADR 6758).
(2) A window under an `/SMask` or a stencil on another grid, decoded whole today. (3) ADR 6734's paired
reduction under a mask.
