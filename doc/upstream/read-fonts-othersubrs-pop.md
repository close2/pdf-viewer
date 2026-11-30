# read-fonts: the `OtherSubrs` `pop` protocol is not modelled

Status: **filed upstream** (2026-11-29, https://github.com/googlefonts/fontations/issues/2493 ). Drafted by round 2381 for `googlefonts/fontations` (A1264,
ADR 4027); review 2345 finding T08. Until a release carries the fix, `pdf-font` refuses a glyph whose
`pop`s would read a dropped `OtherSubrs` result, and draws `.notdef`
(`crates/pdf-font/src/upstream_defect.rs`). Hint replacement on an otherwise empty stack — every
hinted font's shape — reaches the right subroutine through the defect and is drawn.

## 1. read-fonts `ps::cs`: `pop` does nothing, and an `OtherSubrs` call's results are dropped

**Filed**: https://github.com/googlefonts/fontations/issues/2493
**Errata checked**: 2026-11-29 — none: `doc/errata/` holds ISO 32000 and ISO 19005 errata, and no
errata of the Adobe Type 1 Font Format are published or held.
**Profile / component**: `read-fonts` 0.44.0, `src/ps/cs.rs` (`CallOtherSubr`'s `_` arm calls
`self.stack.drop(num_args)`; `Pop` does nothing), and `src/ps/cff/stack.rs` (`pop` on an empty stack
answers index 0), through `Type1Font::draw`.
**What the clause says**: the Adobe Type 1 Font Format chapter 8: `arg1 arg2 … argn n othersubr#
callothersubr pop … pop`, where each `pop` moves one result from the PostScript interpreter's stack
to the BuildChar stack; hint replacement is `subr# 1 3 callothersubr pop callsubr`, entry 3 returning
`subr#`. (As review 2345 transcribed it; the document is not held here, finding T11.)
**What it does instead**: for entry 3 and every entry it does not model, the arguments are dropped
and `pop` returns nothing. The following `callsubr` finds `subr#` only because popping an empty
stack reads slot 0, which still holds it; with any operand below `subr#`, `callsubr` calls that
operand instead, and the operand itself is lost to the operator after it.

---

**Title**: `ps::cs`: `callothersubr` results are not returned by `pop` (Type 1 hint replacement with
operands below `subr#`)

**Version**: `read-fonts` 0.44.0 (`skrifa` 0.47.0), `Type1Font::draw`, `ppem = None`.

**Reproducer**: a PFA Type 1 font, `lenIV 4`, whose `Subrs` 0 to 6 are `return` and `Subrs 7` is
`0 10 hstem return`, and whose glyph is (plain)

```
0 600 hsbw  0 0 rmoveto
5 7 1 3 callothersubr pop callsubr
0 rlineto  0 100 rlineto  closepath endchar
```

(`type1_font(&hint_replaced(&[5], &[0]), &[], &hint_subrs())` in
`crates/pdf-font/src/upstream_defect/tests.rs`, asserted by
`upstream_t08_pop_does_not_return_an_othersubrs_result`.)

**Expected**: `pop` returns 7, `callsubr` calls subroutine 7, and `5 0 rlineto` draws a line from
(0, 0) to (5, 0), then a line to (5, 100).

**Actual**: a move to (0, 0), a line to (0, 100), and a close: `callsubr` popped 5 and called
subroutine 5, and the first `rlineto` found one operand.

**Suggested fix**: model the PostScript operand stack for `callothersubr`: push entry 3's argument
back for its `pop`, and an unknown entry's arguments for theirs (FreeType's `psaux` does the same).
