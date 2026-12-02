# 4263 — A symbolic font's unselected name is the character chosen where every method fails

Session 2457. Status: **accepted**. Context: ADR 3429 (a symbolic `TrueType` font's ignored
`/Encoding` is a recorded recovery), ADR 0067 (the program names the glyph it drew).

**What turned.** `pdf-model`'s `text_extraction` walk found four pdf.js documents newly below 90% of
`pdftotext`'s words — `canvas.pdf` at 0 of 182. Bisected with `pdf-model`'s `readback` example on
`canvas.pdf` between 1f31c23d9 and 830c8045a: the first commit reading it back blank is 2ae60ea3e
(round 2182, audit 2180's B02). All four are subsets whose descriptor sets the Symbolic flag and
whose `/Encoding` names every code through `/Differences`; three embed a program whose only `cmap`
is a (3, 0) subtable.

**Two readings, one of them ours wrong.**

1. **The (3, 0) subtable is no statement about characters.** §9.6.5.4: such a subtable "should map
   from character codes in the range 0xF000 to 0xF0FF by prepending the single-byte codes in the
   (1, 0) subtable with 0xF0". `invert_charmap` inverted whatever `skrifa`'s `Charmap` selected, and
   for a font with no Unicode subtable it selects the symbol one, so each glyph was "named" U+F001,
   U+F002 and on — the Private Use Area, which §14.8.2.6.1 says "should only be used if no other
   Unicode value is available". `text_from_the_code`'s own documentation already said inverting a
   (3, 0) subtable "gives *codes* rather than Unicode, so every method above correctly declines";
   the code did not. It now inverts nothing for a symbol subtable.
2. **The character chosen is the producer's name for the code.** ADR 3429's third decision stands:
   §9.10.2's second method applies where "the glyph selection algorithm (see 9.6.5) uses a glyph
   name", and for these fonts it did not. The clause then ends: "If these methods fail to produce
   a Unicode value, there is no way to determine what the character code represents in which case
   a PDF processor may choose a character code of their choosing." This reader's choice, below what
   the program says of the glyph it drew and above the code itself, is the name the ignored
   `/Encoding` writes for the code, through the Adobe Glyph List. It is a choice, written as one: it
   selects no glyph and is read by nothing but `LoadedFont::text`.

**Rejected.** Holding the four in `TEXT_BELOW_FLOOR` as the clause's silence: the clause is silent,
but the silence is a permission, and spending it on U+F001 when the file names `h` is the worse
choice by the standard's own preference against the Private Use Area. Putting the names back into
the second method: that is the reading audit 2180 retired.

**Test.** `pdf-font`'s `a_symbolic_fonts_unselected_name_is_the_character_chosen_where_every_method_fails`
— a shipped face with a (3, 0) format 4 `cmap` and no `post` names, `/Differences [1 /h /i]` — read
`"\u{f001}"` before and reads `h` and `i` after.
