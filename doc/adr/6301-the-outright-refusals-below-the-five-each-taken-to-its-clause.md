# 6301 — The outright refusals below ADR 6253's five, each taken to its clause

Session 2762. Status: **accepted**. One class is built (ADR 6302); the rest are read to their clause
and the refusal stands. Context: ADRs 5974 and 6253, whose method this repeats; ADR 6269; ADRs 0816,
1115, 1245, 1286, 1991, 2749 and 6199; `doc/questions/A48`, `doc/questions/A2218`. Clauses: ISO
32000-2 §8.6.6.4, §9.7.4.2, §9.7.4.3, §9.7.5.1, §9.10.2, §14.3.2 and Tables 115 and 118; ISO
19005-2 sections 6.2.4.4, 6.2.11.3, 6.6.2.3 and 6.6.4, and their part 4 twins.

## The ranking

The method is ADR 5974's, unchanged: the cross-check's conversion stage with `--report=json` on
each run, over both corpora at six targets, counted by round 2721's `rank.py` and round 2728's
`auth.py`. A source the file defeats is now named by `error.unopened.because` (ADR 6269), so the
ranking reads that field and not standard error. The counts belong to the run.

The classes taken are the outright ones that no earlier ADR read source by source. Excluded are the
4f class (the variant that must attach a file), `fonts/to-unicode-present` (ADR 5974) and ADR
6253's five. They are taken largest first.

## The classes

- **`metadata/extension-schemas-embedded`.** The real sources state a structure-valued property
  in a namespace the 2005 XMP edition does not define, such as `xmpTPg:SwatchGroups` (ADR 1991).
  Section 6.6.2.3.3's container would have to name the fields of a type that no file states.
  ADR 1245's `undeterminable = "discard"` is the operator's answer. **Refused, rightly.**
- **`fonts/to-unicode-maps-every-shown-code`.** The real composite sources (PDFBox's 4322 and
  5838) are `Identity`-ordered. §9.7.4.2 makes such a CID name a glyph rather than a character,
  and §9.10.2 gives no other route (ADR 1115). The rest show glyph names that neither the Adobe
  Glyph List nor Annex D lists (ADR 5974), or a glyph with no name at all. **Refused, rightly.**
- **`logical-structure/role-map-terminates-at-a-standard-type`.** A2218 answered it. Mapping a
  producer's type is a statement of what it meant. The operator's `role-map` table and
  `role-map-preset` (ADR 6199) are the routes. **Refused, rightly.**
- **`fonts/cid-system-info-agrees-with-the-cmap`.** Fixtures only. The CIDFont's collection is the
  one this reader reads, and restating either side would relabel the glyphs. **Refused, rightly.**
- **`fonts/font-programs-embedded`.** The program is not in the file, and A48 forbids filling that
  absence. A composite font's CID names glyphs of a program that is missing (§9.7.4.2). `--font`
  moves the simple-font cases. **Refused, rightly.**
- **`fonts/cid-to-gid-map-present`.** Fixtures only. An absent entry is already written as
  Identity wherever ISO 32000-1 describes the file. What remains is either a PDF 2.0 file, where
  Table 115 requires the entry and gives no default, or a value that is neither a stream nor
  `Identity`, which is the producer's own statement. **Refused, rightly.**
- **`fonts/embedded-cmap-states-its-own-write-mode`.** Fixtures only. §9.7.4.3 says vertical writing
  is selected by the WMode entry "in the associated CMap dictionary". That does not rank the stream
  dictionary above the program: §9.7.5.1 has a CMap specify the writing mode in whatever form it
  takes, and a predefined CMap has no stream dictionary. Table 118 asks the two to agree, but not
  which stands when they differ. This reader refuses such a font. **Refused, rightly**, with ADR
  1286's `write-mode` as the route. Its sentence said that no interface exists. It now names
  `write-mode`, and a test holds it.
- **`metadata/identification-part-number`.** Built: ADR 6302.
- **`graphics/separations-of-one-name-agree`.** Fixtures only. §8.6.6.4 makes the two definitions
  differ on a screen, so the choice is the operator's `winner`. **Refused, rightly.** Its sentence
  said the rewrite was still owed. It now names `winner`, and a test holds it.
- **`graphics/device-cmyk-needs-a-default-a-blending-space-or-a-cmyk-output-intent`.** ADR 2749's
  overprint-mode loss either needs authorising or is impossible: the state is written inside a
  resource dictionary, or the mark is blended in four components. **Refused, rightly.**
- **The fence** (ADR 0816) **and the targets' own exclusions** (implementation limits, external
  stream data). Each `because` is the argument. They were not re-read source by source here.

## Consequences

- Sources moved: the nine with a UTF-16 or UTF-32 packet, at 2b, 2u, 4 and 4e (ADR 6302). The
  record counts them before and after.
- A later XMP edition defines `xmpTPg:SwatchGroups`'s type. ISO 19005-2 names only the 2005
  edition (ADR 1991), and the later one is not in `doc/md/`, so it is a route still to weigh and
  not one taken here.
