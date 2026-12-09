# 2668 — What a round reads and runs, measured, and what it could cost less

Session 2668, 2026-12-09. Asked by the owner: "use one round again, to evaluate, if we can improve
token usage again. Take a look at the files every agent has to read. Can we split them. Evaluate if
we could use sonnet for some tasks (like tests and gate verification). Maybe we can even combine
some test and gate runs." Predecessors: reviews 1769, 1814 and 2048. ADR 5549 states what this
review proposes; Q2169 asks the owner what is the owner's. The proposed files are in
`doc/reviews/2668/`; the orchestrator's copies are what it adopts.

## 1. Measured

Commands, so each figure can be produced again: `python3 -I tools/round-tokens.py <dir>` over a directory of links to the 78 transcripts of rounds
  2600–2669 (made by `doc/reviews/2668/link-transcripts.sh <dir>`); `doc/reviews/2668/reads.py <dir>` for the first request and for the
  results of reads of each required file; `wc -c` and `tools/round.sh --lines` for the files.

**What a round costs.** 78 transcripts, $1 021 at list rates, 9 147 requests: a mean of $13.1 and
117 requests a round; cache reads are most of each. The cost is still requests × context.

**The fixed first request doubled.** Rounds 2600–2609 ran as the `round` agent type
(A635's allowlist, a file in the `.claude` user directory's `agents/`): median first request **26 407 tokens**. Rounds
2610–2669 run as T3 threads under the `.claude.ai` user directory, which has no `agents/`, so they get the
whole harness — every T3 tool schema, the Artifact and Docs connectors, the skills list: median
**54 519 tokens**. The difference, 28.1k tokens, is re-read by every request: 3.3 M tokens, about
**$1.64 a round (12.5 %)**. Of the 54.5k, `CLAUDE.md` is ~9k (33 844 bytes) and the memory index
is now 131 bytes; the rest is the harness.

**What a round is told to read, in bytes** (≈ bytes ÷ 3.7 tokens):

