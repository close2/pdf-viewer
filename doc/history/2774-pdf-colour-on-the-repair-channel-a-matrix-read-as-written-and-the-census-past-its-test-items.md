# 2774 — `pdf-colour` on the repair channel, a matrix read as written, and the census past its test items

2026-12-11, `pdf-viewer-lane6`, branch `round-2774` (db2ea91ee). The audit lane: Q023's 2315-E02, E03,
E01 and E05, each re-verified open on this base first (`CRATES` three crates; `matrix_of`'s
`filter_map`; `code_lines` breaking at a `#[cfg(test)]`; `if let Ok(Some(..))` at `redaction.rs:351`).

- **E02** (ADR 6397): `pdf_colour::repair` declares `colour/` classes on ADR 3477's channel; a reader
  records where it repairs, a parser of a caller's entry returns a typed refusal. `DECLARERS`,
  `CRATES`, `CENSUSED` and the archive's `MAPPING` take the crate; its 293 sites in 27 files, unread,
  enter `HELD` (ADR 3574's ratchet), which a test keeps to the files that entered unread.
- **E03** (ADR 6398): `matrix_of` returns `Result<Transform, MatrixNotSixNumbers>`. Failing first: a
  type 1 shading's `[2 0 0 /X 2 0 0]` drew at scale 2, and a tiling pattern's logged nothing. Now the
  identity, `colour/shading-matrix-malformed` at the shading's object and
  `model/pattern-matrix-malformed` at the content, said in the page's report; `COVERAGE` names it.
- **E01** (ADR 6399): `code_lines` blanks each top-level `#[cfg(test)]` item to its end and reads on.
  The premise was short: a `#[cfg(test)]` helper cut the read too (`cff.rs` from 395, `variable_text.rs`
  from 1452), so 133 sites appeared, not 18. `metrics.rs`'s 18 (a Sonnet draft, each checked here) and
  `shown.rs`'s one read: eleven markers, four naming `font/cid-widths-malformed`, four repairs held;
  `cff.rs`'s 81 and `variable_text.rs`'s 33 held. Plants: after a module, a declaration, a helper.
- **E05** (ADR 6400): an `Err` from `Datasets::bound` refuses the splice and the resource goes whole,
  naming the kept field. Failing first: `G` bound by `$record.F[*]` beside a redacted `F` was spliced.
  The check's shared and unshared cases are tested for the first time.
- Teaching: five stamped stages re-read whole (the page walk's Stage 3; the glyph walk's whole walk
  and Stages 2, 4, 5), nothing false — the change there is a helper and comments — and stamped.

No owner audit file edited. No ledger row moved (§8.7.2, §8.7.3.1, §8.7.4.1, §8.7.4.5.2 stay
`implemented`).

**Gates.** `final.sh` (`-p pdf-colour -p pdf-model -p pdf-font -p pdf-archive -p pdf-archive-convert`,
fuzz, and the gates-profile `corpus`, `raster_golden`, `drawn_while_read`), its fifth run on the final
source: every stage 0; nextest 5941 passed, failed 0 and expected 0. Earlier runs: clippy and the
Windows lint 101 (`many_single_char_names` in `matrix_of`; `too_many_lines` in `a_font_refusal`); E05's
first form refused a kept subform (`one_datasets_packet_is_spliced`), now passed over as `bound` says;
`corpus` and `raster_golden` 101 on main's own state — round 2770's `ProgramNotDecoded` wording had no
`whose_defect` row and moved one report hash (`PDFBOX-3148-2-fuzzed.pdf`, pixels held, 973 others
held), both answered here; two timing tests failed once at load 35 to 85 and passed alone.

**Left, in order.** (1) `metrics.rs`'s four repairs given classes (`/Flags`, the em-box extent, `/DW2`).
(2) `HELD`'s files: `pdf-colour`'s (`function.rs` 100, `icc.rs` 61 first), `cff.rs`, `variable_text.rs`.
(3) Q023's E08 to E11. (4) Q022's 2313-S01 once `raster-gpu` is free.
