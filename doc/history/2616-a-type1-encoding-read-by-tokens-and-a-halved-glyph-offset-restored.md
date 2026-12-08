# 2616 — A Type 1 encoding read by tokens, and a halved glyph offset restored

2026-12-08, worktree `pdf-viewer-lane3` on `main` at `faad7558a`. The batch's robustness round
(`CLAUDE.md`'s second denominator); ADRs 5133 and 5134.

- **The surveys, before** (`safedocs survey`, the commands of round 2613): `batch4`'s `LIBRE_OFFICE`
  and `OOO`, 7131 documents, 159 incomplete — 2613's count; `batch4/pdf.js`, never walked, 2368
  documents, 116 incomplete; `batch5`'s fourteen trackers, 18 on `main`.
- **Cause 1, ours (ADR 5133)**: the 16 `no character code maps to a glyph` documents, and the 2 in
  `pdf.js`, all embed whole Type 1 programs whose built-in `/Encoding` is written `dup 32/space put`.
  `type1::assigned_codes` split on white space, so no code was assigned and the font was refused.
  `/` is a delimiter in the cleartext's PostScript syntax (§9.9.1 NOTE 2; §7.2.3 states the rule);
  the scan now reads tokens. Not a repair: the program conforms.
- **Cause 2, ours (ADR 5134)**: `pdfkit-814-0` and `prawn-972-1/2/3` pack glyphs at odd offsets
  under a short `loca` that halved them, rounding down. Each glyph begins where the previous one
  ends by its own bytes; `sfnt::repaired_loca_floor` accepts that walk only where every start is the
  stated one or one past it, and writes a long `loca`. Class `font/sfnt-loca-floor`, mapped in
  `pdf-archive`. `pdftoppm` (FreeType) draws `C k l w Nu` where the file says `Chicken Pesto Pasta
  Salad with Toasted Pine Nuts`; ours now draws the sentence.
- **The file's, read and left, each with its clause**: 15 (now 16) fonts whose program has no outline
  for the codes shown — the glyphs are empty in the bytes, `pdftoppm` draws nothing either
  (`LIBRE_OFFICE-104541-1`, `-100825-0`, `OOO-115618-1`); 11 images 2 bytes a row short of
  §8.9.5.1's grid, drawn sheared as `pdftoppm` draws them; 10 Okular FreeText `/DA (/Invalid_font)`,
  which §12.7.4.3 requires `/DR` to define (no `/C` fill: Table 170, ADR 0238); 36 undefined
  `/Font` names (§7.8.3).
- **Ledger** §9.6.5.2, §9.9.1 `implemented` before and after. **Failed first**:
  `an_assignment_whose_name_follows_its_code_without_a_space_is_read` (old scan),
  `halved_odd_glyph_offsets_are_restored_where_each_glyph_ends` (repair off; control beside it).
- **Looked at** beside `pdftoppm`: `LIBRE_OFFICE-50642-2`, `-94986-0`, `-100072-2`, `OOO-115618-1`.
- **After**: `LIBRE_OFFICE`+`OOO` 144 incomplete, `pdf.js` 114, `batch5` 14. **Golden pages to
  move**: none — of the tracked corpus the tight form's census finds `issue845r.pdf` alone, whose
  `/WinAnsiEncoding` leaves the built-in array unread, and the `loca` census finds no program.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-font, pdf-archive 0; `pdf-sandbox
--bins` 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` of pdf-font, pdf-archive,
pdf-sandbox, pdf-model, pdf-transform: 6102 of 6102, audit difference 0 against 0; rustdoc 0;
`platform-check --lint` 0; conformance 0 at the second run (a default's note, this paragraph).

**Left**: `pdf.js`'s 17 images over the 2^28-sample budget, 13 `Identity-H` fonts with no program
(ADR 0433, the file's), the 8 annotations with no `/Subtype`, the 7 `/Im` names that are not streams.
