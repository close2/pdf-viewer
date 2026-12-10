# 5888 — A CharSet naming a glyph the program lacks

Session 2710. Status: **deferred**, to the next validator round.
Context: ISO 19005-2 sections 5.1 and 6.2.11.4.2; ISO 32000-1 §9.8.1, Table 122 (`CharSet`);
veraPDF rule 6.2.11.4.2-1 on three sources of the cross-check (eight outputs); ADR 5856's use of
section 5.1.

## Context

The cross-check after ADRs 5885–5887 leaves 6.2.11.4.2-1 failing outputs ours passes. `facct2025`
is on `doc/pdfa-blocking-issues.md` already (an exact `/CharSet`; veraPDF's). The other two were not
ruled. In each the CFF program's own charset holds fewer names than the `/CharSet` states:
`6-3-5-t02-pass-a` lists `z` and `y` beside the fourteen the program defines, and
`7.21.4.2-t01-fail-b` lists `d` beside the eleven its program defines. The sources carry the same
font, so the conversion did not cause it.

## The two readings

- **The sentence of section 6.2.11.4.2** asks that the string list every glyph present in the program,
  which is completeness, and our row, `fonts/charset-lists-every-glyph-in-the-program`, asks exactly
  that and says the other direction "is a different fault, which this clause does not state".
- **Table 122** defines the value as "a string listing the character names defined in a font
  subset". A name the subset does not define makes the string something else. Section 5.1 binds
  ISO 32000-1 to a part 2 file, the route ADR 5856 took for Table 113's widths.

The evidence is split, and it is evidence only: the PDF/A-1 suite names the first source *pass*, the
PDF/UA-1 suite names the second *fail* under the same sentence, and veraPDF fails the first at 2b and
passes it at 1b.

## Proposal

Report a name the `/CharSet` states and the program does not define, under section 5.1 and Table 122,
as a second finding of the same row or a row of its own, in both families (ISO 14289-1 section
7.21.4.2 reads the same `pdf_font::shown` helper). It is deferred rather than taken because it turns a
definition in a table into a breach. Before it is taken, read ADR 5856 again to check it is the same
step.

## Consequences

- Nothing changes in this round. The next validator round takes it first.
- For lane 4, once accepted: a `/CharSet` naming an undefined glyph is restated from the program's
  charset, which moves no content.
- **Taken by ADR 5949** (session 2718): a breach, under section 6.2.11.4.2 read through its second
  note, as ADR 3265 read the same subclause for `/CIDSet`; built in both families.
