# 2312 — An architecture and teaching audit against principle 4

A read-only round on main at `89f3cf96b`, built nothing. It audited principle 4 and "On the tension
between 2 and 4": the crate graph from every manifest, each crate's stated responsibility against
its modules, sizes against `doc/todo/74`, optimisations against their numbers, comments against
ADR 1023, and three entry points as a student meets them. The review is
`doc/reviews/2312-architecture-audit.md`, and its findings are in
`doc/reviews/2312-architecture-audit/findings.json`: 14 findings, 6 medium and 8 low.

- **Layers hold**: 55 members, 236 internal edges, no cycle with or without dev edges, and PLAN.md
  §3's rasteriser rule holds for normal edges. One upward edge: `pdf-transform` depends on
  `viewer-core` for `Secret` (A01).
- **Responsibilities**: `pdf-transform` is 73% PDF/A converter (A02); `pdf-model`'s row names
  neither `xfa/` nor `media/` (A03); `pdf-render`'s row omits half its modules and the crate exports
  everything twice (A04); `pdf-syntax`'s crate comment omits its writers (A05); two crate-map
  dependency claims are false (A06).
- **Teaching**: the signature walk teaches a `/SigFlags` gate the code says it lacks, through a
  removed function the teaching gate cannot see (A07). The examples directories are instrument
  stores (A12), and fourteen crate-map rows exceed 2 000 characters (A13).
- **Size**: todo/74 §17 points at a built item; the census's six largest impl blocks and 94 long
  functions are unnamed (A08). Twenty structs are named `Walk`, and the census sums them (A09).
- **Comments**: no comment says *what*, but ~126 source lines narrate history ("used to", "an
  earlier version of this"), a class ADR 1023 named and no gate holds (A10). Eight session
  ordinals sit in manifests the ordinal gates do not read (A11).
- **Optimisations** carried their figure at every site read but two (A14); the regex census was
  mostly wrong when its flags were read.

Five censuses (dependencies, sizes, optimisations, public surface, teaching names) went to Sonnet
subagents, and each flag was re-read before it became a finding. No owner question was needed.

**Gates.** No gate ran (0 of 0). The brief made this round read-only, with no `cargo` command of
any kind, because disk is the machine's limit and the lane has no build directory. The round
changed documentation only; `tools/god-census.py` (Python) was run as an instrument, not a gate.
