# 2673 — A substitute that cannot be addressed is the file's, and a composite font's widths measured

2026-12-09, `pdf-viewer-lane7` on branch `round-2673` (8e683ef13, `main`).

- **`doc/todo/21` §2 is closed by re-reading it** (ADR 5589). §9.7.5.2 forbids an `Identity` `CMap`
  over a non-embedded font, and §9.7.4.2 takes CIDs out of glyph selection. The corpus gate's
  composition holds the §9.7.5.2 row (18 documents) under the file, and the §9.7.3 row, which is
  neither one's fault, holds none. The todo now points at the composition line instead of "40 fonts".
- **§3 traced, still waiting for a witness.** All eight documents on the line "codes reaching no
  glyph *in silence*" (168 codes) were traced with `PDFVIEWER_TRACE_MISSING_GLYPH=1`. None is a
  substituted face lacking a character another face has: they are control codes, code 0,
  `.notdef` by code, and an embedded subset. `issue12963.pdf` is new to the line: an OCR layer's
  embedded 241-byte `HiddenHorzOCR` reused for visible field text. So §1's chain still has no
  witness.
- **§4's composite half has an instrument** (ADR 5590): `pdf-font`'s new example
  `composite_width_census`. Of 31 substituted composite fonts in the corpora, every Latin-named
  one agrees with its face (median 1.000). Every one below 1 is CJK, and the gap comes from its
  `/W` exception ranges, so one median would condense the ideographs. Three pages beside
  `pdftoppm` carry equal ink (0.427/0.427, 0.838/0.867, 0.426/0.425). The restriction stands; the
  witness is now a page that *shows* a `/W` range drawn wider than stated.
- **The corpus gate failed on `main`**: ADR 3121's widget sentence about an unusable font program
  (`PDFBOX-3148-2-fuzzed.pdf`) had no row in `whose_defect`. It now has one under the file, and
  `a_widget_set_in_the_substitute_of_an_unusable_program_is_the_files` failed first. The gate
  passes: 974 documents, 71 incomplete, all four silence lines unchanged.
- **Ledger**: no clause's code changed. 9.7.4.2, 9.7.4.3, 9.7.5.2 and 9.10.2 stay `implemented`.

**Gates.** `final.sh` over `-p pdf-font -p pdf-model`: fmt 0, clippy `-D warnings` 0, pdf-sandbox
bins 0, nextest 0 (3941 passed, 24 skipped; `audit-diff.py`: failed 0, expected 0), rustdoc 0;
conformance 0 after this paragraph was added (it was 100 for its absence). Corpus gate 0.

**Trap.** The corpus gate is `--ignored`, so `main` went red without anyone seeing it. A new
report sentence needs a `whose_defect` row in the same change.

**Left, in order.** (1) §3/§1's chain: a witness document, or a face carried by this binary that
can be addressed by character. (2) §4's composite width: a page showing codes from a `/W` range its
substitute draws wider than stated (`composite_width_census` names the candidates). (3) §4's cap
height: a usable `/CapHeight` on a non-embedded face. (4) §5: a file whose own tables answer.
