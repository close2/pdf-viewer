# 6038 — The graphics rows keep their own walks

Session 2729. Status: **accepted**. Context: `crates/pdf-archive/src/table/graphics.rs`
(`for_each_dictionary`), ADR 6013; principle 2 (an optimisation is justified by a measurement),
principle 4 (the clear construction over the clever one).

## Context

ADR 6013 left each graphics row with one walk of the object population, and called sharing that
walk a redesign. Sixteen predicates walk: thirteen rows and three through
`forbidden_graphics_state_key`. A shared walk would be one pass feeding every row that needs every
dictionary — rows that are today independent functions, each beside its clause, would become
visitors registered on one pass.

## The measurement

Over the thirty dearest files of round 2726's survey, at PDF/A-4, instructions retired
(`perf stat -e instructions:u`) by a temporary probe that opened each file, fetched the population
and found the positions, then walked with an empty visitor:

| | instructions |
|---|---|
| a whole PDF/A-4 report of the thirty | 80.99 G |
| one walk | 6.41 G with the opening and the population |
| sixteen walks | 9.53 G with the same |

Fifteen walks are 3.13 G: **3.9 %** of the report. That is the most a shared walk could save, since
each row's own work per dictionary stays.

## Decision

Not built. Four per cent does not buy turning sixteen clause-cited functions into visitors on a
shared pass; the content survey, `file-structure/no-encryption` and the hexadecimal lexing are each
larger than all sixteen walks together. The probe was removed.

## Consequences

Reopen when the walks' share of a report passes a tenth, measured the same way.
