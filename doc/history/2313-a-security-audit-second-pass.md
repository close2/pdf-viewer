# 2313 — A security audit, second pass

A read-only round on main at `89f3cf96b`, built nothing. It audited the five routes review 2307
left unread: the C ABI's `unsafe`, the device backends' refusal of a worker's list, the filters'
internals, Boa's limits in the script worker, and the DER/CMS parsers beyond their fuzz targets.
The review is `doc/reviews/2313-security-audit-2.md`, and its findings are in
`doc/reviews/2313-security-audit-2/findings.json`: 13 findings, none high, 3 medium and 10 low.

- **The most serious** are S01, S02 and S03. In S01, an image or mesh texture wider or taller than
  the device's limit reaches `create_texture` with no typed refusal; a window records the
  validation error, and a headless device meets wgpu's panicking default handler. In S02, the
  JPEG first-scan walk allocates 24 bytes per stuffed `FF 00` before the pixel bound. In S03,
  revocation material is neither deduplicated nor charged to a per-document budget.
- **Decoders** (S06–S08): the banded JPEG decoders trust a second header walk, `cut` decodes past
  its data, and JPX prices channels rather than components.
- **Signatures** (S04, S05, S09): an XML signature's references are uncounted, verifications are
  unbounded across calls, and high tag numbers misframe.
- **C ABI** (S10–S12): interior NUL reaches C, six slices span the caller's claimed capacity and
  three `with_capacity(count)` can abort, and two consuming calls leak on an early refusal.
- **Script** (S13): one array reader lacks the `u16::MAX` cap the others carry.
- **What holds**: every LZW, Flate, ASCII85, ASCIIHex, RunLength, predictor and CCITT loop; the
  JBIG2 glue; the DER reader; Boa's limits as ADRs 1590 and 1602 draw them; the device's frame and
  resource budgets; the C ABI's null checks. The brief's `unsafe` counts for the backends and the
  signature crates were their `forbid` lines.

Five censuses went to Sonnet subagents, one per route; each flag that became a finding was
re-read here. Three were not taken: the in-process decoder's abandoned threads, a panic across
`extern "C"` under panic=abort, and handle tagging. No owner question was needed.

**Gates.** No gate ran (0 of 0). The brief made this round read-only, with no `cargo` command of
any kind, because disk is the machine's limit and the lane has no build directory. The round
changed documentation only.
