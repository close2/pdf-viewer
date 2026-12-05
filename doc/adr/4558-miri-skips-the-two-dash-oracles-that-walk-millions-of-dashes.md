# 4558 — Miri skips the two dash oracles that walk millions of dashes; its ceiling stays

Session 2540. Status: **accepted**. Follows ADR 2024 (each Miri job's ceiling is about twice its
longest healthy run) and ADR 3495 (the dash bound on the page).

## Context

`miri (pdf-render)` reached its 75-minute ceiling on every run that was not cancelled by a newer
push from 2026-11-23 on; the brief's "since 2026-11-29" is only as far back as the newest two
hundred runs reach. Its last success was the run of 2026-11-23 15:45, in 28 minutes. The commit
after it, `416c024e8` ("the dash bound on the page", 17:59 that day), added two tests to
`dash_bound.rs`.

**A hang or growth.** Run 47484041053's log prints its last test line at 05:32:24, two minutes
into the job — `dash_bound::tests::a_pattern_past_the_bound_is_its_coverage ... ok` — and nothing
for the 74 minutes until the cancel. Miri runs the tests one at a time in name order, so the test
that never finished is the next name, `a_pattern_past_the_bound_off_the_page_is_cut_on_it`. Its
own oracle, `tests::dashes`, walks every dash of a rule twenty million units long under `[1 1]`:
ten million segments built in the interpreter, at thousands of interpreted steps each. It is
neither a hang nor the slow growth ADR 2024 priced; it is one test whose subject is a pattern
past `MAX_DASHES` (500 000), and whose check therefore has to build that pattern.
`every_piece_of_a_cut_subpath_keeps_its_phase`, two names later, is the same: forty rules of
600 000 units under a period of one, about twenty-four million dashes.

## Decision

The two tests carry `#[cfg_attr(miri, ignore = …)]`, as `pdf-syntax`'s file-system tests do
(`file.rs`'s `scratch`): Miri is here for undefined behaviour and aliasing, and what the two
tests check is the arithmetic of a cut against a reference, which a native run checks in
milliseconds and an interpreted one cannot reach. Every other test of the crate still runs under
Miri, including the three dash tests whose patterns are within the bound.

The ceiling stays at 75 minutes: it was set at twice a healthy run, and a healthy run is what
the job is again.

## Consequences

Dropped from Miri, and only from Miri: `dash_bound::tests::a_pattern_past_the_bound_off_the_page_is_cut_on_it`
and `dash_bound::tests::every_piece_of_a_cut_subpath_keeps_its_phase`. A future test whose
subject is a quantity past a bound the crate exists to refuse owes the same attribute.

On the runner (run 47496759832, branch `ci/round-2540-2`) the job passed in 30 minutes: 311
passed, 18 ignored, the two above among them.
