# 2552 — The PDF/UA check reads fonts and table spans as the clauses ask

2026-12-05, worktree `pdf-viewer-lane4` on main at `2da78df4a`. `doc/todo/81` step 3; record 2551's
left items 1 to 3.

- **The font reading moves beneath both checks (ADR 4649).** `pdf_font::stated` holds what a font
  or `CMap` dictionary states, typed, for the rules ISO 19005 and ISO 14289 share: Table 116's
  predefined `CMaps`, the collections' `Registry` and `Ordering`, a Type 2 `CIDFont`'s
  `CIDToGIDMap`, an undefined `CMap`, `UseCMap`, the two write modes, a `TrueType` font's encoding
  and `Differences`, whether a dictionary owes a `ToUnicode`, and the values it may not map to.
  `pdf-archive`'s ten rules over them call it, their wording unchanged; each caller keeps its
  population, clauses and report. Ten unit tests of hand-built dictionaries.
- **The check reads them (ADR 4650)**, `pdfua::fonts`, over every font a resource dictionary
  beneath a page names: 7.21.3.1 to 7.21.3.3, 7.21.6, 7.21.7 and part 2's 8.4.5.3, 8.4.5.4, 8.4.5.7
  and 8.4.5.8, each part's exempt collections its own. The `Supplement` direction is left to
  `doc/questions/Q2010` (pdf-issues #77 corrected the same sentence for PDF/A only). Five tests.
- **Tables' grids (ADR 4651)**, `pdfua::tables`: cells that intersect and a row span past the last
  row are breaches in both parts (ISO 32000-1 Tables 337 and 349); part 2's 8.2.5.26 adds regular
  rows and cells that do not span row groups. veraPDF's 7.2-42/-43 read part 2's regularity into
  part 1, which prints no such sentence: not checked. Five tests.
- **The 137** (a probe of `pdfua::check` over the 483 samples against walk 2547's veraPDF
  verdicts): 42 leave — 36 of 47 font inputs, 7.2-t41 and five 8.2.5.26 — and 95 remain; no input
  veraPDF passes, and no reference-suite or techniques input, is newly refused. Font inputs left:
  embedding, `CharSet`/`CIDSet`, widths and `.notdef` (nine, a content walk's) and the supplement (two).
- **The walk**, inputs 526, part 1 345, part 2 137, met by both 241; veraPDF alone fails 95.
  (c) is 0 for every operation: archive 2a (a) 140 refused 101, 2b and 2u (a) 144 refused 97, 4
  (a) 51 (b) 144 refused 46; merge (a) 213 refused 28; split (a) 290 (b) 129; the rest keep or
  name. No writer keeps a claim the stricter check refuses, so none needed a fix.
- Left, in order: the font rules a content walk decides (a survey of shown glyphs `pdf-model` can
  read); 8.2.5.26's headers; dates written `+0100`; the `Supplement`, once the working group answers pdf-issues #77 (A2010).

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-font, pdf-archive and pdf-model 0
(the first run failed on unquoted verbatim quotations and one `to_owned`); `tools/platform-check.sh
--lint x86_64-pc-windows-gnu` 0; the four worker bins 0; nextest `--lib --bins --tests -j 8` of
pdf-font, pdf-model, pdf-transform, pdf-archive, viewer-core, pdf-vfs and viewer-host under
`xvfb-run -a` 0, 7311 passed, the manifest expecting none; rustdoc 0; `fuzz` 0. The walk 0
under `bounded.sh --lock --tree 12` (its first run, under `--long --tree 6`, met the second lane's
ceiling); `cargo test -p conformance --no-fail-fast` 0 after `git add -N`, its first run failing on
three unattributed quotations and two unmarked defaults.
