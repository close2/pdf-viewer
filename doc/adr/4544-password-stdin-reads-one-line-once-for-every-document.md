# 4544 — `--password-stdin` reads one line once, for every document

Session 2537. Status: **accepted**. Builds RFC 0017 §4.2's `--password-stdin`.

## Decision

1. The password is §7.6.4.1's, user or owner, read from standard input and never from the command
   line, where any process on the machine can read it: the first line, without its `\n` or
   `\r\n`, into a `viewer_core::Secret` (the line is cut in place, not copied). Empty input is the
   empty password.
2. It is read once and offered to every document named; each open takes a fresh `Secret` copied
   from it, since a `Secret` is not `Clone` and each `Command::Open` consumes its own.
3. Status 3 says which: no password given ("--password-stdin reads it from standard input"), or the
   one given opens as neither password. Standard input that cannot be read is status 3 before any
   document is opened.

## Consequences

`tests/quorra_print.rs` encrypts its vector page with `pdf_syntax::serialize_encrypted` and checks
the three cases end to end, the right password's package read back for its text.
