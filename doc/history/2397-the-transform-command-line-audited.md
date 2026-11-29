# 2397 — The transform command line, audited as a person scripting it would

A read-only round on main at `8f01d8ddd`. It built nothing, and worked in the worktree
`pdf-viewer-audit5`. It audited `quorra-transform`'s argument grammar, usage text, exit statuses,
stdout and stderr discipline, output naming and replacement, and its confined and `--in-process`
routes, by reading the binary, its three modules, the seam's exit and report types and RFC 0002
sections 4.1 to 4.5. The review is `doc/reviews/2397-transform-cli-audit.md`; its findings are in
`doc/reviews/2397-transform-cli-audit/findings.json`: 18 findings, 2 high, 6 medium and 10 low.

- **What holds**: the confined route is the default and `--in-process` is announced; a failed pass
  leaves the name as it was; stdout carries bytes or JSON only; passwords never come from argv;
  unknown flags and many inputs on a one-input verb are refused.
- **The high findings**:
  - C01: `attachments --save-all -o dir/` names files by the document's choice, skips the `%d`
    rule, and renames over whatever is there, the input included, at exit 0.
  - C02: no verb compares `-o` with an input, so `optimize in.pdf -o in.pdf` and a repeated
    `merge *.pdf -o all.pdf` replace an input without a word.
- **The medium findings**: a failing tool exits 1 with the usage (C03); non-UTF-8 argv panics
  (C04); another verb's flags are ignored at exit 0 (C05); `-o -` drops the archive conversion
  report (C06); `--report=json` is empty on the error path (C07); exit 4 does not say whether
  files were written (C08).
- **Not re-filed**: 2324-D02, 2387-Y17, 2378-A01/A03/A04/A08, 2385-W06, 2307-S11/S14, 2316-R12,
  2363-W05.
- **Owner questions**: Q1412 (statuses for a partial result and an internal failure), Q1413
  (whether `-o` may replace an existing file or an input).

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk is
the machine's limit and the lane has no build directory. The round changed documentation only: one
review, its findings, two questions and this record. No gate ran (0 of 0).
