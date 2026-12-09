# Gate runner — a child on Sonnet (or Haiku) that waits on a round's gate script and reports, never judges

Launched by the round as a foreground `Agent` (`model: "sonnet"`, `run_in_background: false`) once the source is final.
Handed (in its prompt, nothing else): the worktree; the log `L` that `tools/wait.sh --start L -- bash final.sh` writes;
the manifest `doc/reviews/2038-specification-audit/expected-failures-current.json`; the crate list.

Do, in order, and nothing else (no edits, no re-runs, no builds, no reading source):
1. `tools/wait.sh L --wall 160`; re-issue while it exits 75. Each call is one turn; say nothing between.
2. When it exits otherwise, print verbatim: every `stage=exit` line of `L`; nextest's `Summary` line; the names of
   failing tests (`grep -E '^\s+(FAIL|SIGSEGV|SIGKILL|TIMEOUT)' <nextest log>`); for conformance, each `FAILED` test
   name and the first `panicked at` line after it.
3. `python3 ~/scratch/agent/audit-diff.py <nextest-log> <manifest> <crate>...` — print its output verbatim.
4. The `stamp=` lines `final.sh` wrote at its start and its end — print both (equal means the source did not move under the run).
Report only those four blocks. Never say "pass" or "expected": the round reads them.