| file | bytes | read per round (transcripts) |
|---|---:|---|
| `CLAUDE.md` (in every request, not read) | 33 844 | — |
| `round-rules.md` | 2 994 | 0.9 |
| `round-habits.md` | 5 287 | 1.0 |
| the brief (mean of 70 `round-26*`; 2668's 7 838) | 6 616 | 1.1 |
| `tools/round.sh <kind>` output | ~2 600 | 1.1 |
| `doc/todo/02` §0 + `environment.md` rules + traps + habits (every round) | 18 444 | 0.3–0.5 each |
| a kind's extra list, whole files | 55 k (writer) – 480 k (archive) | 0.2 |

The repository's every-round list is mostly **not** read (0.3–0.5 reads a round per file), and the
kind lists name whole files of 12–291 kB which rounds open by section if at all. What rounds do
read is the orchestrator's three files, ~15 kB ≈ 4k tokens carried for ~110 requests ≈ $0.22.

**What rounds act on.** The 65 records `doc/history/26*.md` cite trap 335 (3), trap 10 (2), a
handover (3), Sonnet (1); none cites a line of `round-habits.md` by its round. In the transcripts,
the commands that recur are `sed`/`grep`/`cat` (7.3 M, 3.7 M, 2.2 M characters returned), cargo
(12.6 calls a round) and `tools/wait.sh` (22.4 calls a round). Rounds 2650–2667 end at a context of
120k–364k, median ~225k: **the 120k handover rule of 2026-12-08 is not followed**, because a round
cannot see its context; 8 of 78 transcripts are handover continuations.

**Waiting.** 712 of 9 147 requests (7.8 %) were a wait that came back unfinished, at a mean context
of 212k; requests right after a wait are 7.9 % of all context read: about **$1.0–1.3 a round**.

**The gates run twice, or three times.** The orchestrator re-ran a round's gates in the round's own
worktree after it reported in 24 of the 46 rounds 2621–2666 (worked in `~/scratch/agent/`).
Round 2666: its full gates 18:29–19:11 (42 min), a targeted final run 19:12–19:21, the recheck
19:22–19:53 (31 min) on the same source — `fmt`, `clippy`, the bins, nextest, rustdoc and
conformance, each the same command over the same `-p` set as the round's. The recheck exists for a
reason the records show (trap 10's stale workers, a round's run over a subset); the repeat does not.

**Contradictions in the orchestrator's files.** `round-rules.md` says chain `--wall 270`;
`round-habits.md` says above ~170 s the harness backgrounds the call, use `--wall 160`.
`round-habits.md` says "three lanes" (four run) and that `CLAUDE.md`'s 92 GiB is stale (it says 70).

## 2. What the earlier reviews recommended, and what became of it

| review | recommendation | now |
|---|---|---|
| 1769 | a slot inside ~150 calls; hand over past ~200k | in the rules (at 120k); unfollowed, the trigger is invisible |
| 1769 | a read is a range; long output to a file | in the rules; `sed` is still the largest class of result |
| 1769, 1814 | an allowlisted `round` agent type | registered (A635), used by 2600–2609, **lost** with the move to T3 threads |
| 1769 | mechanical sub-tasks to Sonnet | in the rules; one record of 65 names one |
| 1814 | the orchestrator tells a round past 200k to hand over | not built |
| 1814 | conformance once, `--test` while iterating | followed |
| 1814 | `round.sh` stops listing `CLAUDE.md` | done |
| 2048 | the brief carries only what is new; habits into `doc/habits/every-round.md` | not done: `round-habits.md` 5.3 kB carries them, briefs 6.6 kB |
| 2048 | `--wall 160` | in the habits; contradicted by the rules' `--wall 270` |
| 2048 | `sccache`, link-time compression, incremental in a round's loop | done |

## 3. Proposals, ranked by tokens saved per round

| # | proposal | saved a round | risk |
|---|---|---|---|
| 1 | round threads get the small tool set again (§3.1) | ~28k a request; **~$1.6** | none to quality; the owner's harness setting (Q2169 item 1) |
| 2 | a gate-runner child on Sonnet waits on the gate script (§3.2) | **~$0.9–1.2** | a misread failure; cache rewrite if a child outlives the hour |
| 3 | the round's one final gate run **is** the merge's recheck (§3.3) | ~30 min of machine per rechecked round; the orchestrator's recheck polls | a stale stamp merged; a round that trims the script |
| 4 | the orchestrator's files split: every-round rules, habits by kind, a shorter brief (§3.4) | ~2k tokens up front, **~$0.11** | a habit not in the kind's section is missed |
| 5 | `CLAUDE.md`: the machine section's long form and the four amendments' text move out (§3.5) | 6.4 kB ≈ 1.7k a request, **~$0.10** — and in every subagent and the orchestrator | principles read less often; the owner's file (Q2169 item 2) |
| 6 | hand over at 150 calls rather than 120k tokens | makes the rule followable; small | a round splits mid-construction |

### 3.1 The small tool set

A round needs Bash, Read, Edit, Write, Grep, Glob and Agent. It does not need the Artifact, Docs,
preview, PR or thread tools, or the skills list. Either the round threads start with the `round`
agent type (copy its file from the `.claude` user directory's `agents/` to the `.claude.ai` one's, and have `delegate_task`
start it — `delegate_task` today takes no agent type), or the round threads' settings turn off the
claude.ai connectors and plugin skills. Either is measured by the next round's first request
against 26.4k. The orchestrator's T3 tools stay in the orchestrator.

### 3.2 A gate runner on a smaller model

Mechanical and delegable: waiting on `tools/wait.sh`, reading `stage=exit` lines, nextest's
Summary, the failing names, `audit-diff.py`'s difference, `batch.sh commit`'s exit, a walk's wait.
Not delegable: reading the specification, a construction, an ADR or a question, **and deciding
what a failure means**. `doc/reviews/2668/gate-runner.md` is the child's whole brief: wait with
`--wall 160` until done, print four blocks verbatim (exits, Summary and failures, the manifest
difference, the source stamp), judge nothing, edit nothing. The parent calls it in the foreground
and blocks: its own context makes no requests while the child polls at ~30–55k on Sonnet's rate.
**Risks**: (a) a misread — none to misread, since the child copies lines and the parent reads them;
(b) the parent's 1-hour cache: a child that returns after the hour costs one rewrite of ~212k
(~$2), so the child returns at 50 minutes with "still running" and is called again; (c) a
delegated child pays the 54.5k first request of §3.1 unless §3.1 is done; a native `Agent`'s first
request is unmeasured, and the first gate-runner measures it.

### 3.3 One run: the round's final gates are the recheck

`doc/reviews/2668/final.sh.template` is the recheck's shape (the orchestrator writes it, with the `-p` set
and the workers trap 10 names) plus a **stamp** at its start and end: `HEAD` and a hash of
`git diff HEAD --binary` with every untracked file. The round runs it once on its final source
and iterates before that with single tests. At the merge the orchestrator recomputes the stamp:
equal to both of the run's, the run is the recheck; different, it re-runs what changed. What it
costs: a round may no longer drop a stage, and a script the orchestrator writes must name each
worker binary the crates spawn (the 2666 trap).

### 3.4 The orchestrator's files

`doc/reviews/2668/round-rules.md` (2 994 → 2 362 bytes) takes the every-round habits that survive and
drops what the brief repeats; `round-habits-by-kind.md` (5 287 → 1 939, read by section)
keeps the rest by kind and drops the void (`state.sh docs` ordering, three lanes, 92 GiB);
`round-brief-template.md` (1 494 bytes common, against ~2.3k common in today's briefs
and the repeated "Where" and "Gates" sections) points at `final.sh` instead of listing gates. Up
front, rules + habits + brief go from ~15 kB to ~7.5 kB. `mk4.py` is the round-2094 generator
by text substitution; its successor would fill the template rather than regex-replace a brief.

### 3.5 `CLAUDE.md`

`doc/reviews/2668/CLAUDE.md.diff` (33 844 → 27 397 bytes): *The machine* becomes a short form of the three
rules every session needs (unsigned commits, the GPU lock and the never-wrap rule, read the caps);
its full text, with the owner's two quotations of 2026-11-03, moves verbatim into `doc/environment.md` (`environment.md.diff`); *What done means* keeps
its closed list of exclusions and names the four amendments in one sentence each, their exact
boundaries already in `doc/scope-ratifications.md`. No principle, owner quotation or exclusion
leaves the repository.

## 4. Rejected

- **Moving principles out of `CLAUDE.md`**: they are the file's purpose; the saving is per request
  but the cost of a principle unread is not measured in tokens.
- **Compacting the repository's every-round files**: 18 kB, read 0.3–0.5 times a round.
- **A Sonnet round for "small" slots**: what makes a slot small is known only after its reading.
