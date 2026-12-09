# 5589 — A substitute that cannot be addressed is the file's, and §3's silence holds no substitution

Session 2673. Status: **accepted**.
Context: `doc/todo/21-font-substitution.md` §2 and §3; ADRs 0140, 0152, 0270, 0281, 0433, 0520, 1401.

## Context

`doc/todo/21` §2 described "40 fonts": composite fonts naming an `Identity` ordering whose codes are
indices into a font nobody supplied. It called them honest refusals and named no clause that made
them the file's rather than this reader's. §3 said the "codes reaching no glyph *in silence*" line
still owed §1's chain of faces: a document whose encoding no single face of its family covers.

## Re-read against the tree

**§2.** ISO 32000-2 §9.7.5.2 states the rule outright: "[t]he Identity-H and Identity-V CMaps shall
not be used with a non-embedded font". §9.7.4.2 says why: with the program absent, "CIDs shall not
participate in glyph selection". `composite::collection_gap` already splits the refusal into four
facts (ADR 0433) and gives each its own sentence. The corpus gate's composition holds the population
by name (ADR 1401). The run on `main` puts every one under the file. The row "an Identity CMap over
a font the file did not embed (§9.7.5.2)" holds 18 documents. The row "an Identity character
collection, whose CIDs no table can name (§9.7.3)", which is neither one's fault, holds none. A font
in this shape that states a `/ToUnicode` with a mapping in it is drawn by character. What is left
is a file the standard forbids, said in the standard's words. **§2 is closed.** Its count is
the composition line, so the todo does not write it down (ADR 0281).

**§3.** Each of the eight documents behind the first silence line was traced with
`PDFVIEWER_TRACE_MISSING_GLYPH=1`. None of them is a substituted face lacking a character that
another face would have:

- `issue20489.pdf` shows code 10, and `standard_fonts.pdf` shows codes 4–9. These are control
  codes that the encodings take to no glyph name.
- `issue18059.pdf` and `issue4650.pdf` show code 0.
- `issue6721_reduced.pdf` shows code 224, which reaches `.notdef`. `issue11403_reduced.pdf` writes
  a UTF-8 no-break space byte by byte.
- `issue14821.pdf` is an embedded subset (ADR 0270).
- `issue12963.pdf` is new to the line. Its 39 codes are ASCII, shown in field appearances through
  `/FXF9`, an embedded 241-byte `CIDFontType0C` named `HiddenHorzOCR`. That is an OCR layer's font,
  and the producer reused it for visible text. Every code reaches the program's glyph 0, so the
  marks are absent from the file's own program, which is not a substitution.

So the chain §1 describes still has no witness, in the corpus or in ADR 0270's web census. §3 stays
open on that alone, and §1 already states the condition: a document, or a face this binary carries
that can be addressed by character.

## Decision

Close §2 in the todo on the re-read above. Rewrite §3's remainder as the traced characterisation.
Neither changes code. The decision is that these populations are the clause's and the file's.
This reader owes nothing more on either.
