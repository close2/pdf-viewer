# 2630 — A closed confined window lets its device go, and the exit SIGSEGV is attributed

2026-12-08, `pdf-viewer-lane5`, branch `round-2630` on round 2626 (`1e276b4fe`) over main `02b2648a9`.

- **The exit `SIGSEGV` (ADR 5245)**: `page_one_s_marks_are_drawn_on_the_graphics_device` was looped on
  the RX 580. Main died in 21 of 300 runs (and once of `SIGABRT`, heap corruption); round 2626 in 14 of
  200. So the defect is older than the accessibility bridge. In all 37 cores the main thread is in
  `__run_exit_handlers` (libgallium) and `raster-warm-up` is in `warm_compute_lane`: the device was never
  dropped, so it never joined the thread compiling its compute lane. The window's `Rc` sits in the
  strip's `documents`, a cycle only a close breaks, and the test never closed it. Now the strip's
  `close-request` drops every lane it holds, and the test closes its window and asserts that the lane is gone.
  Afterwards: 300 of 300 alone and 300 of 300 beside twelve busy loops, with no crash. Planted (the
  document's lane not taken at the close): the assertion fails.
- **Printing's open question answered**: GTK 4.18.6's source (`gtkprintoperation.c`,
  `gtkprintoperation-unix.c`) shows a job cancelled from a deferred first `draw-page` spools nothing,
  provided `draw_page_finish` follows `cancel`. `doc/todo/15` row 1 says so. No GTK run settled it:
  `PrintOperationAction::Print` found no *Print to File* printer under Xvfb.
- **Printing itself not built**: the round handed over at its context bound; `doc/todo/15` row 1 states its shape.

**Gates.** Over `viewer-gtk`: fmt 0; clippy `-D warnings --all-targets` 0; `pdf-sandbox` and
`viewer-confined` bins 0; nextest `-j 8` under `xvfb-run -a` 105 of 105; `cargo test -p viewer-gtk
--lib` 92 of 92; rustdoc private 0; conformance 0 after `git add -N`.

**Left, in order.** (1) Printing, as todo 15 row 1 states it. (2) The miniatures and the files panel, the
launched hand-over, the import's fetch. (3) Media, scripts, the archival conversion and a fresh
encryption; then `--confined` as the default.

**Trap.** A test that ends while a device it brought up is still alive leaves `main` with the driver's
threads running, and dies in the driver's exit handlers. Drop the device, or close what holds it,
before the test returns.
