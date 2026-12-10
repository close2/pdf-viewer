# 2713 — Page one's count pays for two audit fixes, and a CFF's names are indexed

2026-12-10, `pdf-viewer-lane3`, `round-2713` on main `6b597bc4f`; record 2699's left; ADR 5909.

- **The four `frame_kinstructions` past their bands, found.** Counted outside the walk by the
  walk's own child at main's commits (one draw a step; the count is deterministic and read 3431.1
  against the walk's 3430.2 on HEAD), bisected from round 2670's base `8e683ef13`, where all four
  sat inside, and the profiles of neighbouring commits compared function by function. Two commits:
  `4520e8fa9` (ADR 5607, the list's bound asked inside a show) crossed `xfa_filled_imm1344e`
  (3184.1 → 3199.9) and `opt_demo` (2875.1 → 2888.0) over their edges, `show_text` +10.7 thousand;
  `020ac42ef` (ADR 5653, a CFF's names shared per identifier in a `BTreeMap`) moved
  `xfa_filled_imm1344e` 3199.9 → 3431.1, `bug1815476` 45575.7 → 46042.0, `PDF20_AN001-BPC`
  9841.5 → 9892.5 (`CodeToGlyph::read` 125.0 → 281.2 thousand on the first). The whole process
  executed fewer instructions after it; the banded object more.
- **Answered (ADR 5909).** The sharing's table is a vector indexed by the identifier, sized by the
  String INDEX, and ADR 5653's sharing is kept: `CodeToGlyph::read` 142.0, the four rows 3226.9,
  45634.1 (inside, unmoved), 9863.0, 2889.1. What is left above three bands is ADRs 5607's and
  5653's principle-3 bounds, so those three bands move by the file's rule around the new figures,
  written as moved for those ADRs: 3194 .. 3260, 9764 .. 9962, 2860 .. 2918.
- **`poppler-57-0`'s 4 pixels**: not reached; round 2699's probe binary has no source in the tree,
  and a whole-page draw is three minutes under this load. Left.
- **Trap**: a banded own-object count moves when work crosses from the C library into the program,
  and the whole-process total beside it can fall in the same commit: compare both before calling a
  change a regression or a saving.

**Gates.** One run of `final.sh` (stamps equal), `-p pdf-font`: fmt 0; clippy 0; Windows lint 0
(added: `pdf-font` is in its set); worker bins 0; nextest 534 of 534, audit difference 0 against 0;
rustdoc 0; `launch_path` walk 0 (added: the brief's), the six `frame_kinstructions` inside, 3226.914
on the xfa row; conformance exit 100: `repair_census` on the new `unwrap_or(0)` (marked) and
`records` on this paragraph, both fixed and rerun: conformance 0, fmt 0.

**Ledger**: no row touched; no owner audit file edited. **Left**: `poppler-57-0` (bisect against
the whole page, then the construction); the drift 2026-12-09 → `76805417e`, inside its bands.
