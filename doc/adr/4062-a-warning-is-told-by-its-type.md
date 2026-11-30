# 4062 — A warning is told by its type

Session 2406. Status: **accepted** and **built**. Context: review 2388 finding Y19 (high); ADR
3981 (review 2342 finding H02), which made `NativeWindow::tell` the way a refusal, a warning or a
repair note brings back a status line Table 147's `/HideWindowUI` or full screen had hidden; and
`CLAUDE.md`'s four reader levels. Code: `crates/viewer-host/src/said.rs`,
`NativeWindow::{warn, speak}`; the sweep `crates/viewer-host/tests/every_warning_is_told.rs`; the
window tests `crates/viewer-ffi/src/window/warning_tests.rs` and
`trusted_list_tests.rs::warn_is_heard_where_the_document_hid_the_status_line`.

## Context

ADR 3981 routed the core's `Event::Warned` through `tell`, call site by call site. The host's own
`warn`-level sentences kept going through `say`: an embedded document opened at
`--embedded-documents=warn`, a remote file supplied at `--remote-documents=warn`, a clip handed
over at `--media-files=warn`, a server's answer whose note carried the submission's warning (and
the trusted lists' refresh and a signature policy's fetch with it), and a launched file at
`--launched-documents=warn`. A document that asked for `/HideWindowUI` therefore still turned the
reader's `warn` into `off`. The C ABI's window was worse for a launched file: it dropped the
warning and said only that the file was handed to the host.

Each was a call site that did not remember; a seventh would be written the same way.

## Decision

**Which way a sentence goes is the type's, not the call site's.**

- A level's warning is a `viewer_host::Warning`. `Sending::Warn`, `Unpacking::Warn`,
  `Remote::Supply`'s `note` and `Launched::Hand`'s `warning` carry one, and a `Warning` is not a
  `&str`: it cannot be handed to `say` without a deliberate step.
- A sentence built around a warning is a `viewer_host::Said`, which remembers that it carries one:
  a submission's, an import's or a policy fetch's `submit::Reply` note, a clip's hand-over
  sentence (`hand_over_media`), and each line of the trusted lists' refresh.
- A window tells a `Warning` with `NativeWindow::warn` and says a `Said` with
  `NativeWindow::speak`, which tells it where it warns and says it otherwise. Both are provided
  methods, so the GTK, Qt and C ABI windows inherit them.
- `Launched::Hand` carries the warning alone and each window words its own hand-over around it,
  so the C ABI's window, which names the host's opener rather than `xdg-open`, keeps it.
- `Display` is kept on both types for the terminal hosts of `viewer-ui`, which print every
  sentence to a terminal no document can hide and say so where a document asks
  (`report_unobeyable_chrome`).

**A sweep holds the rule where the type cannot.** `every_warning_is_told.rs` reads every arm a
window crate matches on a value that can carry a warning and fails where the arm calls `say`. The
population is every crate that names `NativeWindow`. On the tree the review read it names the five
arms the finding names in `viewer-host`.

## Consequences

A sentence that was a `String` beside a level is now one of two types, and its tests read
`words()` or `told()`. A clip that went to the player because no sound helper was there carries
that reason as a plain `Said`, so the reason alone does not bring a hidden line back; at `warn`
the same sentence carries the warning and does.
