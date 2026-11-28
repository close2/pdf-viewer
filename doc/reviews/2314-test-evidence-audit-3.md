# Test evidence audit, third pass: round 2314

Baseline: `6485f55b4`, branch `round-2314`. Read-only: nothing was built, and no `cargo` command ran.
The question is `CLAUDE.md` principle 5's: is each test's expected value derivable from the
specification, and does its comment say from where? This pass takes what reviews 2308 and 2311
recorded as not reached. Findings are in
[`2314-test-evidence-audit-3/findings.json`](2314-test-evidence-audit-3/findings.json), in the 2038
schema with `severity` and `fix_group` as 2308 and 2311 have them. The scripts are in
[`scripts/`](2314-test-evidence-audit-3/scripts/), and the per-test tables are the `class-*.tsv`
files beside them.

## Method

1. **Census** (`scripts/cite.py`, 2308's script, unchanged) over the crates of the brief. It finds
   candidates and decides nothing:

   | crate | tests | no citation | names another implementation | no assert macro |
   |---|---|---|---|---|
   | pdf-signature | 666 | 319 | 17 | 101 |
   | pdf-pki | 66 | 26 | 0 | 0 |
   | pdf-script | 200 | 145 | 2 | 2 |
   | pdf-formcalc | 127 | 84 | 1 | 0 |
   | viewer-core | 691 | 263 | 82 | 5 |
   | viewer-host | 493 | 257 | 6 | 2 |
   | viewer-ui | 163 | 69 | 2 | 5 |
   | viewer-accessibility | 60 | 18 | 1 | 0 |

   pdf-model (3209), pdf-transform (1499) and pdf-font (468) count as 2311 found them.

2. **Quotations** (`scripts/quotes.py`, 2311's script with one change). The earlier script read a
   `src/` file only from its own `#[cfg(test)]` line, so a test module that a parent includes with
   `#[cfg(test)] mod tests;` (`src/**/tests.rs`, `*_tests.rs`) was never read: 2314-D02. The
   patched script reads them. I calibrated it first (trap 13): a planted blockquote ending
   "shall be pink" was reported, and its true twin was not. Over every crate it finds 4169
   quotations and **no blockquote miss**. There are 64 inline misses in the module files the earlier
   sweeps skipped. Two are real misquotations of RFC 5280 (2314-D01). Most of the others quote
   RFCs and ETSI texts the tree does not hold (2314-D04). Over the crates 2311 did not sweep, the
   six normative-looking inline misses are all conversion artefacts, unheld RFC 3161 text, or
   quotations of `CLAUDE.md`.

3. **Classification, by twelve Sonnet subagents.** Each read the bodies of its list against a
   shared brief: the 2311 classes, plus `wrong` and `misquote`. The lists were:
   - pdf-model `xfa/`, `xmp`, `jpeg2000` (176)
   - pdf-model `media/`, submission, `view`, outlines, destinations, page labels and optional
     content (216)
   - pdf-model `geospatial/` as of the baseline (112)
   - pdf-model's remaining uncited tests (238 + 233)
   - the 293 pdf-transform tests that 2311 classified by name only, in two halves
   - pdf-font's CFF, Type 1 and substitution tests (149)
   - pdf-signature and pdf-pki's uncited tests (176 + 169)
   - pdf-script and pdf-formcalc's uncited tests (229)
   - the viewer crates' uncited tests (607)

   The tables are the `class-*.tsv` files: 2598 rows in all. The viewer subagent read about 90
   bodies, the ones that assert a document's behaviour. It assigned the rest by file, and its
   `derivable` rows for `*_audit.rs` files rest on the module header.

4. **My reading and recomputation** (`scripts/recompute.py`). I checked every row that became a
   finding at the source, except where `findings.json`'s `evidence` says "subagent read". The
   subagents' two `wrong` rows are below. One turned out to be a comment error (T06). The other is
   a departure from a printed table that the test does not mark (T07).

   The subagents recomputed about 250 values. All of them agree, except for those two rows. Among
   them:
   - IOGP worked examples: Transverse Mercator (British National Grid by an independent Krüger
     series), Lambert, Mercator A and B, RD New, Equal Earth, Cassini, UPS, LAEA, Hotine, and
     Laborde from the held formulas.
   - Laborde agrees with the test and not with the held 2019 Table 10's row 2. That row has its
     Laborde and Hotine columns swapped, as `epsg/method_tests.rs:346` says.
   - The RFC 8032 Ed448 vectors, the RFC 3394 and RFC 3217 key wraps, and a NIST CAVP one-pass MQV
     vector.
   - CFF operand and real encodings, and the Type 1 keys.
   - FormCalc examples 25.5, 25.28 and 25.31, and util.printf conversions.
   - WAVE, AVI, AIFF, MP4, ASF and SWF timings, page labels, and the §12.3.2.2 zoom and origin for
     Fit, FitB, FitV, FitBV, FitR and XYZ.
   - Image decode arrays, shading and blend values, and the CCITT and JPEG EXTEND codes.

## Findings

**No B finding**: no recomputation showed the code to be wrong. T01 may become one if read-fonts'
flooring of a real `nominalWidthX` reaches a drawn advance.

| id | sev | where | what |
|---|---|---|---|
| T01 | medium | `pdf-font/src/cff_scale_tests.rs:162` | A real `nominalWidthX` of 495.5 is asserted to read 495, because read-fonts floors it. TN 5176 states no floor. |
| T02 | medium | `pdf-formcalc/tests/hybrid_form.rs:154` | "Page 1062 lists an unknown accessor among the error exceptions": p1062 lists only NaN and ±Inf. |
| T03 | low | `substituted.rs:565`, `trust/tests.rs:727`, `unreadable_program_substitute.rs:236` | A tautology, a fixture its comment contradicts, and `contains("")`. |
| T04 | low | nine tests in five crates | `assert_ne`, disjunctions or if-guarded assertions where the clause fixes the value. |
| T05 | low | about 55 sites | More tests that pass with nothing judged when a corpus, face or tool is absent (2311-T06's family). |
| T06 | low | `pdf-transform/tests/archive/truetype_cmap.rs:463` | StandardEncoding's 0xE9 is Oslash, not Odieresis (Table D.2). |
| T07 | low | `media_screen_background.rs:96`, `xfa/picture.rs:1360` | "The stated default" where Table 294 says implementation-defined, and an unmarked departure from Example 26.23's printed "18". |
| T08 | low | 15 tests | Choices pinned with no word that they are choices, including `1e40` called a real (§7.3.3 has no exponent form). |
| T09 | low | about 14 tests | Corpus counts pinned as values, and bands with no reason. One is 45.1 ± 0.1 where the inverse is 45.15348. |
| T10 | low | `render_real_pdf.rs:106`, `shadings.rs:944` | A synthetic scene judged only by agreement with three renderers, and colours "pinned against the reference renderers". |
| T11 | low | `viewer-accessibility/tests/tree.rs:1179` | The test pins the impossible label "page 4 of 3". |
| D01 | low | `pdf-signature/src/trust/names/tests.rs:28,58` | Two RFC 5280 "quotations" that are not its words. |
| D02 | medium | review scripts `quotes.py` | The 2308 and 2311 quotation sweeps skipped every `src/**/tests.rs` and `*_tests.rs` module. |
| D03 | low | `xmp.rs:4273`, `colour_paths.rs:273`, `composite_fonts.rs:104`, `geospatial/epsg/tests.rs:167` | Wrong clause number, "exactly 0.25", ACE/ACI, and a refusal premise the 2026 IOGP edition retired. |
| D04 | low | `doc/md/` | Whole families cite texts the tree does not hold: the Adobe JavaScript reference, TN 5176/5177, Type 1, a dozen RFCs, ETSI TS 119 312/612/615/172, PKITS, and OpenType. |

Nothing in this pass takes its expected value from poppler, mupdf, pdf.js or Acrobat, with two
exceptions: T10, and T01's dependency.
`tests/jpeg2000.rs:453` compares with OpenJPEG. Its header argues that OpenJPEG is ISO/IEC 15444-5's
reference software, so this is not principle 5's forbidden move, and I agree. Its skip-pass is in
T05.

## Suggested fix groups, in order

1. **G1 font evidence**: T01. Write the failing width test first, then decide between a reported
   dependency defect and an ADR.
2. **G2 script and form citations**: T02.
3. **G3 one-sided assertions**: T03, T04, T05 and T11. T05 joins 2311-T06's single construction.
4. **G5 quotations and citations**: D02 first, so the gate reaches module files, then D01, D03,
   T06 and D04.
5. **G4 unmarked choices**: T07 and T08. This is one line per test.
6. **G1 render and colour assertions**: T09 and T10. T10's `shadings.rs` joins 2308-D01's
   corner-table question.

## Not reached

- **viewer crates**: about 520 of the 607 uncited tests were classed by file and name, not read.
  So were all of their cited tests.
- **pdf-signature and pdf-pki**: only the 345 uncited tests were read. The 387 cited ones were not.
  PKITS's 92 verdicts could not be checked, because `PKITS.pdf` is not held.
- **pdf-model**: in the named areas, cited tests were read only in `xfa/`, `xmp`, `jpeg2000`,
  `media/` and the navigation files. Elsewhere only the uncited ones were read.
- **The 64 inline misses in module test files**: only the normative-looking ones were read. The
  rest quote texts not held (D04), so they cannot be settled until those texts are.
- **Not reached at all**: `pdf-media-worker`, `quorra-sound` and `xfa-barcode`. The census counts
  them at 102, 16 and 32 tests.
