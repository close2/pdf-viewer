# 2557 — The PDF/UA check reads what the page shows

2026-12-06, worktree `pdf-viewer-lane4` on main at `b6329b66d`. `doc/todo/81` step 3; record 2552's
left items (the font rules a content walk decides) and the 95 inputs veraPDF fails and we passed.

- **The survey (ADR 4685)** is a part of the interpreter's `Ledger`, not a second walk:
  `content::survey` interprets a page with a surveying ledger, filled where the interpreter has the
  fact — each painting operator, show, `sh`, inline image and image `Do` with the sections open around
  it (and around each `Do` that entered its stream), and each shown string under the font dictionary a
  `Tf` or `/Font` named. Only page content and its forms are judged for standing. A sequence is tagged
  where the stream's parent tree claims its `/MCID`. Nothing on the open path asks for one.
- **The program readings move to `pdf_font::shown` (ADR 4686)**: embedding, own program, glyph count,
  `.notdef`, defined glyphs, width agreement, `CharSet`, `CIDSet`; `pdf-archive`'s rules call them.
- **The rules (ADR 4687, 4688)**: a mark tagged or an artifact and never both (part 1 7.1 with ISO
  32000-1 14.8.2.2.2, part 2 8.2.2 and 8.3.1); 7.21.4.1/8.4.5.5.1 embedding and defined glyphs,
  7.21.4.2 `CharSet`/`CIDSet` (part 1 only), 7.21.5/8.4.5.6 widths, 7.21.8/8.4.5.9 `.notdef`; a
  `Figure` states `/Alt` or `/ActualText`, a part 1 `Formula` `/Alt`. Nine fixture tests and three
  survey tests; `pdf_ua_claim`'s fixtures show their unembedded Helvetica in mode 3.
- **A writer named (ADR 4689)**: the viewer's save kept the claim over a free-text note set in an
  unembedded Helvetica; it now names `AppearanceFontNotEmbedded`.
- **The 95**: 17 leave (7.1 ×4, 8.2.2 ×2, the font rules ×8, `Figure` ×2, `Formula` ×1), 78 stay, none
  new. Stay: rules not built (7.18.x ×14, 8.2.4 ×9, 7.2 ×7, 7.10/8.7 ×4, 5-x ×6, 7.4.4 ×4, 7.5 ×4,
  7.9 ×3 and others) and four the readings leave (one each of 7.3-1, 7.7-1, 7.21.4.2-1, 7.21.3.1-1).
  Newly refused while veraPDF passes: `7.7-t01-pass-b`/`-c`, a `Formula` with `/ActualText` and no
  `/Alt` — section 7.7 names `Alt` alone and no held erratum corrects it, so the clause stands (ADR
  4688). No reference-suite or techniques input is newly refused.
- **The walk**: inputs 526, met by both 235; (c) is 0 for every operation.
- Left, in order: the 78's rules (7.18.x, 8.2.4, 7.2); part 2's vertical metrics (8.4.5.6); the
  `ToUnicode` exemption by referenced glyph names; part 1 7.3's "graphics tagged Figure"; dates
  `+0100`; the `Supplement` (A2010).

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-font, pdf-archive, pdf-model and
pdf-transform 0; `tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0; the four worker bins 0;
nextest `--lib --bins --tests -j 8` under `xvfb-run -a` 0, 7341 passed, the manifest expecting none;
rustdoc 0; `fuzz` 0; the writer walk 0, veraPDF alone failing 78; `launch` 101 with 0 outside (the
script stage's load flake); `cargo test -p conformance` 0 after a ledger test name and seven
`not a repair` judgements.
