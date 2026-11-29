# 2358 — An open document keeps what its pages share

2026-11-29, worktree `pdf-viewer-lane3`. The owner's A1203, first half: review 2327's G1 caches,
measured first. ADR 3999 has the argument and the figures; Q1283 asks about the budget.

- **Measured first.** A new `turn_path` row, `generated/shared-resources.pdf` page 2 with
  `within = true`. It is a turn inside a three-page document whose pages share a DCT photograph
  under a Flate `/SMask`, a Flate picture, an `ICCBased` space and a GRACoL output intent. The gate
  writes the document from the committed photograph and profile
  (`tests/support/shared_resources.rs`). The turn is drawn on a device that showed page 1
  (`frame_cost::Before::ThisDocument`). Main's tree with the harness only read 137.9 to 267.5 ms a
  turn, nearly all of it interpretation.
- **Built.** `pdf_model::content::document_memo::DocumentMemo`, carried by `FontCache` and made on
  first use. It keeps decoded rasters, `ICCBased` spaces, output intent profiles and the four
  per-`Do` image reports, under the in-page memos' keys. It is bound to the document's bytes, holds
  64 MiB, and evicts least recently used first. A raster answered from it is the same `Arc`, so the
  device's address-keyed upload cache hits with no change to its key. Decode-ahead skips what the
  memo holds.
- **Found on the way.** `image::short_of_its_grid` inflated a `FlateDecode` image at every `Do` of
  every page to count its samples, so page 2 still read 9.7 ms. With the reports kept it reads 0.2.
- **After.** The row's turn is 1.66 to 1.84 ms and its seventh frame 1.12 to 1.24, in four pairs
  alternated with main. Step is unchanged at 10.4 to 11.3. Bands were taken for all three machine
  files, with the llvmpipe and OpenGL adapters measured too.
- **Left, in order.** H03's tint transform and `/TR` function memos, in-page first. H09's
  form-lexing share, measured before anything is built. Shadings across pages, which needs the mesh
  charge settled first. A1203's second half, idle interpretation of N+1, priced in ADR 3999.

Ledger: no row moves. §8.9.5, §14.11.5 and §7.3.8.2 stay `implemented`, and what they draw is
unchanged (`a_page_answered_from_the_memo_draws_what_it_draws_alone`).

**Gates.** Over `-p pdf-model -p pdf-colour -p render-raster -p viewer-core -p conformance`: fmt
0, clippy `-D warnings --all-targets` 0, `pdf-sandbox --bins` 0, nextest `--lib --bins --tests`
4819 of 4822, the 3 failures all this round's and fixed, then 905 of 905 on the re-run of `content_suite`, `turn_path` and `conformance`. rustdoc of
`pdf-model` and `render-raster` 0, fuzz `check --bins` 0, `cargo test -p conformance` 0.
`state.sh launch` 37 banded, 0 outside; `turn` 36 banded, 36 judged, 0 outside.
