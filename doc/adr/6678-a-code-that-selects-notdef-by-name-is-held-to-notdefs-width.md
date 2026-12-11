# 6678 — A code that selects `.notdef` by name is held to `.notdef`'s width

Session 2809. Status: **accepted**, built in `crates/pdf-font/src/loading/program.rs` (`LoadedFont::named_notdef`)
and `crates/pdf-font/src/loading/advances.rs` (`LoadedFont::program_advance`), which
`crates/pdf-font/src/shown.rs` (`width_disagreement`) and `crates/pdf-archive/src/table/fonts.rs`
(`widths_agree_with_the_program`) read. Context: ADR 6645, whose round left this; ADRs 2948 and 2956. Clauses: ISO
19005-2 section 6.2.11.5; ISO 19005-4 section 6.2.10.5; ISO 32000-2 §9.6.2.1 (Table 109), §9.6.5.2, §9.8.1 (Table 120).

## The question

ADR 6645 gave a code a Type 1 program's own array leaves to its `.notdef` fill the name `.notdef`, and the drawing
step draws that glyph (ADR 2956). The width row still compared nothing for it: `program_advance` takes its glyph from
`program_glyph`, which reads the code table, and the table holds no glyph for the fill. `program_glyph` also declines
glyph 0 outright, so a `/Differences` entry naming `.notdef` was not compared either.

## What the texts say

Part 2's section 6.2.11.5 holds every font embedded and used for rendering to a consistency of the glyph width
information between the font dictionary and the embedded program, to a thousandth of a unit, and names no glyph it
leaves out. Part 4's section 6.2.10.5 states the same for every glyph referenced for rendering, exempting only a glyph
referenced in rendering mode 3. (Both are cited and paraphrased, ADR 0187.)

ISO 32000-2 Table 109 states the producer's side for `/Widths`:

> These widths shall be consistent with the actual widths given in the font program.

and, where a code falls outside `/FirstChar` to `/LastChar`, sends it to the descriptor, whose Table 120 entry says:

> This shall have a predictable effect only if all such codes map to glyphs whose actual widths are the same as the
> value of the MissingWidth entry.

A code whose encoding selects `.notdef` by name maps to that glyph: §9.6.5.2 requires every Type 1 program to
contain "an actual glyph named .notdef", and its charstring states a width in `hsbw` or `sbw` as every other glyph's
does. ADR 2948 already advances such a code by that width where a dictionary states no `/Widths`.

## The decision

**Where the encoding in force selects `.notdef` by name in an embedded Type 1 program, the program's width for the
code is `.notdef`'s.** `LoadedFont::named_notdef` answers the program's own `.notdef` when `selected_glyph_name` is
`.notdef` (the fill, or a `/Differences` entry naming it), and `program_advance` falls back to it after
`program_glyph`. The width row therefore compares the dictionary's width — `/Widths`, or `/MissingWidth` outside the
range — with the program's, as it does for every other glyph.

**What stays declined, and why.** A `.notdef` that stands in for a name the program lacks (§9.6.5.2's substitution)
is a fallback, not the glyph the encoding selects, and its width is a statement about a character the program does
not have; the file already fails section 6.2.11.8 for it. The same holds for CID 0 reached by §9.7.6.3's fallbacks,
and for a code a `TrueType` or CFF table sends to glyph 0. A bare CFF's unencoded code is the same question as this
one, and deciding it needs Technical Note #5176, which is not held (`doc/questions/Q2310`). Layout is not touched:
`metrics::program_widths` reads the program for a dictionary without `/Widths`, and `program_advance` is the
validator's and the converter's instrument only.

## Evidence

ADR 6645's planted pair, unchanged: veraPDF's `6-2-11-8-t01-fail-a` copy with NimbusSans-Regular's Type 1 program under
`/FontFile`, a custom array assigning 65 and 66, no `/Encoding` in the dictionary; the fail file shows `<00>`, which
`/FirstChar 32` sends to `/MissingWidth`, and the control shows `<41>`. Fonts and width rows only; the plant's stream
artefacts, and part 4's identification rows on a file that identifies part 2, are left out.

| file, target | this tree before | this tree now | veraPDF 1.30.3 |
|---|---|---|---|
| fail, 2b | 6.2.11.4.1, 6.2.11.8 | 6.2.11.4.1, **6.2.11.5**, 6.2.11.8 | **6.2.11.5** |
| fail, 4 | 6.2.10.4.1, 6.2.10.9 | 6.2.10.4.1, **6.2.10.5**, 6.2.10.9 | **6.2.10.5**, 6.2.10.7 |
| control, both | none | none | none |

The width row now agrees with veraPDF at both targets. That agreement raises confidence in the reading; it is not its
ground, which is the clause's and Table 109's. The older disagreements ADR 6645 names (6.2.11.4.1, 6.2.11.8, and
6.2.10.7 at 4) are untouched.

## Consequences

- A file whose `/Widths` or `/MissingWidth` disagrees with `.notdef`'s width at a code that names it now fails
  section 6.2.11.5 / 6.2.10.5 as well as 6.2.11.8 / 6.2.10.9. The converter's width restatement takes the
  program's statement from the same `program_advance` (`pdf-archive-convert`'s `program_statement`), so a width it
  restates for this row is `.notdef`'s; which files it restates is its own decision and is not changed here.
- `program_charstring_advance` and `program_vertical_advance` are unchanged: neither reads a Type 1 program.
