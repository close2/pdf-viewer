# 2625 — A wheel tick over an unchanged view reads nothing, and a notch over a tagged page re-places again

2026-12-08, `pdf-viewer-lane6` on main c27b00e04 with round 2622 (unmerged). `doc/todo/46`.

- **Measured first** (`viewer-core/examples/wheel_cost`, new: a tier-2 host's wheel, a reading
  counted as a render request whose held `Arc<DisplayList>` is not the page's last). On ISO
  32000-2, pages 1, 10, 407, 962 and 1001: a scroll of nothing, a scroll against the top and a
  zoom notch against either bound read **0 of 64** ticks each, ~1 µs. The brief's premise did
  not hold.
- **What did not hold either was ADR 0777's seam**: every notch that changes the magnification
  read its `NoZoom` page whole (64 of 64), because ADR 3285's first reading defers §14.9's
  structure and `first_read`/`interpret_to_draw` dropped every replacement such a reading made.
  With it kept, three quarters of the rest was `open::read` walking the page tree again.
- **Built (ADR 5205)**: `open::Replaceable` keeps the replacement with its reading's `deferred`;
  a reading for marks re-places from any, a whole reading (search, print) only from one that
  deferred nothing; a re-placement takes `OnScreen::object`. Per notch, `perf stat` instructions
  page 10 13.3 M → 4.0 M, 407 9.7 M → 2.0 M, 962 19.8 M → 4.1 M, 1001 15.5 M → 3.2 M; plain
  page 1 unchanged; `wheel_cost` min of five, 407 1.30 ms → 124 µs, 962 2.73 ms → 337 µs.
- **Tests**: `viewer::tests::a_notch_over_a_tagged_no_zoom_page_re_places_and_reads_back_the_structure`
  (fails with the drop planted back) and `a_wheel_tick_over_an_unchanged_view_interprets_nothing`.
- `doc/todo/46` is a priced remainder: what a notch costs is `content::replace` itself.
  Ledger unchanged (§12.5.3 `implemented`).

**Left, in order.** (1) Nothing owed by `doc/todo/46` until `46-the-kernel-floor`'s condition.

**Gates.** viewer-core: fmt 0, rustfmt of the touched files 0, clippy `-D warnings --all-targets`
0, rustdoc private 0; pdf-sandbox, pdf-media-worker and pdf-transform bins 0; nextest `--lib
--bins --tests -j 8` under `xvfb-run -a` of viewer-core and its reverse dependents (viewer-ui,
-gtk, -qt, -ffi, -confined, -host, -accessibility, -device, pdf-transform; print-windows is
Windows-only) 3852 of 3852, the manifest's difference none; viewer-core again after the clippy
fixes 803 of 803; no public type changed, so no fuzz; launch 0 (49 banded, 0 outside); turn 101,
3 of 36 outside (issue12841_reduced turn and seventh, 22060_A1_01_Plans turn) — `render-raster`
does not depend on `viewer-core` (`cargo tree -i`), and the A/B against main (02b2648a9, six alternations a document, load 38–47) does not separate
them: minima 169.6 here against 183.4 ms and 308.7 against 313.6, medians 263 against 235 and 369
against 350;
conformance 0 after `git add -N`.
