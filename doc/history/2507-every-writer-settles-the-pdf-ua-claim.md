# 2507 — Every writer settles the PDF/UA claim in one place, and none keeps a claim it did not show

2026-12-03, worked in the worktree `pdf-viewer-lane3`, on main at `108f30bb9`. The round built
review 2505's fix group G1 (P01) and G3 (P04, P05, P06), for `doc/todo/81`.

- `pdf_model::pdfua` reads ISO 14289's identification (`Claim`) through the namespace
  `xmp::PDFUAID`. Every writer states what it cannot show keeps the part (`Unshown`) and asks once:
  `settle_update`, `settle_packet`, `not_carried` or `carried`. The answer is `Kept`, `Removed` with
  the reasons, or `Unclaimed`. ADR 4346 has each writer's answer.
- The writers routed through it: `split`, `merge`, `pages`, `optimize`, `redact`, `archive`,
  `attachments` (attach, to a page, remove), `update` (all four edits), and the viewer's save and
  fresh copy. `Report::accessibility` and `view::Written::accessibility` carry the settlement. The
  CLI prints `accessibility: <output>: <loss>` and the viewer reports it as an event.
- P04: `attachments --attach` writes `/Desc` from the name in the tree. P05: a title removed takes
  the claim. P06: inserted or replaced pages take the claim.
- The archive cuts the identification wherever it edits the packet. It reads its output back, and
  it refuses rather than write a claim after a conversion that changed the document.

**The gate.** `crates/pdf-transform/tests/pdf_ua_claim.rs` runs 13 operations over a hand-built
part 1 fixture and a part 2 fixture. Each output keeps the claim and passes `pdfua::check`, or drops
it with the loss named. Kept: `optimize`, `attachments --attach`, `SetInformation` with a title.
Every other operation removes the claim.

**Evidence** (veraPDF 1.30; the samples and the run are outside the tree, never committed). The 195
`pass` files of veraPDF-corpus PDF_UA-1 and PDF_UA-2 went through six CLI operations each. Every
output was kept or removed as the table says. The archive to 2b declined 46 UA-1 files on ordinary
ISO 19005 rows. All 390 kept outputs (optimize, attach) pass veraPDF ua1/ua2, as their inputs do;
before this round, `--attach` failed UA-2 8.14.1 (P04).

No ledger row changed status: §14.3.2 and §7.11.3 were already `implemented`, and ISO 14289 has no
ledger.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model, pdf-transform and viewer-core
0; nextest of the three `--lib --bins --tests` 0 (5586 passed; no failure, as the manifest
expects); rustdoc `-D warnings --document-private-items` of the three 0; `fuzz` `cargo check --bins`
0; `cargo test -p conformance --no-fail-fast` 0 after `git add -N`, its first run having failed on
this round's `§` before ISO 14289 clause numbers, blockquotes of ISO 14289, four unexplained
`.ok()` defaults and a scratch path in this record, all fixed.
