# 5680 — The password type is `pdf-syntax`'s

Session 2684. Status: **accepted**. Context: review 2312, A01; ADR 0545 (`Secret`); ADR 0800.

## Context

`pdf-transform`, a library over the PDF readers, depended on `viewer-core`, the application-logic
crate, for one type: `Secret`, §7.6.4.1's password held so that it cannot be printed. A transform
is a batch job over documents no window has open, and the dependency pointed up the layers.

## Decision

`secret.rs` moves to `pdf-syntax`, bottom-up the first crate that reads a password — §7.6.3 and
§7.6.4's algorithms are there — and the one every crate that hands a password on already depends
on. `viewer-core` re-exports it, so its hosts and the print and FUSE crates name it as before;
`pdf-transform` re-exports `pdf_syntax::Secret` and drops `viewer-core`. The type is unchanged,
`#![forbid(unsafe_code)]` included; the test that a `Command::Open` trace does not print it moves
to `viewer-core`'s `command.rs`, where `Command` is.

## Consequences

`pdf-transform`'s dependencies name no application crate. A second password type is still what
this avoids: there is one, one layer lower.
