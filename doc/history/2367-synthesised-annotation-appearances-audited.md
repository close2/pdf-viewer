# 2367 — Synthesised annotation appearances, audited per subtype

A read-only round on main at `1770b6cff`, worked in the worktree `pdf-viewer-audit3`. It built
nothing. It audited, subtype by subtype, the appearance `pdf-model` builds when an annotation has
no `/AP`, against ISO 32000-2 §12.5.2, §12.5.4, §12.5.5 and Tables 175 to 195. The review is
`doc/reviews/2367-annotation-appearances-audit.md`. Its findings are in
`doc/reviews/2367-annotation-appearances-audit/findings.json`: 8 findings, 2 medium and 6 low.

- **E01.** A written construction loses the annotation's `/CA` and `/ca`. Table 166 then forbids
  every reader to apply them, so the archive conversion turns translucent markup opaque.
- **E02.** A written Text icon fills `/Rect`. The viewer draws it in the 20-unit square
  `anchored_icon` hangs from `/Rect`'s corner.
- **E03, E07.** FileAttachment and Sound ignore Table 166's common `/C` row.
  `text_icon`'s comment still calls those two subtypes refused.
- **E04.** Line endings are stroked with the line's dash pattern, which is an undocumented choice.
- **E05.** A FreeText's text is laid out over its own border, while the widget path insets it.
- **E06.** Point arrays are truncated silently at the first bad number.
- **E08.** No test covers a rotated quad or the written stream of any markup subtype, and the
  FileAttachment tests cite no clause.

Review 2332's M01 to M06 are not filed again, and M04 was found fixed. One Sonnet subagent
carried the test census, and its answers were spot-checked by grep. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
