# 2357 — Every loss a profile takes reaches its page, and the photograph answers four more faults

An archive round in the worktree `pdf-viewer-audit`, over the owner's answers A1176 and A1177 and
review 2320's fix groups G3 (L06, L07, L08) and G1 (L01, L02, L03). Each test was written first and
seen to fail with the change planted back out.

- **L06, A1177 (ADR 3995).** `append-statement` is now built as a site's first step wherever the
  decision table answers the requirement with one loss whatever the document holds
  (`config::stated_by_requirement`). The page lists the requirement, the loss and each place the
  input's verdict names, from `statement/requirements.rs`. Requirements raised in the output, and a
  rebuilt encrypted source's `no-encryption`, are listed with their count. Two kinds of site pass
  the step over by name: a site whose loss each document decides, and a stated rewrite, which
  A1177 keeps off the page. `state-every-loss.toml` records the second as the owner's choice.
- **L07.** `state-every-loss` answers the widget-action row and the eight action rows with
  `try = ["append-statement", "discard"]`. **L08** is A1177's choice, recorded.
- **A1176 (ADRs 3996, 3997).** `fenced::ROWS` gains the inline LZW and Crypt filters, the `ri`
  operand, the two `CMap` rows (pages reached through the font, as for the Type 3 widths) and `q`
  nesting. `photographed::offered` keeps 2u and 2a refused. Under `content-as-drawn`, an
  unrecognised `ri` operand is first written as `/RelativeColorimetric` (ISO 32000-2 §8.6.5.8),
  proved like an operator written out.
- Not done: the content-stream value limit. `integer_reals` answers it losing nothing, and runs
  after the photographed pages are chosen.

The `archive_corpus` walk passed before and after (8 of 8). No new refusal, and no conforming
source moved. Refusals fell from 51 to 47 at 2b and from 42 to 38 at 4. Under `state-every-loss`,
pdf.js's refusals fell from 142 to 87 (2b) and from 78 to 51 (4).

Ledger: no row changed. §8.6.5.8 stays `implemented`, and the ISO 19005 rows are `pdf_archive`'s
table.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p pdf-transform -p pdf-archive -p
conformance`. `pdf-sandbox --bins` 0. nextest `--lib --bins --tests` of those three crates: one
failure, a steps test whose witness site now admits the step. Its witness moved to a stated
rewrite, and the rerun was 0 (2419 passed). rustdoc `-D warnings --document-private-items` of
`pdf-transform` 0. `cargo test -p conformance` 0. The fuzz `check --bins` is 0, owed because
`Listed` gained a field. veraPDF passes all ten test outputs.

Left: compose the statement after the decisions, so that a per-document loss is listed too. Then
the content-stream value limit, L01's retyping of the refusal kinds, and review 2320's G4, G2, G6
and G5.
