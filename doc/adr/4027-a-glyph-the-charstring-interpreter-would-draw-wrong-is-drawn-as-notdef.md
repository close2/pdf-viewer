# 4027 — A glyph the charstring interpreter would draw wrong is drawn as `.notdef`, and said

Session 2381. Status: **accepted**. Context: the owner's `doc/questions/A1264` (option 1, 2026-11-29);
review 2345 findings T01, T02, T04 and T08; ADR 0006 (Type 1 and CFF through `read-fonts`), ADR 2572
(the operation budget a walk spends), ADR 2586 (a refused glyph is named), ADR 2573 (the precedent
for an upstream report).

## Decision

Each of the four defects is drafted as an issue under `doc/upstream/` for the owner to file, and a
glyph whose charstring reaches one is refused before `read-fonts` runs and `.notdef` is drawn in its
place, named in the page's report with the defect and its draft. No fork is carried (A1264: "Do not
fork `read-fonts` and `skrifa` unless upstream stalls").

**Where the defects are found** (`crates/pdf-font/src/upstream_defect.rs`). None of the four is
visible in what the interpreter hands its sink, so each is found by a walk over the bytes first:

- a CFF glyph — a bare `/FontFile3` program or an OpenType program's `CFF ` table — by the
  subsetter's own Type 2 walk (`embed::reach`), which now reads the subroutine INDEX through a
  small trait so that the drawing path can hand it the dependency's own INDEX, and records T02's
  operators and T04's `endchar` with bytes after the call where it meets them;
- a Type 1 glyph by a walk of its own (`upstream_defect::type1`), because the subsetter has no
  Type 1 walk. `read-fonts` hands out the subroutines and a `seac`'s components but not a glyph's
  own charstring, so the `eexec` section is read again (`type1_glyphs_given::Stored`) and kept only
  where its `CharStrings` agree name for name with the dependency's, on the first glyph drawn.

**What each detector refuses**, exactly the construction its draft reproduces:

- T01: a `setcurrentpoint` in a `seac` accent whose placement (`adx − asb + sbx`, `ady`) is not
  zero, followed in that accent by a path operator;
- T02: any of Technical Note #5177's sections 4.4 to 4.6 operators but `div`;
- T04: an `endchar` inside a call whose caller has bytes after it other than a lone `return`;
- T08: `pop`s after an `OtherSubrs` call whose results the interpreter drops — except one `pop`
  of hint replacement's single argument on an otherwise empty stack followed by `callsubr`, which
  the interpreter reaches through a stale stack slot and which every hinted font uses.

A walk that cannot follow (a reserved operator, a computed subroutine number, a multiple master
blend, the budget) answers "no defect found", and the glyph is drawn as before.

**What is drawn**: `LoadedFont::outline` draws the program's own `.notdef` (a Type 1 program's named
glyph, a CFF or `sfnt` program's glyph 0), `OutlineRefused::drawn_as_notdef` marks the refusal, and
`LoadedFont::notdef_stand_in` lets `pdf-model` count it; an atomic flag keeps that question off the
lookup path until a font has refused one. The page says
`font /F: glyph N is refused: <defect> (<draft>); .notdef is drawn in its place; k of the code(s)
… draw .notdef in place of such a glyph`. The corpus walk counts it as this reader's.

**The writer**: `type1::as_cid_keyed_cff` writes each glyph as the interpreter draws it and proves it
through the same interpreter, so a glyph reaching a defect is refused by name there too.

## Cost

Principle 2: page one pays nothing where the walk can find nothing, and little where it can.

- **A face this program substituted is never walked.** The shipped faces (`data/standard-fonts/`'s
  Foxit CFF programs; the Liberation faces are `glyf` and never reach the interpreter) are ours,
  so `upstream_defect::tests::no_shipped_face_reaches_a_defect` walks every glyph of each once and
  proves each walk reaches the charstring's end with no defect. A machine or pack face reached by
  substitution is a stand-in the page already reports, and is not walked either.
- **Only a glyph drawn is walked**, when its outline is first built, and the answer is kept in the
  font's outline cache beside the outline; a bare CFF is walked inside its drawing, one opening of
  the program for both.
- **Most glyphs are answered from their bytes.** T04 needs a call — impossible in a program with
  no subroutine, and otherwise a byte 10 or 29 — and T02 the escape byte 12 followed by one of the
  operators it names; a CFF glyph holding neither is not walked, and a Type 1 glyph holding neither
  10 nor 12 likewise. The standard library's word-at-a-time byte search makes that answer cheap.
- **A subroutine proven clean is walked once per font**: one that calls nothing, declares no stem,
  holds no mask, no `endchar` and no such operator, and returns with the stack emptied by its own
  operator, is noted in the font's table (`embed::reach::CleanSubrs`), and a later call to it only
  empties the stack. Widening that to subroutines that call clean ones was measured and cost more
  than it saved, and was not kept.
- **The pdf-model tally is cold**: a show string asks the font one atomic question, and only a font
  that has drawn a stand-in has its codes counted (`Interpreter::count_stand_ins`).
- No walk can stop early for T02 or T04: any later byte may be such an operator or the tail after
  an `endchar`, so a glyph that is walked is read to its end.

The round's report gives the launch gate's counted figures against HEAD for each step.

## Retiring it

Each reproducing test in `crates/pdf-font/src/upstream_defect/tests.rs` asserts today's wrong
outline and fails the day a `read-fonts` release fixes the defect; that failure retires the
detector and its `Defect` variant.
