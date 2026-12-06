# Q2069 — May a PDF/A-2 output keep `/Version /2.0` in its catalog, to keep a PDF/UA-2 claim?

Source: round 2571, ADR 4774 (a PDF 2.0 source written at PDF/A-2 as 1.7).

## Where it stands

A source stating PDF 2.0 and holding nothing else past ISO 32000-1 is now written at PDF/A-2 with
`%PDF-1.7`, and its catalog's `/Version` is restated `1.7`. ISO/TS 32005 clause 5.1 asks a file
using it to be "versioned as PDF 2.0 using either the header or the value of the Version entry in
the document's catalog dictionary", and ISO 14289-2 section 6.2 requires ISO/TS 32005, so every
PDF/UA-2 claim is cut from such an output, named. On the PDF/UA samples that is 51 files at 2u
whose claim the source met.

## The option

ISO 19005-2 constrains the header (section 6.1.2) and says nothing of the catalog's `/Version`
(section 6.1.12 of part 4 has no part 2 counterpart), and section 5.1 says the version number does
not decide conformance. So `%PDF-1.7` with `/Version /2.0` would pass a PDF/A-2 validator and keep
the PDF/UA-2 claim. The cost: by Table 29's own rule the file then states that it conforms to PDF
2.0, while section 5.1 of ISO 19005-2 holds it to ISO 32000-1 — the output says two things about
its version.

## The question

Keep ADR 4774 (restate `/Version` as 1.7 and cut the PDF/UA-2 claim, named), or write `/Version
/2.0` in a PDF/A-2 output whose source claimed PDF/UA-2, so it stays both?

Until answered, ADR 4774 stands.
