# 2490 — The syntax layer audited for what a hostile file can make it do

2026-12-03, worked in the worktree `pdf-viewer-audit`, on main at `8492b4860`. A read-only audit of
`crates/pdf-syntax` against CLAUDE.md principles 3 and 2. It covers lengths and counts, recursion
depth, cycles, decode budgets, the rebuild scan, encryption, laziness and immutability.

Review: `doc/reviews/2490-syntax-layer-hostile-file-audit.md`. Its findings are in
`doc/reviews/2490-syntax-layer-hostile-file-audit/findings.json` (`2490-N01` to `N14`: 5 high,
8 medium, 1 low). The high ones:

- a chain of streams whose indirect `/Length` names the next overflows the stack through
  `Document::get`;
- the rebuild scan is quadratic on a file of unterminated streams or strings;
- an object stream's pairs are matched in quadratic time, and are parsed once per duplicate offset;
- the embedded-file scan parses every entry with no dedupe by offset;
- the recovery's 64 MiB budget does not charge failed decodes.

The parser's depth, the `/Prev` walk, nested object streams, reference chains, the repair log, the
decoders' bounds and the /R 6 hash were checked and hold.

Three Sonnet censuses went over every file of the crate: allocations, recursion, and
file-controlled loops. Findings resting on a census line and not re-read say so. 2471-M01 and
2307-S05 were not re-filed. S05's unbuilt half, a chain-length cap, is N07.

One question was filed: Q1711, on the shape of a per-document decode budget. No ledger row moved.

**Gates.** None ran. The brief makes this round read-only with no `cargo` command of any kind, and
it changed no code. No gate ran (0 of 0).
