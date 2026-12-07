# 2588 — `DCTDecode` crosses to a pool of confined workers

2026-12-07, worked in the worktree `pdf-viewer-lane4`, on the unmerged stack of rounds 2584, 2583 and
2585. The round took the owner's `doc/questions/A1727` to its last step: build the pool of decoder
workers (`Q1609` construction 3), re-run the A/B, and switch `pdf-model` off `decode_in_place` only
if both rows fit inside their bands.

- **The pool (ADR 4909).** ADR 4563's construction, built again: idle workers and a live count behind
  one mutex and a condition variable, a worker started only for a request that finds every live one
  busy, each confined as the single worker was. Eight for the shared sandbox (never more than the
  caller's rayon threads), derived from `22060`'s four photographs and four masks that the ahead
  budget admits at once. On that page the eight held 214 MiB resident at their peak.
- **The A/B (ADRs 4909, 4910).** ADR 4676's instrument: the turn walk's own child, 32 threads,
  routes and pool size chosen by an environment variable in a copy of the tree, alternated in one
  clock hold. First hold, `22060` `turn` medians: in place 155.0, pool of 8 180.7, of 4 206.3, one
  worker 438.5 (band ends 216.3; `seventh` 216.2, which the pool of 4 missed at 235.8). Second hold,
  six children an arm: `22060` 152.0 in place against 193.6 through the pool, slowest 202.0;
  `issue12841` 103.6 against 128.3, one child of six at 153.2 against 152.4.
- **Switched.** Both rows inside their bands, so `pdf-model` decodes `DCTDecode` through
  `pdf_sandbox::decode`, and `zune-jpeg` meets a document's bytes only in the confined worker.
- **The launch gate (ADR 4911).** 47 of 49 figures inside. The two `frame_kinstructions` floors fell,
  because callgrind does not follow the worker. A function-by-function count of one binary switched
  both ways puts all of the drop in `zune_jpeg`, at the same number of commands. Both bands were
  re-taken by the file's own rule and none was widened.
- **The turn gate.** Every photograph row was inside in the first two walks. Outside: `issue14415`
  `seventh` 37.99 (band ends 37.9), then `turn` 41.54 (41.0) and `seventh` 39.69, and `issue19802`
  `seventh` 24.19 (20.1). An A/B at `nice` 0 (ADR 4910) put both rows' arms together: over twelve
  children `issue14415` read 47.6 in place against 47.2 through the pool, and `issue19802`, which has
  no image, read 24.6 on main against 25.7 on this tree. The switch stays. The walks were run again
  at loads of 30 to 117 and passed, judging 12 and then 3 of 36 figures.
- **Trap.** `tools/wait.sh --until` ends the wait and not the command. A gate chain left running
  after it matched was nearly doubled by a second nextest started beside it.

**Gates.** fmt 0, clippy `-D warnings --all-targets` (`pdf-sandbox`, `pdf-model`) 0, the Windows
lint 0, the worker bins with `pdf-media-worker` and `pdf-transform` 0. Nextest `-j 8` `--lib --bins
--tests` of `pdf-sandbox`, `pdf-model`, `render-raster`, `print-job`, `confined-transport`,
`pdf-transform`, `pdf-jpx-write` and `viewer-core`: 6 275 passed, 0 failed. Rustdoc 0. `state.sh
launch` 101 (two counted floors, re-taken in ADR 4911), then 0 (49 banded, 0 outside). `state.sh
turn` 101 twice, then 0 twice (above).
Conformance passed with the new files intent-added. No public type changed, so the fuzz check was not owed.
