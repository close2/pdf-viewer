# 2704 — The settled rows read again from §7.4.7, and every quotation of a note read letter for letter

2026-12-10, `pdf-viewer-lane7` on branch `round-2704` (5ef582482, `main`).

**The quotation check as a program** (ADR 5837): `cargo run -q -p conformance --bin verbatim` reads every
quotation of four words or more in every note against `doc/md/` and the printed PDF (its page furniture
out), folding hyphens, apostrophes, table cell walls and a bracketed letter's case, and keeping every
other letter's case. `-- --self-test` plants three misses into each of 25 verbatim quotations and finds all
75. Over the ledger it prints the count to read down; a `case` or `absent` is a question, not a failure.

**A status a note states is the row's**: `Problem::StatusMisstated` in the ledger gate. It failed on main's
ledger with four: §11.7 and §11.7.5 calling §11.7.5.3 (and §11.7 §11.7.2) `departed` after ADRs 2549 and
2532 implemented them, §7.7.2 calling §14.5 `inapplicable`, §12.11.1 calling §12.11.5 `out-of-scope`.

**The order.** `reading_order -- 7 8 9 11` from §7.4.7 (16a4f2657): §7.4.7, §8.7.4.1, §11.7, §11.7.5,
§8.7.4.5.3, §8.5.3.3.1, §9.7.4.3, §9.7.5.2, and §11.7.4.3 and §8.6.5.7 formula by formula.
- **§7.4.7**: the greeting is `PDFSBX06` and the identity `protocol.rs`'s `BUILD`, not "`PDFSBX04`"; other
  renderers' figures and corpus counts out. New `inline_images.rs` test: an inline image naming
  `JBIG2Decode` (one page information segment, default pixel black) draws; planting a refusal of an
  undelimited filter in `inline_image.rs` failed it (`MalformedInlineImage`).
- **§8.7.4.1**: the buckets are `content/pattern/initial.rs`'s, added to `code`; `rendering_intent.rs`'s
  `a_patterns_own_ext_gstate_augments_that_state` named; a history sentence and pixel counts out.
- **§8.7.4.5.3**, **§8.5.3.3.1**, **§9.7.5.2**: corpus counts and history out; claims true.
- **§11.7.4.3**: B = Cb and B = Cs substituted into §11.3.6's formula give destination-over and
  source-over under one union alpha, as `blend.rs` derives and tests; a history sentence out.
- **§8.6.5.7**: the three bullets and the price read; true. **§9.7.4.3**: named items true.
- **§7.7.2**: Table 25 quoted without its "(PDF 1.5)" and "(PDF 1.6)", found by the program.

**Gates.** `final.sh` over `conformance` and `pdf-model`, with `platform-check --lint` added (as 2701's). First
run: fmt 0, clippy 101 and windows 101 (`too_many_lines` on `Problem`'s `Display`, `Option<Option<_>>` in
`verbatim.rs`; both fixed), bins 0, nextest 100 (3975 run, one failed: this record's Gates paragraph), doc 0,
conf 100 (the same test). On the final source: fmt 0, clippy 0, bins 0, nextest 0 (3975 run, 3975 passed;
`audit-diff.py`: failed 0, expected 0), doc 0, windows 0, conf 0 (524 run, 524 passed). No fuzz check.

**Left, in order.** (1) `reading_order -- 7 8 9 11` from §11.7.2 (the row after §9.7.5.2 in this
round's order). (2) `--bin verbatim`'s `case` findings, then its `diverges`, then its `absent`, row by row.
