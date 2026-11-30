# read-fonts: Type 2's arithmetic, storage and conditional operators are not implemented

Status: **fixed on upstream `main` (not filed)** — verified 2026-11-29 on `googlefonts/fontations` `main` (`read-fonts/src/ps/charstring.rs:1558-1581` implements all TN #5177 §§4.4–4.6 operators except `random`, which is intentionally omitted for determinism); resolves on the next `read-fonts` release past `0.44.0`. Drafted by round 2381 (A1264,
ADR 4027); review 2345 finding T02. Until a release carries the operators, `pdf-font` refuses a
glyph whose charstring reaches one and draws `.notdef` (`crates/pdf-font/src/upstream_defect.rs`).

## 1. read-fonts `ps::cs`: Technical Note #5177 sections 4.4 to 4.6 clear the stack

**Filed**: not filed — already fixed on `googlefonts/fontations` `main` (`read-fonts/src/ps/charstring.rs:1558-1581`, all except `random` which is omitted for determinism)
**Errata checked**: 2026-11-29 — none: `doc/errata/` holds ISO 32000 and ISO 19005 errata, and no
errata of Adobe Technical Note #5177 are published or held.
**Profile / component**: `read-fonts` 0.44.0, `src/ps/cs.rs` (`Operator::from_two_byte_opcode`, and
`evaluate_impl`'s unknown-operator arm, which calls `reset_stack`), through `CffFontRef::draw`.
**What the clause says**: Adobe Technical Note #5177 (The Type 2 Charstring Format), section 4.4
defines `abs`, `add`, `sub`, `div`, `neg`, `random`, `mul`, `sqrt`, `drop`, `exch`, `index`, `roll`
and `dup`, section 4.5 `put` and `get` over a transient array, and section 4.6 `and`, `or`, `not`,
`eq` and `ifelse` — for example "num1 num2 add (12 10) sum", which leaves the sum on the argument
stack (as review 2345 transcribed it; the note is not held here, finding T11). A charstring of a
font with `CharstringType 2` may use any of them.
**What it does instead**: only `div` (12 12) is decoded. Every other operator above is unknown to
`from_two_byte_opcode`, so `evaluate_impl` clears the stack and goes on, and the next path operator
reads no operands or stale ones. Nothing reports it.

---

**Title**: `ps::cs`: Type 2 arithmetic, storage and conditional operators (TN 5177 §§4.4–4.6) are
not implemented

**Version**: `read-fonts` 0.44.0 (`skrifa` 0.47.0), `CffFontRef::draw`, unscaled.

**Reproducer**: a bare CFF (name-keyed, predefined `ISOAdobe` charset, no Private DICT subroutines)
whose glyph 2 is the charstring

```
0 0 rmoveto  10 20 add  0 rlineto  endchar
bytes: 8b 8b 15  95 9f 0c 0a  8b 05  0e
```

The fixture is `cff(&ADDED, &[])` in `crates/pdf-font/src/upstream_defect/tests.rs`, and
`upstream_t02_type2_add_is_not_implemented` asserts today's result.

**Expected**: `add` leaves 30, so `30 0 rlineto` draws a move to (0, 0) and a line to (30, 0).

**Actual**: nothing is drawn: the stack is cleared at `add`, and `rlineto` finds one operand.

**Suggested fix**: implement sections 4.4 to 4.6, with the transient array of section 4.5 sized as
the note's Appendix B gives it (32 elements) and `random` as the note defines it.
