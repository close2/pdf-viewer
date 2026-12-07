# Q2080 — May the project ask upstream why 8.2.5.26-t05-pass-e passes a `Headers` naming no `ID`?

Source: round 2582, ADR 4866 (ADR 4822 kept).

## Where it stands

veraPDF's corpus file `PDF_UA-2/…/8.2.5.26-t05-pass-e.pdf` states, in its own outline, "Headers
attribute is associated with ID that is not present" under "Expected result: pass". Its row header
cell states `/Headers [(Index)]`, and no structure element of the file states the `ID` `Index`.

ISO 32000-2 Table 384, `Headers`: "An array of byte strings, where each string shall be the element
identifier (see the ID entry in "Table 355 - Entries in a structure element dictionary") for a TH
structure element that shall be used as a header associated with this cell." ISO 14289-2 section
6.2 makes "a file shall adhere to all requirements of ISO 32000-2" a condition of conformity, and
its section 8.2.5.26 asks for header information "as specified in ISO 32000-2:2020, 14.8.5.7". So
the check refuses the file (`HeaderBreach::NamesNoHeader`, ADR 4822), and veraPDF passes it.

Searched on 2026-12-07: `pdf-association/pdf-issues` holds no erratum to Table 384's `Headers`
sentence (#200, ISO approved, rewrites §14.8.4.8.3's search and keeps the sentence; #794 corrects
the table's `Summary` punctuation). veraPDF's open issues name nothing about this file.

## The question

1. **Keep ADR 4822 and raise it upstream** (*recommendation*): a question on the veraPDF corpus
   (the file's expected result) and, if the PDF/UA working group answers that section 8.2.5.26
   means to relax Table 384, an issue on `pdf-association/pdf-issues`. The round files nothing
   outside the project; this asks whether the owner wants it filed, and by whom.
2. Keep ADR 4822 and file nothing; the file stays a recorded disagreement.

## Meanwhile

ADR 4822 stands: the check refuses the file, and the PDF/UA walk lists it as the one input veraPDF
alone passes among part 2's tables.
