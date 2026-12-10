# 2682 — Clause 8's first fourteen settled rows read again, and CI's print-start band taken over four runs

2026-12-10, `pdf-viewer-lane7` on branch `round-2682` (4fb3220d2, `main`).

**The order.** `reading_order -- 7 8 9 11`, resumed from §8.1: ranks 20 to 33, one commit (252f5b455), each
clause read in the PDF and its note checked against the code. §8.9 (rank 34, the same commit) was read and is
true; its code is round 2681's `image/`, so its row is untouched.

- **Read and true**: §8.6, §8.9.
- **§8.1**: "the two rasterisers" is three backends, and clause 10 is not the display list's boundary — black
  generation and transfer are read before the list is built.
- **§8.2**: "Table 32" does not exist (Figure 9, Table 50); a quotation the clause does not contain; its test was a
  §8.5.2 one. New `path_construction.rs` test that `BT` without `ET` is reported; disabling the note failed it.
- **§8.3, §8.3.1, §8.3.2.1, §8.3.2.5**: `Transform` and `TargetSpec` are `geom.rs`'s and `backend.rs`'s, not
  `lib.rs`'s; §8.3.1 does not say the spaces are related by matrices (§8.3.2.1 does), and `Transform` is not the
  only geometry type crossing a crate; §8.3.2.1 defines a space, and names none.
- **§8.3.2**: the subclauses start at §8.3.2.1. **§8.3.2.2**: three backends; `render-raster`'s agreement test named.
- **§8.3.2.3**: "every sentence of it is in `page.rs`" — none of the three quoted sentences is there.
- **§8.3.3**: new test that `0 1 -1 0 e f cm` turns the axes counter-clockwise; swapping `b` and `c` in the
  interpreter's `cm` failed it. `doc/md/` keeps this minus sign (it splits `rc` into `r c`).
- **§8.6.1**: `to_rgb` is one of three conversions, not "the one route". **§8.6.2**: both quotations are other
  clauses' (Table 51, the per-space range rules); its test is the clause's image rule exactly, now said.
- **§8.6.3**: `Separation` and `DeviceN` share one arm, `ICCBased` is two; the `CalCMYK` unit test named.

No status moved. **The band** (A2153, ADR 5661): `github-windows-latest` is rule 3 over the eight warm starts of
runs 48170096597, 48196934793, 48267884990 and 48288009995 — profile 0.32 .. 0.61, created 1.56 .. 3.09, hello
2.71 .. 5.46; the floors are 48288009995's faster runner, the ceilings unchanged.

**Gates.** `final.sh` over `pdf-model` and `print-windows`, with `platform-check --lint x86_64-pc-windows-gnu`
added for `pdf-model`'s tests: fmt 0, clippy 0, bins 0, nextest 0 (3544 run, 3544 passed; `audit-diff.py`:
failed 0, expected 0), rustdoc 0, platform 0. Conformance failed this paragraph alone, and is 0 after it.

**Left, in order.** (1) `reading_order -- 7 8 9 11` from §7.2 (bdc44c2cc); §8.6 and §8.9, read true, keep their ranks. (2) §8.9 once round 2681's
`image/` is merged. (3) `render-cpu`'s and `pdf-transform`'s §8.9.5 unit-square citations, after rounds 2670 and 2677.
