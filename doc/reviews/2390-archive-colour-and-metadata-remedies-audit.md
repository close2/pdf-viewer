# 2390 — The archive converter's colour, transparency and metadata remedies audited

A read-only audit of main at `14e5d9775`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit6`.

The question is what a converted file draws and states once each remedy outside the fonts has run.
The remedies are: the output intent and its profile, the `/DefaultRGB` and `/DefaultCMYK`
defaults, the blend-mode and rendering-intent restatements, the image and form rewrites (`/Alternates`,
`/OPI`, JPEG 2000 colour boxes), and the metadata packet (the Information dictionary moved, the
dates, `xmpMM:History`). The evidence is the code, read against ISO 19005-2 §6.2.3–6.2.10 and §6.6,
ISO 19005-4 (`doc/pdfa/`) and ISO 32000-2. Each finding names the failing test a fix round writes
first.

The findings are in `doc/reviews/2390-archive-colour-and-metadata-remedies-audit/findings.json`,
ids `2390-Q01` to `2390-Q07`: **7 findings: 1 high, 5 medium and 1 low.**

## The findings

| id | severity | one line |
|---|---|---|
| Q01 | high | At part 2 a page in both RGB and CMYK gets the `DeviceN` `/DefaultCMYK` over §10.4.2.5's formula. This viewer's own drawing of its CMYK marks then moves by up to 115 of 255 (process magenta becomes `#FF00FF`). The change is `Stated`, not a loss, so `as-shown` takes it, although the inks' ICC default ADR 2747 built for part 4 would answer the same sentence within one level. |
| Q02 | medium | Beside a CMYK intent the converter adds, every `DeviceGray` mark becomes the press's black ink (`0 g` draws `(35,31,32)`). The change is stated, not a loss, and the device-independent `/DefaultGray` that 6.2.4.3 admits and that outranks the rule is never written. |
| Q03 | medium | A supplied RGB or grey intent carries the sentence "this renderer already showed those colours that way". Only the shipped sRGB makes that true. |
| Q04 | medium | `/Alternates` is removed as `Mechanical`, but this viewer draws a visible-`/OC` alternate (§8.9.5.4 d) on screen and the `/DefaultForPrinting` one (c) in print. The converted page shows the base image, with no loss and no history entry. |
| Q05 | medium | The JPEG 2000 box kept is the APPROX-1 one or the first, chosen without precedence. This viewer and §7.4.9 rank precedence first, so the kept box can be one nobody drew, and the loss's sentence says no difference is seen. |
| Q06 | medium | `names_the_same_instant` refuses a zone stated on one side only. Issue #251, which `spelled_date` applies, makes `D:20250102030405` and `…T03:04:05Z` one instant, so a part 4 `/PieceInfo` file is refused or "restated" to the same value. |
| Q07 | low | `xmpMM:History` records some losses and not others of the same kind. The colour family's gaps are the JPEG 2000 fallback, halftone, `/DefaultRGB`, alternates, and the BM and rendering-intent restatements. |

**Pages that look different today without a stated loss.** Q01, Q02, Q04 and Q05. Q01 and Q02 have
sentences in the report, but as `Decision::Stated`. A profile whose yardstick is the window
(`as-shown`: "touch nothing it would") therefore cannot refuse them, and in both cases a
construction already in the tree, or admitted by the same subclause, would draw the page as it was.

**Metadata another validator would trip on.** Q06 is a refusal or a needless restatement, not a
non-conforming output. No path that writes a packet was found to produce one a validator rejects.
Extension-schema descriptions, the identification schema and the trailer `/ID` (whose second
element changes, with the first kept, per ADR 3971, as 6.6.5 asks when history is added) were read
and held.

## The brief's list, item by item

- **Device colour converted or an intent added.** Nothing is converted: every remedy reinterprets
  the numbers through a profile or a default. Which profile is chosen is `shipped_for` (ADR 1153,
  ADR 2701). The proof that a page draws the same is `tests/archive/drawn_through_the_intent.rs`,
  which renders source and output for the shipped sRGB intent, the assumed-inks intent, a CMYK page
  under blending, and the masks. It has no case for the mixed page (Q01), grey beside a CMYK intent
  (Q02) or a supplied RGB profile (Q03).
- **Transparency.** No target is part 1, so nothing is flattened. Blend modes: an array with no
  defined name becomes `Normal`, which is Table 57's own answer, and a bare undefined name costs
  `content-as-drawn` (ADR 3643). Both were held against `pdf-archive`'s `check_blend_mode`. Soft
  masks are not touched by any remedy read. ADR 2708 records the mask movement under the inks'
  intent.
- **Images.** `/Alternates`: Q04. `/OPI`: held, since nothing in this tree draws an OPI proxy
  differently. Interpolation is the authorised loss `image-smoothing`, recorded in history.
- **JPEG 2000.** Q05. The proof of unchanged headers and the refusal of any part 2 box were held.
- **XMP from the Information dictionary.** Table 349's crosswalk is shared with `update` and
  `merge`. Dates are spelled through `spelled_date` (Issue #251). The packet is edited in place and
  never round-tripped. Q06 is the one place the comparison does not follow the writer.
- **The statement page.** Its facts are computed from the file and its vocabulary is closed.
  2320-L06 already filed its narrow reach and it is not re-filed here.

## What was read and not read

Read: `archive/prepare/colour_and_graphics.rs`, `archive/decision/colour_and_graphics.rs`
(intent, defaults, remedies table, the CMYK answers), `rewrite/values.rs`'s blend-mode restatement,
`sites.rs`'s blend-mode sites, `jpeg2000.rs`'s selection and proof, `prepare/metadata.rs`'s packet
preparation, dates and kept `/ModDate`, `serialize.rs`'s `/ID`, and the viewer-side code each finding
rests on (`pdf-colour` `device_cmyk.rs` and `parsing.rs`, `pdf-model` `image.rs` and `jpx.rs`,
`transparency/press.rs`). ADRs 2712, 2713, 2747, 2795 and 2693 were read in part.

Not read: `default_rgb.rs` and `supplied_cmyk.rs` in full, `spot_separation.rs`, `overprint.rs`,
`halftones.rs`, `transfer.rs`, `icc.rs`'s profile rewrites, extension-schema description
(`prepare_schema_descriptions`) beyond its outline, and `statement.rs` past its module comment.

## Fix groups, in order

1. `part-two-cmyk-default-draws-as-shown` (Q01)
2. `grey-beside-a-cmyk-intent` (Q02)
3. `shown-alternate-image` (Q04)
4. `jpx-keeps-the-drawn-box` (Q05)
5. `dates-under-issue-251` (Q06)
6. `intent-sentence-says-what-moved` (Q03)
7. `history-records-every-loss` (Q07)
