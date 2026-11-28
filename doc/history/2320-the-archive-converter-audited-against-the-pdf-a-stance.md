# 2320 — The archive converter audited against the owner's PDF/A stance

A read-only round on main at `30e5cb712`. It built nothing, and worked in the worktree
`pdf-viewer-audit2`. It audited `pdf-transform`'s `archive/` against the owner's stance: archive
every PDF the reader can see, the elegant remedy first and otherwise a stated loss, with no refusal
absolute. The review is `doc/reviews/2320-archive-stance-audit.md`, and its findings are in
`doc/reviews/2320-archive-stance-audit/findings.json`: 13 findings, 2 high, 6 medium and 5 low.

- **What holds**: the appended statement page composes only constants and facts computed from the
  file, under three bounds. Every loss is typed and reaches the report and `xmpMM:History`.
  A775's refusal is the only one an owner answer makes absolute, and it is the only one written so.
- **The most serious**:
  - **L01**: an inline image's LZW or Crypt filter and an undefined `ri` operand are refused by
    the fence under every profile. They are content-stream faults outside the photograph's gate.
  - **L06**: `append-statement` is legal at about thirteen sites, so 23 of the 43 loss words
    never reach the page, whatever `state-every-loss` asks.
  - **L09**: `--remedy-sites` and `archive_unbuilt` count a static predicate and validator
    failures, not what the converter refuses.
  - **L05**: a page-tree row is called final while `recovered-structure` lifts it.
- **The rest**: the CMap rows (L02), the implementation limits (L03), an incomplete history
  entry (L04), `state-every-loss` refusing a widget action (L07), ADR 3913's Stated cut (L08),
  catalogue entries without tests (L10), writers the second verdict cannot check (L11, L12), and no
  profile-level fallback target (L13).
- **Two owner questions**: Q1176 (may the photograph answer every content-stream fault) and
  Q1177 (is a Stated removal of producer bytes a loss for the page).

The round did not re-file anything from reviews 2307 to 2316.

**Gates.** No gate ran, because the brief made this round read-only, with no `cargo` command of any
kind: disk is the machine's limit and the lane has no build directory. The round changed
documentation only: one review, its findings, two questions and this record. No gate ran (0 of 0).
