# 6902 — A GPOS table that does not read is declined, not read as absent

Session 2837. Status: **accepted**. Context: ADR 6901 (the refusals of `pdf-font` carry their
cause); ADR 1682 (a face's own pair kerning). Code: `kern_feature_lookups` in
`crates/pdf-font/src/pairs.rs`. Test: `a_table_that_does_not_read_says_why`.

## Context

`Pairs::read` asks `GPOS` first and the `kern` table after. A `kern` table present and not
readable already declined the program (`NoPairs::Unreadable`), and every damaged record under
`GPOS` — a script, a language system, a feature, a lookup — did too, under the rule written at
those sites: "the program is declined, not kerned in part". The `GPOS` header itself was the one
exception: `font.gpos()` refusing read as no `GPOS`, so a program whose `GPOS` was cut short was
kerned by its `kern` table, or reported as stating no pairs.

## Decision

A `GPOS` table that the directory names and `skrifa` cannot read is `NoPairs::Table` with the
reader's refusal. An absent `GPOS` still falls through to the `kern` table.

## Consequences

A face with a damaged `GPOS` and a sound `kern` table is set unkerned rather than kerned by the
older table; the run's report names it as a face whose kerning tables could not be read. That
is the rule the rest of the reader already applied, and a partially read table is the case it
exists for.
