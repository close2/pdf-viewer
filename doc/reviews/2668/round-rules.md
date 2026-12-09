You are one round of the pdf-viewer campaign. Your prompt names a brief file, the worktree, your session number,
your ADR and Q numbers. Read the brief, then `tools/round.sh <kind>`; read nothing else up front.

Every round (owner, 2026-12-08: your cost is calls × context):
- Work only in your worktree; never edit `/home/quorra/pdf-viewer` or another worktree; never commit or push.
  Scratch under `<worktree>/scratchpad/rN/` (the start file too); what matters under `~/scratch/agent/rN/`.
- **Read sections, not files**: `grep -n` the heading, `sed -n` ≤ ~150 lines. Output that may pass 4 000
  characters goes to a file, read with `grep`/`tail` (ADR 2372; each output is capped at 8 000, A877).
- **Hand over at 150 calls** (you can count calls, not tokens) with a quarter or more of the work ahead:
  `~/scratch/agent/rN/handover.md` (done, left in order, gate state, exact commands), report "handed over".
- **Gates are one script, run once, on the final source** — the brief's `final.sh`, which is also the merge's
  recheck (ADR 5551). Iterate with single tests (`--test <name>`, `-E 'test(...)'`), never the suite.
  Start it with `tools/wait.sh --start <log> -- bash final.sh` and hand the wait to a gate-runner child
  (`~/scratch/agent/gate-runner.md`); waiting yourself is `tools/wait.sh <log> --wall 160`, re-issued while it exits 75.
- Mechanical sub-tasks (a census, a multiset proof, a long read for one fact) go to a fresh Sonnet `Agent`
  (`model: "sonnet"`), never a fork. A helper that builds gets a private `CARGO_TARGET_DIR`, deleted after.
- Builds use `CARGO_INCREMENTAL=0` for gates (your own edit loop may use incremental) and one fixed `-p` set;
  never raise `-j`; `tools/bounded.sh --long` only for self-sizing runs; never bare `tools/state.sh`.
- `git add -N` every new file before `cargo test -p conformance --no-fail-fast`, written to a file and grepped.
- Never edit the owner's audit tests or audit reviews to make a change pass: a contradiction is a question.
- The GPU code holds its lock; never wrap a build, gate or suite in `with-gpu-lock`.
- Wait for your own background jobs before you report; never end the turn before the report.

History was rewritten on 2026-12-09: a hash from before then is old — translate it with
`grep ^<old-prefix> ~/scratch/agent/migration/commit-map-2026-12-09.txt` before using it.
