# 2433 — A cycle of forms that mark nothing is read once at each depth

Round 2433, in the worktree `pdf-viewer-lane3`, on main at `3cc6acfaa`. It took round 2417's one
remaining `page` fuzz timeout, `2a84c760`. ADR 4167; Q1544 unused.

- **The cause.** The brief read the file as one form drawn twice beside a long comment. Recovery
  reads it otherwise: the page draws `/F Do /G Do`, and `/F` is a `/F Do /F Do` fan-out whose
  sixteenth form misspells `/Resources`, so its `/F` is the page's (Table 93's fallback) and the
  fan-out is a cycle sixteen forms long. ADR 0793 refuses re-entry only at `MAX_FORM_DEPTH`: 2^63
  paths. Found with `perf` (the interpreter, `add_clip` and state clones, no lexing) and confirmed
  by correcting one byte, which took the page to 1.3 ms. `markless.rs` read every form of a cycle
  at every `Do`, and so every form whose reading reaches the bound.
- **The fix** (ADR 4167). A cycle of forms that mark nothing is decided as one, with no bottom,
  its forms answered by the form the scan entered it by. A reading that reaches the bound is read
  once a page per depth and per set of the forms it reaches that are on the chain above it, which is
  all that `run`'s report there asks of the invocation. A form invoked at the bound is always read,
  because its refusal names its label.
- **Tests** in `tests/hostile_budgets.rs`, run on main before the fix: the self-drawing form, the
  fuzz shape and the sixty-five-level fan-out were each killed at 90 s, and pass here in 14 to
  18 ms. The control on two chains passes on main, and it fails with the chain's part of the key
  planted empty. The control on two labels holds the guard at the bound (argued, not planted).
- **Left.** A chain key that differs on exponentially many paths (ADR 4077's time problem), and a
  scan deeper than sixty-five distinct forms, which answers no and is read on every path.

**Fuzz.** The timeout input took 6 ms through the release fuzz binary. The ten-minute run over a
copy of 2417's corpus with that input in it: 0 oom, 0 timeouts, 0 crashes, coverage 9997 to
10149. One slow unit, `a6689d88` (26 KB, a page filling with a pattern, 10.4 s in the release
fuzz binary), is left for a later round.

**Launch.** Counted once on the final source: exit 0, 37 figures banded, 0 outside.

**Gates.** Over `-p pdf-model -p viewer-confined -p conformance`: fmt 0, clippy `-D warnings
--all-targets` 0 (after two lint fixes), rustdoc 0, `cargo build -p pdf-sandbox --bins` 0. Nextest
of pdf-model and 26 reverse dependents: exit 0, 7817 passed, failures 0 against 0
expected. `cargo test -p conformance`: 101 on this record's placeholder
only (`records`), and `--test records` 0 once it was filled.
