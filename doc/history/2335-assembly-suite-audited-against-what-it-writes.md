# 2335 — The assembly suite audited against what it writes

A read-only round on main at `6efcad871`. It built nothing, and worked in the worktree
`pdf-viewer-audit5`. It audited `pdf-transform`'s whole-file verbs, and the writer and linearizer
in `pdf-syntax`, against ISO 32000-2 §7.5, §7.7.3, §12.3, §12.7, §12.8, §14.4, §14.7 and Annex F.
The review is `doc/reviews/2335-assembly-suite-audit.md`. Its findings are in
`doc/reviews/2335-assembly-suite-audit/findings.json`: 12 findings, 2 high, 6 medium and 4 low.

- **What holds**:
  - Inheritable attributes are flattened.
  - References that leave a piece are nulled, counted and warned.
  - The merge renames name-tree keys on collision.
  - §14.7's parent-tree keys are carried.
  - The serializer's xref and trailer are sound.
  - Recompression stops at image codecs.
  - No verb invents marks.
- **The findings**:
  - J01: every field of a source crosses into every piece, whatever pages were taken.
  - J02: `split` and `optimize` keep signatures whose byte range no longer matches the file.
  - J03: catalog keys in neither list are dropped silently.
  - J04: `merge` unions `/NeedAppearances`.
  - J05: `update` keeps carried annotations' `/StructParent`.
  - J06: `update` resolves carried destination names in the holder's namespace.
  - J07: `update`'s deletion reports no reference it nulled.
  - J08: no rewrite keeps the source's permanent `/ID`.
  - J09: field names are compared as bytes.
  - J10: `/SigFlags` bit 2 outlives the signatures.
  - J11: `/Lang` is first-wins silently.
  - J12: dropped attachments are reported only as a count.
- **Not re-filed**: 2315-E09, 2308-T05, 2311-T06, and 2324's redaction findings.
- **Owner question**: Q1227, on whether to prune J01's fields.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk is
the machine's limit and the lane has no build directory. The round changed documentation only: one
review, its findings, one question and this record. No gate ran (0 of 0).
