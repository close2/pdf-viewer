# 2387 — Today's fix rounds verified, first half

A read-only round on main at `14e5d9775`. It built nothing and fixed nothing. It verified ten fix rounds against the findings each one claims to close: 2322, 2323, 2328, 2329, 2330, 2337, 2347, 2348, 2349 and 2350. The review is `doc/reviews/2387-fix-verification-first-half-audit.md`. Its findings are in `doc/reviews/2387-fix-verification-first-half-audit/findings.json`: 34 findings, 2 high, 14 medium and 18 low.

- **Most serious**:
  - **Y01.** A redaction skips a page written directly in /Kids, and the page's /Redact is never applied.
  - **Y02.** /DocMDP is read from the current catalog, so a later update that removes /Perms brings back the word *valid*.
  - **Y06.** The interpreter's seccomp profile admits a fork through `clone`.
  - **Y08.** The FDF template import skips 2349's import semantics.
  - **Y19.** Redaction keeps stale signatures.
  - **Y24 and Y25.** The gates' not-judged exit swallows a failure, and an uncounted figure exits 0.
- **Not closed**:
  - 2307-S05 (three loops left, as stated)
  - 2313-S02 (large frame)
  - 2317-C01 and C03 (partial)
  - 2319-G01 (Y02)
  - 2324-D05 and D11
  - 2343-C01, C03 and C04 on the template path
  - 2346-Q03 (counted half)
- **Held**: every other claimed finding, each in one line of the review's table.

Six subagents read the diffs. The six flags listed in the review's method were reread here against the code, and Y07 and Y31 are marked unconfirmed. No owner question was asked.

**Gates.** None ran: the brief made this round read-only, with no `cargo` command of any kind, because disk is the machine's limit and the lane has no build directory. The round changed documentation only. No gate ran (0 of 0).
