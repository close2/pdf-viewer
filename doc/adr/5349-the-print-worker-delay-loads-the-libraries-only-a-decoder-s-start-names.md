# 5349 — The print worker delay-loads the libraries only a decoder's start names

Session 2643. Status: **accepted and built** (`crates/print-windows/build.rs`). ADRs 5198, 5223,
5285, 5289; `doc/questions/A2138`.

## Context

CI run 48214178139 read the print worker's `hello` at 5.446 and 5.521 ms against
`doc/checks/print-start.toml`'s row 3.67 .. 5.46; the two runs before read 4.07 to 4.55. Q2138
asked to widen the row over all six starts; the owner answered *measure, then widen* (A2138):
round 2635 moved image decoding into the worker (ADR 5289), and a larger program to load is a
cause in the tree nobody had measured.

**The measurement.** The notebook (i7-3540M, release, inside Defender's exclusions), the round's
stack rebased on `main`: `a` the commit before round 2635 (31daf6e77), `b` this tree (8b4578f62),
each copy in a folder of its own granted by `--install`, `form-in-form-without-resources.pdf` as a
dry run, the order rotated each round, the first start after each link not counted. Medians of 40
warm starts, ms:

| reading | `a` hello | `b` hello | `c` hello | `created`, all three |
|---|---|---|---|---|
| 1 | 6.218 | 8.607 | — | 6.20 to 6.28 |
| 2 | 6.249 | 8.682 | 6.299 | 6.15 to 6.25 |
| 3 | 6.101 | 8.559 | 6.181 | 6.13 to 6.18 |

`b`'s least `hello` (7.99) is above `a`'s third quartile in every reading: round 2635 costs
2.4 ms of `hello` on the notebook, about 39 %, and `profile` and `created` do not move — as CI's
run showed. The worker grew from 19 246 592 to 20 245 504 bytes.

**The cause is in its imports, not its size.** `b`'s worker imports three libraries `a`'s did not:
`userenv.dll` (`CreateAppContainerProfile`, `DeriveAppContainerSidFromAppContainerName`,
`GetAppContainerFolderPath`), `combase.dll` (`CoTaskMemFree`) and `oleaut32.dll` (`GetErrorInfo`,
`SysFreeString`, `SysStringLen`, the `windows` crate's error text). The worker sets
`Isolation::InProcess` and never starts a decoder, but `pdf-sandbox`'s decode chooses its
isolation at run time, so its Windows start — `windows-sandbox`'s container, token and job — is
linked with it, and the loader maps and initialises those three libraries
into every worker before its first statement. `hello` is the load and the layers read back, so it
holds that cost and the stages before it do not.

## Decision

1. **The worker delay-loads the three** with the MSVC linker's `/DELAYLOAD` and `delayimp.lib`,
   written by `print-windows`' build script for `quorra-print-worker` alone. The import stays in
   the program and is resolved at its first call, which the worker never makes; the broker, which
   does create containers, is linked as before. `c`, this tree with the switch, reads `hello` at
   6.299 and 6.181 ms beside `a`'s 6.249 and 6.101: the cost is gone, so A2138's "avoid it
   instead" holds and **no band moves**. Its report names every layer and it prints a `DCTDecode`
   page with its image, as `b` did.
2. **Not a feature that unlinks the start.** A `pdf-sandbox` feature turning the out-of-process
   start off would unify across the package: `quorra-print` and `quorra-print-worker` are one
   package's two programs, and the broker needs what the worker does not. Delay-loading costs
   nothing in either and touches no source the worker runs.
3. **`windows-gnu` keeps the imports.** GNU's linker has no delay-load switch; a GNU-built worker
   maps the three at its start and is slower by about this much. The shipped and CI builds are
   MSVC's.
4. **CI's row stays as round 2627's run made it**, and `ci/round-2643-1` is its reading: a `hello`
   back inside 3.67 .. 5.46 confirms the cause on the runner; one outside is read again before the
   row moves (ADR 5223 rule 6).

## Consequences

A library the worker's code names and never calls costs its start anyway; the import table, not
the program's size, is where to look first. `llvm-readobj --coff-imports` on two builds is the
reading. A future dependency of the worker that adds a library to that table is caught only by a
start outside its band.
