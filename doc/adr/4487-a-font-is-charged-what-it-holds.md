# 4487 — A font is charged what it holds, and keeps outlines to a bound

Session 2528. Status: **accepted**. Context: the owner's `doc/questions/A1719` (option 1 with
option 3's per-part caps), review 2492's U05 and U06, ADRs 0710 and 4485.

**The decision.** `pdf-font` reports, and never charges:

- `LoadedFont::loaded_bytes` is the font itself, its program, its composite `CMap`, its
  `/ToUnicode` and the collection's, and its widths, and `LoadedFont::resident_bytes` adds its kept
  outlines;
- `LoadedFont::outline_bytes` is the outlines alone;
- `ToUnicode::resident_bytes` is counted once, since no public method changes a parsed table;
- `CMap::resident_bytes` and `crate::Runs` report their parts the same way.

`pdf_model::Type3Font::resident_bytes` charges a Type 3 font its encoding, `/CharProcs` and
`/Resources` entries, widths and `/ToUnicode`, where it was charged nothing before.

`FontCache` charges every kept font its resident size. It takes the charge again at each lookup,
because outlines grow after a font is kept. The page's resident account charges each distinct font
once, at its first `Tf` or `/Font` selection, by `LoadedFont::loaded_bytes`: the resident size less
the kept outlines.

**Why the account does not charge outlines.** A font's kept outlines depend on which glyphs every
interpretation through the same `FontCache` drew before. Charging them made the fonts line of page
10 of a replaced interpretation differ from the whole one's (`tests/replacement.rs`, 791 731
against 826 931 bytes). A refusal must be a function of the document. So the outlines are bounded
where they are kept, by the per-font cap, and the document's cache charges them.

**The per-part cap built here is the outlines'.** `pdf_font::MAX_OUTLINE_BYTES` is 64 MiB per
font. A glyph past it is built, drawn and dropped rather than kept. So one font grows at most that
much between the selections that charge it.

**`FONT_BUDGET` is now 4 MiB of resident bytes.** ADR 0710's measurement chose 2 MiB of program
and measured about as much again held beside it. 4 MiB of resident bytes therefore holds those
fonts, inside the owner's band of "below 10 MB".

**Left open.** The caps for `/ToUnicode` destinations (U02) and glyph names (U03) are not built in
this round.

**Costs.** One lock of the outline cache per cache lookup, and one map entry per font a page
selects. A page that draws many fonts' outlines to their caps is bounded only by the cap times its
fonts: no deterministic outline charge per interpretation is built here.
