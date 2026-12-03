# 4310 — The oracle's held lists, re-read on the pinned `mupdf`

Session 2469. Status: **accepted**. Context: ADR 4309 (the pinned `mupdf` 1.28.0 with colour
management), ADR 4273 (the lists read on Debian's 1.25.1 without it), ADR 4264 (pages that turn
with this machine's references), `doc/questions/A1613`.

**The run.** `pdf-model`'s `oracle` walk on poppler 25.03, `mupdf` 1.28.0 with `lcms2mt` and
ghostscript 10.05.1. Every page was placed by the clause that says why, never toward a reference.

**Back where the notebook held them.** The eleven pages ADR 4273 moved because the `mupdf` drew
without colour management are contradicted again, by `mupdf` and `ghostscript` both on §10.3's ICC
route: `calrgb.pdf` pages 1, 5, 11, 12 and `issue9940.pdf` to `CONTRADICTED_CALRGB_TO_SCREEN`
(§10.3.1); `function_based_shading_cmyk.pdf` pages 1 and 2, `postscript_type4_many_outputs.pdf`
and `transparent.pdf` to `CONTRADICTED_DEVICE_CMYK_CONVERSION` (§10.3.2 NOTE);
`visibility_expressions.pdf` to `CONTRADICTED_VISIBILITY_EXPRESSION` (§8.11.2.2);
`issue3694_reduced.pdf` to `CONTRADICTED_GLYPH_EDGES`. ADR 4273's notes on those groups are
retired with them; `ICC.1-2022-05.pdf` still agrees and `issue6069.pdf`/`issue6108.pdf` stay on a
page we report, which were never the reference's.

**New on this build.** `IOGP-373-07-02-2026-07-v74.pdf` page 1 is contradicted: a `/DeviceCMYK`
cover with no output intent, ours and `poppler` equal to the unit, `mupdf` and `ghostscript`
within two units on Artifex's profile — `CONTRADICTED_DEVICE_CMYK_CONVERSION`, the §10.3.2 NOTE's
choice. `text_field_own_canvas_calc.pdf` page 3 leaves `CONTRADICTED_NEED_APPEARANCES_REGENERATION`
(now empty, its note kept): 1.28.0 regenerates the field and returns white, so one reference draws
the stored appearance — `NOT_COMPARABLE_A_MARK_ONE_REFERENCE_DRAWS`. `freeculture.pdf` page 2 goes
back to `AMBIGUOUS_DENSE_TEXT_AT_BOOK_SIZE` with the rest of its book.

**This machine's `poppler` and `ghostscript`, which ADR 4273 left unplaced.**
`checkbox_no_appearance.pdf` (§12.5.5, `mupdf` synthesises the box) and `issue20453.pdf`
(§9.7.5.2, `ghostscript` substitutes a face) to `NOT_COMPARABLE_A_MARK_ONE_REFERENCE_DRAWS`;
`bug1978317.pdf` (poppler finds no trailer, `gs` is killed at 30 s, ours 0.71 of 255 from `mupdf`)
and `issue18986.pdf` (blank, `gs` alone) to `NOT_COMPARABLE_ONE_REFERENCE_REBUILT_THE_FILE`;
`issue9418.pdf`, which `poppler` now reconstructs, to `AMBIGUOUS_RECOVERED_PAGE_TREE` and
`JUDGED_WITHOUT_A_THIRD_READING`. `bug1050040.pdf`, `issue11651.pdf`, `issue13343.pdf` page 1,
`issue2840.pdf`, `multiple-filters-length-zero.pdf` and `pdfbox/PDFBOX-5792-240045.pdf` page 6
agree and leave their groups.

**Two groups.** `AMBIGUOUS_ALPHA_MASK_OUTSIDE_ITS_GROUP`: three `pdf.js` fixtures where
§11.6.5.1 states the `/Alpha` mask outside its group — `TR(0)`, and `/BC` "consulted only if the
subtype S is Luminosity" — and a different reference departs on each; ours is the clause's answer on
all three. `AMBIGUOUS_JPEG_DECODER_TOLERANCE`: `pdfbox/jpegrgb.pdf`, a 4:2:0 baseline JPEG that four
decoders bring to four pictures inside ISO/IEC 10918's latitude, `poppler` 4.9 of 255 from the rest.

**Rejected.** *Keeping ADR 4273's placements beside a note*: they described a reference the
walk no longer runs. *Holding the alpha-mask pages as undiagnosed*: the clause decides every pixel.
