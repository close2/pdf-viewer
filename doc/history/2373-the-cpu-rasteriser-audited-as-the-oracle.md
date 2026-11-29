# 2373 — The CPU rasteriser audited against clause 8 as the oracle

A read-only round on main at `82fb721b5`, worked in the worktree `pdf-viewer-audit4`. It built
nothing and fixed nothing. It read `render-cpu`'s stroke, fill, image and coverage code, and the
`pdf-render` and `pdf-model` rules it consumes, against ISO 32000-2 §8.4.3, §8.5, §9.3.6 and §10.7.
Where the oracle hands `tiny-skia` a decision, it read `tiny-skia` 0.12.0's own source. The review
is `doc/reviews/2373-cpu-rasteriser-audit.md`. Its findings are in
`doc/reviews/2373-cpu-rasteriser-audit/findings.json`: 5 findings, none high, 2 medium and 3 low.

- **P01.** A dash pattern with a zero-length dash is dispensed at a resolution scale of 1 in the
  path's own space, so dots drift along every magnified curve, about 16 px on a 100 px circle.
  Both device backends measure with `kurbo`.
- **P02.** Portions of one fill wound against each other cancel in `area`'s winding integral
  wherever no sign of it shows in their row. The mark can disappear, against §10.7.4.
- **P03.** `tiny-skia`'s dasher accumulates in `f32`. `[0.1 0.1]` over 1000 units ends about 0.096
  units early (simulated).
- **P04.** A smoothed image past 65 535 samples on one side is divided by 65 535.
- **P05.** The stated residue of ADRs 1341/1347 is twice too small under the even-odd rule.

The other items on the brief's list held, or are stated choices with an ADR: the fill rules on
degenerate paths, `m`/`h`, caps and dots, the miter limit at equality, dash validation and phase,
the thinnest line, §10.7.5, nested clips, text modes 4–7, coverage, and large coordinates. The
brief's "8.4.3.6 flatness" is §10.7.2; §8.4.3.6 is the dash pattern. Reviews 2338 and 2155 were
checked for overlap. No subagent was used, and no owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
