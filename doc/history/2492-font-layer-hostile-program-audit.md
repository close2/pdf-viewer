# 2492 — The font layer audited for what a hostile font program can make it do

2026-12-03, worked in the worktree `pdf-viewer-audit`, on main at `2afeea1f9`. A read-only audit
of `crates/pdf-font`, of `pdf-model`'s font cache, and of `skrifa` and `read-fonts` where they parse
font bytes, against CLAUDE.md principle 3 and principle 2.

Review: `doc/reviews/2492-font-layer-hostile-program-audit.md`. Its findings are in
`doc/reviews/2492-font-layer-hostile-program-audit/findings.json` (`2492-U01` to `U16`: 6 high, 5
medium, 5 low). The high ones:

- the Type 1 defect walk follows `seac` with no depth check, so a glyph that accents itself
  overflows the stack on the page-one path;
- a /ToUnicode destination has no length bound and a sequence range copies it 256 times, though
  §9.10.3 says 512 bytes;
- a bare CFF's glyph names are copied per glyph whatever their length, at load;
- the writers' CFF reader multiplies FDArray entries by Subrs items;
- the outline cache is bounded in entries, not bytes;
- FontCache charges program bytes only, and a Type 3 font costs nothing.

The dependencies' bounds (stack 513, depth 10, 10^6 operations, composite depth 32, `maxp` sizes)
and their `unsafe` accounting were checked and hold. So do this crate's subroutine depth, CFF INDEX
offsets, CMap caps and their reports, and the /UseCMap depth.

Four Sonnet passes went over the crate: a census of prior findings, the charstring walks,
allocations with CMaps and caches, and the dependencies. Findings that rest on a census line and
were not re-read say so. 2317-C09, 2321-W39, 2331-N05, the 2345 series, 2307-S03, 2391-Y11,
2466-B01, 2194-T03/T04, 2315-E04, 2307-S15 and 2366-Z01 were not re-filed.

Two questions were filed: Q1719, on what FONT_BUDGET charges, and Q1720, on a destination past 512
bytes. No ledger row moved.

**Gates.** None ran. The brief makes this round read-only with no `cargo` command of any kind, and
it changed no code. No gate ran (0 of 0).
