# read-fonts: `endchar` inside a subroutine does not end the glyph

Status: **filed upstream** (2026-11-29, https://github.com/googlefonts/fontations/issues/2492 ). Drafted by round 2381 for `googlefonts/fontations` (A1264,
ADR 4027); review 2345 finding T04. Until a release carries the fix, `pdf-font` refuses a glyph whose
charstring reaches an `endchar` inside a call with bytes after the call, and draws `.notdef`
(`crates/pdf-font/src/upstream_defect.rs`).

## 1. read-fonts `ps::cs`: `callsubr`/`callgsubr` discards whether the subroutine ended the glyph

**Filed**: https://github.com/googlefonts/fontations/issues/2492
**Errata checked**: 2026-11-29 — none: `doc/errata/` holds ISO 32000 and ISO 19005 errata, and no
errata of Adobe Technical Note #5177 or the Type 1 Font Format are published or held.
**Profile / component**: `read-fonts` 0.44.0, `src/ps/cs.rs` (`CallSubr | CallGsubr` ignores the
result of `evaluate_impl`; `EndChar` returns `false`, which leaves only the innermost loop), through
`CffFontRef::draw` and `Type1Font::draw`.
**What the clause says**: Adobe Technical Note #5177 section 4.7: "A charstring subroutine must end
with either an endchar or a return operator. If the subroutine ends with an endchar operator, the
return is not necessary." Section 4.2: `endchar` "finishes a charstring outline definition". The
Type 1 Font Format's `endchar` likewise finishes the character. (As review 2345 transcribed them;
neither document is held here, finding T11.)
**What it does instead**: `evaluate_impl` returns `Ok(true)` when it saw `endchar`, but the call
site discards it, so the caller goes on running the bytes after its `callsubr`.

---

**Title**: `ps::cs`: `endchar` inside a subroutine does not end the glyph

**Version**: `read-fonts` 0.44.0 (`skrifa` 0.47.0).

**Reproducer, CFF**: a bare CFF whose Global Subr INDEX holds one subroutine, `endchar` (`0e`), and
whose glyph 2 is

```
-107 callgsubr  100 100 rmoveto  50 hlineto  endchar
bytes: 20 1d  ef ef 15  bd 06  0e
```

(`cff(&CALLED_THEN_DRAWN, &[vec![14]])` in `crates/pdf-font/src/upstream_defect/tests.rs`,
asserted by `upstream_t04_cff_endchar_in_a_subroutine_does_not_end_the_glyph`).

**Expected**: the glyph ends in global subroutine 0, so nothing is drawn.
**Actual**: a move to (100, 100), a line to (150, 100), and a close.

**Reproducer, Type 1**: `Subrs 0` is `closepath endchar`, and the glyph is
`0 600 hsbw 0 0 rmoveto 100 0 rlineto 0 callsubr 0 100 rlineto closepath endchar`
(`upstream_t04_type1_endchar_in_a_subroutine_does_not_end_the_glyph`).

**Expected**: one line, to (100, 0). **Actual**: two lines, to (100, 0) and to (100, 100).

**Suggested fix**: propagate the `endchar` through the call — when `evaluate_impl` of a subroutine
reports it, the caller stops as well.
