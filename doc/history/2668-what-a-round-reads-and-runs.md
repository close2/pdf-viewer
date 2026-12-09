# 2668 — What a round reads and runs, measured

2026-12-09, `pdf-viewer-lane7` on branch `round-2668` (c7184748d, `main`).

- **The review** (`doc/reviews/2668-what-a-round-reads-and-runs.md`): 78 round transcripts of
  2600–2669 through `tools/round-tokens.py`, $13.1 and 117 requests a round. The fixed first request
  rose from 26.4k tokens (the `round` agent type) to 54.5k (T3 threads, the whole harness): ~$1.6 a
  round. Waits are 7.8 % of requests at a mean context of 212k. The orchestrator re-ran a round's
  gates on the same source after 24 of 46 rounds (2666: 42 min of gates, then 31 min of recheck).
  The 120k handover rule is not followed (contexts end at a median ~225k); `round-rules.md` and
  `round-habits.md` contradict each other on `--wall`.
- **ADR 5549 (proposed)**: the round's final gate run, stamped by its source's hash, is the merge's
  recheck; the waits go to a gate-runner child on a smaller model that copies results verbatim;
  round threads get a round's tool set; the orchestrator's files split by kind.
- **Q2169** asks the owner: the round threads' tool set, `CLAUDE.md` 33 844 → 27 397 bytes (the
  machine section's long form to `doc/environment.md`, the four amendments' text to
  `doc/scope-ratifications.md`, verbatim), and Sonnet for gate waits.
- **Proposed files** in `doc/reviews/2668/` (the orchestrator's copies worked in `~/scratch/agent/`): `round-rules.md`
  2 994 → 2 362, `round-habits-by-kind.md` 5 287 → 1 939, `round-brief-template.md`,
  `final.sh.template`, `gate-runner.md`, `CLAUDE.md.diff`, `environment.md.diff`.
- **Ledger**: no clause touched; no row changed.

**Gates.** No code changed, so no fmt, clippy, nextest or rustdoc is owed; `cargo test -p
conformance --no-fail-fast` after `git add -N`: 0, after the evidence gate moved the proposals into
the tree (`doc/reviews/2668/`).

**Left, in order.** (1) The owner's answer to Q2169. (2) The orchestrator adopts ADR 5549 items 1, 2
and 5 and measures the next round's first request and waits with `tools/round-tokens.py`.
