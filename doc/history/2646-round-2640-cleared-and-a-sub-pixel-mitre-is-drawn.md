# 2646 — Round 2640's commit is cleared, and a sub-pixel stroke's mitre is drawn on every backend

2026-12-09, `pdf-viewer-lane6`, on round 2640's `0b001532f` rebased onto main `9500a5158`.

- **The A/B (ADR 5373).** `0595996ad` (F) against its parent `4d005ea8f` (M), arms from `git
  worktree add` with the submodule directories symlinked, the walk's own `turn_probe` child in
  release, F M M F five times on each page under one `bounded.sh --lock --clock --nice 0`, with
  each child's load beside it (4.7 to 179). Median / minimum ms: `issue14415` `turn` 45.1 / 38.7
  against 50.6 / 35.1, `seventh` 46.9 / 38.1 against 43.9 / 36.6; `Type3insideType3` `turn`
  2889.7 / 2282.2 against 2526.0 / 2388.6, `seventh` 2661.3 / 2366.5 against 2537.8 / 2388.6.
  The leans cross, and the commit cannot separate the arms: `turn_path.rs` names no `render_cpu`
  item, `render-cpu` is a dev-dependency there, `print-job` is not linked, and the `pdf-render`
  change is a doc comment. **Cleared**, and no band moved.
- **The fourth miss.** `state.sh`'s turn filter kept only the summary, and the misses reached the
  log through `failure_reasons`, which keeps three lines under a panic (ADR 4749). The filter now
  keeps the gate's own `: OUTSIDE` lines.
- **Item 2 (ADR 5374, `doc/todo/11` item 6's last decline).** "A stroke at or under one device
  pixel … the library draws a hairline, which has no joins at all" was stale. The processor
  declines under one *level* (ADR 1102), not one pixel. Measured at 0.3 to 0.9 device pixels at
  ratio 166.676: the processor and raster put the wedge within 0.41% of its closed form, Vello
  within 20%, and every backend reaches the tip. No shape disappears, so this is a gate and not a
  fix: `mitre_limit.rs`'s `every_backend_draws_the_mitre_of_a_stroke_under_one_device_pixel`
  passed on the tree it was written for. The bullet is struck, and `draw_long_mitres`'s comment
  is restated.
- **Ledger.** §8.4.3.5 `implemented` before and after, with the test and one note sentence added.

**Left, in order.** (1) `doc/todo/11` has no open item a round can take alone. Item 9 waits on
`QUORRA_FEEDBACK` 51, item 4's group blit is the libraries' (section 36), item 2's general case
and item 5 have no witness or a priced rasteriser, and item 7's remainders are priced choices
(ADRs 1359, 1374). (2) `issue14415` on main: this tree's walk judged all 36 figures and missed
its three (`turn` 64.98, `seventh` 58.83, `step` 23.26), and the A/B's children at a load of 32 or
under read 36.9 to 93.7 on either arm. An A/B of main against `47774d3f`, the train's last walk
that held the row, is owed on that page (ADR 5269's shape).

**Gates.** Fixed set `-p render-cpu -p render-raster`: fmt 0; clippy `-D warnings --all-targets`
0; rustdoc private 0; `pdf-sandbox` bins 0. Nextest `-j 8 --lib --bins --tests` under `xvfb-run
-a` of those and `render-gpu`, `viewer-device`: 641 of 641 (the manifest lists none). No public
type changed, so no fuzz check. Conformance 0 (511 passed). Launch 0 (49 banded, 0 outside). Turn
101 (36 banded, 36 judged, 3 outside, every one printed by the new filter).
