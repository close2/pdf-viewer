# 2383 — The lexer and object syntax audited

A read-only round on main at `795f3ddc6`. I worked in the worktree `pdf-viewer-audit3`. It built
nothing and fixed nothing. It read `pdf-syntax`'s `lexer.rs` and `parser.rs`, and the generation
handling in `document/objects.rs` and `document/parsing.rs`. It read them against ISO 32000-2 §7.2,
§7.3, Annex C, and errata #365 and #379. The review is `doc/reviews/2383-lexer-and-objects-audit.md`,
and its findings are in `doc/reviews/2383-lexer-and-objects-audit/findings.json`: 6 findings,
2 medium and 4 low.

- **K01.** An array or dictionary opener in key position is skipped alone. Its contents become
  entries, and an inner `>>` closes the outer dictionary.
- **K02.** A reference with a generation past 65 535 is read as its object number rather than null.
- **K03.** A header generation past 65 535, or negative, is read as 0, so `N 0 R` reaches it.
- **K04.** A salvaged real-form prefix with an integral value comes back as an integer.
- **K05.** A comment between `stream` and its end-of-line marker becomes data.
- **K06.** Six right behaviours have no test pinning them to a clause.

Held, by reading: every Table 3 escape, octal overflow, line continuation, and the EOL-to-LF rule.
Also held: hexadecimal white space and odd digits, `#xx` and `#00`, the number forms and their
keywords, keyword boundaries, a missing `endobj`, and the stream keyword's marker and `/Length`
check. Audit 2243's findings were not filed again. One Sonnet subagent took the census of which
behaviours a test pins. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
