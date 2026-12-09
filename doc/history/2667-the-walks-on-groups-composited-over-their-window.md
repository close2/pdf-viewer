# 2667 — The walks on groups composited over their window, and the branch is not what moved them

2026-12-09, worktree `pdf-viewer-lane3`, branch `round-2667`: `round-2663` (rounds 2657 and 2663,
ADRs 5461, 5462, 5509) rebased onto main `5a6a697ba`, clean. The orchestrator's walks on `round-2663`
at load 22-37 read `shared-resources.pdf` p2 `turn` 2.89, `seventh` 1.56, `step` 22.25 and
`images.pdf` p1 `step` 39.73 outside their bands, and `launch_path`'s `Well-Tagged-PDF-WTPDF-1.0.pdf`
turned back 5.211 (band to 5.180). This round asked whether the branch moved them.

- **The A/B.** Arms: main `5a6a697ba` (a detached worktree, its own build directory, removed after)
  and the rebased branch; release; each figure the walks' own child (`turn_probe`, `launch_probe`
  `page-turn`) run by hand with the walks' environment; six pairs, alternated ABBA; one
  `bounded.sh --lock --clock` hold; load 10.4-14.0 throughout. Minimum / median of six, main → branch:

  | figure | main | branch | band |
  |---|---|---|---|
  | shared-resources p2 turn | 1.64 / 1.79 | 1.73 / 1.79 | 1.40-2.21 |
  | shared-resources p2 seventh | 1.12 / 1.21 | 0.96 / 1.23 | 0.94-1.49 |
  | shared-resources p2 step | 9.48 / 10.37 | 9.93 / 10.92 | 8.85-13.56 |
  | images p1 step | 29.06 / 30.39 | 29.36 / 30.72 | 23.80-37.60 |
  | WTPDF turned back | 3.45 / 3.65 | 3.47 / 4.01 | 3.25-5.18 |

  Every range overlaps the other arm's; no figure separates. The orchestrator's `step` 22.25 was the
  median of three children reading 10.81, 22.25 and 38.43, with 20.61 ms of it `transfer`
  (`encode` 0.06): the read-back waited, not the processor's walk this branch changed.
- **No cause, so no fix**: the branch's code (`render-cpu`'s groups, `least_spend`, `refuses_mark`)
  is not on these frames' cost. Nothing was edited but the records.
- **The walks on the branch**: `turn_path` 36 figures banded, 36 judged, 0 outside (the four rows'
  children at load 14.7-29.6; `shared-resources` p2 1.61 / 1.11 / 10.34, `images` p1 `step` 29.03);
  `launch_path` 83 figures banded, 0 not judged, 0 outside, bring-up 55.3 ms judged (band
  43.9-65.3), WTPDF turned back 4.743, at load 12.0-14.2. Record 2663's Gates and its commit message
  now say so.

**Gates.** No code changed, so tier 1, nextest, rustdoc and `fuzz` are not owed. `turn_path` exit 0
(3 of 3); `launch_path` exit 0 (1 of 1); `cargo test -p conformance --no-fail-fast` exit 0.

**Ledger**: no clause touched. **Left**, in order: record 2657's left 2 and 3 (a surface's first row
cut as the page's; the group buffer's `memset`), as 2663 left them.
