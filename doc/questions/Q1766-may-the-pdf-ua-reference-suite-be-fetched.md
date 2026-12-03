# Q1766 — May the PDF Association's PDF/UA Reference Suite be fetched, and under what licence?

Source: `doc/todo/81` section 3 (a corpus of PDF/UA inputs from the PDF Association's reference
suite and the Matterhorn Protocol's examples, "where their licences allow"), and review 2505.
Status: **open** — answered when `A1766-may-the-pdf-ua-reference-suite-be-fetched.md` exists beside this file.

## Why it needs the owner

Round 2505 fetched two free sets under CC BY 4.0: veraPDF's corpus (`PDF_UA-1` and `PDF_UA-2`) and
the PDF Association's techniques-for-accessible-pdf. Copies are on the scratch disk and are not
committed. The PDF/UA Reference Suite's page on pdfa.org answered every automated request with
HTTP 403. So its licence was not read and its files were not fetched. Every file the round did find
is one or two pages long. None is a long, prose-heavy document of the kind a merge or a split
actually meets.

## Options

1. **The owner downloads the suite from a browser** into the scratch disk's `pdfua-samples`, and
   states its licence in the answer.
2. **The suite is skipped.** The gate of todo 81 is built on the veraPDF and techniques files,
   together with hand-built fixtures from `tools/conformance/test-support/`.
3. **A purchase**, if the suite turns out not to be free.

## Recommendation

Option 1 if the suite is free. Otherwise option 2. The gate's verdicts come from the clauses and
from fixtures built from them, so missing samples narrow the evidence and do not block the gate.
Meanwhile the gate's round uses the veraPDF and techniques files.
