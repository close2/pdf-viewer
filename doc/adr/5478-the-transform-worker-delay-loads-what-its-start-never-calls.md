# 5478 — The transform worker delay-loads what its start never calls

Session 2659. Status: **accepted and built** (`crates/pdf-transform/build.rs`). ADRs 5349, 5389,
5437; records 2648, 2654.

## Context

ADR 5437 delay-loaded `userenv.dll`, `combase.dll` and `oleaut32.dll` for `pdf-view-worker` and
left `quorra-transform-worker` until a reading showed its cost. The transform worker is in the same
position: its confinement's first statement sets `Isolation::InProcess`
(`pdf-transform/src/bin/quorra-transform-worker.rs`), so it never starts a decoder, and the three
are linked only through `pdf-sandbox`'s start of one.

**The reading**, ADR 5437's construction. The notebook (i7-3540M), release, `main` d665de280 with
the Windows print stack and this round's tree: `a` that tree, `b` it with this decision, each copy
in its own folder granted to `ALL APPLICATION PACKAGES`; `pdf-sandbox`'s `worker_start` example,
40 starts of each under `Profile::Interpreter`, the first counted apart as cold; the order turned
each reading. Given nothing on its standard input, the worker greets, finds no arguments and ends.
Warm medians, ms:

| reading | `a` confined | `b` confined | `a` unconfined | `b` unconfined |
|---|---|---|---|---|
| 1 | 17.192 | 14.356 | 13.749 | 11.490 |
| 2 | 16.633 | 13.913 | 13.648 | 11.229 |
| 3 | 17.044 | 14.183 | 13.411 | 11.222 |

`b`'s least confined start (12.40 to 12.52) is below `a`'s least (14.93 to 15.46) in every
reading: about 2.8 ms confined and 2.3 ms unconfined, a sixth of the start. `llvm-readobj
--coff-imports` reads 16 libraries loaded at `a`'s start and 13 at `b`'s, the three under
`DelayImport`.

## Decision

`pdf-transform`'s build script delay-loads the three for `quorra-transform-worker` alone, through
`windows-sandbox/delay_load.rs`'s one list, as `viewer-confined`'s does for `pdf-view-worker`. The
import stays, resolved at a first call the worker does not make.

## Consequences

A transform run on Windows waits about 3 ms less for its worker on the notebook. `pdf-media-worker`
is the one confined worker not read for this; its start is a sound's first play, not a page's. A
`windows-gnu` worker still maps the three at its start (ADR 5349 rule 3).
