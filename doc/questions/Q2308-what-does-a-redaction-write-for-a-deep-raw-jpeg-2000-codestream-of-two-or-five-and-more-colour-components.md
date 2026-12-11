# Q2308 — What does a redaction write back for a deep raw JPEG 2000 codestream of two, or five and more, colour components?

Source: round 2807; ADR 6165 stage 4; ADR 2480; ADR 6661 §3.
Status: **open** — answered when `A2308-what-does-a-redaction-write-for-a-deep-raw-jpeg-2000-codestream-of-two-or-five-and-more-colour-components.md` exists beside this file.

## What is asked

ADR 6165's stage 4 is the other half of §12.5.6.23's JPEG 2000 refusal: an image deeper than
sixteen bits (or signed) whose `/JPXDecode` data is a **raw codestream** — no JP2 or JPX boxes, so no
colour specification box — and whose codestream states two, or five and more, colour components.
Redaction clears its samples under the region and must write it back as JPEG 2000 (a sample past
sixteen bits has no other encoding here, ADR 2470). ADR 2480 writes such a source as a JPX file stating
CMYK for four components and refuses it, by name, for any other count than one, three or four,
because it would have to state a colour space the source never stated. That refusal is why the row
stays `departed`.

## What the clauses say, and where they stop

- ISO 32000-2 §7.4.9: "The JPXDecode filter shall expect to read a full JPX file structure", and
  "Data used in PDF image XObjects shall be limited to the JPX baseline set of features, except for
  enumerated colour space 19 (CIEJab). In addition, enumerated colour space 12 (CMYK), which is part
  of JPX but not JPX baseline, shall be supported in a PDF file."
- The same clause on `/ColorSpace`: "If present, it shall determine how the image samples are
  interpreted, and the colour space specifications in the JPEG 2000 data shall be ignored."
- ISO/IEC 15444-1 Annex I (the JP2 header, I.5.3.3) enumerates greyscale, sRGB and sYCC and admits a
  restricted ICC profile (monochrome or three-component matrix); ITU-T T.801 Annex M's baseline adds
  no space of two or of five and more channels. CMYK (12) is four, CIEJab (19) three.

So **no colour specification the standard admits in a PDF's JPX data describes two, or five and
more, colour channels**. The file the redaction would write needs a `colr` box (I.5.3 makes the JP2
header's colour specification box required), the only boxes that could describe the data are a
vendor colour space (method 4) or an unrestricted ICC profile, and both are outside §7.4.9's baseline
limit. Where the dictionary states `/ColorSpace` (a `/DeviceN`, say), that governs and the box is
ignored by a reader, but the box must still be written and still has nothing conforming to say.
The source itself already departed from §7.4.9 by being a raw codestream.

## The options

1. **Write the codestream back raw, as the source was** — the cleared samples in a bare `j2c`
   codestream, with no boxes. The output departs from §7.4.9 in exactly the way the producer's file
   did and in no new way; nothing is invented. The tree's decoder reads a raw codestream today (it
   read the source). *Recommended*: the redaction carries the producer's departure rather than
   creating one, and the dictionary's `/ColorSpace` keeps governing.
2. **Write a JPX file with a vendor colour space box** under an identifier this tree defines. ADR
   2480 rejected inventing an identifier, and the result is outside the baseline §7.4.9 limits PDF to.
3. **Keep the refusal**, by name, and leave §12.5.6.23 `departed` on it.

Which does the owner want? Under option 1 the row would leave `departed` once the deep raw path is
built and tested; under 3 it stays.
