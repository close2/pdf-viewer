# read-fonts: a flex inside a `seac` accent ends without the accent's offset

Status: **filed upstream** (2026-11-29, https://github.com/googlefonts/fontations/issues/2491 ). Drafted by round 2381 for `googlefonts/fontations` (A1264,
ADR 4027); review 2345 finding T01. Until a release carries the fix, `pdf-font` refuses a glyph that
reaches this and draws `.notdef` (`crates/pdf-font/src/upstream_defect.rs`).

## 1. read-fonts `ps::cs`: `setcurrentpoint` in a `seac` accent drops the accent's placement

**Filed**: https://github.com/googlefonts/fontations/issues/2491
**Errata checked**: 2026-11-29 — none: `doc/errata/` holds ISO 32000 and ISO 19005 errata, and no
errata of the Adobe Type 1 Font Format are published or held.
**Profile / component**: `read-fonts` 0.44.0, `src/ps/cs.rs` (`SetCurrentPoint`, `handle_flex`,
`handle_seac`), through `ps::type1::Type1Font::draw`.
**What the clause says**: the Adobe Type 1 Font Format (version 1.1), `setcurrentpoint` (12 33):
it "sets the current point in the Type 1 font format BuildChar to (x, y) in absolute character
space coordinates without performing a charstring moveto command"; chapter 8's flex ends with
`OtherSubrs` entry 0 leaving the end point for `pop pop setcurrentpoint`. `seac` places the
accent's origin at `(adx, ady)` relative to the base's. So inside an accent the point is absolute in
the accent's own character space, and moves with the accent like every other point. (The sentences
are as review 2345 transcribed them; the document is not held in this repository, finding T11.)
**What it does instead**: `handle_seac` starts the accent at `x = adx + sbx − asb`, `y = ady`;
`handle_flex` pushes the end point the charstring stated, and `SetCurrentPoint` assigns it to
`self.x`/`self.y` outright. Every segment after the flex in that accent is drawn displaced by the
accent's placement.

---

**Title**: `ps::cs`: `setcurrentpoint` inside a Type 1 `seac` accent loses the accent's offset

**Version**: `read-fonts` 0.44.0 (`skrifa` 0.47.0), `Type1Font::draw` with `ppem = None`.

**Reproducer**: a PFA Type 1 font, `lenIV 4`, `FontMatrix [0.001 0 0 0.001 0 0]`, no `Subrs` needed,
with four charstrings (plain, before charstring encryption):

```
/n      0 500 hsbw  100 0 rlineto  0 100 rlineto  -100 0 rlineto  closepath endchar
/tilde  20 500 hsbw  0 100 rmoveto
        0 1 callothersubr
        10 0 rmoveto 0 2 callothersubr     10 10 rmoveto 0 2 callothersubr
        10 0 rmoveto 0 2 callothersubr     10 -10 rmoveto 0 2 callothersubr
        10 -10 rmoveto 0 2 callothersubr   10 0 rmoveto 0 2 callothersubr
        10 10 rmoveto 0 2 callothersubr
        50 90 100 3 0 callothersubr  pop pop setcurrentpoint
        0 50 rlineto  closepath endchar
/A      0 600 hsbw  20 200 0 110 196 seac
```

`110` is `n` and `196` is `tilde` in `StandardEncoding`. The fixture is built by
`crates/pdf-font/src/upstream_defect/tests.rs` (`t01_program(200)`), and
`upstream_t01_a_seac_accent_loses_its_offset_at_setcurrentpoint` asserts today's result.

**Expected**: `tilde` alone draws its points at (20, 100), (60, 100), (90, 100) and then (90, 150).
In `A` the accent's first point is (200, 100), moved by (180, 0) — so every later point is moved by
(180, 0) too, and the segment after the flex ends at (270, 150).

**Actual**: `A` draws (200, 100), (240, 100), (270, 100) and then **(90, 150)**: the `rlineto` after
`setcurrentpoint` starts from the accent's own coordinates.

**Suggested fix**: have `SetCurrentPoint` add the offset `handle_seac` applied to the component
(or push the flex end point in the offset frame in `handle_flex`).
