# 2368: text extraction, selection and search, audited against 9.10

A read-only round on main at `1770b6cff`, worked in the worktree `pdf-viewer-audit4`. It built
nothing. It audited what a reader copies and searches against several clauses: §9.10.2's methods
and their order, §9.10.3, §14.9.4's `/ActualText`, §14.9.5's `/E`, §14.8.2.3's hyphens and
§14.8.2.5's orders. It also audited the inferred word and line breaks in `pdf-model` and the copy
and search in `viewer-core`.

The review is `doc/reviews/2368-text-extraction-audit.md`. Its findings are in
`doc/reviews/2368-text-extraction-audit/findings.json`: 12 findings, 1 high, 5 medium and 6 low.

- **X01.** The readback cursor is Tm's translation alone, so a step across a CTM change (a form,
  a `cm`, an annotation) is measured between two frames. Adjacent widget values read back glued.
- **X02 to X04.** A soft mask's text is read back. A composite font's space is CID 0's width. A
  backward step writes nothing, which glues right-to-left words stored in reading order.
- **X05 and X06.** A display-order right-to-left run is found but pasted backwards. A line-end
  hard hyphen hides a word from search on untagged pages.
- **X07 to X12.** Fake bold, tiling-cell text, ligature copy, text outside the crop box, a
  refused font's codes, and the superscript line break.

§9.10.2's order, the Type 3 route, `/ActualText` (nested and consecutive), the soft hyphen and the
search's folding all hold. 2321-W02, about off optional-content text, was confirmed still open and
was not filed again. One Sonnet subagent traced the readback through patterns, soft masks and
annotations, and its claims were spot-checked before they were filed. No owner question was
needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
