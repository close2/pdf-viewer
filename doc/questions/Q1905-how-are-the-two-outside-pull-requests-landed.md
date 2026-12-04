# Q1905 — How are the two outside pull requests (#3 macOS Seatbelt, #4 promise jobs) landed?

Source: the owner, 2026-12-04: "I have noticed that there are 2 PR open. Please take a look. Evaluate, if they make sense,
and if we should merge them." Pull requests #3 and #4 on `close2/pdf-viewer`, both opened by an outside contributor on
2026-11-13.
Status: **open** — answered when `A1905-how-are-the-two-outside-pull-requests-landed.md` exists beside this file.

## What the two pull requests are

**#3 — "macOS workers confine themselves with Seatbelt, and the starting process holds their ceiling"** (26 files,
+1044 −128):
- Each confined worker enters a `(deny default)` Seatbelt profile through `sandbox_init(3)`, at the point where Linux
  installs seccomp.
- macOS refuses `RLIMIT_AS`, so the spawning process polls the worker's physical footprint every 20 ms and kills it past
  its ceiling (`pdf_sandbox::watch`).
- A new crate, `darwin-sandbox`, holds the only two foreign calls, so `pdf-sandbox` stays `forbid(unsafe_code)`.
- It closes the macOS half of `doc/todo/35`. Main still runs macOS workers unconfined: `ENFORCED_BY_THIS_BUILD` is
  Linux-only.

**#4 — "A document's scripts perform their promise jobs, and a rejection nothing handled is said"** (8 files, +784 −13):
- Boa's job queue is drained after every script run, under the run's own wall budget.
- An unhandled rejection is reported (`HostPromiseRejectionTracker`).
- On main, `Promise.resolve().then(f)` never calls `f`, an `async` function stops at its first `await`, and a refused
  `import()` never settles. ES2020 section 8.4 requires all three.

## What the orchestrator found

- **Both fill real gaps.** Neither change exists on main in any form, and both follow the project's principles and style:
  each clause is cited, ADRs are written, every unsafe call carries a SAFETY comment, the watch fails closed, and the
  tests were written first.
- **Neither can be merged as it stands.**
  - Both branch from `c19287fc6` (2026-11-13), 701 commits behind main, and GitHub reports both as conflicting.
  - Their ADR numbers 2864, 2865 and 2866 are already taken on main.
  - Neither was built or tested on Linux: the contributor checked on macOS only, and says so.
  - #4 edits the script engine that rounds 2508 and 2514 have since changed: the timer budget (ADR 4354), the format-walk
    budget (ADR 4390) and the `JSON.parse` nesting guard (ADR 4391).
- **#3 has stated limits beside Linux.** It is still strictly better than today's nothing.
  - The ceiling is enforced up to 20 ms late, by a kill. Linux refuses the allocation itself.
  - Seatbelt cannot refuse threads, `fcntl` or executable memory.
  - It does refuse what the sandbox exists for: the filesystem and the network.
- **This VM cannot run macOS.** CI's `macos-latest` jobs are the only check on #3 we have.

## The questions

1. **May outside contributions be merged at all?** The project's licence is Apache-2.0 (owner, 2026-09-03), and its
   section 5 makes a contribution submitted to it Apache-2.0 too. *Recommendation:* yes, under that clause, with no
   separate agreement.
2. **How are they landed?**
   - (a) A round rebases the contributor's commits onto main, keeping them as the author. It resolves the conflicts,
     renumbers the ADRs and gates the result fully on Linux, with CI's macOS job as #3's check. The orchestrator then
     pushes it to main.
   - (b) The contributor is asked to rebase, and the PRs are merged on GitHub.
   - (c) The work is redone in-tree, crediting the PRs.

   *Recommendation:* (a). The conflicts are with code the rounds wrote, and (a) is quickest while keeping the
   contributor's authorship.
3. **Is #3's partial confinement acceptable on macOS?** Its limits are a late, polled ceiling and a narrower refusal set
   than seccomp. *Recommendation:* yes, with the limits stated in its ADR, as the PR already does. It replaces no
   confinement at all.
4. **What is said on GitHub?** Once a PR's work is on main, the PR is closed with a short comment naming the commits that
   landed it and thanking the contributor. That is a public message. *Recommendation:* yes, with that wording. The
   orchestrator posts nothing on GitHub until this question is answered.

## Until the owner answers

Nothing is posted on GitHub and nothing from either PR is pushed to main. The orchestrator may start the porting rounds of
option (a) on local branches, so the work is ready either way.
