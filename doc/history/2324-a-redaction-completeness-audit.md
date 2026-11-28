# 2324 — A redaction completeness audit against A834

A read-only round on main at `69ae222f4`, built nothing; worked in the worktree
`pdf-viewer-audit2`. It looked for every place in a redacted output where what the region held can
survive, as the person who receives the file would look (§12.5.6.23, `doc/questions/A834`). The
review is `doc/reviews/2324-redaction-audit.md`, the findings
`doc/reviews/2324-redaction-audit/findings.json`: 17 findings, 3 high, 8 medium, 6 low.

- **The most serious**: D01, a tiling pattern's cell is never entered, so an image in it under the
  region is kept and hidden by the cut, the clip the clause forbids; D02, a redaction with a refused
  page still writes its output with that page's content intact (Q1188 asks the owner); D03, a choice
  field's `/I` with its `/Opt` restates the removed value.
- **Field values** (D03, D04, D10): `/I`, siblings' `/AS`, a kept widget's appearance, and scripts
  that restate a removed value.
- **The search for copies elsewhere** (D06–D08, D12, D16): streams read by an optional `/Type`, a
  silent pass when nothing reads back, XMP thumbnails, payloads and shared originals unnamed.
- **Verification** (D09): no production check of the written file; two tests hold a whole-file
  scan, and none of `tests/redact.rs`'s 144 runs it.
- **What holds**: text, images, masks, inline and codec images, paths, shadings, forms and soft-mask
  groups are removed; `/Alternates`, `/Thumb` and private data go; the output is a full rewrite with
  no history; ADR 3725's elsewhere list is carried and named as decided.

Four Sonnet subagents each answered a fixed list of carriers; each row that became a finding was
re-read at its lines here except where its `source` says otherwise.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk is
the machine's limit and the lane has no build directory; the round changed documentation only. No
gate ran (0 of 0).
