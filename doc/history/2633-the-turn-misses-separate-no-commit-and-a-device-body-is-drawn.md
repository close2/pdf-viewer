# 2633 — The turn misses separate no commit, and a body under one level is drawn on the device

2026-12-09, `pdf-viewer-lane6`, begun on round 2625's `5082f31aa` and rebased onto main `c6a08a80a`.

- **The misses (ADR 5269).** Last walk that held both rows: round 2588's on `f03306067`, which put
  `DCTDecode` through the worker pool (the train's last pass, `47774d3f`, predates it). A/B of the
  walk's own child, `f03306067` against main, F M M F, `--lock --clock` at `nice` 0, beside other
  lanes and another user's valgrind: `issue12841` medians 278.1 / 219.6 (minima 154.4 / 154.6) at
  load 104–302; `22060` 506.6 / 561.8 at 58–90, then 380.1 / 499.5 (minima 224.6 / 202.5) over ten
  children an arm at 28–316. The lean reverses between holds: nothing separates, nothing to
  bisect. Main's quiet `22060` children read 202.5 and 211.5, inside. But this tree's walk, under
  its ceiling, missed `22060` `turn` 243.2, `seventh` 248.5 and `step` 62.3 (to 50.9) — a `step`
  decodes nothing — and 5 more it did not print. Load on ADR 4910's ~23 ms margin is the reading,
  not yet shown. No band touched, no question filed: nothing says a band is wrong.
- **The defect (ADR 5270, `doc/todo/11`).** §10.7.4, "no shape ever disappears": `render-raster`
  drew nothing for a stroke body at 0.002 and 0.001 of a device pixel, because quorra states the
  exact area and under one level that is no level. Now `thin_line` declines such a body and the
  encode strokes it at `band_substitute_width`, butt-capped, at
  `expressible_coverage(w / W)`, with its caps as marks at `enlarged_mark_at`'s coverage — the
  processor's construction at the processor's boundary. A scene that measured a body keeps the
  thinnest (`MeasuredBodies`) and is rebuilt at a view where it could fall under one level.
- **Test.** `sub_pixel_coverage.rs`'s `a_rule_under_one_level_of_alpha_still_marks_both_rasters`
  (renamed in the ledger): fails on pristine `5082f31aa` (0.002 at 0° on the device), passes here.
- **Ledger.** §10.7.4 `departed` before and after; its note's `render-raster` sentence restated.

**Left, in order.** (1) `doc/todo/11` item 9's union clip on the device (`QUORRA_FEEDBACK` 51).
(2) A turn walk at a quiet hour with every outside line kept, and an A/B of `22060`'s `step`
beside its `turn` (ADR 5269); `issue12841` had no quiet child in either hold.

**Trap.** Two A/B arms' release build directories took the shared quota over 350 GiB mid-gate
(`Disk quota exceeded`); `quota -s` before a second build directory, and delete arms at once.

**Gates.** render-raster: fmt 0; clippy `-D warnings --all-targets` 0 (101 before `encode`'s
split); rustdoc private 0; `pdf-sandbox` bins 0. Nextest `-j 8 --lib --bins --tests`, `xvfb-run -a`,
of render-raster, quorra-draw, viewer-device, -gtk, -qt, -ui: 670 of 671, the one `viewer-gtk`'s
`page_one_s_marks_are_drawn_on_the_graphics_device` SIGSEGV (1 of 3 alone), another lane's, not
this round's; the manifest lists none. No public type changed, so no fuzz. Turn 101 (above). After
the rebase: clippy and bins 0, launch 0 (49 banded, 0 outside), conformance 0 (511 passed).
