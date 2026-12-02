# 4259 — The inflater stays `zlib-rs`, measured against `miniz_oxide`

Session 2456. Status: **accepted**. Context: `CLAUDE.md` principles 2 and 3; `doc/questions/Q1129` and
the owner's `A1129` ("measure miniz_oxide against zlib-rs on launch_path, turn_path, and the corpus
inflate benchmark (replacing zlib-rs if bands hold, else keeping zlib-rs under option 1
accounting)"); ADR 4019 (zlib-rs 0.6.9's soundness floor); ADR 4260 (the accounting); ADR 1969 (an
A/B taken alternately in one hold). ISO 32000-2 §7.4.4 is the filter; no ledger row moves, since
both backends implement the same RFC 1950/1951 decoding the clause names.

## The decision

`flate2` keeps `features = ["zlib-rs"]`. `miniz_oxide`, which forbids `unsafe`, moves eight of the
launch gate's counted figures out of their bands — five above, three below — and inflates at about
two thirds of `zlib-rs`'s rate; so the owner's condition, "if bands hold", is not met. `zlib-rs`
stays as a measured exception and its `unsafe` is accounted for under option 1: `doc/stack.md`'s
first row of "The `unsafe` the document process links", which the sweep of ADR 4260 holds to the lock.

## How it was measured

One source, two builds: the workspace's one `flate2` line set to `["zlib-rs"]` and to
`["rust_backend"]`, built `--release` (fat LTO) into two target directories, and every binary run
alternately A B B A over six runs of each. Changing the line also drops `zlib-rs` from `Cargo.lock`,
so a switch is a lock change too and the Miri test of ADR 4019 would no longer be the floor.

### The inflate microbenchmark

`crates/pdf-syntax/examples/inflate_bench.rs` inflates every indirect stream whose first filter is
`FlateDecode`, through `pdf_syntax::filter::decode` as a page does, over the six documents of
`doc/checks/launch-path.toml` and the 42 PDF fixtures under `crates/` and `tools/` (no GWG file, and
the bytes are read where they lie, never copied into the tree): 48 files, 6293 streams, 16 988 821
bytes in, 213 886 785 out. Both builds decode every stream whole and print the same hash of every
output byte, `ecc7486d17c688f3`, so the two are compared on identical work. Five timed passes per
run, in milliseconds:

| run | backend | five passes, ms | MB/s out, each pass |
|---|---|---|---|
| 1 | `zlib-rs` | 356.1, 354.6, 360.7, 352.1, 352.9 | 601, 603, 593, 607, 606 |
| 2 | `miniz_oxide` | 517.8, 519.3, 507.3, 521.9, 520.5 | 413, 412, 422, 410, 411 |
| 3 | `miniz_oxide` | 508.0, 527.3, 483.6, 494.5, 477.2 | 421, 406, 442, 433, 448 |
| 4 | `zlib-rs` | 346.0, 341.3, 346.7, 345.3, 336.3 | 618, 627, 617, 619, 636 |
| 5 | `zlib-rs` | 335.5, 340.7, 347.9, 338.5, 336.6 | 637, 628, 615, 632, 635 |
| 6 | `miniz_oxide` | 818.3, 587.6, 497.9, 624.5, 569.5 | 261, 364, 430, 342, 376 |
| 7 | `miniz_oxide` | 479.1, 483.3, 481.7, 491.9, 479.4 | 446, 443, 444, 435, 446 |
| 8 | `zlib-rs` | 343.6, 337.9, 336.0, 342.6, 336.9 | 623, 633, 637, 624, 635 |
| 9 | `zlib-rs` | 372.0, 378.5, 349.7, 338.1, 338.6 | 575, 565, 612, 633, 632 |
| 10 | `miniz_oxide` | 517.2, 498.6, 490.3, 495.3, 479.6 | 414, 429, 436, 432, 446 |
| 11 | `miniz_oxide` | 501.3, 504.5, 490.2, 490.0, 484.4 | 427, 424, 436, 437, 442 |
| 12 | `zlib-rs` | 377.7, 342.9, 345.1, 338.8, 339.2 | 566, 624, 620, 631, 631 |

- `zlib-rs`: 30 passes, median 343.2 ms = 623 MB/s, best 335.5 ms = 637 MB/s, total 10.41 s
- `miniz_oxide`: 30 passes, median 498.2 ms = 429 MB/s, best 477.2 ms = 448 MB/s, total 15.54 s

`miniz_oxide` inflates at 0.69 of `zlib-rs`'s median rate. A first sitting taken while this round's
own release builds ran read the same order (`zlib-rs` 345 to 553 ms a pass, `miniz_oxide` 494 to
1166 ms) and is not quoted.

