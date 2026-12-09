# 5549 — A round runs its gates once, and waits in a small context

Session 2668. Status: **proposed** (the orchestrator's to adopt; items 3 and 4 wait on Q2169).
Context: review 2668 (`doc/reviews/2668-what-a-round-reads-and-runs.md`); ADRs 2372, 2462;
reviews 1769, 1814, 2048; A635. Files: `doc/reviews/2668/`.

## Context

A round costs its requests times its context (review 1769). Review 2668 measured rounds 2600–2669:
the fixed first request went from 26.4k tokens to 54.5k when rounds moved from the `round` agent
type to T3 threads; 7.8 % of requests are a wait at a mean context of 212k; and the orchestrator
re-ran a round's gates, in the round's worktree on the same source, after 24 of 46 rounds.

## Decision

1. **The round's final gate run is the merge's recheck.** The orchestrator writes `final.sh` for
   each round (the recheck's stages over the round's `-p` set, with each worker binary those
   crates spawn built first). It stamps `HEAD` and a hash of the uncommitted and untracked source
   at its start and end. The round runs it once, on its final source, and iterates before that with
   single tests. At the merge the orchestrator recomputes the stamp; equal to both, it does not
   re-run; different, it re-runs.
2. **The wait is a child's.** Once `final.sh` is started, the round calls a gate-runner child in the
   foreground on a smaller model, whose brief is `gate-runner.md`: it waits, then copies four blocks
   verbatim (stage exits, nextest's Summary and failing names, `audit-diff.py`'s difference, the
   stamps) and judges nothing. It returns within 50 minutes, "still running" if need be, so the
   parent's one-hour cache never lapses. What a failure means stays the round's to read.
3. **Round threads start with a round's tool set** — Bash, Read, Edit, Write, Grep, Glob, Agent —
   by the agent type or by settings that leave out the connectors and skills (Q2169 item 1).
4. **`CLAUDE.md`'s machine section and the four amendments' text move** to `doc/environment.md` and
   `doc/scope-ratifications.md`, verbatim, if the owner agrees (Q2169 item 2).
5. **The orchestrator's files are split**: every-round rules; habits by kind, read by section; a
   brief template that carries only what is new and points at `final.sh`.

## Consequences

- About $2.6–3 a round of ~$13 if items 1–3 hold (review 2668 §3), and ~30 minutes of the shared
  machine per round the orchestrator would have rechecked.
- A round can no longer trim a stage from its gates; a stage it adds is named in its record.
- The stamp is only as good as the files it hashes: a change outside the worktree (a submodule
  link, the build directory) is not in it, and those are what a recheck re-runs by hand.
- Measured, not assumed: the first round under items 2 and 3 runs `tools/round-tokens.py` on its
  own transcript, and the gate-runner's first request is recorded beside 26.4k and 54.5k.
