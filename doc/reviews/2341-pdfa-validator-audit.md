# 2341 — The PDF/A validator audited against ISO 19005-2 and ISO 19005-4

A read-only round on main at `c548d828a`. It built nothing, ran nothing and fixed nothing; worked in
the worktree `pdf-viewer-audit3`. It read `pdf_archive`'s requirement table, all six tranches, against
clause 6 of `doc/pdfa/ISO_19005-2_2011.md` and of `doc/pdfa/ISO_19005-4_2020.md`, with
`doc/errata/pdfa.md`, `pdf_archive::coverage`, the veraPDF corpus gate's header and the identification
writer in `pdf-transform`. The findings are in
[`2341-pdfa-validator-audit/findings.json`](2341-pdfa-validator-audit/findings.json), in review 2038's
schema: **6 findings, 2 high, 1 medium, 3 low**. One question goes to the owner: Q1248.

Reviews 2282 (the 19005 specification audit) and 2307 to 2339 were checked so that nothing is filed
twice. A04 is the part of 2282-B01 that its fix did not reach. 2320-L11 (the converter's second verdict
cannot see what it writes) is not filed again.

## The counts

These are the counts the census script prints over the table at `c548d828a`.

- **Rows.** 269 in total: 198 `Implemented`, 45 `Processor`, 25 `Unchecked` and 1 `OutsideValidation`.
  243 rows bind every target. 11 are level-scoped: 9 from Level A and 2 from Level U. 15 are scoped to
  a flavour.
- **Clauses with no rule.** In clause 6, 11 subclauses of part 2 and 8 of part 4 have no row. Each of
  the 19 has a `coverage` reading that marks it as stating no requirement, scoping, or restated. The
  same holds for part 2's A.2 to A.5 and part 4's A.3, B.4 and B.5. `coverage::frontier()` is empty.
  No row cites a clause that is not there.
- **Rules with no test.** 20 of the 198 `Implemented` rows (A06).

## The findings

- **A01 (high).** A PDF/A-4 file passes when 64 or more bytes follow its last `%%EOF`, and also when it
  has no `%%EOF` at all. The rule looks only at a 64-byte window. The veraPDF fixture carries 8 bytes,
  so the corpus agrees with the window (trap 8).
- **A02 (high).** The `/Length` rule trusts the parser, and the parser takes a stated length whenever
  `endstream` follows it after any whitespace. A Length that counts the EOL passes. So does one that
  stops short of trailing blanks, and one followed by several EOLs. This holds at every target.
- **A03 (medium).** At part 2, the identification rows accept A, B or U whatever the target. A file
  stating B is passed at 2u. The comment's reason, that a predicate is not given the target, is false.
  Part 4 is exact for each flavour. Q1248 asks how a Level A claim checked at 2b should be judged.
- **A04 (low).** `Info` and `PieceInfo` in file_structure, and an appearance's `N` in interaction,
  are still read with `Dictionary::get`. So a dangling `/Info` refuses a conforming file, and a
  dangling `/PieceInfo` accepts a non-conforming one.
- **A05 (low).** The limit rows stop at nesting depth 64 without a word, while the parser goes to 256.
- **A06 (low).** No test names 20 `Implemented` rows; A01 and A02 are among them.

## The brief's questions, answered

- **Does a rule test what its clause says?** For the rows read closely, yes. Those rows were the
  header, the trailer, the information dictionary, the implementation limits, page boundaries, device
  colour and the output intent, the halftone rules and annotation appearances. Each reads the clause
  rather than veraPDF's test. The exceptions are A01, A02 and A03.
- **Are 2u and 2a kept apart from 2b?** For the extra rules, yes. `Applies::FromLevel` binds 6.2.11.7.2
  from U, and 6.2.11.7.3 and 6.7 from A. `Level`'s order `B < U < A` matches clauses 5.3 and 5.4. The
  exception is identification (A03).
- **Is the converter's output conforming by construction, or only by test?** By construction for the
  identification properties (`identification_properties`) and for the stream framing:
  `pdf_syntax::write` writes `\nendstream`. Each output is then checked again by the validator.
  Because of A01, A02 and 2320-L11, that second check cannot see some of what it is meant to check.
- **Where the validator and veraPDF disagree, is the verdict recorded?** Yes, in `tests/corpus.rs`.
  That gate reports and does not gate, and the owner's rule of 2026-09-07 is in its header. This round
  found no unrecorded disagreement. That is weak evidence, because the corpus's fixtures do not reach
  A01's or A02's shapes.
- **Errata.** `doc/errata/pdfa.md` names the row each erratum touches. Erratum #123 is applied in the
  validator and in the writer, and #253 is read into `identification-revision-year`.

## Fix groups, in order

1. **G1, the file-structure byte rules** (A01, A02, A05). Each fix is a byte reading next to its rule,
   with the twin tests written first.
2. **G2, identification** (A03). Start after Q1248, or build the exact-U-and-B half now.
3. **G3, the null-reference residue** (A04). Four sites, and one test file that already exists.
4. **G4, the untested rows** (A06). One pass/fail twin per row, so that the census reads 0.

## What was read, and what was not

Read: the table's assembly, `Requirement`, `Applies` and `Check`. The predicates for 6.1.2, 6.1.3,
6.1.5, 6.1.6.1, 6.1.7.1, 6.1.13, 6.2.3, 6.2.4.3, 6.2.5 (halftones and TR2), 6.3.3 and 6.6.4 / 6.7.3.
The parser's length confirmation. The corpus gate's and the cross-check's headers. Two Sonnet
censuses, one of rows against tests and one of clauses against rows and readings.

Not read: the font tranche's predicates (6.2.11), XMP's schema rules (6.6.2), transparency and Annex
Q, embedded files (6.8 / 6.9), signatures, the 4e and 4f annex rows, and the sentence-by-sentence
mapping inside `coverage`.
