# 2570 — The PDF/UA check reads part 2's structure types, and the save reads descriptions

2026-12-06, worktree `pdf-viewer-lane4` on main at `4e21ed214`. `doc/todo/81`; record 2568's item 5,
then part 2 8.2.5, part 1 7.9, 7.10/8.7 and 8.8 among the 49 inputs veraPDF fails and our check passed.

- **The save (ADR 4765)**: an ink annotation an FDF import brought in with `/Contents ()` kept a part
  2 claim that 8.9.2.4.8 refuses, because the save asked only whether `/Contents` was present. The
  save and the check now share one reading (`contents_unmet`). Part 1 asks for the key; part 2 asks
  for a description. The save leaves popups and printer's marks out of the tree, and under part 2
  also the annotations that are artifacts (8.9.2.2, 8.9.2.4.9). `Unshown::AnnotationTypeRefused`
  names a deprecated type, or under part 2 a file specification without `/AFRelationship`. The test
  in `viewer-core/tests/pdf_ua_claim_on_save.rs` failed first. Five save fixtures are in
  `pdfua/tests.rs`.
- **8.2.5 and 7.9 (ADR 4766)**: `pdfua::type_rules` reads 8.2.5.8, .12, .14.1, .14.2, .20, .23,
  .24, .25, .27 and .29.1 as types, kids, attributes and `/Ref` after role mapping, and part 1's
  `Note` IDs. Sentences about intent are not read (.12's evident level, .13, .26's sufficient scope,
  .31). Where veraPDF reads otherwise is recorded: 8.2.5.29-1, 8.2.5.27-1, 8.2.5.23-1.
- **7.10/8.7 and 8.8 (ADR 4767)**: `pdfua::navigation` reads the `/Name` and `/AS` of configuration
  dictionaries, and whether part 2's open action, link and outline destinations and go-to actions
  are structure destinations. veraPDF's 7.10-1 drops the clause's `/Configs` condition, and we keep it.
- Nine type-rule fixtures, each with passing and failing halves.
- **The 49**: 12 leave (7.9 ×3, 7.10/8.7 ×2, 8.2.5.12, 8.2.5.20 ×2, 8.2.5.25, 8.2.5.29, 8.8 ×2).
  37 stay. By the clause: 7.10-t01-fail-a and -b (no `/Configs`, ADR 4767). Not built:
  8.2.5.26-t05/-t06 (ADR 4766). The rest are record 2568's: 7.1-t06, 7.4.4 ×4, record 2564's
  twelve, 5-x ×6, 7.20 ×2, and one each of 7.15, 7.16, 7.3, 7.7, 7.21.3.1, 7.21.4.2, 8.10.1 and
  8.4.5.3.1. None is newly refused while veraPDF passes.
- Left, in order: 8.2.5.26's header sufficiency; the viewer's attach writing `/AFRelationship`;
  `pdf-transform attachments --to-page` against 8.9.2.4.10; part 2's vertical metrics; `/RC`
  against `/Contents` (8.9.2.3).

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model, viewer-core and pdf-transform
0; `tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0; pdf-sandbox, pdf-media-worker and
pdf-transform bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` 0, 5766 passed, the
manifest expecting none; rustdoc 0; `fuzz` 0; `cargo test -p conformance` 0 (once 1, three findings fixed: two table designations, a repair marker, the record); the
PDF/UA walk (`pdf_ua_claim`) 0 over 526 inputs: met by both 239, veraPDF alone failing 37, (c) 0 for every operation.
