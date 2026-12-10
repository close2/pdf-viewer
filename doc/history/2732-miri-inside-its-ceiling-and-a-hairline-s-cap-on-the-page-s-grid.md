# 2732 — Miri inside its ceiling, and a hairline's cap pushed on the page's grid

2026-12-10, `pdf-viewer-lane3`, `round-2732` on main `21b7dd39b`; ADRs 6061 and 6062.

- **`miri (pdf-syntax)` (ADR 6061).** Cancelled at 30 minutes in every full run. Jobs
  149138673227 and 149083585219, timed by the gap between printed results: 154 of 175 tests in
  510 s (LZW pump 283 s, repair log 139 s), then twenty minutes inside `tree.rs`'s walks through
  `shared_leaves`, which reach `MAX_TREE_PAIRS` (2^20) or `MAX_TREE_KEY_BYTES` through 4096
  leaves. Here (`cargo +nightly miri test -p pdf-syntax --lib -- --report-time`) one of them
  passed nine minutes unfinished; the other eighteen unprinted tests took 308 s, 259 of it
  `xref.rs`'s 100 000-record plant. The three bound walks carry `#[cfg_attr(miri, ignore = …)]`
  with the reason (a count bound, not memory; ADR 0450's per-test declination, no `--skip`), and
  the workflow's comment says so. The ceiling stays 30. Whole run here: 155 passed, 20 ignored,
  977 s, with the xref plant scaled while it was tried; that scaling was reverted, because
  `xref.rs` is under two stamped teaching stages and one is lane 7's. Expected on CI: about
  13 minutes.
- **`poppler-57-0`'s ten interior pixels (ADR 6062).** `window_probe` put nine in one group: every
  window right of about x 300 parts from the page and from a 600 × 150 window from (0, 300).
  `--against` that window and `--bisect`: 562 896 commands to one, a stroke 0.103 units long,
  round cap, under `/SA`, which §10.7.5 makes the library's hairline. `tiny-skia`'s `extend_pts`
  adds the cap's push in `f32` at the coordinates it is handed (555.49 on the page, 25.49 in a
  window from 530), rounding it to another unit. `hairline_edge::capped_on_the_grid` makes the
  library's own push on the page's vertices and hands it butt-capped segments; the page drawn
  whole still takes the library's call and is unchanged. **Failed first**:
  `a_short_stroke_in_a_window.rs`, four windows, two pixels each; after, none. The 421 × 298
  window: 10 → 0, the tenth pixel (569, 375) gone with the same change, not bisected alone.
- **Trap**: a probe window's corner is an input. Windows that agree with each other can all part
  from the page; compare against windows whose corners sit at other magnitudes before bisecting.

**Gates.** `final.sh` once on the final source, `-p pdf-syntax -p render-cpu`, stamps equal
(`70b64c9eaa1f2093`): fmt 0; clippy 0; worker bins 0; nextest 0, 853 of 853, audit difference
0 against 0; rustdoc 0; conformance 100, 530 of 531 — `hostile_shapes`
`a_body_past_its_processor_time_is_named` ("400 ms of spinning is past 50 ms") with the load
average at 85, passing 3 of 3 run alone after: a spin timed by the wall got under 50 ms of
processor; nothing here touches it. Re-run with this record added: 531 of 531, 0.

**Ledger**: §10.7.4 `departed` before and after, its note and tests extended. No owner audit
file edited. **Left**: CI's first run of the miri job, to read its time; `xref.rs`'s plant at
1000 records under `cfg!(miri)` when that file is next opened.
