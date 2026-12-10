# 5878 — One budget for a font program, through every writer walk

Session 2709. Status: **accepted** and **built**. Context: CLAUDE.md principle 3; review 2492 finding
U10, review 2498's R06; ADR 2628 (`PROGRAM_SEAC_OPERATIONS`, the shape), ADR 4027 (the Type 1 defect
walk), ADR 5654 (U04).
Code: `crates/pdf-font/src/cff.rs` (`PROGRAM_OPERATIONS`, `ProgramBudget`, `PROGRAM_BYTES`,
`first_reserved_seac`, `subroutine_body`, `charstring_with_advance`, `readable_font_dicts`),
`cff_cids_given.rs`, `cff_stretch.rs`, `embed/reach.rs` (`Reached::walk_within`), `embed/accented.rs`,
`embed/cff.rs` (`Closure::of`), `embed.rs` (`Refusal::PastItsBudget`), `type1.rs`,
`upstream_defect/type1.rs`, `type1_to_cff.rs`.
Tests: `pdf-font` `hostile_programs::a_type1_program_past_its_budget_is_refused_by_name_before_it_is_drawn`
(4 096 glyphs, each a subroutine fan-out of about 262 000 operations, under 20 s and 64 MiB: 0.4 s).
Plant run: with the budget never charged the conversion wrote the program after 104 s of processor.

## Decision

1. **One budget per program per writer.** `PROGRAM_SEAC_OPERATIONS` becomes `PROGRAM_OPERATIONS`
   (32 × 10⁶, ADR 2628's figure) and `ProgramBudget` carries what is left: each glyph's walk is given
   the smaller of `CHARSTRING_OPERATIONS` and what is left, and charged what it read.
2. **Each walk answers a spent budget by name or on the side it already errs on.** `type1_to_cff`
   refuses ("pass the bound of 32 000 000 operands and operators"); `Closure::of` refuses with
   `Refusal::PastItsBudget` rather than keeping the face whole, since the walks after a subset would
   spend as much again; an advance restatement refuses with `NotRestated::Program`;
   `readable_font_dicts` counts every later glyph lost, its existing side.
3. **The price is paid once.** A Type 1 program is priced by its defect walk over every glyph, before
   any glyph is drawn, translated or proved; those later walks run the same charstrings, so they are a
   constant multiple of a priced program. A glyph the walk stops in before its end (a blend, a `seac`
   in a component) is priced at what it read; the interpreter's own limits bound the rest.
4. **What a writer emits is capped before it is held**: `PROGRAM_BYTES` (64 MiB) over the translated
   Type 1 charstrings and the stretched ones; the existing `MOST_CID_BYTES_GIVEN` and `Path`'s own
   bound stand for theirs.

## Cost

A legitimate program past 32 × 10⁶ operations of walks is refused; ADR 2628 measured none near it.
