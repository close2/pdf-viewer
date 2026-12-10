# 2678 — The reading order is a program, and twenty-three more settled rows were read: sixteen notes were wrong

2026-12-09, `pdf-viewer-lane7` on branch `round-2678` (6efa2ad21, `main`).

**The order.** `cargo run -q -p conformance --bin reading_order [-- 7 8 9 11]` is round 2674's script as a
program (ADR 5629): rows ranked by the commit that last wrote each `note = ` line. A reading that changes
nothing leaves no commit, so a round resumes by clause, never by rank; `doc/todo/01` gains it as sweep 28.

**Rows, oldest note first** (the clause read in the PDF, not only `doc/md/`):

- **Read and true**: §8.5.2, §8.5.3, §8.7.1, §8.7.4.5.1, §7.7.3, §7.8; §7.8.1's `code` gains `content/run.rs`.
- **§8.4.3**: "six parameters" — §8.4.3.1 is the introduction and five parameters follow.
- **§8.5.2.2**: "either rasteriser" is three backends. New `pdf-font` unit test pins the quadratic's elevation to
  the cubic; elevating by a half instead of two-thirds failed it.
- **§8.7.4, §8.7.4.5**: "on both backends" — three, and vello's `render-gpu` refuses Type 1 by name. The rows now
  name `the_gpu_refuses_a_sampled_shading_by_name` and `cpu_and_quorra_agree_on_a_sampled_shading`.
- **§7.7.1**: "§7.5.5's recovery" — the standard states none; finding the `/Catalog` by scan is this reader's.
  New `robustness.rs` test; disabling `find_catalog_by_scan` failed it.
- **§9.6.1**: the descriptor exception omitted Type 0 and "in non-tagged" documents. **§9.6.2.3**: "`/Subtype` is
  not consulted" — four readers consult it, each asking `MMType1` what it asks `Type1`, and the fourteen read `Type1` alone.
- **§7.9.1**: a quotation missing "object" (under `--bin quotations`' five-word floor). **§9.2.1**: a quotation
  ISO 32000-2 does not contain; replaced by the clause's own two sentences. **§9.2**: "§9.2.2's font
  dictionaries" — §9.2.2 is showing text. **§9.2.3**: three effects, not two; Type 3 is not a third route.
- **§11.1**: "an *extension* of the opaque one" is not this clause's; its consequence is "need not implement these
  exactly provided the results are equivalent". **§11.3**: three backends, with both comparison tests named.
  **§11.3.1**: `Command::Group` carries more than a command list. **§11.3.5.1**: the Normal rule is §11.6.3's.
  **§11.3.8**: summarises §11.3.1 to §11.3.7 and states no group case.

No status moved. **The sweep**: nineteen comments outside `render-cpu` and `pdf-transform` cited §8.9.5 or
§8.9.5.x for the unit square and now cite §8.9.4; `mask_grid.rs`'s line 20 already says it is not §8.9.5.1.

**Gates.** `final.sh` over eleven crates (`conformance`, `pdf-syntax`, `pdf-font`, `pdf-model`, `pdf-render`, the three
renderers' and `raster-scene`, `viewer-host`, `viewer-ui`): fmt 0, bins 0 (with `pdf-transform`'s worker: trap 10
failed four archiving tests on the first run), nextest 100 (7169 run, 1 failed: this paragraph; `audit-diff.py`:
expected 0), rustdoc 0, ledger 0, platform 0. Clippy 101 is `navigational_direction.rs`'s unfulfilled
`expect(clippy::expect_used)`, untouched since 9f1acc10f: `clippy.toml` allows `expect` in tests; `--keep-going` finds nothing else. Conformance failed this paragraph and
`a_body_past_its_processor_time_is_named` under load; it passes alone, and conformance is 0 after this paragraph.

**Left, in order.** (1) The blame order from §8.1 on (`reading_order -- 7 8 9 11`; §8.1 to §8.6.x share one
commit). (2) `render-cpu`'s and `pdf-transform`'s §8.9.5 unit-square citations, after rounds 2670 and 2677.
