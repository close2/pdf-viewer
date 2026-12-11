# 6486 — A 3D stream's DeviceRGB is judged at part 4 through the page its annotation is on

Session 2785. Status: **accepted**. Carries out ADR 6389's `SpecAgainstUs` ruling on PDF/A-4e's
`6-2-4-3-t02-fail-a`, which superseded ADR 5859 item 5. Clauses: ISO 19005-4 sections 6.2.3, 6.2.4.3
and B.2.3; ISO 19005-2 section 6.2.4.3; ISO 32000-2 Tables 309, 311 and 314, its erratum #18, and
§8.6.5.6; ISO 32000-1:2008 Table 300.

## The reading

Table 311 makes a 3D stream's `ColorSpace` "The RGB colour space in which the 3D artwork's colour
values are encoded", and erratum #18, ISO approved, adds that where the name is `DeviceRGB` and the
page on which the annotation referencing the stream is used has a `DefaultRGB`, that default is used,
by §8.6.5.6. So the name is a use of `DeviceRGB` on that page, remapped by that page's default as
section 6.2.4.3's first licence names, and the subclause governs it; Annex B.2.3 is addressed to a
processor that colour manages 3D artwork and exempts no file (ADR 6389).

## Where it is recorded, and who reads it

The survey's page walk records it (`Walk::three_d_artwork`): a page annotation of subtype `3D` whose
`3DD` is the stream, or a 3D reference dictionary whose own `3DD` is (Tables 309 and 314), naming
`DeviceRGB`. It is a `DeviceColour` on the annotation's page, its default read from the page's
resources as the page content's is, its blending space the page group's that the annotations'
appearances are walked under, its route direct. A `CalRGB` or `ICCBased` entry is not a device space
and is not recorded; an absent one names no space. Part 4's `DeviceRGB` row judges it, and part 4's
section 6.2.3 page row counts it as a device colour on that page. The rows for alternate and
underlying spaces select by route, and the `DeviceCMYK` and `DeviceGray` rows by family, so none of
them sees it.

## Part 2 passes over it

ISO 32000-1:2008's Table 300 lists no `ColorSpace` for a 3D stream, so in a PDF/A-2 file the name
selects nothing. `DeviceColour::only_in_iso_32000_2` says so, and part 2's rows skip such a use.

## The converter

Its `DeviceRGB` remedy is unchanged and answers the use: an RGB output intent licenses it on every
page, and where the profile in hand is of another family the `DefaultRGB` it writes into each
resource dictionary explicitly associated with a content stream includes the page's, the one erratum
#18 reads. Both routes read the survey's device colours. The witness, converted to 4e, took the
intent, our validator held the output conforming over 143 requirements, and veraPDF 1.30.3 passes it
at 4e and fails the source. One consequence is lane 4's to weigh: at a part 2 target the converter's
`default_rgb::draws_in_rgb` counts this use too, so where another row already asks for a
`DefaultRGB` and this is the file's only `DeviceRGB`, the default answers nothing.

## The corpus

The witness now fails under section 6.2.4.3 and agrees, so its ruling is retired. A census of the
PDF/A-4, 4f and 4e folders with object streams expanded found three 3D annotations in the first two,
none naming `DeviceRGB`, and in 4e only this witness names it on a 3D stream.
