# 6126 — Annotation subtypes, extension containers and unmapped fonts, read source by source

Session 2740. Status: **accepted**. Context: ISO 19005-2 sections 6.3.1, 6.6.2.3.3 and 6.2.11.7.2;
ISO 32000-2 §9.6.5.4, §9.10.2, §12.5.2 (Table 166), §12.5.3 (Table 167), §12.5.6.18; ADRs 0931,
1115, 1120, 1123, 5974; round record 2740.

## Context

The round was asked to take three more classes of the converter's refusals to their clauses: the
22 sources `annotations/subtype-defined-in-iso-32000-1` stops alone, the 18 that
`metadata/extension-schema-container-fields` stops, and the 81 `fonts/to-unicode-present` refuses
outright. The census is round 2721's conversion stage, `--report=json` per conversion, each source
re-read with `qpdf` and `pikepdf`.

## Annotation subtypes: three candidates, built by nobody yet

| what the annotation is | sources | what removal loses |
|---|---|---|
| 3D (`/3DD`) | 7 | 3D artwork, which part 4e alone admits |
| Sound, Movie, RichMedia | 6 | the media stream |
| `/FREETEXT`, `/line` (unknown: a name is its bytes) | 5 | `/Contents`, `/RC`, `/T` or `/Subj` text |
| Screen with a `/T` title (Isartor `6-5-2-t01-fail-g`) | 1 | the title |
| private subtype, appearance only (Isartor `6-5-2-t01-fail-c`) | 1 | nothing a reader does |
| Screen with no `/A`, `/AA` or `/T` (veraPDF 2b `fail-d`, 4 `fail-b`) | 2 | nothing a reader does |

Table 167's Invisible flag says what a reader does with an annotation it has no handler for: it
renders "such an unknown annotation using an appearance stream specified by its appearance
dictionary, if any". A Screen with no action has no media to play. So for the last three, all the
annotation gives a reader is its normal appearance, drawn at `/F 4`. That appearance is exactly
what ADR 1123's relocation keeps on the page. **The loss stands today** because the converter
relocates only when an operator answers the site with `preserve`. Its default removal takes the
marks with the annotation. A mechanical answer would relocate by default where the whole
population is appearance-only, and refuse the appended-page fallback, which moves the marks to
another page. That is a change to the preparation's composition, not a flip of a decision, so it
is the next round's construction. No question is owed: ADR 1120's amendment already puts the
relocation on the near side.

## Extension container fields: the loss stands for all 18

Sixteen sources leave out a field that section 6.6.2.3.3's tables require, such as a property's
`valueType` or `category`, or a value type's `description`, `namespaceURI` or `prefix`. The file
states none of them anywhere. Four declare an `xmlns:` prefix that suggests the missing value,
but a namespace declaration is serialisation, not a stated field. Isartor `6-7-8-t02-fail-b` binds
`pdfaSchema` to the schema URI without its trailing `#`. In the XMP data model a property is its
namespace URI and local name, so those are other properties, and no respelling the model defines
reaches them. veraPDF `6-6-2-3-3-t05-pass-a` omits `pdfaSchema:property`. That is ADR 0931's
deliberate disagreement, and writing an empty `rdf:Seq` would add a value the file does not state.

## `fonts/to-unicode-present`: all 81 keep their refusal

| reason | sources | argument |
|---|---|---|
| a glyph name in neither list | 60 | ADR 5974: the producer's own labels |
| a code selecting its glyph without a name | 11 | §9.6.5.4 and §9.10.2's second method |
| composite, outside the registered collections | 9 | §9.7.4.2, ADR 1115 |
| a font this program substituted | 1 | the names would be the substitute's |

§9.10.2's second method applies only "[i]f the font is a simple font and the glyph selection
algorithm … uses a glyph name". §9.6.5.4 selects a TrueType glyph by name only where "the font
has a named Encoding entry of either MacRomanEncoding or WinAnsiEncoding, or … the font
descriptor's Nonsymbolic flag … is set". Of the eleven, nine have a symbolic program with no
Unicode `cmap` and no listed names. `0000490.pdf`'s refused font is its embedded symbolic Wingdings,
which has no encoding. `survey.pdf`'s two symbolic TrueType fonts state a dictionary encoding,
which is not a named one, so their codes select by `cmap` and their `/Differences` names select
nothing. Two of the nine composite fonts (PDF/UA fixtures) carry a (3, 1) `cmap`. Reading a glyph's
character from it is §9.10.2's closing "a character code of their choosing", which ADR 1115
declined. No font states a character the converter does not already derive.

## Consequences

No source moved in these three classes. The relocation by default is the next construction, and
it would move three fixtures at 2b and 2u.
