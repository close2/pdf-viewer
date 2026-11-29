# 2380 — The archive converter's font remedies audited

A read-only round on main at `0554e750a`. I worked in the worktree `pdf-viewer-audit6`. It built
nothing and fixed nothing. It read `pdf-transform`'s `archive/fonts.rs` and `archive/fonts/`, the
survey's text walk in `pdf-archive`, the `/ToUnicode` derivation and `prepare.rs`'s order. It read
them against ISO 19005-2 §6.2.11, ISO 19005-4 §6.2.10 and ISO 32000-2 §9.6–9.10. The review is
`doc/reviews/2380-archive-font-remedies-audit.md`, and its findings are in
`doc/reviews/2380-archive-font-remedies-audit/findings.json`: 5 findings, 1 high, 3 medium and 1 low.

- **V01.** The pack, CJK-pack and re-keyed subsets ignore `shown_complete`. Past the survey's 4 MiB
  budget, codes lose their glyphs silently.
- **V02.** The TrueType `cmap` restatement drops `/Encoding` and writes no `/ToUnicode`, so
  extraction can turn 'A' into U+F041.
- **V03.** The `/ToUnicode` population is the source's findings, and two rewrites move a font out
  of its §6.2.11.7.2 exemption.
- **V04.** Constructed field appearances show codes in fonts the embedding cut or restated from the
  pages alone.
- **V05.** The directly admitted face's route proves advances only, never glyph selection.

Held: widths never restated in the dictionary, `/CharSet` and `/CIDSet`, `.notdef`, the twin-code
report, and the photographed page's gate. One Sonnet subagent traced `pdf-font`'s extraction route
for V02. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
