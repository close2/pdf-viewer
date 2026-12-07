# 2585 — The PDF/UA check reads Annex L's errata, ISO 32000-1's grouping sentences and the last font rules

2026-12-07, worktree `pdf-viewer-lane4` on main at `80cace3f7`. `doc/todo/81`; record 2547's two
unread rules: Annex L's containment and the font rules.

- **Premises.** The containment check was already built from data (ADR 4754's Table 5), and most of
  the font rules already sat in `pdf_font` (ADRs 4649 and 4686). Both premises held only in part.
- **Annex L (ADR 4885).** A script compared Table L.2 with Table 5: 712 Children and 681 Parents
  entries against 1189 pairs. They agree except `P` > `Table`, which pdf-issues #83 adds to L.2.
  `WP` > `Figure`, printed `c`, is `0..n` by #440 and now says so. A generated test checks every row
  three ways: each listed child is admitted, a `0..1` child standing twice is refused, and every
  unlisted type is refused.
- **Part 1 (ADR 4886).** ISO 32000-1 14.8.4.3.5: Tagged PDF "does not enforce any strict rules
  regarding the order and nesting". Built: 14.8.4.2's grouping elements hold no content item, and
  the root has no more than one child. An empty root is allowed, since Table 322's `/K` is optional.
  Link and Annot children's "may" lists are not read. `Q2083` asks about `Caption` and `BlockQuote`.
- **Writers (ADR 4888).** The walk found that `merge` (137 outputs) and `attach --to-page` (2) kept a
  part 1 claim over two top-level elements. A part 1 merge now wraps them in one PDF 1.7 `Document`.
  Filing puts the annotation's element inside the root's only child, also where `/K` is an array of one.
- **Fonts (ADR 4887).** The `cmap` paragraphs (`CmapWording`: part 1 prints ISO 19005-2's words,
  part 2 ISO 19005-4's) and the Type 1/Type 3 glyph-name exemption moved to `pdf_font::shown`. The
  archive calls them, and `pdfua::content` reads them: `CmapSubtables`,
  `DifferencesWithoutUnicodeCmap`, `ToUnicodeGlyphName`. Each has a test with a fixture.
- **The walk**: 526 inputs; met by both 238 → 204; veraPDF alone failing 23 → 17; ours alone 8 → 42.
  - 36 of the new 42 are refused by the grouping rule (31 `Caption`, 5 `BlockQuote`); `Q2083` asks.
  - The 8 still stand under ADRs 4688, 4822 and 4609. Two `TOC` inputs among them also hold content.
  - The six that left the veraPDF-alone list are 7.1-t06-fail-a, 7.2-t19 ×3 and 7.2-t43-fail-b/c.
    Each is now refused only by the grouping rule, not by the clause veraPDF names, so ADR 4866's
    verdicts on them stand.
  - (c) is 0 for every operation.
- Left, in order: `Q2083`, `Q2080` and #77's answers; Link/Annot children if a reading closes them.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-font, pdf-model, pdf-archive,
pdf-transform and viewer-core 0 (fifth run: `type_complexity`, `doc_markdown`, `too_many_lines`);
pdf-sandbox, pdf-media-worker and pdf-transform bins 0; nextest `--lib --bins --tests -j 8` under
`xvfb-run -a` over those five 0, 6737 passed, the manifest expecting none; rustdoc 0; `tools/platform-check.sh --lint
x86_64-pc-windows-gnu` 0; `fuzz` 0; `cargo test -p conformance` 101 on ADR 4885 naming an out-of-tree
script, then 0; the PDF/UA walk 0 (third run; the first two 101 on the writers' (c)), 2479 s, peak
6.87 GiB.
