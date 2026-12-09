# 2656 — `batch.sh` sees a new path under a shared ignore pattern, and `22060` holds at a quiet hour

2026-12-09, `pdf-viewer-lane6`, on main `d665de280`.

- **The population (ADR 5453).** `git status` names no ignored path, so record 2653's 32 new links
  under `/doc/*.pdf` and `/doc/md/*` missed `commit`'s population and were `git add -f`'d by hand.
  `population` now also takes each ignored untracked path whose matching pattern matches a tracked
  path, except a link `open` or `worktree.sh` made to the main checkout's copy; `commit` stages with
  `-f`; `check` reads `!!` as added. Test
  `commit_takes_a_new_path_under_an_ignore_pattern_that_covers_tracked_links` failed on main's script
  (population 3 of 4, the new link left out) and passes; on this lane the new reader lists nothing.
- **The wording.** `pdf-model`'s `tests/replacement.rs` says the link does not resolve because
  `doc/specs` is not checked out, in place of "is not unpacked".
- **The filter (ADR 5454).** `TURN_WATCH="22060 personwithdog" tools/state.sh turn` keeps every
  figure line of the named rows, inside its band as well as out; unset, the section is unchanged.
- **The A/B (ADR 5455).** Main against `4f2354c46` (old `f03306067`), the walk's `turn_probe` child,
  release, `22060` p1, two holds of 16 an arm, F M M F then M F F M, under `bounded.sh --lock
  --clock --nice 0`, loads 11.2 to 18.7. `turn` medians (minima) F 175.2 (160.0) / M 182.7 (167.3),
  then 173.7 (160.9) / 175.7 (165.8); rank test z −1.92 and −1.24. **No separation**, nothing to
  bisect. `personwithdog` `step` on main first: 98.0 to 104.7, median 100.8 (band to 127.10), so
  record 2652's 132.55 does not recur and no A/B of it is owed.
- **The walk.** `TURN_WATCH="22060 personwithdog" tools/state.sh --round 2656 turn`, load 16 to 13:
  exit 0, 36 judged, 0 outside; `22060` `turn` 185.82 (to 216.30), `step` 41.12; `personwithdog`
  `step` 111.89.
- **Ledger.** No row touched: no clause's code changed. No band moved, no question filed.

**Left, in order.** Nothing of this subject. `22060` and `personwithdog` leave the watch once the
train's next walk holds them too.

**Gates.** fmt and clippy `-D warnings --all-targets` over `-p pdf-model -p conformance` 0;
`pdf-sandbox --bins` 0; rustdoc `-D warnings --document-private-items` 0;
nextest `--lib --bins --tests` 0, 3919/3919; conformance after `git add -N` 0, 513/513.
`expected-failures-current.json` unchanged (it lists none).
