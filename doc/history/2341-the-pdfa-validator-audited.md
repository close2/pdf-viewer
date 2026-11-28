# 2341 — The PDF/A validator audited against ISO 19005-2 and ISO 19005-4

A read-only round on main at `c548d828a` that built nothing; worked in the worktree
`pdf-viewer-audit3`. It audited `pdf_archive`'s requirement table against clause 6 of both owned
parts, the PDF/A errata record, `coverage`, the veraPDF corpus gate and the converter's
identification writer. The review is `doc/reviews/2341-pdfa-validator-audit.md`, and its findings
are in `doc/reviews/2341-pdfa-validator-audit/findings.json`: 6 findings, 2 high, 1 medium and 3 low.

- **A01.** PDF/A-4 accepts any data after `%%EOF` when there are 64 bytes or more of it, and also
  accepts a file with no `%%EOF` at all.
- **A02.** The `/Length` rule accepts lengths that count the EOL before `endstream`, or that miss
  trailing whitespace, because the parser tolerates them.
- **A03.** Part 2's identification rows do not bind the claimed level to the target, so a file
  stating B passes at 2u. Question Q1248 is open.
- **A04 to A06.** The null-reference residue of 2282-B01, a silent nesting-depth cut-off in the
  limit rows, and 20 `Implemented` rows that no test names.
- **Counts.** 269 rows: 198 implemented, 45 processor, 25 unchecked and 1 outside validation. Every
  subclause of clause 6 has a row or a `coverage` reading.

Reviews 2282 and 2307 to 2339 were checked for overlap, and nothing was filed twice.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
