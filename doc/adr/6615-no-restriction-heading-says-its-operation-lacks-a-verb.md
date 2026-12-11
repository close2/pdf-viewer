# 6615 — No restriction heading says its operation lacks a verb

Session 2801. Status: **accepted**. Context: CLAUDE.md principle 3 (*A document's restrictions are the
reader's to set*); review 2316 findings R10 and R11; ADRs 1144, 1954, 2844. Code:
`crates/viewer-host/src/restriction.rs`, its four renderers (`viewer-gtk`, `viewer-qt`, `viewer-ffi`,
`viewer-ui`'s `chrome.rs`), `crates/pdf-model/src/restriction.rs`.
Test: `restriction::tests::every_operation_heads_its_levels_in_both_scopes` (viewer-host).

## Context

Every window's restriction menu said of `assemble` "no verb in this window yet" (`INERT`, chosen by
`inert`), while every window sends `Command::Archive`, which asks `Operation::Assemble` and refuses,
warns or asks by its level (ADR 1954). `pdf_model::restriction`'s list of absences said a window's
copying was the host's and `Operation::Extract` the batch tool's, while `viewer_core`'s `Command::Copy`
asks `Extract` for every window (ADR 1144). Both premises held.

## Decision

- **The note is removed, not emptied.** With assembling a window verb, `inert` answered nothing for
  every operation; a function that always answers nothing and a field it fills are a claim with no
  case behind it. `INERT`, `inert` and `Row::Operation`'s `note` are gone, and each renderer shows an
  operation heading as its word. `Row::Scope`, `Row::Machine` and `Row::Act` keep their notes, which
  say true things. The old test asserting `assemble`'s note under both scopes became one asserting
  that every operation heads its levels under both.
- **`pdf_model::restriction` states where `Extract` is asked**: at `viewer_core`'s `Command::Copy` and
  at `pdf_transform`'s verbs, and Table 22's carve-out for assistive technology is answered by where
  the level is asked — at the copy, never at the queries text and §14.9's structure are read through
  (ADR 2844). The copying bullet left the list of absences.

## Consequences

- A future operation no window performs needs its note argued again; the menu cannot say it now.
- `--restrictions` still means two things between the windows and `quorra-transform` (review 2316
  R12). One grammar needs the operation words and the list reader in `pdf-model`, which
  `viewer-core`, `viewer-host` and `pdf-transform` all reach, and a level per operation in
  `pdf_transform::Policy`; it is not part of this decision.
