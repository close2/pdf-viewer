# 2456 — The inflater stays zlib-rs, and every unsafe the document process links is named

Round 2456, in `pdf-viewer-lane3` on main at `69716ef07`, took the owner's A1129 as far as the
inflater and option 1's accounting; moving `DCTDecode` into the confined worker is the next round's.
ADRs 4259 and 4260.

- **The failing test first** (ADR 4260): `tools/conformance/tests/unsafe_dependencies.rs` walks
  `pdf-syntax`'s and `pdf-model`'s closure in `Cargo.lock` and `fuzz/Cargo.lock` (members through
  their own `[dependencies]`, so no test dependency counts; 142 packages in each) and failed on main
  with every one unnamed. `doc/stack.md` now has "The `unsafe` the document process links": a table
  of the 79 that carry `unsafe`, grouped by what reaches them, each row with its ADR, and a list of
  the 63 that carry none. Where the source is unpacked the sweep scans it (comments and literals
  blanked) and fails a package on the wrong side; it prints each count, and stack.md writes none.
  Planted: `zlib-rs` dropped from its row was named unlisted in both locks; `zlib-rs` moved to the
  "none" list was named with its 462 lines. A line-by-line `//` scanner miscounted five packages
  that forbid `unsafe` in strings and `/*!` blocks, and the calibration holds each shape.
- **The microbenchmark** (`crates/pdf-syntax/examples/inflate_bench.rs`): the launch documents and
  42 in-tree fixtures, 6293 Flate streams, 214 MB out; both builds print the same output hash.
  Twelve alternated runs of five passes in one clock hold: `zlib-rs` median 343 ms (623 MB/s),
  `miniz_oxide` 498 ms (429 MB/s).
- **The launch A/B**: twelve alternated runs plus one top-up. Eight counted figures leave their
  bands on `miniz_oxide`, five up (AN001 open +16 %, frame +10.7 %; bug1815476 open +14.7 %, frame
  +3.2 %, open allocation) and three down (WTPDF open −7.5 %, ISO open −6.3 %, frame −1.7 %); every
  `zlib-rs` run is inside all 37. Clocks at load 13 to 39 do not separate them.
- **The turn A/B**: four runs, A B B A, eight to twelve minutes each, so two of each rather than
  six; all 36 figures inside their bands on both; `personwithdog.pdf` turns about 13 % slower on
  `miniz_oxide` in both its runs, the rest overlap.
- **The decision** (ADR 4259): keep `flate2` on `zlib-rs` as a measured, accounted exception; the
  `Cargo.toml` comment that said it "costs no safety" now says what was measured.

**Gates.** Over `-p pdf-syntax -p conformance` (an example and a test file; no library changed, so no
reverse dependent builds differently): fmt 0, clippy `-D warnings --all-targets` 0, `pdf-sandbox
--bins` 0, nextest `--lib --bins --tests` under `xvfb-run -a` 0 (978 of 978), rustdoc 0, `cargo test
-p conformance` 0 (493 passed). `tools/state.sh --round 2456 launch` 0 (0 of 37 outside).

Left: the turn A/B to six runs each, an hour's hold at eight to twelve minutes a run; the clocked
launch A/B likewise, on a machine quiet enough for the gate to judge its clocks; A1129's option 2,
`zune-jpeg` into `pdf-sandbox`'s worker, which takes its row out of the table's first group.
