# 2307 — A security audit of the untrusted-input boundaries

A read-only round on main at `71bc0ea6d`, built nothing. It audited principle 3 route by route:
every decoder of bytes that cross a process boundary, every budget, `unsafe` and `forbid`, the
network and the broker's ports, and the fuzz coverage. The review is
`doc/reviews/2307-security-audit.md`, and its findings are in
`doc/reviews/2307-security-audit/findings.json`: 17 findings, 2 high, 6 medium and 9 low.

- **The most serious** are S04 and S01. In S04, a fan-out of Form XObjects that mark nothing is
  bounded only by depth 64, so a few kilobytes can run 2^64 interpretations. In S01, the default
  windows parse the document in the unconfined process, and ADR 0597's reason for leaving it there
  has since been answered by ADRs 0607, 0725 and 1944.
- **Transport** (S02, S03). The host zero-fills a worker's claimed length of up to 2 GiB before
  any byte arrives. Within one exchange it answers resource requests without a count.
- **Budgets** (S05, S06, S15, S16, S17). The filter chain is charged per stage. A failed object
  stream is decoded again on every lookup. Variable text decodes under `Limits::default()`. The
  video deadline is set by the file. The image bound counts pixels rather than bytes.
- **Network** (S07, S08, S09, S14). The IPP client follows redirects, and on an https hop ureq
  panics for want of a provider. Its reply is unbounded, and its lengths are cut with `as u16`.
  The transform broker's beside-the-document read follows symbolic links. No IPP call is wired
  yet.
- **`unsafe` and fuzzing** (S10–S13). zlib-rs and zune-jpeg decode document bytes with no
  principle-3 accounting in `doc/stack.md`. Three binary roots forbid nothing. Six groups of
  cross-process decoders have no fuzz target.
- **What holds**: the ring, the stream budget, the confined viewer's codec, the media and script
  wires, the sandbox's parent-side parse, the transform broker's fences, `submit`'s URL check
  before TLS, and the five lifting crates against A979. The three new `ipp` packages are as
  `doc/stack.md` describes them.

S01 and S10 are put to the owner as `doc/questions/Q1128` and `Q1129`, each with its options, the
measurement each option needs, and a recommendation.

Three censuses (fuzz targets, dependency `unsafe`, budgets) went to Sonnet subagents. Every flag
they raised was re-read before it became a finding, and two were not taken (ADR 0793's cycle
report, and Type 3 re-entry).

**Gates.** None ran. The brief made this round read-only, with no `cargo` command of any kind,
because disk is the machine's limit and the lane has no build directory. The round changed
documentation only. Before merging, `cargo test -p conformance --no-fail-fast` ran on this
record: exit 0.
