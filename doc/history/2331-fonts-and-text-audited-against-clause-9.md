# 2331 — Fonts and text audited against clause 9

A read-only round on main at `780363e65`. It built nothing, and worked in the worktree
`pdf-viewer-audit3`. It audited `pdf-font` and the text paths of `pdf-model` against ISO 32000-2
clause 9 and principle 5. The review is `doc/reviews/2331-fonts-and-text-audit.md`, and its findings
are in `doc/reviews/2331-fonts-and-text-audit/findings.json`: 6 findings, all low.

- **What holds**:
  - §9.6.5.4's TrueType route, including Table 113.
  - §9.7.6.2 and §9.7.6.3's CMap decoding and its fallbacks.
  - §9.4.4's arithmetic in both writing modes.
  - §9.3.6's clipping.
  - The bounds on the CMap, ToUnicode, CFF and `/W` readers.
  - The tests, which take their expected values from the clauses.
- **The findings**:
  - N01: a TrueType glyph name meets the AGL Specification's algorithm before `post`.
  - N02: `Tw` applies to an out-of-codespace one-byte code 32.
  - N03: a bfrange's undefined overflow is handled two ways.
  - N04: a Type 3 quad ignores `/FontBBox`.
  - N05: the hinting budget is the dependency's and is unrecorded.
  - N06: eleven comments narrate history.
- **Not re-filed**: the Type 3 glyph fan-out, which is 2307-S04's class.
- **No owner question.**

Two censuses were delegated to Sonnet subagents: test provenance, and bounds on font
interpretation. Every site filed was re-read here.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk is
the machine's limit and the lane has no build directory. The round changed documentation only: one
review, its findings and this record. No gate ran (0 of 0).