### The launch gate, counted half

The instruction and byte figures do not depend on the machine's load, so they decide; each moved by
less than 0.02 % between the runs of its build, and the table gives the first run's. Thousands of
instructions in this program:

| document | open, `zlib-rs` | open, `miniz_oxide` | first frame, `zlib-rs` | first frame, `miniz_oxide` |
|---|---|---|---|---|
| `PDF20_AN001-BPC.pdf` | 2179.2 | **2527.7** (+16.0 %) | 10885.0 | **12048.9** (+10.7 %) |
| `Well-Tagged-PDF-WTPDF-1.0.pdf` | 10124.3 | **9368.2** (−7.5 %) | 41291.4 | 41302.2 |
| `ISO_32000-2_sponsored_EC3.pdf` | 54322.7 | **50873.5** (−6.3 %) | 125429.5 | **123286.4** (−1.7 %) |
| `bug1815476.pdf` | 1728.1 | **1982.4** (+14.7 %) | 63782.1 | **65823.2** (+3.2 %) |
| `xfa_filled_imm1344e.pdf` | 284.6 | 284.6 | 3319.6 | 3319.6 |
| `opt_demo.pdf` | 404.1 | 404.1 | 3180.5 | 3180.6 |

Bold is outside the row's band; `bug1815476.pdf`'s open also allocates 0.309 MiB on `miniz_oxide`,
outside 0.200 .. 0.300. What each figure buys: on the two large opens (`WTPDF`, ISO 32000-2),
whose cross-reference and object streams are many and short, `zlib-rs` costs 6 to 8 % more
instructions than `miniz_oxide`; on the two first frames whose page is a few long streams
(`PDF20_AN001`, `bug1815476`) and on their opens, `miniz_oxide` costs 3 to 16 % more, and the
microbenchmark, which is dominated by long streams, says the same at a larger scale. This round
did not attribute the difference by function, so the reading of short against long streams is the
figures' pattern, not a profile's. `xfa_filled` and `opt_demo` are equal on both.

### The launch gate, clock half

Twelve runs of the gate's test binary from each build, alternated in one `--clock` hold (ADR 1969),
without `PDFVIEWER_LAUNCH_CLOCKS`, so each clock is one sample and is printed, not judged. "outside"
counts the figures out of their bands; every `zlib-rs` run is inside all of them, every
`miniz_oxide` run has the eight above (run 2 a ninth, a clock). Run 5 found the binary being relinked
and did not run; run 13, taken after the hold ended, replaced it.

| run | backend | outside | warm open, ms (AN001, WTPDF, ISO, bug1815476, xfa, opt_demo) | first page, ms (same order) |
|---|---|---|---|---|
| 1 | `zlib-rs` | 0 | 1.81, 3.08, 15.70, 1.11, 0.85, 0.88 | 93.9, 113.1, 108.1, 131.5, 96.8, 129.5 |
| 2 | `miniz_oxide` | 9 | 1.41, 4.18, 19.38, 1.33, 1.03, 0.72 | 128.3, 137.6, 172.5, 117.2, 143.3, 132.7 |
| 3 | `miniz_oxide` | 8 | 2.01, 5.65, 15.89, 1.16, 1.24, 0.55 | 125.7, 118.0, 90.5, 111.3, 114.3, 84.3 |
| 4 | `zlib-rs` | 0 | 2.05, 3.17, 24.27, 1.60, 1.00, 0.74 | 108.4, 122.9, 108.4, 125.5, 132.5, 180.4 |
| 5 | `zlib-rs` | did not run (the binary was being relinked) | | |
| 6 | `miniz_oxide` | 8 | 2.66, 4.54, 15.60, 1.24, 1.10, 0.58 | 128.3, 131.3, 147.2, 137.2, 144.9, 112.5 |
| 7 | `miniz_oxide` | 8 | 2.41, 3.35, 17.51, 1.74, 0.80, 1.94 | 100.7, 137.4, 107.1, 116.3, 86.3, 118.1 |
| 8 | `zlib-rs` | 0 | 1.32, 4.15, 24.05, 1.89, 0.61, 0.72 | 90.7, 250.2, 91.9, 109.7, 112.4, 109.5 |
| 9 | `zlib-rs` | 0 | 1.21, 3.13, 20.11, 1.81, 0.78, 1.02 | 109.1, 124.5, 107.6, 124.3, 116.7, 96.0 |
| 10 | `miniz_oxide` | 8 | 1.47, 3.29, 15.14, 1.46, 0.59, 0.52 | 88.4, 107.4, 95.5, 135.7, 85.5, 93.2 |
| 11 | `miniz_oxide` | 8 | 1.41, 5.01, 15.83, 1.71, 0.58, 0.70 | 89.9, 100.9, 91.3, 101.3, 81.9, 86.5 |
| 12 | `zlib-rs` | 0 | 1.40, 3.17, 42.66, 1.11, 0.57, 0.71 | 131.6, 115.5, 249.5, 122.3, 149.9, 94.6 |
| 13 | `zlib-rs` | 0 | 1.32, 3.36, 20.42, 1.78, 0.94, 0.57 | 96.8, 104.2, 103.5, 129.3, 112.8, 91.0 |

