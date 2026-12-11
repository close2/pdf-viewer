# 6367 — A CFF width is read with its Private DICT's own numbers

Session 2770. Status: **accepted**. Context: CLAUDE.md principle 5; ADRs 2540, 3185; review 2314
finding T01. Code: `pdf_font::cff`'s `evaluated_widths`, `StatedWidths`, `width_operand`,
`nominal_width`. Tests: `cff::width_tests::a_real_nominal_width_is_added_as_the_dict_states_it`,
`a_real_default_width_is_read_as_the_dict_states_it`,
`a_width_restated_under_a_real_nominal_width_reads_back_as_asked`, and
`cff::scale_tests::a_real_nominal_width_is_read_as_the_number_it_states`.

## Context

Adobe Technical Note #5176's Table 23 gives `defaultWidthX` and `nominalWidthX` the type number,
default 0, and Technical Note #5177 section 3.1 makes a charstring's width its operand added to
`nominalWidthX`, or `defaultWidthX` where it states none (neither note is held in `doc/`; this is
their reading, as ADR 3185's). `read-fonts` floors both entries on read, as FreeType does, and the
tree followed it: a test asserted that a real 495.5 reads 495, an expected value taken from the
dependency. Under it a width operand of 4.5 read 499.5 and a `defaultWidthX` of 250.5 read 250,
in the widths the PDF/A row compares and the substitute metrics use.

## Decision

The reader asks `read-fonts` only for the charstring's width operand (`ps::cs::evaluate`, which
returns it as stated) and adds the Private DICT's numbers itself, found the way `read-fonts` finds
the DICT for the subfont; a name-keyed Top DICT naming no Private DICT is Table 23's zeros. The
writer states the advance against the same number: a three-byte integer operand where the
difference is whole, and a five-byte 16.16 operand (Technical Note #5177's operator 255) where
`nominalWidthX` carries a fraction, so the program reads back the advance it was asked for.

## Consequences

Programs with whole-number entries, which are nearly all, read and are written as before. The
floor is `read-fonts`' documented choice and no longer reaches this tree; reporting it upstream is
left to the owner.
