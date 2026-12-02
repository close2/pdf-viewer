# 2462 — The confined forward turn, profiled and cut

2026-12-02, worktree `pdf-viewer-lane5`. ADR 4272's first item: the forward turn's boundary
(+1.3 to +4.4 ms), profiled on the device before any change, then its largest part cut. ADR 4289.

- **The profile.** `examples/confined_against_in_process` now prints a forward turn's parts:
  `turn_handle_ms`, `turn_frame_ms`, `turn_draw_ms`, the codec off the clock, and
  `turn_outlines`/`turn_outlines_held`. One sitting at a load of 10 to 16: the worker's
  interpretation costs what the window's does (+0.1 to +0.35 ms), crossing and decode 0.35 to
  0.67 ms, and the device's draw of the same marks +1.44 (BPC), +1.46 (WTPDF), +2.42 (EC3), +1.55
  (2008) — 53 to 80 % of the boundary. A stateless decode made every shared glyph outline a new
  `Arc`, and `render-raster`'s caches, keyed by address, uploaded them again.
- **The cut.** `display_list::Shared` in `HeldLists`: a decoded outline, image samples or shading
  kind whose bytes equal a live one's earlier decode is handed that `Arc`. Weak entries, pruned
  at every frame's close, so it holds nothing it shares; byte equality, as ADR 0725's whole-list
  test; a list finds only what earlier lists kept. Failing first:
  `a_new_page_finds_the_outlines_and_samples_it_shares_with_the_page_on_hand`; bound:
  `a_shared_outline_nothing_holds_any_longer_decodes_afresh`. Not the protocol reference ADR 4272
  named: it saves only the 0.35 to 0.67 ms crossing and needs both sides kept in step.
- **After.** Outlines the device finds, quickest turn, in process → confined: 83/87 → 83/87
  (2008), 64/140 → 69/122 (EC3), 81/85 → 82/84 (BPC); 0 before. The A/B (two trees alternated,
  six runs, one clock hold, load 11 to 14): `turn_ms`' boundary +1.28 → +1.25 (BPC), +2.60 →
  +1.03 (WTPDF), +3.28 → +1.12 (EC3), +2.05 → +0.77 (2008); the draw's +0.4 to +2.2 → −0.3 to
  −0.65. In band on all three banded rows (11.17, 12.46, 13.85).
- **The open, not cleared.** The after tree's confined `cold_open_ms` read above the before
  tree's (EC3 16.94 → 21.63, out of band), where the change has no path to the open but the before
  arm named its worker by `PDF_VIEW_WORKER` (the old host refuses the new worker's build stamp)
  and the after arm found it beside itself. A noisy four-run check pointed at the lookup and
  cleared nothing. BPC, `bug1815476.pdf`, `opt_demo.pdf`: boundary +0.35 to +0.64, out of band.

Ledger: no row moves; nothing a page draws changes.

**Gates.** Over `-p viewer-confined -p viewer-ui`: fmt 0; clippy `-D warnings --all-targets` 0; workers' `--bins` 0; nextest `--lib --bins --tests`
303 of 303, 2 skipped (0 expected); rustdoc 0; no public type changed, so no fuzz check;
`cargo test -p conformance` 0. The counted launch 0 (37 banded, 0 outside); the turn walk 101:
36 judged, 1 outside, its figure lines not kept by `state.sh`; `render-raster`'s test links neither
changed crate (`cargo tree`), so it cannot be this change, and is not re-run. Left, in order: the open's difference between the trees, both arms naming their worker, on a
quiet machine; the open's own +0.35 to +0.64 ms, profiled as the turn was; then the default switch
(A1128 option 2).
