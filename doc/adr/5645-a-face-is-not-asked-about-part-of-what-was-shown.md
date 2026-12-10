# 5645 — A face is not asked about part of what was shown

Session 2680. Status: **accepted**. Context: review 2380 finding V01, its whole-face half; ADR 5625;
ISO 19005-2 sections 6.2.11.5 and 6.2.11.8, ISO 19005-4 sections 6.2.10.5 and 6.2.10.9.

## Context

ADR 5625 made the three routes that cut a program refuse a font the survey kept only a prefix of.
Three routes do not cut a program but ask one about the codes the survey saw: `face_widths` asks
the whole substituted face for a glyph and a width of each, `composite::shown_widths` asks a
supplied composite program for each CID, and `restate_metrics` compares the file's own program with
the dictionary's widths and vertical advances. Past the prefix, a code the face lacks reaches
`.notdef`, and a width that disagrees goes unrestated; the second verdict, which abstains on an
incomplete font, cannot see either. The premise holds: all three read `SelectedFont::shown` and
none asked `shown_complete`.

## Decision

All three refuse such a font by name (`fonts::SHOWN_NOT_ALL_ASKED`), a reason of its own because
it names the two sections a question asked of a whole face answers rather than the subsetting
section. `restate_metrics` asks only where the conversion is asked to make the widths or the
vertical advances agree, so a document past the budget whose fonts all agree converts as before.
The comparison with another font sharing a program (`another_font_differs`) reads the refusal as
"may differ" and writes a copy, which is the safe answer.

A narrower rule was weighed and set aside: a simple font's 256 codes could stand in for what was
shown. But a code the encoding sends to `.notdef` would then refuse fonts that never draw it, and
a width restated for a code never drawn changes a program nothing asked to change (ADR 0947).

## Consequences

`fonts::tests::the_whole_face_is_not_asked_about_part_of_what_was_shown`,
`fonts::tests::the_files_own_program_is_not_compared_over_part_of_what_was_shown` and
`fonts::composite::tests::a_supplied_program_is_not_asked_about_part_of_what_was_shown` hold both
sides. V01 is closed.
