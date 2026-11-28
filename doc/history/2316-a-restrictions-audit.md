# 2316 — A document's restrictions audited against their four levels

A read-only round on main at `6485f55b4`. It built nothing, and worked in the worktree
`pdf-viewer-audit4`. It audited every place a document limits its reader, or triggers an act on the
reader's machine, against `CLAUDE.md` principle 3's restrictions section. The review is
`doc/reviews/2316-restrictions-audit.md`, and its findings are in
`doc/reviews/2316-restrictions-audit/findings.json`: 12 findings, none high, 5 medium and 7 low.

- **What holds**: `pdf_model::restriction` reads and never decides. One `Level::verdict` serves all eleven
  operations, in viewer-core and in pdf-transform's `consult`. The seven machine acts have four levels
  each, with stated defaults, and no document can raise any level. The policy crosses the confined
  protocol for both scopes, and the broker decides every machine act the worker requests.
- **The most serious**:
  - **R01**: Table 99's `/Locked` is refused inside `ViewState::set_group`, silently.
  - **R02**: Table 227's `ReadOnly` is filtered in `set_field` with no level, while bit 10 on the same
    widget has all four.
  - **R03**: `quorra-confined` refuses `--media-files=` although it carries the level.
  - **R04**: `quorra-confined` has no runtime control for the restriction levels.
  - **R06**: A193's answer (4), a script's `launchURL` and `submitForm` through the link and submission
    levels, is unbuilt and untracked.
- **The rest**: links and remote documents have no runtime control in any window (R05). The window
  and the batch tool classify an attachment save differently (R07). Import data (R08) and a full-screen
  page mode (R09) have no level. The menu calls Assemble inert although the archive verb asks it (R10).
  A module comment is stale (R11). `--restrictions` has two grammars (R12).
- **Two owner questions**: Q1156 (are `ReadOnly` and a layer's `/Locked` restrictions?) and Q1157 (which
  document-triggered acts with no level should get one).

The round did not re-file anything from reviews 2307 to 2313, and none of their findings covers this
ground.

**Gates.** No gate ran (0 of 0). The brief made this round read-only, with no `cargo` command of any
kind, because disk is the machine's limit and the lane has no build directory. The round changed
documentation only: one review, its findings, two questions and this record.
