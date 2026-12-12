# 6743 — A census with its reports kept, and two colour rows read by the clause

Session 2817. Status: **accepted**. Context: ADRs 5974 and 6253 (the method), 6725 and 6726, 6685
(the substitute face read back), 6741, 6742, 1188 (the separations supply); ADR 0187. Clauses:
ISO 19005-2 and ISO 19005-4 sections 6.2.4.3 and 6.2.4.4; ISO 32000-2 §9.6.5.2 and §12.7.3.

## The census

`tools/archive-cross-check.py`'s conversion stage, with `--report=json` added to each run as round
2756 did, converted both corpora at 2b and at 4. Every report is kept outside the tree. Each source
was compared with round 2756's report at the same target. The counts belong to the run and are not
restated here. Every changed source is either written now where it was refused, refused over fewer
rows, or one of the two below.

- **Written then, refused now: one.** veraPDF's 2b permissions witness, on
  `signatures/signatures-use-signature-fields`. The row is right by the clause (ADR 6742).
- **Refused over another row set: one.** Isartor's `6-3-4-t01-fail-f` at 2b and at 4 now also
  stops on `fonts/font-programs-embedded` (it stopped already, on an appearance row). Its
  ZapfDingbats is symbolic and states no `/Encoding`. The face this program ships for it is a bare
  CFF program with no encoding of its own, so its built-in encoding is Standard. Once the face is
  embedded, §9.6.5.2 gives a reader that built-in encoding, and the code the page shows reaches
  `four`, a glyph the face lacks. ADR 6685's read-back catches this and refuses. The refusal is
  correct; the write round 2756 recorded would have drawn nothing where the window drew a mark.

## The two rows

- **`graphics/separations-of-one-name-agree`.** Both parts' section 6.2.4.4 requires every
  `Separation` array naming one colourant to state the same alternate space and tint transform.
  They are compared as PDF objects, with compression and indirection set aside. The row stops the
  same eight veraPDF fixtures it stopped before, and no real file. Two definitions that differ draw
  the tint differently, and the file does not say which its producer meant, so the row stays
  **refused**. ADR 1188's `supply` with `winner` is the operator's route. Two arrays that differ only
  by a filter and by indirection are **carried** at both parts; a test pins each. veraPDF 1.30.3
  fails such an output at 2b and at 4, and passes the same file with the two arrays identical. It
  fails a direct alternate space beside an indirect one, and a Flate-encoded tint transform beside
  a plain one. The clause sets both differences aside, so the carry stands. veraPDF's verdict is
  evidence about our reading, and here it reads the comparison more narrowly than the clause does.
- **`graphics/device-cmyk-needs-a-default-a-blending-space-or-a-cmyk-output-intent`.** Its stopped
  sources are the seven real files of before, all on overprint mode 1. The default stays refused,
  and the refusal now says whether the loss or the state stands in the way (ADR 6741).

## Consequences

- The next repair the census points at: a symbolic standard-14 face embedded with nothing
  restated, whose shipped program carries no built-in encoding of its own. Stating the names the
  window drew by as the font's `/Encoding`, as `pdf_font::shipped_program` already does for these
  families, would keep the page. That is a font repair, and it needs its own reading.
