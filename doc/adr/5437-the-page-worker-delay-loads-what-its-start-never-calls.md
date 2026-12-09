# 5437 — The page worker delay-loads what its start never calls

Session 2654. Status: **accepted and built** (`crates/viewer-confined/build.rs`,
`crates/windows-sandbox/delay_load.rs`). ADRs 5289, 5349, 5350; records 2643, 2648.

## Context

ADR 5349 found that `quorra-print-worker` imported `userenv.dll`, `combase.dll` and
`oleaut32.dll` without calling them — `pdf-sandbox`'s start of a decoder is linked with its decode
whichever isolation the process later chooses — and delay-loaded the three for that worker alone.
`pdf-view-worker`, the confined window's page worker (ADR 5350), is in the same position: its
first statement sets `Isolation::InProcess` (`viewer-confined/src/worker.rs`), so it never starts
a decoder, and its MSVC build imported the same three (`CreateAppContainerProfile`,
`DeriveAppContainerSidFromAppContainerName`, `GetAppContainerFolderPath`; `CoTaskMemFree`;
`GetErrorInfo`, `SysFreeString`, `SysStringLen`). Its start is on the confined window's launch
path, so whatever the loader does before its first statement is time-to-first-page.

**The reading.** The notebook (i7-3540M), release, `main` d665de280 with the Windows print stack:
`a` that tree, `b` it with this decision, each copy in its own folder granted to
`ALL APPLICATION PACKAGES`; `pdf-sandbox`'s `worker_start` example, 40 starts of each under
`Profile::Interpreter`, the first counted apart as cold; the order turned each reading. Warm
medians, ms:

| reading | `a` confined | `b` confined | `a` unconfined | `b` unconfined |
|---|---|---|---|---|
| 1 | 16.586 | 13.611 | 13.576 | 11.119 |
| 2 | 16.188 | 13.212 | 12.687 | 10.763 |
| 3 | 15.827 | 13.196 | 13.051 | 10.667 |

`b`'s least confined start (11.5 to 12.5) is below `a`'s least (14.4 to 14.7) in every reading:
about 3 ms, a fifth of the start, confined and not alike. `llvm-readobj --coff-imports` reads 16
libraries loaded at `a`'s start and 13 at `b`'s, the three now under `DelayImport`.

## Decision

1. **`viewer-confined`'s build script delay-loads the three for `pdf-view-worker` alone**, as
   `print-windows`' does for `quorra-print-worker`: MSVC's `/DELAYLOAD` and `delayimp.lib`. The
   import stays, resolved at a first call the worker does not make; one it did make would still
   work, a call later.
2. **One list, beside its cause.** The three names and the link arguments move from
   `print-windows/build.rs` into `windows-sandbox/delay_load.rs`, which both build scripts include
   by `#[path]`, as `confined-transport/build_stamp.rs` is included: the crate whose start names
   the libraries is where a fourth would be added, and two copies of the list would drift.
3. **Not the other workers.** `quorra-transform-worker` and `pdf-media-worker` were not read for
   this; record 2648 found the transform worker importing what this one did, and its start is not
   on a window's launch path. Taking it is the same two lines once a reading shows its cost.

## Consequences

The confined window's first page waits about 3 ms less for its worker on the notebook. A
`windows-gnu` worker still maps the three at its start (ADR 5349 rule 3). A library a future
dependency adds to the worker's imports is seen only by reading the table again, as ADR 5349 said.
