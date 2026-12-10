# 6056 — The redaction's walk charges every content stream it enters

Session 2731. Status: **accepted** and **built**. Context: ISO 32000-2 §8.10.1; CLAUDE.md
principles 1 and 3; review 2500 finding W05. Code: `crates/pdf-transform/src/redact.rs`
(`MAX_WALKED`, `ENTRY_CHARGE`, `Walk::walked`, `Walk::run_stream`). Test: `pdf-transform`
`tests/hostile_redaction.rs` `a_form_drawn_twice_forty_deep_is_refused_by_the_walk_s_bound`.

## Context

The walk enters a form at every `Do`, guarded only by the stack of forms open and its depth, and
a form's edit depends on its CTM, so a visited set does not answer. Forty forms each drawing the
next twice ask for 2^40 entries. Plant on the old walk: seventeen forms (2^17 placements, a path
never painted at the bottom) were walked whole in 2.39 s and the page not refused. The test is
seventeen deep, not forty: the interpreter the walk is held to runs first and enters every
placement too — forty deep it held 2.9 GB and 372 s of processor time before the walk began — and
pdf-model bounds that run by what it keeps, not by a count (ADR 1809). That is left, named.

## Decision

Every content stream the walk enters — the page's, a form's, a tiling cell's — is charged its
length plus `ENTRY_CHARGE` (4 KiB, what entering costs beyond the bytes: the frame saved, the
resources cloned) against `MAX_WALKED` (256 MiB) per walk. Past it the page is refused by name
(`redact/walked-content`, in the refusal's text), the redaction's direction for anything it cannot finish. The second
walk and `verify`'s walk are walks of their own and bounded the same way.

## Consequences

A page placing more than 65 536 forms, or interpreting more than 256 MiB of content through its
forms, is refused rather than redacted. That is the cost, chosen over a walk without an end.
