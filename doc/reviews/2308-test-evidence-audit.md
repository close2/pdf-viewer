# Test evidence audit: round 2308

Baseline: `71bc0ea6d`, branch `round-2308`. The audit is read-only, and nothing was built or run
under `cargo`. The question comes from `CLAUDE.md` principle 5: is each test's expected value
derivable from the specification, and does its comment say from where? Findings are in
[`2308-test-evidence-audit/findings.json`](2308-test-evidence-audit/findings.json), which uses the
2038 schema plus `severity` and `fix_group`. The recomputation scripts are in
[`scripts/`](2308-test-evidence-audit/scripts/).

## Method

1. **Census, by script** (`scripts/cite.py`). For each `#[test]` in the nine crates of the brief,
   the script checks whether the test's comment or body cites anything: §, ISO, a table, an annex,
   an RFC, ICC, ITU or an ADR. It also checks whether the test names another implementation, and
   whether it has an assert macro. The census finds candidates and decides nothing:

   | crate | tests | no citation | names another implementation | no assert macro |
   |---|---|---|---|---|
   | pdf-syntax | 455 | 171 | 23 | 12 |
   | pdf-ccitt | 19 | 4 | 0 | 0 |
   | pdf-colour | 217 | 94 | 1 | 2 |
   | pdf-font | 468 | 202 | 4 | 0 |
   | pdf-model | 3181 | 1033 | 408 | 138 |
   | pdf-render | 331 | 222 | 4 | 2 |
   | render-cpu | 286 | 103 | 59 | 9 |
   | pdf-transform | 1499 | 582 | 98 | 37 |
   | pdf-archive | 404 | 147 | 43 | 48 |

   I sampled the "no assert macro" rows (`pdf-archive/tests/unwitnessed.rs`,
   `silent_repairs_spec_audit.rs`, `pdf-syntax/tests/encryption_fixtures.rs`). They assert through
   helpers (`fails`, `passes`), so they are not empty tests. Most of pdf-render's uncited tests
   cover internal geometry and image reduction, where no clause applies.
