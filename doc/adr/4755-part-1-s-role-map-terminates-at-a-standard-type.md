# 4755 — Part 1's role map terminates at a standard type, and no standard type is remapped

Session 2568. Status: **accepted**. ISO 14289-1 section 7.1; ISO 32000-1:2008 14.7.3, 14.8.4, Table
321.

## Context

Seven part 1 corpus inputs under veraPDF's 7.1-4 to 7.1-7 passed our check. Section 7.1's role-map
and `Suspects` sentences were unread.

## Decision

`pdfua::role_map` reads three sentences of section 7.1 for part 1:
- **Mapping** (`Unmet::RoleMap`, `UNMAPPED`): every element's chain ends at a standard type of ISO
  32000-1 14.8.4, which is the PDF 1.7 namespace's vocabulary. A circle of non-standard types
  "terminates" nowhere, so it breaches this sentence.
- **Remapping** (`REMAPPED`): no `/RoleMap` key that is a standard type maps to another name. A circle
  through a standard type remaps that type, so it breaches this sentence.
- **Suspects** (`Unmet::Suspects`): `/MarkInfo /Suspects true`. Table 321's default is false.

**Which standard type is "nearest" is not read.** That is a judgement of meaning, and only whether
the chain ends at a standard type is decidable.

**A type mapped to itself remaps nothing.** `7.1-t06-fail-a` maps `LI` to `LI`. That is not a
mapping to another type, and the chain ends at the standard `LI`. So it stays, as `8.2.4-t02-fail-a`
did under ADR 4734. veraPDF's 7.1-6 ("A circular mapping shall not exist") is a sentence section 7.1
does not print.

H7 and above are not ISO 32000-1 types. Part 1 section 7.4.3 lets a file define them, and section
7.1 then asks that they be mapped.

## Consequences

6 of the 7 inputs leave. `7.1-t06-fail-a` stays by the clause. No input veraPDF passes is newly
refused.
