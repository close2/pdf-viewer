# 5199 — `quorra-print` reads each document confined by default on Windows, and `--unconfined` is said

Session 2624. Status: **accepted and built** (`options::Reading`, `Options::confined`, the report's
confinement line). RFC 0017 section 4.4; `doc/todo/35`'s printer item 2; supersedes ADR 5081's
decision 1. ADRs 5160, 5197, 5198.

## Context

ADR 5081 kept `--confined` a switch until CI printed through it; run 48135688472 did, every layer
held (ADR 5160), and ADR 5160 held the default back for one reason, the grant, which ADR 5197 now
makes and checks. ADR 5198 measured what the default costs a print's start: about 21 ms warm on a
two-core notebook, under the time a queue takes to show the job.

## Decision

1. **On Windows each document is read in the confined worker unless `--unconfined` is given.**
   `--confined` stays, and asks for the worker or nothing; the two together are a usage error.
2. **`--unconfined` is the in-process route, said**: the report's confinement line is RFC 0017
   section 4.4's stated loss with its reason, "`--unconfined` asks for it". A person who chooses
   it chooses it on the command line, and the report says so on every job; no fallback chooses it
   for them. A worker that cannot be started — the grant missing, the program absent — stops the
   job with status 3 and the reason (ADR 5197), and never falls back to the process.
3. **`--choose` alone is read in this process for now**, said the same way with its reason: the
   dialog is win32k's and its answer is not yet carried into a worker (`doc/todo/35`'s item 5).
   Refusing it would take the dialog away from every interactive print; reading it here unsaid
   would claim a confinement that is not there. `--choose --confined` stays status 9.
4. **On another system nothing changes**: there is no container, job object or win32k to install,
   the in-process line says the build is not for Windows, and `--confined` still runs the worker
   unconfined, as the tests on Linux run it.
5. **The C ABI's job stays in-process** (ADR 5077, `doc/todo/35`'s item 6).

## Consequences

- CI's `print-windows` job prints every fixture through the worker, after `--install` (ADR 5197);
  the dry run the confined package is compared with byte for byte is the `--unconfined` one.
- The report's JSON object carries `worker`, the start's stages (ADR 5198), or null in-process.
