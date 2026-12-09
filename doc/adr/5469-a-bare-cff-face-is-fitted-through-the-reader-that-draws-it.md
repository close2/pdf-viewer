# 5469 — A bare CFF face is fitted, and proved through the reader that draws it

Session 2658. Status: **accepted**. ADRs 0358, 0988, 2769, 2789, 4989, 5341; `doc/questions/A2116`;
ISO 32000-2 §9.2.4, §9.6.2, §9.8, §9.9 (Tables 124 and 125); ISO 14289-1 section 7.21.5.

## Context

ADR 5341 gives a filled field's unembedded simple `/DA` font, at widths not the shipped face's, a
copy of the face fitted to them, and refused it for a bare Compact Font Format face because
`fitted::outlines` wrote no bare program. Ten of the shipped faces are bare CFF programs — the Foxit
Times, Courier, Symbol and Dingbats faces — so a field in Times at the producer's own widths still
lost the PDF/UA claim (ADR 4989).

`stretch_cff` refused a bare program on two readings of the bare reader (`read-fonts`'
`CffFontRef::draw` at no pixel size, which states a coordinate's whole part): a point on the 16.16
grid would be drawn at its floor, and whole units would make two points a unit apart one point.
ADR 2789's writer, `cff::with_outlines_scaled`, already answers both: it states every scaled x as a
whole unit and every y as it was, so the bare reader draws exactly what it states, and it does not
state a line whose two ends round to one point, which the read-back admits by name.

## Decision

1. **`stretch::bare_cff_outlines`** writes the fitting into a bare program: the same scale range
   and default `FontMatrix` as `cff_outlines`, `with_outlines_scaled`'s charstrings, and the
   read-back proof (ADR 0988) run through the bare reader the viewer draws such a face with
   (`cff::draw`): the same commands, each y the same, each x within one unit of `x × scale`, the
   charstring widths unchanged. A bare program has no `hmtx`, `head` or `hhea` to follow.
2. **`fitted::outlines`** sends `Format::BareCff` to it, so `fitted::face` — scale, then
   `restate::with_widths` (`cff::with_advances`), then the rename, which leaves a bare program as
   it is because the Foxit licence (`LICENSE_FOXIT`) reserves no name — writes the copy, and
   `stretch::within_in_ems` reads a bare program's em from its `FontMatrix`.
3. **The field writer** (`shipped_program::fitted_copy`) fits both shipped formats. The copy goes
   under the producer's `Type1` dictionary as §9.9's `/FontFile3` with `/Subtype /Type1C`, the
   row the unmodified face already took; a descriptor it is given is measured off the copy
   (`Measured::of_cff`). It is held to the window as ADR 5341 holds a `glyf` copy: read back by
   `LoadedFont`, each shown code the same glyph at the bit-identical width, the program advance
   within 1/1000 unit, and the outline within `fitted::draws_as_written`'s distance.
4. **The archive gains the same construction**: `described.rs` asks `fitted::outlines` and
   `fitted::face` for the fitting the keeping profile writes (ADR 2769), so a bare Foxit face it
   formerly embedded unmodified with the loss `substitute-stretch` named is now written fitted.

## What is retired

ADR 5341's decision 3 sentence "A bare Compact Font Format face is refused as before
(`fitted::outlines` writes no bare program)", and `stretch_cff`'s module paragraph refusing a bare
program. `FieldFontNotEmbedded` remains for a font drawn from a machine's face, and for two shown
codes reaching one glyph at two widths.

## Witnesses

pdf-model: `a_typed_value_in_a_bare_cff_da_font_at_widths_not_the_faces_embeds_a_fitted_copy`
(Times, Courier and Symbol, failing before the change with the claim removed), and ADR 4989's
test now on a Times whose `/Differences` name, at the code a typed character reaches, a glyph the
face does not hold. pdf-font: `every_shipped_bare_cff_face_draws_its_outlines_at_the_windows_scale`,
`a_times_at_widths_not_the_faces_is_given_the_face_fitted`, and the read-back's plant through the
bare reader in `the_read_back_refuses_a_cff_outline_that_was_not_scaled`.
