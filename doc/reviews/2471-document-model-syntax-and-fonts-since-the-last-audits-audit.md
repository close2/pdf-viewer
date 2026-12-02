# 2471 — The document model, syntax and fonts audited since the last audits

This is a read-only audit of main at `162df2279`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`.

The question is what changed in `pdf-model`, `pdf-syntax` and `pdf-font` since `a9e3fe024`, outside
fixtures, tests and `pdf-model`'s XFA modules: about 7,400 added lines over 26 commits. The main
subjects are:

- forms decided once from their bytes (`content/markless.rs`, ADRs 4075, 4076, 4103, 4167, 4183,
  4203, 4204), which replace the operator cutoff (ADR 4077);
- glyphs the charstring interpreter would draw wrong, drawn as `.notdef` (`upstream_defect`,
  ADR 4027);
- the symbolic TrueType readback (ADR 4263);
- the whole copy a refused update offers, and the closure and unsigning walks that moved into
  `pdf-syntax` (ADRs 4172, 4219, 4235, 4236);
- the memo budget as a host setting, and the read ahead's speculation (ADRs 4171, 4227);
- the form XObject media clip (ADR 4179), the annotation author and the `/NM` collision refusal
  (ADRs 4175, 4176), and the `GoToE` chain and tree lookup (ADR 4033);
- the callers in `pdf-model` of the DCT code that moved into `pdf-sandbox` (ADR 4283).

The code was read as a hostile file would read it and as a reader of the specification would. The
priorities were a wrong page drawn from a valid file, an unbounded parse, and a repair made
silently. Each finding names the failing test, or the measurement, a fix round takes first.

To avoid filing anything twice, I checked the findings of reviews 2307 to 2398 and 2466 to 2470 that
name these crates. 2467-L01, L02, L04 and L05 (rich media and the EPSG methods) and 2470-V03 (the
confined save's file) are left to those reviews.

The findings are in
`doc/reviews/2471-document-model-syntax-and-fonts-since-the-last-audits-audit/findings.json`, ids
`2471-M01` to `2471-M07`: **7 findings: 2 medium and 5 low.** None is high.

## The findings

| id | severity | one line |
|---|---|---|
| M01 | medium | The fresh copy's encryption dictionary is made direct by a recursion with no visited set. A shared or cyclic graph under any unused key of `/Encrypt` grows to 2^64 nodes when the reader saves a copy, and past depth 64 a value becomes null with no repair recorded. |
| M02 | medium | A1223 agreed that the copy is encrypted afresh at revision 6. ADR 4219 keeps the source's revision 2 to 4 handler instead, so the program writes new files with RC4 or AES-128, which ISO 32000-2 deprecates. No question went back to the owner (Q1635). |
| M03 | low | T04's detector refuses a glyph whenever the caller has any byte after an `endchar` subroutine except `return`. A tail of only `endchar` is drawn correctly by `read-fonts`, yet the glyph is drawn as `.notdef`. |
| M04 | low | Every embedded Type 1 font decrypts and scans its whole `eexec` section a second time on its first glyph, before the byte check ADR 4027 says keeps page one from paying. |
| M05 | low | A refused glyph with no `.notdef` to stand in for it draws nothing, but its refusal says ".notdef is drawn in its place". |
| M06 | low | `attachment::named` is a key lookup built on the listing: it stops at 4096 entries and compares decoded text where Tables 205 and 153 name the key with a byte string. |
| M07 | low | The `/NM` collision check is quadratic in the import, and linear in the page's `/Annots` for each imported annotation. |

## What held

- **ADR 4263.** The (3, 0) subtable now inverts to nothing. Both quotations are verbatim in `doc/md/`:
  §9.6.5.4's "prepending the single-byte codes" and §9.10.2's closing permission. The choice is
  written as a choice, below the program and above the code. The test's expected `h` and `i` come
  from the fixture's `/Differences`, not from another reader.
- **`markless.rs`.** Every admitted operator is admitted with exactly Table 50's operands. The scan
  refuses where a reading could report, and the walk is Tarjan's, with each form decided once. The
  resource fallback is the page's, as `draw_shown_xobject` takes it. §8.10.1's quoted steps are
  verbatim.
- **The `upstream_defect` walks.** Both are bounded by `CHARSTRING_OPERATIONS` and a depth of 10.
  The Type 1 `Stored` table is used only after `agrees_with_reader` proves its order is
  `read-fonts`' own.
- **`for_identifier`.** It follows Algorithms 2, 3, 5 and 7 as quoted, and the quotation of
  Algorithm 5 step (f) is verbatim.
- **The closure and unsigning walks.** The closure walk is bounded at the parser's own depth, and
  the unsigning walk at `MAX_FIELD_DEPTH` with a seen-set. A dictionary without `/T` is "simply a
  Widget annotation", as §12.7.4.2 says in ISO 32000-2, so the walk's early return is right.
- **The form clip.** Table 291's and Table 294's quotations in `form_clip.rs` are verbatim, and the
  placement matches its test's hand-derived corners.
- **The JPEG callers.** `grey_plane_of_frame` still declines a frame that is not one luminance
  component. The sandbox's bound and `pdf-model`'s `MAX_SAMPLES` are the same 2^28.
- **No `unsafe`.** No new `unwrap` or `expect` outside tests, and `pdf_syntax::Document` is
  untouched: the fresh copy reads the edit log beside it.

## What was not read

- The geospatial projections (`perspective.rs`, `equidistant_conic.rs`, `system.rs`). Round 2414
  built them against Guidance Note 7-2's printed examples, and 2467-L05 already audits that path.
- `rich_media.rs`'s changes, beyond what 2467 filed.
- The examples (`inflate_bench`, `xfa_merge_cost`).
- `document_memo.rs` beyond its budget and speculation paths.

The KIO page overwrite (ADRs 4231, 4233, 4253) touches no file of these three crates.

## Fix groups, in order

1. **`fresh-copy-encryption`** (M01): a visited set and a node budget, or the closure walk's own
   copy, for the encryption dictionary, with a typed refusal past the bound.
2. **`owner-question`** (M02): Q1635. Nothing moves until it is answered.
3. **`upstream-defect-precision`** (M03, M05, M04): narrow T04 to a tail that draws, word the
   no-`.notdef` refusal truthfully, then measure the Type 1 first-glyph cost.
4. **`name-tree-lookup`** (M06, M07): a byte-keyed tree lookup by `/Limits`, and a per-page name set
   for the import.
