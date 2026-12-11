# 6341 — Every refusal sentence held to the answers built, and the authorise-only classes read again

Session 2767. Status: **accepted**. Twelve sentences are corrected and two unreachable refusal
rows removed, and one restatement is built: an XMP date in §7.9.4's grammar. Context: ADRs 6253 and 6301, whose method and two corrected sentences
this extends; ADRs 1176, 1209, 1285, 1286, 2536, 2601, 2638, 3533, 6029, 6077, 6078, 6101, 6102,
6103, 6125, 6126, 6149, 6197, 6198; `doc/questions/A2229`, `A448`. Clauses: ISO 32000-2 §7.9.4,
§8.6.5.8, §12.6.4; ISO 19005-2 sections 6.5.1 and 6.6.2.3.1, and their part 4 twins.

## The sentences

A refusal is what a person reads before deciding what to do with a file, so one that says no route
exists where the converter builds one sends them away from an answer they had. Every sentence
`decide` or a configuration check can print (`REFUSED_BY_NAME`, the rows of `REMEDIES` that refuse,
and the `Because` values built at the sites) was read against the `supply`, `derive` and `preserve`
answers, the profile keys and the `--authorise` words the converter builds. Twelve were false or
incomplete; each now names its answer, and a test pins each:

- **The `ri` operand.** It called the `/RI` and `/Intent` entries' rewrite unbuilt. `REMEDIES`
  restates them as RelativeColorimetric, §8.6.5.8's intent for an unrecognised name.
- **A reference XObject.** `preserve` drops `/Ref` and keeps the proxy (ADR 1285). The sentence names
  that answer and the profiles that give it.
- **A 3D stream in a format Annex B does not name.** It said the loss is not offered. Plain PDF/A-4
  with `--authorise forbidden-annotation` removes the annotation.
- **The content-stream fence.** Section 5.2's closed list holds five exceptions, not two. Where
  nothing granted `content-as-drawn`, the operator row now says that grant writes a run as the
  number drawn (ADR 2638). It says so by its condition, because the survey runs only once granted.
- **A destination profile already held.** Its two refusal rows could never print: `REMEDIES`
  answers both requirements first, as a `Stated` restatement. The rows are removed, and a test now
  fails any refusal row that a remedy shadows.
- **A derive's `on-failure`.** The attachment's removal is built (`--authorise embedded-file`, and a
  page `preserve`'s `discard`, ADR 2536). Only a failed derive does not fall back to it.
- **`.notdef`.** Simple CFF, CID-keyed CFF and simple Type 1 programs are extended too (ADR 2601).
- **A CMap neither embedded nor predefined.** `preserve` with `source = "shipped-cmaps"` (ADR 1286).
- **Data outside the file.** `preserve` with a declared tool (ADR 1209).
- **JPEG 2000's baseline.** `keep-everything` gives `preserve` too. The test derives the list from `doc/profiles/`.
- **An integer past 64 bits in a content stream.** ADR 3533 writes it as a real, but only as a
  direct numeric operand. The sentence now states that condition.

The `Because` kinds stay as they were, as ADR 6301 kept its two.

## The authorise-only classes, read again

The ranking on this base counts 2 055 conversions, the same as round 2762's. Taken largest first:

- **`metadata/properties-use-known-schemas`** (207 sources, 202 stopped by it alone). Each was
  converted with the loss authorised, and every removal was read. Every real file's removal but one
  is the inverse shape (text where Dublin Core defines an array or a language alternative), which
  A2229 keeps refused. The one is a zone written `-5':00`, which neither ISO 8601 nor §7.9.4 spells,
  since both write two hour digits. Structures stated as text, fractions, quotients and text around
  a number keep the loss (ADRs 6029, 6077). Two shapes are rewrites the standard defines, both in
  veraPDF fixtures only:
  1. `8.0` as an item of an Integer array (two sources). This is ADR 6077's argument applied to an
     item. `pdf_model::xmp`'s editor offers only simple values, so the build reaches a second
     crate. It is left.
  2. An XMP date in §7.9.4's notation, `D:20221116191452+00'00` (two sources). **Built.** The
     `D:` prefix names the grammar, and §7.9.4 defines the instant, including each omitted field's
     default. `pdf_syntax::Date::parse` reads it, and `pdf_model::xmp::spelled_date` writes it, as
     it already does for the information dictionary's move. `prepare::same_value` offers this
     after the zone restatement and keeps it only where the read-back puts the property inside its
     schema. Where that covers every misused property, the row is
     `Decision::Mechanical(Rewrite::DateFromThePdfGrammar)` (`date-from-the-pdf-grammar`). A `D:`
     text the grammar does not read keeps the removal.
- **Annotation flags** (64): A448 at part 2, ADR 6198 at part 4. The 52 part 4 conversions state an
  appearance. **Embedded files** (62, 54): ADR 6078; `derive` and `preserve` are the routes.
  **Subtypes and 3D** (47, 32, 19): ADRs 6126 and 6149. **Actions** (42, 24, 24, 15): ADRs 6078,
  6101 and 6125. **Language identifiers and interpolation**: ADR 6102. **Appearance states**:
  ADR 6103. **Container fields**: ADR 6126. Each class was re-read, and its loss stands.
- **`actions/no-deprecated-set-state-or-no-op-actions`** (12 sources, 10 alone). All are fixtures:
  half `NOP` and half `SetState`, each inside a `/Next` chain. ISO 32000 defines neither type and
  says nothing of an action type a processor does not recognise. So no held clause shows that
  removing one loses nothing. The loss stands.

## Consequences

- Conversions moved: five, of two veraPDF sources, each passing veraPDF at its own flavour.
  `6-1-5-t02-pass-a` moved at 2b and 2u, and `7.2-t27-fail-b` at 2b, 2u and 2a. The sentences
  move none: they are text, and the removed rows could not be reached.
- `a_date_in_the_pdf_grammar_is_restated_in_iso_8601_and_nothing_is_lost` failed first as
  `Unauthorised`, with the rewrite wired and the restatement absent.
- Next: the array item, through `pdf_model::xmp`.