The machine's load average was between 13 and 39 throughout, from three other lanes, and the clocks
do not separate the backends: medians of first page are within the spread of either build's runs.
A first sitting with `PDFVIEWER_LAUNCH_CLOCKS` set took 491 s a run and left 34 of its 71 clock
figures not judged for load, so it was stopped after its first run; a clock comparison that this
load would let the gate judge is left to a quiet machine, and the counted half above does not need it.

### The turn path

`render-raster`'s `turn_path` from each build, alternated A B B A in the same hold: each page's
turn in ms, with the turn's interpretation in brackets (`?` where the line printing it took another
shape). A run takes eight to twelve minutes at this load, so the hold was stopped after four runs —
two of each rather than six — to leave the lock to the other lanes.

| page | run 1 zlib-rs | run 2 miniz_oxide | run 3 miniz_oxide | run 4 zlib-rs |
|---|---|---|---|---|
| `ISO_32000-2_sponsored_EC3.pdf p101` | 26.66 (4.91) | 29.59 (4.92) | 27.50 (5.39) | 27.68 (4.73) |
| `personwithdog.pdf p1` | 67.14 (5.14) | 76.81 (7.33) | 79.86 (5.35) | 70.58 (7.55) |
| `issue12841_reduced.pdf p1` | 100.02 (89.44) | 90.11 (79.91) | 94.09 (?) | 95.27 (83.13) |
| `22060_A1_01_Plans.pdf p1` | 154.91 (106.72) | 128.32 (?) | 146.00 (95.04) | 134.47 (92.17) |
| `issue13931.pdf p1` | 95.50 (81.93) | 74.73 (61.41) | 68.70 (?) | 68.60 (56.67) |
| `images.pdf p1` | 122.60 (100.61) | 122.77 (102.75) | 115.40 (?) | 108.84 (88.81) |
| `issue14415.pdf p1` | 36.36 (9.59) | 36.55 (12.08) | 34.61 (8.89) | 35.04 (10.08) |
| `issue19802.pdf p1` | 17.88 (2.27) | 17.74 (2.46) | 17.49 (?) | 17.36 (2.31) |
| `ContentStreamNoCycleType3insideType3.pdf p1` | 2685.97 (9.86) | 2706.95 (?) | 2800.80 (6.90) | 2585.08 (6.64) |
| `bug1743245.pdf p1` | 43.93 (9.28) | 44.29 (10.16) | 46.81 (?) | 43.08 (8.96) |
| `bug1721218_reduced.pdf p1` | 623.12 (173.74) | 594.86 (?) | 602.25 (?) | 607.28 (191.69) |
| `shared-resources.pdf p2` | 1.88 (0.23) | 1.68 (0.20) | 1.84 (?) | 1.80 (?) |

Outside its band, per run: run 1 `zlib-rs` 0 of 36, run 2 `miniz_oxide` 0 of 36, run 3
`miniz_oxide` 0 of 36, run 4 `zlib-rs` 0 of 36.

Every figure of both builds is inside its band. One page separates the backends beyond the spread of
its own runs: `personwithdog.pdf` turns in 76.8 and 79.9 ms on
`miniz_oxide` against 67.1 and 70.6 on `zlib-rs`, about 13 % slower. The rest overlap. On two runs
of each the turn path is not a reason to switch, and its one clear difference points the same way
as the launch gate's.

## Why not move the bands

A band moved to admit a backend's figures is a band moved to make a gate pass (ADR 1969). The
mixed direction is itself the finding: neither decoder is uniformly cheaper, and the documents the
gate holds first-page latency on are the ones `zlib-rs` is faster for.

## Reopening

When `miniz_oxide`'s inflate loop is rewritten, or `zlib-rs` drops below the rate here, run
`inflate_bench` on both builds and the launch gate's counted half again; the switch is one line in
`Cargo.toml` and a lockfile change.
