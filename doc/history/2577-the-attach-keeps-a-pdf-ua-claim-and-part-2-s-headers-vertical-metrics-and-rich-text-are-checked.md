# 2577 — The attach keeps a PDF/UA claim, and part 2's headers, vertical metrics and rich text are checked

2026-12-07, worktree `pdf-viewer-lane4` on main at `24212c55f`. `doc/todo/81`; record 2570's list of
what was left, in its order.

- **The attach (ADR 4821)**: the viewer's attach to a page wrote no `/AFRelationship`, so a save of
  a part 2 document lost the claim (ADR 4765's `AnnotationTypeRefused`). Both the viewer's save and
  `attachments --to-page` now write a page's file specification through
  `filing::annotated_file_specification`, with Table 43's `Unspecified`. The test in
  `viewer-core/tests/pdf_ua_claim_on_save.rs` failed first. No host field yet: no host asks.
- **`--to-page`** already wrote `/AFRelationship /Unspecified`, a `/Contents` and an `Annot` filing,
  and `pdf_ua_claim.rs` holds that part 2's check finds nothing; it now shares the viewer's writer.
- **8.2.5.26 (ADR 4822)**: `pdfua::headers::part_2` reads three of Table 384's sentences over
  `TableStack`: a `Scope` outside Row, Column and Both; a `Headers` ID no `TH` states; and, where a
  table uses `Headers`, a headed `TD` stating none (the clause's NOTE 4). Sufficiency is not read.
- **8.4.5.6 (ADR 4823)**: under part 2, a vertical composite font's `vmtx` advance against `/DW2`
  and `/W2`'s `w1`, as `pdf-archive` reads ISO 19005-4 6.2.10.5; the position vector is not compared.
- **8.9.2.3 (ADR 4824)**: a markup annotation's `/RC` characters against its `/Contents`, by
  `rich_text::same_characters`; a malformed `/RC` is not compared. The viewer's save asks it too
  (`Unshown::RichTextNotContents`).
- Fixtures: three table tests, two vertical-font tests (`tests/pdf_ua_vertical_metrics.rs`, in
  `text_suite`), one rich text test, one filing test, two save tests.
- **The 37**: 2 leave, 8.2.5.26-t05-fail-a and -t06-fail-a; 35 stay, each record 2570's with its
  reason. 8.2.5.26-t05-pass-e is now refused while veraPDF passes it: its `/Headers` names an `ID`
  no element states, which Table 384 forbids (ADR 4822). None of the 37 is an 8.4.5.6 vertical or
  an 8.9.2.3 input.
- Left, in order: a host's choice of `/AFRelationship` on the attach (ADR 4821); the save's
  `/RC` read through the update for an imported stream; the 35.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model, viewer-core and pdf-transform 0;
`tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0; pdf-sandbox, pdf-media-worker and
pdf-transform bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` 100, 5784 of 5785,
the one `hostile_host_reads::a_page_of_replies_to_one_note_threads_in_bounded_time` at 3.6 s under
four lanes' load, 0 alone in 1.5 s; rustdoc 0; `fuzz` 0; `cargo test -p conformance` 101 then 0
(two blockquotes of ISO 14289-2 made prose, a §12.7.3.4 that PDF 2.0 does not have, a repair
marker, this record); the PDF/UA walk (`pdf_ua_claim`) 0 over 526 inputs: met by both 238,
veraPDF alone failing 35, (c) 0 for every operation.
