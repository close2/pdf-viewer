# 2509 — Split, merge and pages keep a PDF/UA document PDF/UA, and an added annotation is filed

2026-12-03, worked in the worktree `pdf-viewer-lane3`, on main at `17f9b2413`. The round built
review 2505's fix groups G6-rewrite-carry (P11 to P14) and G2-in-place-annotations (P02, P03), for
`doc/todo/81`. A failing test came first for each; every one failed on main's sources.

- P11 (ADR 4357): `split` and `pages` carry the source's packet; `merge` carries the first
  contributing source's where every source states the same identification. Each settles through
  `pdfua::settle_packet`, so a rotation, a split or a merge of conforming files keeps the claim.
- P12: a source whose catalog `/Lang` is not the output's has it on its top-level elements.
- P13: different parts, or a claiming source beside one that claims nothing, settle as
  `SourcesClaimDifferently`; `H` beside numbered headings alone as `HeadingsMixed`
  (`pdfua::Headings`). P14: a page `pages --insert` duplicates takes the claim, named.
- Part 2's single root: `pdfua::check` reads ISO 14289-2 section 8.2.5.2 (`DocumentRoot`); the
  structure carry's Annex L wrapper already wrote it, and `/IDTree` collisions were already refused.
- G2 (ADR 4358): `pdfua::file_annotation` files an added annotation into the tree in the same
  update (element, object reference, `/StructParent`, parent-tree entry, `/Tabs /S`). The viewer's
  save and fresh copy and `attachments --to-page` use it where the document claims a part. A
  highlight without `/Contents` still takes the claim (`AnnotationUndescribed`). `check` now reads
  the parent tree for each annotation and part 2's `/AFRelationship`.

**Evidence** (veraPDF 1.30, outside the tree): 6 UA-1 and 4 UA-2 passing samples through rotate,
split, self-merge, `--insert` and `--to-page`. Every kept output passes. The first `--to-page` run
on UA-2 found two defects, both fixed and re-run to PASS: an `Annot` filed inside a `TR` (Annex L),
and no `/AFRelationship` (part 2 section 8.9.2.4.10). A self-merge of two UA-2 files was refused on
duplicate `/ID`, as designed.

No ledger row changed status; §14.7.5.4 and §14.9.2.2 gained code and tests.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model, pdf-transform and viewer-core
0; nextest of the three `--lib --bins --tests` 0 (5596 passed; the manifest expects no failure,
and its first run's one failure, split's own `what_a_piece_does_not_carry_is_named`, was its list
naming `/Metadata`, now carried); rustdoc `-D warnings --document-private-items` 0; `fuzz` `cargo
check --bins` 0; `cargo test -p conformance --no-fail-fast` 0 after `git add -N`, its first run
having failed on two defaults without a `not a repair` mark and on this record's gates paragraph.
