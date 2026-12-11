# 2806 — A converter refusal carries the error that caused it

2026-12-11, `pdf-viewer-lane4`, branch `round-2806` (`main` after 2803), the PDF/A converter lane.
ADR 6653; ADRs 6654 to 6660 and Q2307 unused.

- **2315-E15, fixed** (ADR 6653). The converter mapped `pdf-font`'s, `pdf-syntax`'s, the XMP writer's and
  `png`'s typed errors to constant sentences. `Because::NotBuiltYetFrom(sentence, Box<Cause>)` now carries
  the source error whole: the sentence and the word `not-built-yet` are the ones `NotBuiltYet` gave, and
  the report prints `stopped on <cause>` on the line under the sentence and a `cause` key in its JSON.
- **The shape was chosen by measurement**, both as compiler errors on this tree: the cause inside
  `Because` costs it and `Decision` their `Copy`, 239 library errors in one wave, fixed by rustc's own
  suggestions with no signature changed; the cause beside a `Copy` `Because` gave 769 in its first wave
  alone (the 497 `Result<_, Because>` signatures), before its moves and the decision side.
- **What `Copy` and `Eq` cost.** The refused-by-name rows are read through their family slices
  (`refused_by_name_rows`), since the const concatenation needs `Copy`. Three sources define no equality
  and sit behind an `Arc`, compared by identity; `Because`, `Decision`, `census::Standing` and two report
  structs drop `Eq`.
- **Sites.** Every one the handover listed, in `fonts/pack.rs`, `fonts/described*`, `fonts/rekeyed.rs`,
  `fonts/machine_cid.rs`, `prepare/metadata.rs` and `drawn.rs`, and the pattern beside them: 53
  `map_err`s, three `Err` arms and two match arms. A refusal over another's carries it (`Cause::Step`),
  a PNG not drawn the decoder's error (`NotDrawn`). Three `|_|` stay: two `u16::try_from` counts, and
  `Date::parse`, which returns an `Option`.
- **Tests, one per family**: report (`describe`'s two lines; the word unchanged), CFF
  (`built_descriptor`), restating (a sixteen-unit em names the glyph and the units, the review's own
  case), the XMP writer (`described`), PNG (`drawn::image`). Every sentence a test reads is unchanged.
- **The teaching walk.** All five stages and the whole walk of `how-a-document-becomes-pdfa.md` rest on
  edited files and were re-read whole and stamped: stage 2 names `refused_by_name_rows` and
  `NotBuiltYetFrom`, stage 5 the `stopped on` line and the `cause` key; stages 1, 3, 4 and the whole
  walk stand.
- **Ledger:** no row moved (error plumbing under reviewed rows); no owner audit file edited.

**Gates.** `final.sh` over pdf-archive-convert and its four reverse dependencies, one run on the final
source (both stamps `d5612e3cb676069f`): fmt, clippy, bins, the Windows lint, rustdoc, `fuzz`, the gates
worker, `archive_corpus` (8 of 8), the validator's corpus and the invoice's three stages all 0; nextest
2495 of 2495, failed 0 and expected 0; conformance 539 of 540, the one failure this paragraph's
placeholder, so conformance alone is rerun on this record.

**Left, in order.** (1) The review's `remaining`: about a hundred `map_err(|_| ..)` sites in
`pdf-transform`, `pdf-signature` and `pdf-pki`. (2) A field whose value needs a machine face beside its
`/DR` font (ADR 6629's residue). (3) Q2300's answer.
