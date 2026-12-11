# 2786 — A descriptor's unstated extent and a descent above zero, classed and written as the font states them

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2786` (`main` after 2782).
ADRs 6493 and 6494; ADRs 6495 to 6500 unused; Q2287 unused.

**The reading (ADR 6493).** Table 120 types `/Ascent` and `/Descent` as numbers, required except for
Type 3 fonts, and Issue #190 makes `/Descent` a number less than or equal to zero; ISO 32000-1's
Table 122 prints the same rows. §9.8.2 states no sign (the brief's premise). So both departures are
the file's, not a bound of the reader's: `font/descriptor-extent-unstated` (absent or no number,
outside Type 3, `extent_required`) and `font/descent-positive`, logged in `vertical_extent` and
mapped to section 5.1 alone.

**The census, before mapping.** Converter fixtures: 83 descriptors, 3 without `/Ascent` (already
failing on `/Flags`); validator: 36, 19 without either; none positive. ADR 6445's "79 of 82" did not
hold. Outside it, pdf-font's `symbolic_font_with_binary_program` stated neither, and two exact-log
tests heard the class; it now states the em box, which reads as before.

**The construction (ADR 6494).** Inside section 5.1's whole-file rewrite, which stays
`Mechanical`: a `/Descent` above zero is written negated in its own type, the reading this viewer
gives it; an unstated entry is written from the embedded sfnt program's `hhea`, and a stated one
stays the producer's. That is mechanical only because the program states it. Type 1 and bare CFF
programs state no pair, so their descriptors, and those embedding none, are left to the output's
check, which refuses by the class's name (`base_standard/descriptor_extents.rs`).

**Tests.** Two on the log in pdf-font; the converter's `descriptor_extent` holds a conforming
control, each departure failing section 5.1 alone, and both conversions at 2b and 4, which failed
first (neither file converted). veraPDF finds all eight outputs compliant, four at each part.

**Teaching.** Re-read whole, nothing false, stamped: the glyph walk's whole walk and Stages 1 to 4,
the selection walk's Stage 1, the PDF/A walk's whole walk and Stage 3. **Ledger:** no row changed
(§9.8.1, §9.8.2 stay `implemented`); ADR 6445's Status line points to ADR 6493.

**Gates.** One `final.sh` over `-p pdf-font -p pdf-archive -p pdf-archive-convert -p pdf-model`
(pdf-model added: the classes reach a page's repaired list), plus the gates worker, pdf-model's three
corpus gates, `archive_corpus` and the validator's `corpus`: 14 stages. Written before the run; the
statuses and the audit difference are in the round's report.

**Left, in order.** (1) A substituted program's `hhea` written into the descriptor the embedding route
keeps, where the source embeds none. (2) A Type 1 or CFF program's extent, which would be measured,
not stated. (3) A zero `/Descent` at part 2 against ISO 32000-1's printed sentence (no repair).
