# 5653 — A bare CFF's glyph names are shared, and bounded in length

Session 2681. Status: **accepted** and **built**. Context: ISO 32000-2 §9.6.5.2 (a name-keyed
program's names and encoding), §9.9 (Adobe Technical Note #5176 as the format of `/FontFile3`
`/Type1C`), ISO 32000-2 Annex C, CLAUDE.md principle 3; review 2492 finding U03, review 2498's C6.
Code: `crates/pdf-font/src/cff.rs` (`CodeToGlyph::read`, `CffError::GlyphNameTooLong`,
`MAX_GLYPH_NAME_BYTES`), `crates/pdf-font/src/name_keyed.rs` (`NameKeyed`), `crates/pdf-font/src/type1.rs`.
Tests: `pdf-font` `tests/hostile_programs.rs`'s `a_name_every_glyph_shares_is_held_once` and
`a_name_past_the_bound_refuses_the_program_by_name`.

## Context

A CFF charset gives each glyph a string identifier, and nothing stops it giving one identifier to
every glyph. `CodeToGlyph::read` copied the string per glyph, so 65 535 glyphs sharing a one-mebibyte
string held 64 GiB, at load, on the page-one path. Sharing alone leaves one product: the 256 codes
of a built-in encoding each copy their glyph's name into the font's `GlyphNames` table, which holds
owned text.

The audit asked for the format's own limit on a name's length. Technical Note #5176's Appendix B is
not in `doc/specs/`, so its figure cannot be verified here. ISO 32000-1 Annex C recommended 127 bytes
for a name object; ISO 32000-2 Annex C keeps that only as history. No clause in reach bounds a glyph
name.

## Decision

1. **A name is held once per string identifier** and shared as an `Arc<str>` by every glyph and
   every code that answers it: `NameKeyed::by_name`'s keys and `builtin_names` are `Arc<str>`. What
   the reader holds is the program's distinct strings plus a pointer a glyph.
2. **A glyph name longer than `MAX_GLYPH_NAME_BYTES` (1024) refuses the program by name**
   (`CffError::GlyphNameTooLong`, naming the first glyph that carries it). This is a choice, not a
   figure the standard states: eight times the 127 bytes ISO 32000-1 recommended, which admits every
   name a font is known to carry and caps the 256 copies `GlyphNames` makes at 256 KiB.

## Consequences

- A program with a longer glyph name does not load, and the font falls back as any unreadable
  program does, reported. Its cost: such a program draws with a substitute rather than its own
  glyphs. The alternative, keeping the font and dropping the name, would be a silent cut.
- The figure is reopened by reading Technical Note #5176 Appendix B: if it states a limit, the
  constant cites it.
