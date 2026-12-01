# 2427 — An archived image keeps what was drawn, and a date reads its zone as the erratum says

Round 2427, in the worktree `pdf-viewer-lane4`, on main at `1ddf97f9d`. It fixed review 2390's Q04, Q05
and Q06, each still open at HEAD, and settled round 2407's withheld grey. ADRs 4143 to 4146.

- **Q04** (ADR 4143): `archive/shown_alternates.rs` asks §8.9.5.4 steps c) and d) of every image with no
  `/OC`, on screen and in print. Where one alternate is drawn in both, the base image's object is written
  as that alternate (its `/OC` removed) and the row is `Stated`; where screen and paper differ it is
  refused by name; elsewhere `Mechanical`. Tests: `shown_alternate.rs` (against HEAD's code, read and not run: `Mechanical`, and
  the archive drew the blue base where the source drew the red alternate).
- **Q05** (ADR 4144): `pdf_model::image::jpx_drawn_specification` is the ranking `jpx_colour_choice`
  draws with, and `jpeg2000::selected` keeps that box where no `/ColorSpace` is declared. The proof now
  compares the fields a kept box states, not its position. Two boxes marked best convert where this
  viewer draws one. Tests: `jpx_drawn_box.rs` (against HEAD's code, read and not run: the APPROX-1 or first box was kept).
- **Q06** (ADR 4145, superseding ADR 2748 section 2's rule; pointer line added): Issue #251 reads an
  absent dictionary zone as GMT; ISO 16684-1 leaves an absent packet zone unknown, so it names no
  instant. `D:20250102030405` beside `…T03:04:05Z` is kept (against HEAD's code, read and not run: refused); a restated zone-less
  date's output keeps on a second pass.
- **Item 4** (ADR 4146): the withheld `/DefaultGray` is now the loss `grey-as-the-press-black`,
  `as-if-printed` takes it, `state-every-loss` states it, the rest refuse; `GREY_AS_THE_PRESS_BLACK` is
  deleted. `drawn_through_the_intent.rs`'s grey-in-a-CMYK-mask test now authorises it.

Ledger: §7.4.9 `departed`, §7.9.4 and §8.9.5.4 `implemented`; no row moved.

Left: a loss naming the rendition lost where screen and paper draw different alternates; narrowing the
grey loss to greys outside a four-component group (the survey does not record a mask group's blending).

**Gates.** Over `-p pdf-model -p pdf-transform -p pdf-archive`: fmt 0; clippy `-D warnings
--all-targets` 0; `cargo build -p pdf-sandbox --bins` 0; nextest `--lib --bins --tests` under `xvfb-run
-a` 0 (5277 passed, 57 skipped), and of the reverse dependents `pdf-vfs`, `viewer-core`, `viewer-host`,
`viewer-ffi` 0 (1437 passed, 7 skipped); nothing against `expected-failures-current.json`; rustdoc
`-D warnings --document-private-items` of `pdf-model` and `pdf-transform` 0; `cd fuzz && cargo check
--bins` 0; `cargo test -p conformance` 0. Ignored corpus tests: `archive_corpus` and `pdf-archive`'s
`corpus` 0 (9 passed); `tools/state.sh launch` 0 (37 figures banded, 0 outside). veraPDF 1.30.3
`--flavour 4`: the alternate, JPX-precedence and three zone-less fixtures' outputs PASS.
