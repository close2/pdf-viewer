# 7038 — A bare CFF's unencoded code names no glyph

Session 2854. Status: **accepted**, a reading with no change in behaviour, recorded in
`crates/pdf-archive/src/table/fonts.rs` (`widths_agree_with_the_program`'s passed-over list). Context: ADR 6678, which
left this for want of the text; `doc/questions/Q2310` and `A2310`. Clauses: ISO 19005-2 section 6.2.11.5; ISO 19005-4
section 6.2.10.5; Adobe Technical Note #5176 sections 11 and 12 and Appendix B (cited and paraphrased).

## The question

ADR 6678 holds a code a Type 1 program's encoding selects `.notdef` *by name* to `.notdef`'s width, and passes over a
code that reaches glyph 0 by a fallback. Which of the two a bare CFF's code is, where the program's own encoding
gives it no glyph, needed #5176.

## What the text says

Section 11 describes the charset and the encoding as arrays parallel to the glyphs, indexed by glyph, and makes
glyph 0 `.notdef` by definition, present in every font, and *unencoded*, so that neither array represents it.
Section 12 adds that every glyph no custom or predefined encoding specifies is unencoded, and its note 4 says a
predefined encoding maps codes to string identifiers and a custom one codes to glyphs. Appendix B prints the two
predefined encodings with `.notdef` (identifier 0) at every code they assign nothing.

## The decision

**The program names no glyph for such a code.** A CFF's encoding is a statement about glyphs, glyph 0 is never
encoded, and Appendix B's `.notdef` rows are a code-to-identifier table's spelling of a code with no glyph rather
than a choice of `.notdef`. That differs from a Type 1 program, whose encoding array holds the *name* `.notdef` at
the slots it fills (ADR 6645), and the two texts are what differ. So the code is the fallback case: its width is a
statement about a character the program lacks, and section 6.2.11.8 is the clause that is about it. The behaviour
already did this, because `program_glyph` declines glyph 0 and `named_notdef` reads only a Type 1 program; what
changes is that the reason is now the text and not the absence of it.

**What stays open.** A PDF `/Differences` entry naming `.notdef` in a bare CFF selects glyph 0 by name, which
section 11 says every font has; holding it to that width needs `pdf-font` to tell a name the PDF encoding chose from
one the program's built-in encoding supplied, which `selected_glyph_name` does not yet. It is the next item of the
bare-CFF work and touches `pdf-font`.
