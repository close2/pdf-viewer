# 5974 — The converter's refusals over the corpus, ranked, and each taken to its clause

Session 2721. Status: **accepted**.
Context: ADR 5821 (the cross-check), ADR 5973; `CLAUDE.md`'s authoring line and
`doc/scope-ratifications.md`'s four amendments; `doc/pdf-a-conversion-limits.md`.

## Context

The round was asked to rank the converter's refusals by how many corpus sources each stops at
each target, and to take the largest classes in order: the clause that forbids the source's
construct, whether a remedy that invents no marks exists, and either that remedy or the
refusal's argument written down.

## The reading

`tools/archive-cross-check.py`'s conversion stage over `doc/corpora` and `doc/veraPDF-corpus`
(3 411 sources, six targets), with each conversion's `--report=json` kept so that every refused
row is counted, not only the last line on standard error. 20 466 conversions: 10 146 written
(exit 0), 10 224 refused (exit 4), 96 the file defeated (exit 2, the sixteen sources ADR 5821
named). A row "stops" a source where it is the only row the source is refused over.

Rows the converter refuses (`decision = refused`), by sources stopped at any target:

| row | refused | stopped | why it refuses, and where that is argued |
|---|---|---|---|
| `embedded-files/pdfa-4f-carries-embedded-files` | 3 311 | 2 945 | not this target: 4f is the variant that must attach a file |
| `fonts/to-unicode-present` | 99 | 81 | §9.10.2 gives no route (below; ADR 1115) |
| `file-structure/file-header` | 63 | 58 | not this target: PDF 2.0 constructs, and part 2 needs `%PDF-1.n` |
| `file-structure/document-information-dictionary-holds-only-a-modification-date` | 122 | 29 | declined: a key Table 349 does not define; the operator's `unmapped` answer |
| `metadata/extension-schemas-embedded` | 23 | 19 | a structure value: `pdf-a-mitigations.md`'s undeterminable case |
| `optional-content/configuration-names` | 22 | 18 | a missing `/Name`: the operator's `name-template` (ADR 1952) |
| `fonts/to-unicode-maps-every-shown-code` | 27 | 17 | 15 composite fonts (§9.7.4.2's CID, ADR 1115), the rest below |
| `logical-structure/role-map-terminates-at-a-standard-type` | 24 | 17 | Q2218, unanswered (ADR 5946) |
| `annotations/appearance-dictionary-present`, and its part 4 twin | 14, 17 | 14, 17 | the fence: a subtype whose clause states no artwork |
| `fonts/to-unicode-values-are-usable` | 14 | 13 | twelve veraPDF fixtures whose code selects no glyph name |
| `fonts/cid-system-info-agrees-with-the-cmap` | 12 | 12 | veraPDF and Isartor fixtures; the collection is undecidable |

Below these every class stops ten sources or fewer, and each carries its own sentence. Apart from
these, 2 607 exit-4 conversions refuse nothing outright. They stop at a loss nobody authorised,
whose remedy exists behind `--authorise`. The largest is `metadata/properties-use-known-schemas`
(463 sources), the one route `pdf-a-conversion-limits.md` section 3.9 leaves open.

## Decision

**The largest class is answered by its argument, and no remedy exists that does not invent.**
Of the 72 sources refused `fonts/to-unicode-present` at 2u with `NAME_NOT_LISTED`, 47 are
veraPDF or Isartor fixtures and 25 are real files. Read by the converter's own readers, the
unlisted names are: Type 3 `triangle`, `striangle` and `square` in 41 fixtures; Type 3 `n00`,
`i0`, `c51` and `C100` in the real files; and TeX and subsetter Type 1 names (`epsilon1`,
`prime`, `summationtext`, `G100`). §9.10.2's second method reads a character only from a name
the Adobe Glyph List or Annex D lists. Every one of these names is a label its producer chose.
`triangle` does not say which of Unicode's triangles was meant, and `C100` reads as a code only
to a person. Writing a character for any of them would be the guess
`pdf-a-conversion-limits.md` section 4.3 refuses. The refusal stands.

**The sentence is corrected.** It called every such name "a subsetter's private label", and the
corpus shows that most of them are not. It now names both producers, the subsetter and the
Type 3 font naming its own glyph procedures. The test
`a_type_three_fonts_shown_code_nothing_maps_refuses_the_row_by_name` failed first on the old
sentence.

**No other class in the table lacks an argument**, so no other class was reopened. Each one is
a target's own exclusion, an operator answer the report names, the fence, or an unanswered
question.

## Consequences

- Sources moved from refused to written: none. The ranking found no class without its argument,
  and no remedy that writes only what the file states.
- Owner's word, if wanted: §9.10.2 permits no stand-in for a name that states no character
  (U+FFFD, say). Whether level U may carry one is a question of what level U promises, not a
  conversion. It is not asked here, because the clause's own answer is a refusal.
- The ranking is reproducible: the cross-check's conversion stage with `--report=json` added to
  each run, and each report's `decided` rows counted by `decision = refused`. The cross-check
  script itself is unchanged.
