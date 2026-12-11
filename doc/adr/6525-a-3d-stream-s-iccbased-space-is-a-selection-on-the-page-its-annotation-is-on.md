# 6525 — A 3D stream's ICCBased space is a selection on the page its annotation is on

Session 2790. Status: **accepted**. Context: ADR 6486, which made the stream's `DeviceRGB` a use on
that page; ADR 2098, the converter's answer to a duplicated profile. Clauses: ISO 19005-4 sections
6.2.3, 6.2.4.2 and 6.2.4.3 and Annex B.2.3; ISO 32000-2 Table 311, its erratum #18, and §8.6.5.5.

## What already judged it

Table 311 admits three values for a 3D stream's `ColorSpace`: the name `DeviceRGB`, a `CalRGB` array,
or an RGB-based `ICCBased` array. The rows that hold a profile to §8.6.5.5 do not read uses. They read
every `ICCBased` array the file states (`for_each_colour_space`, a structural population by choice). So
they already judged a 3D stream's profile, and a unit test now pins that. They judge it at part 2 as
well, as they judge an array under any key. At that part the 3D annotation is forbidden in its own right.

## What did not

Section 6.2.4.2's last requirement binds a space that is *used*, and its row reads the survey's
selections. Annex B.2.3 has the artwork specified in the space the stream's entry names, so an `ICCBased`
space there is used on the annotation's page. `Walk::three_d_artwork` records it as an `IccSelection`
there: reached directly, at the stream's entry, beside the page's output intent and the page group's
blending profile. It is recorded whatever its family. Table 311 admits only an RGB-based profile, but a
CMYK one is still the space the artwork is specified in, and a CMYK one is the only kind the row can fail.
No part 2 row reads selections, so the selection carries no part flag. Its type's documentation says so.

A `CalRGB` array is device-independent, and no row of section 6.2.4 restricts one. Section 6.2.4.3 and
section 6.2.3 judge device spaces only. So nothing is recorded for it, and a test pins that it wants no
licence where `DeviceRGB` does.

## The converter

The duplicate collapse answers the artwork as it answers a page's space: every array naming the profile
becomes `DeviceCMYK`, which the intent's own profile renders. Table 311 admits neither a CMYK profile nor
`DeviceCMYK`, so the file breaks that table before the conversion and after it alike. This reader does not
draw the artwork (the clause 13 exclusion); it draws the annotation's appearance, which is unchanged.
`tests/archive_three_d_artwork.rs` holds that answer, and holds the `DefaultRGB` route for a page whose
only RGB use is the artwork, beside a CMYK intent.

## The corpus

A census of the 3 413 files under `doc/veraPDF-corpus`, `doc/corpora` and `doc/corpora-own`, object
streams expanded with qpdf and calibrated on a planted array inside one, found 18 3D streams. Three
name a space, all in the PDF/A-4e folders: `CalRGB` in `6-2-4-1-t01-pass-a`, an RGB `ICCBased` in
`6-2-4-1-t01-pass-b`, and `DeviceRGB` in `6-2-4-3-t02-fail-a`. None is a CMYK duplicate, so no verdict
moves. qpdf could not read 32 files under `doc/corpora`.
