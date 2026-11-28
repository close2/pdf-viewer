# Test evidence audit, second pass: round 2311

Baseline: `eb4f0f5c5`, branch `round-2311`. Read-only: nothing was built, and no `cargo` command
ran. The question is `CLAUDE.md` principle 5's: is each test's expected value derivable from the
specification, and does its comment say from where? This pass takes what review 2308 (branch
`round-2308`, not yet on main) recorded as not reached. Findings are in
[`2311-test-evidence-audit/findings.json`](2311-test-evidence-audit/findings.json), in the 2038
schema with `severity` and `fix_group` as 2308 has them. The scripts are in
[`scripts/`](2311-test-evidence-audit/scripts/), and the per-test classification tables are the
`class-*.tsv` files beside them.

## Method

1. **Census** (`scripts/cite.py`, 2308's script, unchanged), over the six crates at this baseline:

   | crate | tests | no citation | names another implementation | no assert macro |
   |---|---|---|---|---|
   | pdf-font | 468 | 202 | 4 | 0 |
   | pdf-model | 3209 | 1060 | 408 | 138 |
   | pdf-render | 331 | 222 | 4 | 2 |
   | render-cpu | 286 | 103 | 59 | 9 |
   | pdf-transform | 1499 | 582 | 98 | 37 |
   | pdf-archive | 404 | 147 | 43 | 48 |

   The census reads only the test's own comment and body. Many "no citation" tests sit in a module
   whose header names the clause, or quote the clause verbatim without its number (truetype.rs's
   §9.6.5.4 tests, for example), so the column counts candidates, not defects.

2. **Quotations** (`scripts/quotes.py`). This is 2308's script with two changes. The corpus now
   also holds `doc/pdfa/*.md` and the held errata (`doc/errata/site/**`, and the bodies of
   `issues.jsonl` and `comments.jsonl`), because an agreed erratum is the standard (ADR 3581). The
   normaliser also drops backslashes, because a rustdoc `\[t]he` was counted as a miss. I ran it
   over pdf-font and the five crates 2308 did not sweep. **No blockquote failed** except one
   `decode_arrays.rs:224` conversion artefact (subscripts). The inline misses are 21, 272, 6, 3, 66
   and 13 out of 146, 2115, 30, 97, 394 and 27. I filtered them for normative-looking text
   (`shall`, `should` or `may`, eight words or more), which left 27, and checked each one in
   Python against `doc/md`. Most are conversion artefacts: subscripts (`T c`), page furniture
   inside a sentence, and errata markup. Two are real (2311-D01, D02), and one has emphasis added
   (D03).

3. **Classification, by five Sonnet subagents.** Each was given a list of uncited tests and read
   their bodies. Each classed every test as internal, derivable, captured, target, tolerance, weak
   or choice. The five lists were:
   - pdf-model forms: aform, rich text, variable text, fields, widgets (178 tests)
   - pdf-model content: content, text, colour contexts, annotations, transparency (163 tests)
   - pdf-render and render-cpu (325 tests)
   - pdf-transform, without `redact/`, which round 2306 audits (582 tests)
   - pdf-archive (147 tests)

   Their tables are the `class-*.tsv` files. pdf-transform's subagent read about 190 bodies; the
   rest of its rows say "not read (name only)".

4. **My reading and recomputation** (`scripts/recompute.py`). I checked every flagged row that
   became a finding at the source. I also read, beyond the flagged rows:
   - pdf-font `pairs.rs`: all 21 tests. They are OpenType `kern`/`GPOS` fixtures whose values are
     correct by construction. The coverage bits 0x0001, 0x0002 and 0x0008 match the `kern` table
     format. No finding.
   - `cmap.rs`'s uncited tests. `<8140> <817E> 633` gives 695. The `notdefrange` gives a single
     CID, 231. §9.7.6.3 a) and b) were read against the text.
   - `encoding.rs`. WinAnsi encodes 224 codes, which is 216 plus notes 5 and 6 plus the six that
     note 3 maps to `bullet`.
   - `truetype.rs`'s cmap-subtable tests, which quote §9.6.5.4 verbatim.
   - `metrics.rs`'s width, stretch and `measured_extent` tests.
   - pdf-render `shading.rs` radial tests: `r(s) = 20 + 20s = 200` gives `s = 9`.
   - The image-reduction tests in `paint.rs`, with the function's §10.7.4 departure argument.
   - `blending.rs`'s CMYK tests.
   - render-cpu `transfer_edge.rs` and `stroke_wider_than_its_curve.rs`. Their 1256.72 and
     413.99 are documented quadratures of the stated cubics, not captures.
   - pdf-archive `fonts.rs`'s zlib example. It recomputes: `78 01`, `01 0200 FDFF 68 69`, and
     Adler-32 `013B00D2`, which Python's `zlib` decompresses to `hi`.
   - The pdf-model pattern-tint and black-generation tests (2311-T03, T04).

   The subagents recomputed about twenty more values, and all of them agree. Among them: the
   sub/superscript 15%, 66% and 31%; the soft-mask transfers 64 and 191; the text operators 15,
   (30, 38) and 39.5; the annotation flags 291; the ISO 8601 week counts; and the BBox rotation to
   100. Where a subagent recomputed a value I did not check myself, `findings.json` says so.

