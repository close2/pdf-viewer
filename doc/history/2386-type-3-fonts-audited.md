# 2386 — Type 3 fonts audited

A read-only round on main at `795f3ddc6`. I worked in the worktree `pdf-viewer-audit6`. It built
nothing and fixed nothing. It read `pdf-model`'s Type 3 path (`type3.rs`, `content/text/type3.rs`,
`content/run/compat_type3_ops.rs`, the Type 3 branches of `show.rs` and `font.rs`) and the §8.6.8
machinery a description reaches. It read them against ISO 32000-2 §9.6.4 (Tables 110 and 111),
§9.3.6, §9.4.4, §8.6.8 and §9.10.2. The review is `doc/reviews/2386-type3-fonts-audit.md`, and
its findings are in `doc/reviews/2386-type3-fonts-audit/findings.json`: 5 findings, 2 medium and
3 low.

- **J01.** A `d1` glyph painted with an inherited coloured tiling pattern runs the cell with its
  colours ignored, so the glyph fills black.
- **J02.** A Type 3 font refused for `NoCharProcs` or `NoEncoding` does not advance, so later text
  in the text object is misplaced.
- **J03.** Codes shown inside a glyph description push empty-span text-layer entries.
- **J04.** `/FontMatrix` is read from the first six numbers left after dropping non-numbers, and
  no repair is recorded.
- **J05.** A wrong-typed `/Resources` or `/CharProcs` value is read as absent, and nothing is said.

Held: FontMatrix composition and the advance, `d1`'s colour, `gs`, image and `sh` rules, Issue
#128's resource search, re-entry refusal, §9.3.6's Type 3 modes, unknown codes, and inline images
and shadings. No Type 3 glyph cache exists, and one is not proposed without a measurement. No
subagent was used. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
