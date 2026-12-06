# 2555 — The DCT crossing is timed inside the walk, and three of its stages are removed

2026-12-05, worked in the worktree `pdf-viewer-lane3`, on main at `0625d10a5`. The round took the
step ADR 4563 named next under the owner's `doc/questions/A1727`: time the stages of
`issue12841_reduced.pdf` p1's crossing inside the turn walk's own process, then remove what the
timing shows.

- **The instrument (ADR 4676).** A copy of the tree stamped every stage in the parent and the worker
  in microseconds of one clock, and an environment variable chose the route. The turn walk's own
  child ran by hand with the walk's environment (unpinned, 32 threads, five rounds), its arms
  alternated child by child in one clock hold. HEAD's worker route read a call of 150.8 ms against
  63.2 in place, and a turn of 176.7 against 102.0. The copy out was 49.3 of it, the two mappings
  7.7 and 8.2, the unmapping and answer 5.2, and the request 6.8.
- **The gap.** ADR 4561's probe read 78.3 in place and 115.4 through the worker. Inside the walk, in
  place was 15 to 33 ms quicker, and the copy out cost 8 to 33 ms more, because it took the fresh
  destination's faults (49.3 at a load of about 30). A hold at four threads did not reproduce the
  probe's 37 (copy out 20.5 against 31.5 at 32 threads, but in place 44.9 against 45.5).
- **Removed (ADRs 4673 to 4675).** The destination is faulted in while the worker decodes (copy out
  49.3 → 13.8). The parent's view of a kept region is kept with it (7.7 → 0). The worker keeps its
  mapping of the kept region, and the parent names the region rather than sending it while the length
  matches, through two new request flags (map 7.5 → 0, unmap and answer 5.0 → 0.06). The call fell to
  100.4 and the turn to 138.8.
- **Decision.** `pdf-model` keeps `decode_in_place`, and no band moves. `issue12841` came inside its
  band through the worker (138.8 against 152.4), but `22060` read about 379 through the worker
  against about 152 in place, and its band ends at 216.3. Its frames queue through one worker.
- **Trap 13, kept.** The new test of a held region first used two fixtures of one size, and its own
  premise check (`assert_ne!` of the two grids) failed it. A planted wrong held length failed it too.
- **Trap.** `git add -N` given a glob that names a file not yet written adds nothing at all. The
  first conformance run therefore read none of the new ADRs and had to run again.

**Gates.** Over `pdf-sandbox` (the one crate touched): fmt 0, clippy `-D warnings --all-targets` 0,
the Windows lint 0, the worker bins 0, rustdoc `-D warnings --document-private-items` 0. Nextest `-j 8`
`--lib --bins --tests` of `pdf-sandbox`, `pdf-model`, `render-raster`, `print-job` and
`confined-transport` ran 3 719 tests with 1 failure, the new test's premise. Fixed, `pdf-sandbox`'s 122
passed again. No public type changed, so the fuzz check was not owed. Conformance passed
with the new files intent-added. `state.sh launch` passed with every figure banded, and `state.sh turn`
passed with 36 of 36 figures judged and none outside.
