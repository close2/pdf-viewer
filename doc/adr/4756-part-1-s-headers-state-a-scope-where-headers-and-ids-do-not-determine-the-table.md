# 4756 — Part 1's headers state a scope where Headers and IDs do not determine the table

Session 2568. Status: **accepted**. ISO 14289-1 section 7.5; ISO 32000-1:2008 Table 349.

## Context

Four part 1 inputs under veraPDF's 7.5-1 and 7.5-2 passed our check. Section 7.5's second sentence
was unread: "If the table's structure is not determinable via Headers and IDs, then structure
elements of type TH shall have a Scope attribute." Its first sentence is a "should" (ADR 4642).

## Decision

`pdfua::headers` reads every part 1 table, each cell belonging to the innermost `Table` it stands
in. The table is determinable via `Headers` and IDs when every `TD` states `Headers` and each
identifier it lists is the `ID` of one of that table's `TH` cells. A `TD` stating an empty array has
said it has no headers, and that counts as determined. If the table is not determinable and a `TH`
states no `Scope`, the table breaches the sentence (`Unmet::HeaderScope`, reported once).

veraPDF reads the same sentence cell by cell (`hasConnectedHeader`). This reading takes the
sentence's subject, "the table's structure", as the table.

## Consequences

The four inputs leave. `7.2-t41-fail-a`, which veraPDF fails for another rule, now also shows this
breach. No input veraPDF passes is newly refused. The part 1 nesting fixture in `pdfua::tests`
(`tables_lists_and_contents_built_as_described_meet_the_part`) has headers with no scope, so it now
expects this breach.
