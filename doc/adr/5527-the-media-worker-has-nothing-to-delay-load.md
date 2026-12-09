# 5527 — The media worker has nothing to delay-load

Session 2665. Status: **accepted; nothing built**. ADRs 5349, 5437, 5478.

## Context

ADRs 5437 and 5478 delay-loaded `userenv.dll`, `combase.dll` and `oleaut32.dll` for the page and
transform workers, which link `pdf-sandbox`'s start of a decoder and never make it. ADR 5478 left
`pdf-media-worker` as the one confined worker not read.

**The reading**, ADR 5478's construction. The notebook, release, `main` d665de280 with
`round-2659`: `a` that tree, `b` it with `pdf-media-worker`'s build script delay-loading the three
for its program; each copy in its own folder granted to ALL APPLICATION PACKAGES; `pdf-sandbox`'s
`worker_start` example, 40 starts under `Profile::Media`, the first apart as cold, the order turned
each reading. Warm medians, ms:

| reading | `a` confined | `b` confined | `a` unconfined | `b` unconfined |
|---|---|---|---|---|
| 1 | 12.496 | 12.450 | 10.287 | 10.155 |
| 2 | 12.190 | 12.341 | 10.037 | 10.258 |
| 3 | 12.376 | 12.088 | 9.890 | 10.253 |

No difference, and `llvm-readobj --coff-imports` says why: both programs carry the same twelve
import entries (`kernel32` twice, `advapi32`, `ntdll`, `api-ms-win-core-synch`, `VCRUNTIME140` and
six of the universal C runtime's), and none of the three. The worker never names a decoder's start, so the
linker kept none of it; `b`'s build reported one warning on the program, where `a`'s reported none.

## Decision

No delay-load for `pdf-media-worker`: its build script stays as it was, since a `/DELAYLOAD` of a
library a program does not import buys nothing, and drew `b`'s warning.

## Consequences

Were the media worker to call a decoder's start, the three would appear in its imports and this
reading would be taken again; `pdf-script-worker` is the confined worker still unread.