2. **Quotations, by script** (`scripts/quotes.py`). The script extracted every rustdoc blockquote
   and inline quotation in the test regions of pdf-syntax, pdf-ccitt, pdf-colour and pdf-font,
   then normalised each one (quotation marks, hyphens and case dropped) and searched for it in
   every `doc/md/` file. **All blockquotes matched.** 528 quotations were checked and 95 inline
   ones did not match. I spot-checked nine of those. They are conversion artefacts (`n -byte`),
   `[t]`-style brackets, non-specification phrases (error strings, hayro's panic text), Adobe
   Supplement text cited as such, and two §7.5.6 sentences that exist only in Issue #399's
   corrected text (2308-D05).
3. **Other implementations, by classification.** Two Sonnet subagents read the 293 tests that name
   another implementation in the twelve pdf-model files and the fifteen render-cpu, pdf-transform
   and pdf-archive files with the most such tests. Each subagent classified every test as
   derived, target, tolerance or unclear (`class-A.tsv`, `class-B.tsv`). In pdf-model, 185 were
   derived. In the other three crates, 99 were derived, 7 were target and 2 were unclear. The
   seven are qpdf verdicts; a grep found twelve such assertions in all (2308-T05). I read the two
   unclear rows: both compare with tiny-skia, this backend's own dependency, so they are not a
   principle 5 matter.
4. **Reading and recomputation.** I read these tests and recomputed them by hand:
   - pdf-syntax `filter.rs` (ASCIIHex, LZW, RunLength, ASCII85): the §7.4.4.2 Table 7 example
     recomputes to 45 45 45 45 45 65 45 45 45 66.
   - pdf-syntax `crypt.rs`: the RC4 vector recomputes against RFC 6229. The SASLprep vectors, the
     Table 22 example −44, the Table 20 bounds and the Algorithm 3/7 round trip were read.
   - pdf-colour `colour.rs`: CalGray 160, 225, 89 and 128 recompute. The CMYK interpolation
     recomputes. Lab was recomputed independently. The folded matrix was read.
   - pdf-colour `extended_srgb.rs`: the PIMA 7667 scales and the worked e-sRGB example −0.140196,
     −0.017431 and (0.530911, 0.783694, 1.069364) recompute.
   - pdf-colour `icc.rs` black point: L\* 26.73, 61.65 and 37.84 recompute, and so does
     1.22578.
   - pdf-colour `function.rs` Type 4 operators: round, idiv, mod, atan, bitshift and not were
     checked against PLRM semantics, and they agree.
   - pdf-ccitt `tests/coding.rs`: the Table 11 concealment tests were traced by hand.
   - pdf-font `standard_metrics.rs`: all 2912 table entries were compared with Adobe's AFMs.
   - render-cpu `blend.rs`: the §11.3.6 substitution into the premultiplied form was checked.

## Findings

No B finding: no recomputation showed the code to be wrong. Every number I recomputed either
agreed with the code or was a comment's arithmetic (2308-D04).

| id | sev | where | what |
|---|---|---|---|
| T01 | medium | `pdf-colour/src/icc.rs:3191` | The real CMYK profile test expects other readers' colours and its tolerance is a ratchet against them. |
| T02 | medium | `pdf-font/src/standard_metrics.rs:971,995` | Standard-14 widths are checked against a pdf.js sample and Ghostscript's URW clones (skipped when absent), not against Adobe's AFMs in `data/standard-fonts/afm`. The numbers are right; all 2912 recompute equal. |
| T03 | low | `pdf-colour/src/colour.rs:1502` | The Lab D65-versus-D50 check asserts only "differs by more than 1 level". The derived D65 answers are (152,95,188) and (107,157,90). |
| T04 | low | `pdf-syntax/src/crypt.rs:2317` | The AESV2 salt test only asserts `assert_ne`. The derived key is `071c5bf4fe191bf114c8725f38d458b8`. |
| T05 | low | `pdf-transform/tests/{merge,optimize,split,pages,writer}.rs` | Twelve `qpdf --check` verdicts are asserted, one of them as a whole test. |
| T06 | low | `pdf-colour/src/function.rs:3504` | Division by zero, `ln` of 0 and `sqrt` of a negative return 0. This is an unrecorded choice: Annex B and PLRM call each an error. |
| D01 | medium | `pdf-colour/src/colour/device_cmyk.rs:67-104` | The table says the CMYK overprint corners "follow from" the four inks. They do not, under any model I recomputed. Eleven corners have no source. |
| D02 | low | `device_cmyk.rs:72-79`, ADR 0042 | The table is preferred to §10.4.2.5's formula on oracle agreement counts (802 against 800). |
| D03 | low | `standard_metrics.rs:12-24` | The provenance names pdf.js's `metrics.js`, while the primary AFMs are held in the tree. |
| D04 | low | `pdf-colour/src/icc.rs:3134,3171` | The comment says "seventeen levels" and "unstretched". The asserted value is compensated, and the discrimination is nine levels. |
| D05 | low | `pdf-syntax/src/version.rs:275,296` | The §7.5.6 quotations are Issue #399's corrected text, and the erratum is not named. |

## Suggested fix groups, in order

1. **G1 colour oracles.** T01, T03, T06, D01, D02 and D04, all in pdf-colour. T01 needs an
   independent ICC evaluation script; D01 needs a source for the eleven corners.
2. **G2 font metrics provenance.** T02 and D03: a whole-table AFM test, and the generator pointed
   at `data/standard-fonts/afm`.
3. **G3 syntax and crypt assertions.** T04 and D05. These are small.
4. **G4 writer validity without a foreign verdict.** T05: qpdf becomes printed corroboration, and
   in-tree §7.5 structure checks take its place where it was the whole test.

## Not reached

- pdf-font was read only at `standard_metrics.rs` and `metrics.rs`. Its CFF, TrueType, CMap and
  encoding tests were not read: 202 have no citation, and the largest groups are in `pairs.rs`,
  `truetype.rs` and `cff_operand_tests.rs`.
- pdf-model was covered by the classification of its other-implementation tests only. Its 1033
  uncited tests were not read.
- pdf-render, render-cpu, pdf-transform and pdf-archive were covered by the census and the
  classification. Beyond those I read only the blend tests in render-cpu and the no-assert sample
  in pdf-archive.
- The quotation sweep covered four crates. Running `scripts/quotes.py` over the remaining five is
  the next mechanical step.
