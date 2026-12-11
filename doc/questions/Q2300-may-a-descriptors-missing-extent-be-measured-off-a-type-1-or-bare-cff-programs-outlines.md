# Q2300 — May a descriptor's missing extent be measured off a Type 1 or bare CFF program's outlines?

Source: round 2799; the item ADR 6494 left, ADR 6573, `doc/questions/A48`.
Status: **open** — answered when `A2300-may-a-descriptors-missing-extent-be-measured-off-a-type-1-or-bare-cff-programs-outlines.md` exists beside this file.

## What was found

Table 120 requires `/Ascent` and `/Descent` in the descriptor of every font that is not Type 3.
Where one is missing, the converter writes the number the embedded program states: an sfnt
program's `hhea` ascender or descender, scaled to thousandths. It classes that write `Mechanical`
only because the program states the number (ADR 6494, ADR 6573). A Type 1 program and a bare CFF
one state no such pair; their font dictionaries carry a `FontBBox` and no ascender or descender. The
converter writes nothing into such a descriptor, and the output's check refuses the conversion
naming `font/descriptor-extent-unstated`.

What is left is to measure the outlines, and Table 120 defines the two entries differently. Ascent
is "The maximum height above the baseline reached by glyphs in this font. The height of glyphs for
accented characters shall be excluded." Descent is "The maximum depth below the baseline reached by
glyphs in this font."

- **The Descent is fixed by the outlines.** It is the lowest point any glyph's filled shape reaches.
  Measuring it takes arithmetic only: a curve's extreme point, not its control points.
- **The Ascent is not.** It excludes glyphs for accented characters, and no clause says which glyphs
  those are. A Type 1 program marks some: a glyph built by `seac`, and a Type 2 charstring's
  four-argument `endchar`. Glyph names mark others, through the Adobe Glyph List and Unicode's
  canonical decompositions. Some glyphs carry neither mark: a subset's `g42`, a CID-keyed program's
  glyphs, an accented letter drawn as plain outlines. The file cannot class those, so any rule for
  them is the converter's own.

A census on 2026-12-11 found no file the class stops. It ran `qpdf --json=2` over every PDF under
`doc/corpora` (601 files, 36 of which do not open) and `doc/corpora-own` (2 files). A descriptor
counted if it embeds `/FontFile`, or `/FontFile3` whose `/Subtype` is `/Type1C` or `/CIDFontType0C`,
and lacks a number for `/Ascent` or `/Descent`. None did. Each half of that test fired on its own:
2,278 descriptors embed a program, and 4 lack the pair, all of Type 3 fonts, which Table 120 exempts.

## Why it needs the owner

A48's line is to state an interpretation the standard defines and never fill in an absence. That
line runs between the two entries, not around both. A measured Descent is the clause's own definition
evaluated on the producer's outlines. A measured Ascent is the same, except for a set of glyphs the
clause leaves to the reader, and supplying that set is the converter's choice.

Neither class the brief offered fits. The house's `Mechanical` restatement carries a number somebody
stated (ADR 6494), and nobody stated this one. A loss to authorise takes away something the file
holds, and this would add an assertion the file did not make. The class it would take is A48's own,
`Stated`, whose conditions are a report per document and an `xmpMM:History` entry naming the clause.
A48 granted that class to interpretations the standard defines, and a measured Ascent is one only in
part.

## The question

1. **Refuse as now.** Cost: no code. Such a file is refused naming the class, and a photographed
   page (`page-as-image`) is its only route, at the cost of its text. It frees no file of the corpora.
2. **Measure both, as `Stated`.** The Descent comes from every glyph's exact bounds. The Ascent comes
   from the glyphs not marked accented by `seac`, by a four-argument `endchar`, or by a glyph name
   whose character decomposes canonically with a combining mark; a glyph with no mark counts as
   unaccented. Each write is reported per document and recorded in `xmpMM:History` naming Table 120
   and the rule. Cost: a bounds pass over Type 1 and Type 2 charstrings, and a rule of the
   converter's own written into an archive. The written number also differs from a typographic
   ascent such as `hhea` states, since the tallest unaccented glyph is not a line metric. It frees
   no file of the corpora.
3. **Measure the Descent only, as `Stated`, and keep refusing a missing Ascent.** Cost: the bounds
   pass of 2 without the rule. A descriptor missing only `/Descent` converts; one missing `/Ascent`
   stays refused. It frees no file of the corpora.
4. **Take the Descent from the descriptor's own `/FontBBox`.** The box "should be the smallest
   rectangle enclosing the shape that would result if all of the glyphs of the font were placed with
   their origins coincident and then filled". Where its bottom is at or below the baseline, that
   bottom is the producer's own statement of the depth Descent names. Writing it restates a stated
   number, as ADR 6494's writes do. Its top includes the accented glyphs Ascent excludes, so this
   option answers the Descent only. Cost: little code. The Descent is right only where the
   producer's box is the smallest one, which the clause asks for with "should". It frees no file of
   the corpora.

Suggested answer: 1, reopened when the class first stops a real file. Nothing in the corpora meets
the class today. Options 2 and 3 write a number its producer never stated. Option 4 restates the
producer's own number but answers only half of a descriptor that, where it occurs, may lack both
entries. When such a file appears, option 4 is the first to weigh, because it carries a number the
producer wrote.

## What the tree does meanwhile

The converter refuses such a file naming `font/descriptor-extent-unstated`
(`crates/pdf-archive-convert/src/base_standard/descriptor_extents.rs`, ADR 6494). Nothing is built.
