# 2722 — A window's first column is the page's, and a worker is killed in a page that never ends

2026-12-10, `pdf-viewer-lane3`, `round-2722` on main `aff941c74`; ADRs 5981 to 5983, Q2223.

- **`print-windows` (run 48526755682).** Its one gate failure is `start_band`: a warm `profile`
  0.661 ms against 0.32 .. 0.61, with `crates/print-windows` unchanged since 01dd45c78; the probe's
  "printed [255, 255, 255]" lines are a report that read the same there. Q2223 asks the owner.
- **`viewer-gtk`'s breach test (ADR 5981).** Three CI failures (48451507416, 48486115553,
  48526755682), all after `f3d17e5d8` refused a draw before it draws. Each log prints, as the test
  starts, "would composite at least 68719499712 pixels, past … 68719476736": at CI's size the
  fan-out of page-covering fills is refused at once, the worker is idle when killed, the window's
  `busy` is stale across the 300 ms sleep, and an idle worker's death is found at the next batch.
  Both tests premised on a page that will not finish now open `document_with_leaf(40, 2, "f")`,
  which keeps and composites nothing; the sleep is gone. Passed here before (this display keeps the
  old page under the bound): the three logs are the evidence. No bound raised.
- **§7.4.9 and §11.5.3, sentence by sentence (ADR 5982).** Both departures still true and both the
  owner's: 19 (CIEJab) undrawn, its cost CIE 131 and a choice of conditions, no confinement cost
  (A348); the colorimetric `Y` unexecuted, its cost a call site and no measured time (A23). Kept;
  each note gains one sentence saying so.
- **`poppler-57-0`'s window pixels (ADR 5983).** `pdf-model/examples/window_probe.rs` compares a
  window with the page or a wider window, bisects the list (the four-component page's black list
  trimmed with it) and drops chunks: 562 896 commands to two, then to one black rectangle whose
  right edge is at device x 210.4725 — 134 on the page, 135 in a window from 210. `tiny-skia`'s
  rectangle converter states a rectangle clipped to one column from the clipped edge, ADR 2084's
  row finding across. `scan/surface_edge.rs` now gives a column beyond an edge that leaves few
  columns, as it gave a row. **Failed first**: `a_clip_edge_in_a_window_s_first_column.rs`, 1, 5
  and 24 pixels; after, none. The 421 × 298 window: 62 → 10; the 10 left are interior
  (x 535–569, y 324–388), another cause, not read.
- **Trap**: a test whose premise is a page that takes long depends on the window's size through
  every bound that prices the page; a premise of "never finishes" depends on nothing.

**Gates.** `final.sh` once on the final source (stamps equal), `-p viewer-gtk -p pdf-model -p
render-cpu`: fmt 0; clippy 0; worker bins 0; nextest 3 918 of 3 918, audit difference 0 against 0;
conformance 0; corpus 0; raster golden 101 — held 967, moved 7, every one round 2720's seven on
main, none this round's; rustdoc and the Windows lint 101 on the disk quota, not the code, then
0 and 0 re-run as their own script (same source stamp) after this round's 9.5 GB release build went.

**Ledger**: §7.4.9 and §11.5.3 `departed` before and after; §10.7.4 `departed`, its note, code and
tests extended. No owner audit file edited. **Left**: `poppler-57-0`'s 10 interior pixels (the
probe, `--against` a wider window, then `--bisect`); Q2223's answer.