## Findings

**No B finding.** No recomputation showed the code to be wrong. 2311-T03 could become one: its
`154` does not recompute by any route, and the sibling tests assert `153` for the same colour.

| id | sev | where | what |
|---|---|---|---|
| T01 | medium | `render-cpu/tests/all/transfer_edge.rs:216` | The control assertion is an identity: `plain` is computed from the edge it is compared with. The derived edge is 0.625 (159). |
| T02 | medium | `pdf-render/src/blending.rs:640-776` | Expected colours come from a hand copy of the unsourced corner table (2308-D01). The table gives 76.0 and (0,173,239); §10.4.2.5 gives 0 and (0,255,255). |
| T03 | medium | `pdf-model/tests/pattern_tint_context.rs:225`, `black_generation_paint.rs:212` | `[51,102,154]` recomputes by no route. Identity gives 153, which the same files assert elsewhere, and the press table gives (72,100,133). |
| T04 | low | `pattern_tint_context.rs:133` and nine more | `[52,62,79]` is a bare literal ten times. It does recompute through the corner table (52.42, 61.83, 79.49), but the test never states that route. |
| T05 | medium | `pdf-transform/tests/archive.rs:18008` | The PDF/A-4 transfer test checks its pixel only inside `if let Some`, so a refusal passes. |
| T06 | low | `pdf-transform/tests/linearize.rs:1611` and others | More tests that pass on refusal or skip silently when a tool is absent. |
| T07 | low | `pdf-render/src/paint.rs:1713` | A 55-level band where the documented area-average choice gives 231.8. |
| T08 | low | `fill_rules.rs:117`, `anti_aliased_shading.rs:50`, three BPC tests, `text_clip_pixels` | Loose tolerances with no reason given. |
| T09 | low | `annotations.rs:4004` and six more | The test name claims more than the assertion reaches. |
| T10 | low | `pdf-model/tests/aform.rs:97, :373` | A bare count of 21, and separator styles that Adobe does not document, neither marked as a choice. |
| D01 | medium | `pdf-model/tests/saving.rs:805` | The §7.9.4 sentence "the value of either the hour or the minute after Z shall be 0" is in no held text. |
| D02 | low | `pdf-model/tests/articles.rs:156` | A paraphrase in quotation marks. Table 163's words are "In the first bead, this entry shall refer to the last bead." |
| D03 | low | `pdf-render/src/shading.rs:3423` | Bold added inside a verbatim §8.7.4.5.4 quotation. |
| D04 | low | about 30 tests in five crates | Choices pinned with no note in the test that they are choices. Some comments even call them derivations (`content/text.rs`'s word gap "follows from §9.4.4's tx"). |
| D05 | low | `pdf-font/src/metrics.rs:1819` | A comment carries its history ("was this crate's reading until Errata Collection 3"). |

No test in these crates takes its expected value from poppler, mupdf, pdf.js or Acrobat. Several
tests do take other tools' verdicts, but nothing in this pass adds to 2308-T05:
- The qpdf verdicts are 2308-T05's; T06 here notes only that they skip silently.
- pdf-transform has one value matched to poppler's `pdfseparate` rule (`src/pattern.rs:481`, the
  ordinal in output names), and `tests/optimize.rs:334` follows "qpdf's rule". Both are CLI
  conventions where ISO 32000 is silent.
- In pdf-archive, veraPDF is never treated as decisive. `interaction.rs:3214` sides with the clause
  against veraPDF's verdict.

## Suggested fix groups, in order

1. **G2 paint-context goldens**: T03 first, because it may be a code defect. Then T04.
2. **G1 render and colour assertions**: T01, T02, T07 and T08. T02 joins 2308's G1 (D01 and D02),
   because the corner table is one question.
3. **G3 one-sided assertions**: T05, T06 and T09.
4. **G5 quotations**: D01, D02, D03 and D05.
5. **G4 unmarked choices**: D04 and T10. This is one line per test.

## Not reached

- **pdf-model**: about 570 uncited tests outside content, text, annotations, forms and transparency
  (`xfa/`, `geospatial/`, `xmp.rs`, `media/`, `jpeg2000.rs`, `page_tree_nodes.rs`, `tiling.rs`
  and others). Rounds 2304 and 2305 have `xfa/` and `geospatial/`.
- **pdf-transform**: about 340 tests were classified by name only. The list is in
  `class-transform.tsv`, under "not read". `redact/` was left to round 2306.
- **pdf-font**: the CFF writer tests (`cff_operand_tests.rs`, `cff_stretch_tests.rs`, `cff.rs`'s
  subsetting tests), `type1*.rs` and `substitute.rs` were not read. They are mostly refusal and
  robustness tests, where no clause fixes a value.
- **Normalisation in the quote sweep**: the remaining roughly 245 non-normative inline misses
  were not read one by one. They are mainly this tree's own phrases in quotation marks.
