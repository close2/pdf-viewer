# 2677 — The history row answered, and the converter's walks bounded by what they have seen

2026-12-09, worktree `pdf-viewer-lane4`, branch `round-2677`, base main `e9e05995e`. The PDF/A
converter lane: ADR 5581's row given its answer, and the conversion side's hostile-input HIGHs of the
audit queue (Q016–Q018).

- **The history row** (ADR 5621). `metadata/file-identifier-changes-with-history` is a `WRITER_EMITS`
  row, the metadata family's own slice of that table (`decision/metadata.rs`). Every output is one
  revision written whole, so the row has nothing to compare in it; read across source and output, the
  conversion's own entry keeps the sentence, because the output keeps the source's permanent
  identifier and states a digest of its own bytes as the changing one. `archive_unconsidered.txt` is
  empty. Test: `a_history_entry_added_moves_the_changing_identifier_of_a_file_written_whole`.
- **2500-W07** (ADR 5622). `survivors` remembers each action object per position with its chain
  height, and one allowance of 2^20 units over the conversion refuses by name a doubling of
  survivors (§12.6.2 performs a removed action's tail once per naming). A removal is reported once a
  position, not once a path.
- **2500-W08** (ADR 5623). `holding` is a `Holding` walk that enters each name-tree node object once.
- **2500-W03** (ADR 5624), archive half. A sequences array is never grown past 2^20 slots, the
  structure walk's own bound; past it `IDENTIFIER_TOO_LARGE`. The finding's content-count bound is
  argued against in the ADR (identifiers need not be dense). `redact.rs`'s copy is redaction's.
- **2380-V01** (ADR 5625), subsetting half; premise confirmed. The LGC pack subset, the CJK pack
  subset and the re-keyed face refuse a font whose survey kept a prefix (`SHOWN_NOT_ALL_READ`).
  Left: the whole-face routes (`face_widths`, `restate_metrics`, `composite::shown_widths`).
- **Tests fail first.** Each unit test (`actions::tests`, `sites::tests`, `parent_tree::tests`,
  `fonts::tests`, `fonts::pack::tests`, `fonts::rekeyed::tests`) was run with its defect planted
  back and failed; each bound is a count (steps, charged units, slots), never a clock.
- **The census's 116 320 documents.** `doc/veraPDF-corpus` in the main checkout holds an untracked
  link `veraPDF-corpus -> doc/veraPDF-corpus` (made 2026-11-04), and `examples/archive_unbuilt`
  followed it until the system's forty-link limit: 2 908 documents counted forty times. The walk
  now enters each directory once by canonical path. The link itself is in the main checkout, which a
  round does not edit; `pdf-archive/examples/dates.rs` walks the same way and is left.
- **Ledger**: §7.9.6, §12.6.2, §14.4, §14.7.5.4 `implemented` before and after.

**Gates.** Over pdf-transform: fmt 0, clippy `-D warnings --all-targets` 0, the bins (pdf-sandbox,
pdf-transform) 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` 1 660 of 1 660, the
manifest expecting none; rustdoc private 0; no `fuzz` check (no public type changed);
`cargo nextest run -p conformance` exit 0 after this record's own two findings were fixed. veraPDF
1.30.3 passes the history fixture's output at 4.
