# 5590 — A substituted composite font's widths, measured, and a widget the corpus gate could not place

Session 2673. Status: **accepted**.
Context: `doc/todo/21-font-substitution.md` §4; ADRs 0358, 3121, 1081, 1401.
Files: `crates/pdf-font/examples/composite_width_census.rs`, `crates/pdf-model/tests/corpus.rs`.

## 1. The composite half of §4 has an instrument, and its first reading

ADR 0358 condenses a substituted *simple* font to the widths its `/Widths` states. Table 109
binds that array to the program the document meant. ADR 0358 left a substituted *composite* font
outside the rule, because §9.7.4.2 reaches such a font only by character. The todo's witness for
lifting that is a document with a `/W` array, a `/ToUnicode` and a non-embedded descendant that a
face on this machine covers.

`composite_width_census` takes the measurement:

- It loads every non-embedded `Type0` font through `LoadedFont::load` and keeps those that load
  substituted.
- It walks every code the encoding `CMap` makes addressable, and keeps a code whose CID has an
  entry of its own in `/W` (Table 115, §9.7.4.3) and whose §9.10.2 character is one character.
- It divides that stated width by the chosen face's `hmtx` advance for the character, and prints
  ADR 0358's statistic (the median) beside how many of the codes agree within 1%.

Over the 974 and `doc/corpora`, 58 `Type0` fonts embed no program and 31 load substituted. 25
have 8 or more codes to compare.

- **Every Latin-named one agrees.** `/ArialMT`, `/Arial,Bold`, `/TimesNewRomanPSMT-Identity-H`
  and `/TimesNewRoman,Bold` sit at a median of 1.000, and nearly every code agrees. The faces are
  metric-compatible.
- **Every one below 1 is a CJK font, and the disagreement is a `/W` *exception range*, not a
  narrower face.** A CJK producer's `/W` states only the exceptions to `/DW`: the collection's
  proportional or half-width Latin and kana. A median over those ranges compares one script's
  forms against the face's forms of the same characters. `noembed-identity.pdf` gives 0.500 over
  CIDs 231–632 and shows five CIDs above 840 that take `/DW`. `issue3521.pdf`'s four fonts give
  0.82 to 0.86, and the page shows ideographs only.
- **No page among them draws heavier than a reference.** `issue3521.pdf`, `issue19182.pdf` and
  `noembed-identity-2.pdf`, rendered at 144 dpi beside `pdftoppm`, have ink of 0.427/0.427,
  0.838/0.867 and 0.426/0.425 of 255. If a face drew wider than its stated widths, its letters
  would collide and add ink.

**So the restriction stands, and for a sharper reason than ADR 0358 gave.** ADR 0358's rule scales
the whole font by one median. A composite font's `/W` is typically a list of ranges, not a
statement about every glyph, so one median over it would condense a page's ideographs to fit its
half-width Latin. That makes it the wrong construction for this population, not merely an
unwitnessed one. The witness the todo asks for becomes narrower: **a page that *shows* codes
covered by a `/W` range its substitute draws wider than stated.** The census reads capacity, not
incidence (pdf-font reads no content stream), so it finds candidates and the page decides.

## 2. The corpus gate's composition had no row for ADR 3121's widget sentence

`variable_text` writes "a font program its value is set in is unusable (…), so what is set in it is
laid out in the substitute face its font dictionary describes (§9.5)". It writes this for a widget
whose value's program does not parse. `PDFBOX-3148-2-fuzzed.pdf`, whose `/Verdana` `/FontFile2`
does not decode, raises it. `whose_defect` had no marker for it, so the corpus gate stopped on
`unplaced` on `main`. The new row places it under the file, consistent with "an embedded font
program that would not parse". `a_widget_set_in_the_substitute_of_an_unusable_program_is_the_files`
holds the sentence `variable_text` writes, and it failed before the row was added.
