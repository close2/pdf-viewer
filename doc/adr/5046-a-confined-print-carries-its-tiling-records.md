# 5046 — A confined print carries its tiling records

Session 2605. Status: **accepted**. Closes ADR 4981's and ADR 5031's "the confined protocol carries
none"; ADRs 4494, 4741, 5045. ISO 32000-2 §8.7.3.

## Context

`viewer-confined`'s print page crossed its glyph marks with `tiling: None` and no tiled fills, so a
print from a confined interpretation kept every tile and, for tiled text, lost the text.

## Decision

1. **The cells ride in the list's body.** A tiling's cell is commands of the page's own list —
   its clips, masks and paths — so each crosses in the body after the commands, its paths interned
   with the list's; a tiled region's outline, which no command paints, is interned too. Only a
   marked print page's list carries them; every other list, and so every frame, states none.
2. **The records after the marks.** A glyph mark states whether it is tiled and then its record;
   the tiled fills follow the colour marks as a table: outline index, transform, part (a rule, or a
   stroke and a soft-mask index) and the record — the range of commands, the clip's presence and
   index, the cell's index, the matrix, the steps, the site and the box.
3. **Bounded and refused by name**, as every table is (ADR 4741's shape): each count against
   the bytes left at its least size; tiles past the list's commands or an empty range
   (`a tiling mark's commands`), a clip, a cell, an outline or a shape past its table, and a step
   of zero or a value not finite (`a tiling mark's lattice`) are refusals naming the field.

## Consequences

`viewer-confined`'s `a_print_page_carries_its_tiling_records_across` and
`a_hostile_tiling_record_is_refused_by_name`. The host's spool now gets the brushes a process that
interprets in place gets; the writer's check still decides each.
