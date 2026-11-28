# 2333 — Colour and transparency audited against clauses 8.6 and 11

A read-only round on main at `780363e65` that built nothing; worked in the worktree
`pdf-viewer-audit5`. It audited the colour spaces, the shadings, the blend modes, the transparency
groups, the soft masks and overprinting against ISO 32000-2 §8.6, §8.7, §10.4, §10.5 and clause 11.
The audit covered both the CPU oracle and the GPU raster path. The review is
`doc/reviews/2333-colour-and-transparency-audit.md`, and its findings are in
`doc/reviews/2333-colour-and-transparency-audit/findings.json`: 5 findings, none high, 2 medium and
3 low.

- **The most serious is K01.** When a radial shading's two circles are identical, the CPU oracle
  draws tiny-skia's degenerate convention: a disc in the first colour and the outside in the last.
  The GPU paints nothing, and so does the clause, because every blend circle is the same circle.
- **K02.** A malformed mesh stream ends the mesh silently, although §8.7.4.5.5 says "an error
  occurs".
- **K03 to K05.** Short and nested Indexed tables, tint transforms of the wrong arity, absent CIE
  white points and ICC `/N` mismatches are all read without a report.
- **What holds.** Every blend formula holds in both backends. So do the group compositing
  algebra, §11.5.3's luminosity and the outside-the-box rule, and Table 146. The shading
  edge-flag tables, type 7's point order and type 6's interior points hold, and so does the
  parametric-mesh order.

Reviews 2171, 2184, 2038, 2194 and 2248, and reviews 2307 to 2327, were checked for overlap. None of
their findings is filed again. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
