# 5773 — The validator has a fuzz target

Session 2696. Status: **accepted**.
Context: review 2366 (Z08); `CLAUDE.md` principle 3; ADR 0742; `doc/verify.md`'s fuzz block.

## Context

Review 2366 found that no fuzz target imports `pdf_archive`. The validator adds no reader of its
own, but it is the widest caller of the readers the tree has: one walk over every content stream,
form, pattern, Type 3 procedure and appearance stream, every colour space, ICC profile, font
program and CMap, the structure tree, the metadata, the signatures and the embedded files. A file
a user asks about is as hostile as one they ask to see.

## Decision

1. **`fuzz/fuzz_targets/archive.rs`** opens the input under `Limits::DEFAULT`, the limits the
   product opens with (Z05 names the lowered limits of the syntax targets as their defect), and
   runs `pdf_archive::check` at all six targets and `VersionSurvey::of` once per target. Beyond
   termination and no panic it asserts three properties the crate's own documentation states: a
   report judges exactly the rows `table::binding` yields, in order; a failure counts at least the
   places it names; the survey reads no more than `version_survey::VISITS` values.
2. **Seeded by `document`'s recipe** (`seed_page.py archive`, the smallest file of each structure)
   over the population and `doc/veraPDF-corpus`, whose files are what a validator is asked about.
3. **The assembly suite's half of Z08 is not this lane's.** `pdf_transform`'s operations are the
   converter lane's crate, and moving this session (2312-A02); their target belongs to that move.

## Consequences

A bounded run on this machine (`-s none`, four forks, `-timeout=60`) is recorded in the session's
record with its crashers. Each crasher becomes a test in `crates/pdf-archive/tests/`. The target is
slow per input, as `page` is: one execution is six reports.
