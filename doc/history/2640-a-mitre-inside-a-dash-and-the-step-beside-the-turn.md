# 2640 — A mitre inside a dash is drawn, and `22060`'s step is read beside its turn

2026-12-09, `pdf-viewer-lane6`, begun on round 2633's `e43e86980` and rebased onto main `4d005ea8f`.

- **The step A/B (ADR 5269's open half).** The turn walk's own child on `22060` p1, release
  exports of `f03306067` (F) and main `c6a08a80a` (M), F M M F five times, `bounded.sh --lock
  --clock` at `nice` 0, `step` and `turn` from the same children, load beside each. `step` medians
  F 48.7 / M 46.8 (minima 39.6 / 37.7; 6 and 7 of 10 inside the band to 50.9), `turn` 249.3 /
  234.6 (minima 174.5 / 177.8; 2 of 10 each inside 216.3). Nothing separates, so nothing to
  bisect. `step` and `turn` move together child by child (r 0.58), a whole page slower rather
  than a decode; no child ran under the walk's ceiling of 32 (loads 48.6 to 111.4, another lane's
  survey and builds), so there is no quiet reading to set against the band. No band moved.
- **The defect (ADR 5325, `doc/todo/11` item 6).** §8.4.3.6: "corners within dashes shall be
  treated with the current line join style". `render-cpu` declined §8.4.3.5's long mitre under any
  dash pattern, so `tiny-skia`'s stroker bevelled a kept mitre past ratio 90.51 inside a dash. Now
  `draw_long_mitres` cuts the pattern with the dasher `draw_stroked_outline` uses and asks
  `pdf_render::mitre_wedges` of the dashes with the pattern spent; `print-job`'s dashed
  mixed-mitre XPS outline does the same at ratio 1. `render-raster` and `render-gpu` were right.
- **Tests.** `mitre_limit.rs`: `every_backend_draws_the_mitre_inside_a_dash` (`[60 10]`, and
  `[50 10 0 10]` for the zero-length-dash route) fails on the pristine tree — the processor drew
  0.16 of the wedge's 4166.97 device pixels — and passes on all three backends within 0.1%;
  `no_backend_draws_a_mitre_where_a_gap_removes_the_join` is the discriminator. `print-job`'s
  `a_kept_mitre_inside_a_dash_is_drawn_past_the_stroker_s_own_ratio` failed its read-back against
  the fixed oracle before the writer's change, and passes.
- **Ledger.** §8.4.3.5 and §8.4.3.6 `implemented` before and after; §8.4.3.5's note sentence on
  the dashed decline restated and its three tests added.

**Left, in order.** (1) `doc/todo/11` item 9's union clip on the device (`QUORRA_FEEDBACK` 51).
(2) This tree's turn walk missed `issue14415` `turn` 41.44 (to 41.00) and `seventh` 40.17 (to
37.90), and `ContentStreamNoCycleType3insideType3` `seventh` 3184.9 (to 3039.5), and one more it did
not print. The change reaches no device frame (`render-raster` calls no `render-cpu` stroke code)
and puts the processor's new route behind the comparison it already made, so these are not read
as its; an A/B of them is owed. (3) `22060`'s quiet walk, still owed (ADR 5269).

**Gates.** Fixed set `-p render-cpu -p render-raster -p print-job -p pdf-render`: fmt 0; clippy
`-D warnings --all-targets` 0; rustdoc private 0; `pdf-sandbox` bins 0. Nextest `-j 8 --lib --bins
--tests` under `xvfb-run -a` of those and `render-gpu`, `viewer-device`: 1146 of 1146 (the
manifest lists none). No public type changed, so no fuzz check. Launch 0 (49 banded, 0 outside). Turn 101
(above: 36 banded, 33 judged, 4 outside). Conformance 0. After the rebase: fmt, clippy, bins 0,
`mitre_limit` 4 of 4, conformance 0.
