# 2384 — Content stream operators and the graphics state audited

A read-only round on main at `795f3ddc6`. I worked in the worktree `pdf-viewer-audit4`. It built
nothing and fixed nothing. It read `pdf-model`'s content interpreter: the operator table, the
run loop, the operator families, `q`/`Q`, `apply_ext_gstate`, and the starting state of forms and
patterns. It read them against ISO 32000-2 §7.8.2, §8.2, §8.4, §8.6.8, §8.7.3 and §9.4. The
review is `doc/reviews/2384-content-operators-audit.md`, and its findings are in
`doc/reviews/2384-content-operators-audit/findings.json`: 7 findings, none high, 3 medium and
4 low.

- **C01.** A `q` refused at `MAX_STATE_DEPTH` leaves its `Q` popping the enclosing state. The
  one corpus witness at the bound is mis-held for 81 levels.
- **C02.** A coloured tiling cell that paints a `d1` glyph runs under the glyph's colour
  restriction.
- **C03.** A tiling cell's matrix comes from the `scn`'s stream, and its starting state from the
  stream where it is painted.
- **C04.** A `q` left open at a stream's end is not reported.
- **C05.** Figure 9's object states go unread, except for text operators outside `BT`/`ET`.
- **C06.** A `Q` inside a text object restores `Tm`/`Tlm` saved outside it.
- **C07.** A comment says the rendering intent affects nothing.

Held: every Table 50 operator is dispatched or reported by name, `BX`/`EX`, the `/Contents`
array read as one stream, form inheritance, shading-pattern inheritance (§11.6.7), and every
Table 57/58 key applied or inapplicable under its clause. No subagent was used. No owner
question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
