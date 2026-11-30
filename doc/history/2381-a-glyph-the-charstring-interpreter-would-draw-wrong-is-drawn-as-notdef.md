# 2381 — A glyph the charstring interpreter would draw wrong is drawn as `.notdef`, and said

Session 2381, 2026-11-29, lane 3. ADR 4027 argues it; the owner's A1264 asked for it; review 2345's
T01, T02, T04 and T08 are its subject.

- **Four drafts for upstream**, in `doc/upstream/` in the README's template and an issue's shape:
  `read-fonts-seac-accent-setcurrentpoint.md` (T01), `read-fonts-type2-arithmetic-operators.md`
  (T02), `read-fonts-endchar-in-subroutine.md` (T04, CFF and Type 1), `read-fonts-othersubrs-pop.md`
  (T08). Not filed; the owner files them.
- **Each reproducer runs against the locked `read-fonts`**: `crates/pdf-font/src/upstream_defect/
  tests.rs`'s five `upstream_t0*` tests assert today's wrong outline and fail when a release fixes
  it, which is the signal to retire the refusal.
- **The refusal** (`crates/pdf-font/src/upstream_defect.rs`): a CFF glyph (bare, or an OpenType
  `CFF ` table) is walked by the subsetter's `embed::reach`, now reading its INDEXes through a
  trait and recording T02 and T04; a Type 1 glyph by a new walk, whose charstrings come from the
  `eexec` section read again (`type1_glyphs_given::Stored`) and checked name for name against
  `read-fonts`. A refused glyph draws the program's `.notdef`; `OutlineRefused::drawn_as_notdef`
  and `LoadedFont::notdef_stand_in` carry it to `pdf-model`, whose page report names the glyph, the
  defect and its draft. The Type 1 to CFF writer refuses such a glyph by name too.
- Hint replacement on an empty stack, which reaches the right subroutine through the T08 defect, is
  drawn and tested as drawn.
- Ledger: 9.9.1 implemented -> implemented, its note, code and tests extended.
- Left: a Type 2 `seac` form's components are not walked; a PFB or `eexec` section read otherwise
  than `read-fonts` reads it is drawn unwalked; T09 and T10 (G3) and T03, T05 to T07, T11 untouched.
- **Launch.** The counted A/B against HEAD first put four first-frame figures outside their bands.
  Shipped faces proved free by a test and never walked, one CFF opening per glyph, a byte
  pre-check that answers most glyphs unwalked, clean subroutines walked once per font and a cold
  pdf-model tally brought all six inside (PDF20_AN001-BPC 10 882.9 against HEAD's 10 802.9).

**Gates.** fmt 0; clippy `-D warnings --all-targets` (pdf-font, pdf-model, conformance) 0;
`pdf-sandbox --bins` 0; nextest of the three crates, `cargo test -p conformance`, rustdoc and the
fuzz check as the report gives; launch counted half 0, every figure inside its band.
