# 2322 — `Matrix2D` waits for its first use, and the script stage is counted

The script worker's first run had more than doubled since `dcb4b71ca`: `matrix2d.js` was parsed and evaluated in
every realm's construction. It is now evaluated on the first read of `Matrix2D`, and the first run has a counted
figure beside its clock. Date 2026-11-28. ADRs 3933 and 3934. Review 2309, findings P02 and P03.

**The bisection** used no clock. A program built from each tree constructs a realm under the worker's budget and
runs `0;`, `opt_demo.pdf`'s one script, under callgrind; three runs of each tree, identical every time:
`dcb4b71ca^` 2 323 303 instructions; `dcb4b71ca` 5 413 616, of which `bridge::matrix2d` is 3 091 747; HEAD
5 413 605; HEAD with the fix 2 326 756. So the step is that one commit, the rest of the range moved nothing, and
the machine is cleared. The 2.33× matches the clock's 1.6 ms to 2.7–3.7 ms.

**The fix** (`pdf-script/src/engine/bridge.rs`). The global is a configurable accessor until it is first used.
The first read evaluates the script, and the script's own function declaration replaces the accessor with the
binding that eager evaluation used to make. A write before any read stands, and the script is not evaluated. Two
tests in `pdf-script/tests/matrix2d.rs` cover these cases.

**The counted figure** is `script_first_run_kinstructions` in `launch_path`. The worker cannot be counted where
it runs: under valgrind its confinement fails (Landlock's system call is unhandled, its `RLIMIT_NOFILE` is
refused). So `pdf-script-worker`'s new example `script_first_run` makes the first run on the `Request` the
worker's host builds, and callgrind collects inside that one function. A first version made the run inside the
gate's own test binary; linking the engine there doubled its `.data.rel.ro`, and five rows' `open_anon_mib` read
past their bands, so it moved into the example. On `opt_demo.pdf` it reads 1449.3 thousand in five runs, all the
same, banded 1434 .. 1464; the example built from HEAD without the fix reads 3760.8. Every other row is `none`.
The build lines in `tools/state.sh`, `tools/batch.sh` and `tools/bands.sh` gain `--example script_first_run`.

**Gates.** Over `-p pdf-script -p pdf-script-worker -p viewer-ui -p conformance`: fmt 0; clippy `-D warnings
--all-targets` 0, and the engine examples 0; `pdf-sandbox --bins` 0; nextest `--lib --bins --tests` 678 run, 677
passed (the one failure was this record's length, since cut); the script crates with `engine` 256 passed; rustdoc
`-D warnings --document-private-items` of `pdf-script` and `viewer-ui` 0; `cargo test -p conformance` 0; launch
with clocks 0, none outside, the first run 1.517 ms in its band and 1449.3 thousand counted. No public type
changed, so the fuzz check is not owed.

Files: `crates/pdf-script/src/engine/bridge.rs`, `crates/pdf-script/tests/matrix2d.rs`,
`crates/viewer-ui/tests/launch_path.rs`, `crates/pdf-script-worker/examples/script_first_run.rs` and its
`Cargo.toml`, `doc/checks/launch-path.toml`, the three tools' build lines, and ADRs 3933 and 3934.
