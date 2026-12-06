# 4749 — A failed gate says why, whatever its section keeps

Session 2567. Status: **implemented**. Context: ADRs 1851 (a figure outside its band is a report line), 4730 (every
reason the launch gate fails is a line of its report).

## The defect

`tools/state.sh`'s `run` prints the lines of a command that match its section's filter, and the command's last
twenty lines only when *none* matched. A filter is chosen for the summary of a run that went to its end: `test
result`, `Summary`, a gate's own `^ratchet: ` or `^transform-split:`. ADR 4730 made the launch gate print every
reason it fails as a `launch-path:` line and its filter keep `panicked at`, and record 2563 left the rest: in every
other section, a failure the gate did not turn into one of its own lines — a test's panic under a summary filter, an
assertion beside a report's lines, a build that stopped — set the status and printed `✗ the gate exited 101` above
a summary that names nothing.

## The decision

1. **`run` answers for every section at once.** On a failure (a non-zero exit that is not ADR 3958's `NOT JUDGED`),
   after the filtered lines, it prints `the gate said why:` and the lines of the output its filter did not keep
   that have the shape of a reason (`failure_reasons`): a Rust panic's `panicked at` line and up to three message
   lines under it, a test runner's line naming a failed test (nextest's `FAIL [`, `TIMEOUT [` and the signals',
   libtest's `test … FAILED`), and Cargo's or rustc's `error:` line — in the order printed, each once, at most 16
   and the rest counted. Where no line has that shape (a kill by the bound, a script's own exit), the command's
   last twenty lines are printed under `no line says why`.
2. **`prose_line`**, the one helper beside `run` that filters a command, does the same on a non-zero exit.
3. **A shape and not a vocabulary**, because every command a section filters is a Rust program, Cargo, or a script
   that ends with one; the alternative — each gate printing its every failure as a line of its own prefix, as ADR
   4730 did for launch — is right for a gate with bands, and stays the better answer there, but it is a change per
   gate and it misses the failure nobody foresaw, which is the one a reader most needs named.

**Against the reading cost.** A green section prints exactly what it printed before. A failed one prints at most
seventeen more lines, all of them the program's own, where before it printed none that said why and the reader
reran the gate unfiltered (record 2558, round 2559). Printing the tail of *every* failure was the cheaper edit and
the worse reading: nextest's last twenty lines are the summary's list of names with no panic in them, and a corpus
walk's are its bound's accounting.

`tools/conformance/tests/state_sections.rs`'s `a_failed_gate_says_why_whatever_its_filter_keeps` holds each shape:
a summary filter with libtest's, nextest's and Cargo's lines and a panic; a report-line filter with an assertion
beside it; a failure with no reason's shape; the bound; and a green run that prints nothing more.

## Every section, and its answer

The census is `tools/state.sh`'s 62 sections (59 in `all`, 3 composed), by the shape of what its filter keeps.

| shape | sections | a failure that reached only the panic | answer |
|---|---|---|---|
| keeps every line (`.`) | ledger, oracle-held | none: nothing is dropped | unchanged |
| a test runner's summary | tests (nextest, doctests); confined's second run (`^test result`) | a failed test's name and its panic | `run`'s reasons |
| a gate's own report lines, over a Rust test or program | departures, flags, names, cited, last-sentences, navigation, conformance, questions, records, frontier, docs, corpus, golden, ahead, ahead-strips, oracle, text, selection, accessibility, quorra, fixed, transform, writer, archive, vfs, confined, scripts, toolkit-launch, frame, turn, heavy, save, dates, xmp, actions, on-disk, jpeg2000, ratchets, remedies | an assertion or panic beside the report, a build's `error:` | `run`'s reasons |
| the same, over a Python census | superlatives, gods, comments | a traceback (no reason's shape) | `run`'s tail |
| launch | launch | none since ADR 4730 (its filter keeps `panicked at`; its `FAILED` lines are its own) | `run`'s reasons add the panic's message line |
| through `prose_line` | prose | an error beyond the `§` findings | `prose_line`'s reasons |
| prints its command's output unfiltered | fuzz-stale | none: the walk's output is printed whole | unchanged |
| sets the status from a script's exit | governing, main-checkout | none: the script's output is printed | unchanged |
| prints a census of its own, no gate | annex-o, counts, fuzz, gates-cost, batches, drive, traps, hosts, windows, binaries, disk, instruments | none: no failure to name | unchanged |
