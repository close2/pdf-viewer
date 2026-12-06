# 4774 — A PDF 2.0 source holding nothing else past ISO 32000-1 is written at PDF/A-2 as 1.7

Session 2571. Status: **accepted**, built in `pdf-transform` (`archive/lowering.rs`,
`archive::version_for`, `archive/header.rs`'s `history`, `archive/accessibility.rs`). Context: ADR
4718's first decision; ADRs 2692, 3748, 4773; ISO 19005-2 sections 5.1 and 6.1.2; ISO 32000-2
§7.5.2, Table 29 and Annex I.2; ISO/TS 32005 clause 5.1; ISO 14289-2 sections 6.1 and 6.2.

## Decision

1. **At PDF/A-2, a source stating `2.n`** — in its header or its catalog's `/Version` — is asked
   of `lowering::of`, which reads ADR 4773's survey. Where the survey finished and found nothing
   past ISO 32000-1 but what ADR 4775 restates, the header is `%PDF-1.7` and the source's first
   line is kept in `xmpMM:History` and the report, ADR 3748's restatement and record. A source
   stating `3.n` or later stays refused at part 2 (ADR 2692): the model is ISO 32000-2's and cannot
   rule out what a later standard added.
2. **The catalog's `/Version` is restated `1.7`** whenever it names a version later than the
   header written (`Rewrite::CatalogVersion`): Table 29 makes it the document's version where it is
   later, so `/Version /2.0` over `%PDF-1.7` would state the version the header was lowered from.
3. **Every construct is named**, in `Conversion::past_iso_32000_1` (JSON `past_iso_32000_1`): with
   its places, and kept or "no restatement reaches it". A refusal says the document holds constructs
   ISO 32000-1 does not define and points at that list, ADR 4718's fourth decision; a survey stopped
   at its bound refuses by its own sentence.
4. **A PDF/UA-2 claim is cut, named.** ISO/TS 32005 clause 5.1 has a conforming file versioned as
   PDF 2.0 in its header or its catalog, and ISO 14289-2 section 6.2 requires ISO/TS 32005, so a
   part 2 claim does not cross a 2.0 lowered to 1.7: the settlement names the `file-header` rewrite
   with that reading, the mirror of a part 1 claim at PDF/A-4.

## Rejected

- **Keeping `/Version /2.0` beside `%PDF-1.7`**, which ISO 19005-2 does not forbid and which would
  keep the PDF/UA-2 claim: the file would state, by Table 29's own rule, that it conforms to PDF
  2.0 while section 5.1 holds it to ISO 32000-1. Whether a file both PDF/A-2 and PDF/UA-2 is wanted
  at that price is the owner's question, `doc/questions/Q2069`.

## Evidence

Over the PDF/UA samples whose header is `%PDF-2.0` and whose name does not mark them `fail` (54),
51 convert at 2b and at 2u where every one was refused before, and veraPDF passes each of the 102
outputs at the level it was written for; the other three hold a construct ADR 4775 does not reach.
