# 2716 — Table 15's `/Size` obeyed, and the page tree counted one way

2026-12-10, `pdf-viewer-lane7` on branch `round-2716` (`5b9906cde`, `main`). ADRs 5933, 5934.

- **A2196 (ADR 5933).** Round 2695's `size-rule.patch` applied: `Section::ignoring_past_size`
  takes out each in-use entry past its section's `/Size`; `highest_stated_number` still counts it
  and `XrefTable::ignored_past_size` (new) names it, across a rebuild. The audit test is now
  `an_explicit_current_entry_past_size_is_missing` (its shard keeps the old name: a record).
  `update_numbering.rs` states `/Size 8`, not 7, so W01 still bites. §7.5.5 `implemented`.
- **The corpus, by command** (`size_census` built on main and on this change, over
  `doc/pdf.js/test/pdfs`): main lists 66 documents stating an entry past their `/Size`; this change
  lists 67, 65 drawn by §C.4's rebuild, `issue15716.pdf` with no page one (page object 10 under
  `/Size 8`), and `prefilled_f1040.pdf`, whose last `/XRefStm` states `/Size 1` over its own entry
  (only that entry goes, nothing references it). `display_list_digest` and `raster_digest`, both
  trees: only `issue15716.pdf` differs. The oracle filtered to the 67, both trees: only its page 1
  moves, CONTRADICTED → no render (agrees 51 and 51); `PAGELESS`, the oracle's lists and
  `raster_golden.tsv` moved with it.
- **`raster_golden` moves seven pages that are main's** (`PDFBOX-3148-2-fuzzed`, `bug1743245`,
  `checkbox-bad-appearance`, `checkbox_no_appearance`, `issue15557`, `issue7446`,
  `poppler-395-0-fuzzed`): none in the census set, A/B digests identical; left for the merge.
- **`leaves_under` (ADR 5934)** reads a node as `count_leaves` does, restated (the reader's walk
  logs repairs). Failed first: 100 levels 0 → 1; a kid naming its parent 247 515 → 2; a direct kid 1 → 3.
- **§8.7.4.4 on, the eighteen rows** (two read-only helpers, every false claim re-read here).
  Corrected: §8.7.4.5.7 (ADR 1217, not 0919, places the derivation), §9.7.4.2 (the routes not
  counted; the `substituted_character` test named), §11.7.2 (the 17-sample gap figures are
  ADR 1253's table's, not 5.99/14.52), §9.9 (five CJK glyphs, not six), §9.8.1 (`/FontFamily` is
  also read by `xfa::form_fonts`), §11.4.7 (ADR 1207 supersedes 1069). The rest read true (a
  helper's §9.6.5.4 finding was wrong).

**Gates.** `final.sh` over `pdf-syntax`, `pdf-model`, `pdf-transform` (stamps equal): fmt 0, clippy 0,
Windows lint 0, bins 0, nextest 0 (5600/5600; audit difference 0 against 0), doc 0, fuzz 0; walks
101 (corpus passes; golden only main's 7); conf 100 (a repair marker, this paragraph): fixed,
then fmt and conformance re-run on the final source.

**Ledger**: §7.5.5 `departed` → `implemented`; §7.7.3.2, §8.7.4.5.7, §9.7.4.2, §9.8.1, §9.9,
§11.4.7, §11.7.2 notes (tests where named), status unchanged. **Left, in order.** (1) The seven
`raster_golden` moves on main, read and regenerated. (2) `pdf-font`'s `program.rs` says "six CJK
glyphs" of `issue13316_reduced.pdf`. (3) The census figures and history sentences the helpers
found in §8.9.7, §9.4.2, §9.6.2.1, §9.7.4.2, §9.7.5.2, §9.9, §11.4.7, §11.6.5.2. (4) §7.9.4's
`code` list, after 2712. (5) Q2215.
