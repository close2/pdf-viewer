# 3893 — A form starts from the leading its `Do` left in force, carried through the survey

Session 2298. Status: **accepted and built** in `pdf-archive` (`survey`'s `State::leading`,
`OpenedStream::leading`, `Operator::SetLeading`, `Numbers::last_two`) and `pdf-transform`
(`archive/as_drawn.rs`: `streams_began_in`, `Leading::inherited`). Builds ADR 3828's construction;
extends ADR 3801 and ADR 3697. Clauses: ISO 32000-2 §8.4.2, §8.10.1, §9.3.1 Table 103, §9.3.5,
§9.4.2 Table 106, §9.4.3 Table 107, §7.8.2.

## Context

ADR 3801's walk follows the leading in a page's own content and starts every other stream with
none, because the survey dropped `TL`'s and `TD`'s values (ADR 3828). A show after a cut inside a
form, following a `T*`, `'` or `"`, was refused or photographed where it draws the same enclosed.

## Decision

1. **The survey holds the leading.** `State::leading` is §9.3.1 Table 103's 0 at a page's start;
   `TL` sets it to its operand and Table 106's `TD` to `-ty`, each narrowed to single precision as
   the interpreter narrows it; `q` and `Q` carry it with the rest of the state. Past the reader's
   own bound of 256 saved states it is lost for the rest of the stream, as ADR 3801's walk loses it.
2. **ADR 3801's condition is decided by the operator, not by the stream.** The survey already runs
   every operator through `pdf_model::content::grammar`, the reading the interpreter's repairs are
   classed by, so it knows which operator the reader repaired. A `TL` or `TD` whose grammar classes
   are any but §9.4.1's text object and §7.8.2's operands left over leaves the leading unknown,
   exactly the rule `as_drawn`'s walk applies to its own operators; so does an operand that is no
   number the lexer reads whole (a salvaged `12pt`, an integer past `i64`). The coarser rule — any
   repaired `TL` or `TD` before the `Do` — is not taken: it would refuse forms whose leading the
   walk can state, and the per-operator answer is the one the walk already trusts.
3. **A form reached by `Do` records the leading at its `Do`** (§8.10.1's inheritance);
   `OpenedStream::leading` is `None` for every other route (an appearance, a soft mask's group, a
   pattern's cell, a glyph description), which start with none as before. A form invoked twice on
   one page is not walked twice, so the second `Do` compares: another leading makes the record
   none, and another colour space makes ADR 3697's record `UNCOUNTED`, which it did not before.
4. **`as_drawn`'s walk starts a form from it.** `streams_began_in` merges the records as it merges
   the spaces: two leadings give none.
5. ADR 3558's proof by drawing both files still decides every write.

## Consequences

A form whose `10 100 Td T* (A) Tj q Q 0 -20 Td (B) Tj` follows a page's `14 TL` is written with
`BT 1 0 0 1 10 86 Tm 0 -20 Td (B) Tj ET` after the cut, after `'` and `"` too, and after a
`q 30 TL Q` that restores 14. A form invoked under 14 and 20, or after `/N TL`, keeps its refusal.
