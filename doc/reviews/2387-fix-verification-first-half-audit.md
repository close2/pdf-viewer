# 2387 — The fix rounds of 2026-11-28/29 verified, first half

Round 2387 is read-only and ran on main at `14e5d9775`. It reread ten fix rounds against the findings each one claims to close: 2322, 2323, 2328, 2329, 2330, 2337, 2347, 2348, 2349 and 2350. For each round it asked four questions:

- Does the fix close the finding in every case the finding describes?
- Did it introduce a new defect?
- Does its ADR hold against the clause it cites?
- Would the new tests fail without the fix?

The findings are in [`2387-fix-verification-first-half-audit/findings.json`](2387-fix-verification-first-half-audit/findings.json), in 2038's schema. Each finding also has a `fix_round` and a fix group. There are 34 findings: 2 high, 14 medium and 18 low. Nothing was fixed, and no `cargo` command ran.

## Method

Six subagents each read one or two rounds' diffs, records, ADRs and claimed findings against the code at HEAD. Each subagent searched the findings of reviews 2038 and 2307 to 2319 so that no finding was filed twice. Their flags were then reread here against the code:

- Y01: the `continue` on a page with no id.
- Y02: `permissions` reads the current catalog.
- Y06: `clone` and `clone3` are allowed unconditionally.
- Y08: the template import loop.
- Y19: redaction has no signature handling.
- Y21: the space runs in the literal.

Two findings are marked unconfirmed in their own text: Y07 and Y31.

## Verdicts, round by round

| round | findings claimed | verdict |
|---|---|---|
| 2322 | 2309-P02, P03 | Both held. The lazy accessor and the counted script stage both work. ADR 3933 does not state the lazy binding's observable differences, and one test passes either way (Y28). |
| 2323 | 2319-G01–G05, G07, G08; 2313-S03 | G02 to G08 and S03 held. G01 holds while the current revision still states the restriction, but not against an update that removes or weakens /Perms (Y02). /Lock's /P never reaches the verdict (Y30). Two new edges: Y31 and Y32. Y33 lies outside the diff. |
| 2328 | 2317-C01, C02, C03 | C02 held in confined-transport, but the interpreter profile still admits a fork through `clone`, which reopens the bound (Y06). C01 is partial (Y07). C03's lock held, but no face cancels with it (Y34). pdf-sandbox's `died()` is left as acknowledged. |
| 2329 | 2324-D01, D03, D04, D05, D09 | D01, D03, D04 and D09 held within their stated scope. D05 is partial (Y18). Two new defects: /RO redraws an edited form (Y13), and a repeated cell is trusted (Y16). |
| 2330 | 2307-S05, S06, S15; 2313-S02, S07 | S06, S15 and S07 held. S05 still has three loops left, as its ADR states (Y03), and the windowed route is unbounded (Y04). S02 is not closed for a large frame (Y05). |
| 2337 | 2332-M01–M05 | All held. M03 keeps the one case its record names. A reset combined with a valueless import drops a sibling's inherited value (Y09). |
| 2347 | 2346-Q01, Q02, Q03, Q05 | Q01 and Q05 held. Q02 held, but its test cannot fail (Y27). Q03 holds for clocks only (Y25). Its exit kills sibling tests and folds a FAILED (Y24), and exit 3 is ambiguous (Y29). Q05's defect remains in the band parsers (Y26). |
| 2348 | 2324-D02, D06, D07, D08, D11, D15, D16 | D02 held on both entry points, except that a page with no id is skipped silently (Y01). D11 is closed only for a font in the page's own /Font (Y14). D07's walk truncates silently (Y15). `--partial-output` to standard output loses the name (Y17). The rest held. |
| 2349 | 2343-C01–C04; 2340-O03 | C02 held. C01, C03 and C04 are fixed on `import_fields` but not on the FDF template path (Y08). O03 held for the reader, but merge and update freeze the bound into output (Y10). Two low findings: Y11 and Y12. |
| 2350 | 2335-J02–J04, J08, J10–J12 | All held for the verbs named. Redaction is the one whole-file verb that neither removes signatures (Y19) nor keeps its first /ID (Y20). Three low findings: Y21, Y22 and Y23. |

## The two high findings

- **Y01.** A redaction skips a page written directly in /Kids, without a word. Its /Redact is never applied, no refusal is pushed, and the output is written as a redacted copy that still holds the covered text.
- **Y02.** The /DocMDP level is read from the current catalog's /Perms. A later update that removes /Perms, or restates it at a looser /P, therefore lets the word *valid* through again. That is the case 2319-G01 was filed for.

## Fix groups, in order

1. **G1-redaction-removes**: Y01, Y13, Y14, Y15, Y16, Y17, Y18.
2. **G2-signature-binding**: Y02, Y30, Y31, Y32, Y33.
3. **G4-budgets-and-confinement**: Y06, Y04, Y05, Y03, Y07, Y34.
4. **G5-forms-import-save**: Y08, Y09, Y10, Y11, Y12.
5. **G3-rewrites-and-signatures**: Y19, Y20, Y21, Y22, Y23.
6. **G6-gate-verdicts**: Y24, Y25, Y29, Y26, Y27.
7. **G7-script-lazy-binding**: Y28.

## Not read

- Whether every new test fails for the right reason. This was checked for the rounds 2322, 2323, 2347 and 2349 tests named in the verdicts. It was not checked for the redaction suites, nested_pools, stream-witness or object_stream_budget.
- ADRs 3934, 3938, 3939, 3945–3948, 3953–3956, 3958, 3960, 3961, 3963, 3964, 3970 and 3972 in full.
- The XFA datasets redaction path, which no round claimed.
