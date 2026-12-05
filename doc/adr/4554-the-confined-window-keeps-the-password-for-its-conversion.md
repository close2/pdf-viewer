# 4554 — The confined window keeps the password its file opened with, for the conversion

Session 2539. Status: **accepted**, built. Context: ADRs 1967 (`password::Kept`), 4441, 4444;
record 2522 ("the confined window hands no password to the conversion").

## Context

The confined window converts its file in a second worker (ADR 4444), opening the file it holds
again. The card's password moved into `Command::Open` and no copy stayed on this side, so an
encrypted document could not be converted at all: the worker's open was refused.

## Decision

1. `password_answered` keeps one copy of the card's `Secret` beside the path the card was about
   (`Host::opened_with`); a later attempt replaces it. `start_archiving` lends a copy to
   `Converter::start` **only where that path is the window's file now**, so a password typed for
   a file a document named is never handed to another.
2. The copy reaches the transform worker the way every window's does: `--password-fd 3` on the
   command line and the broker's `World::password` answering it. It is in no argument, no file,
   no trace line (`arguments::brief` prints commands, and a `Secret` prints as its length) and no
   line said.
3. Why the window rather than the viewer worker: the worker parsed the document and is the side
   that is not trusted; a password handed back across its pipe would be one a compromised worker
   chose. The window already held it for the moment of the open.

## Consequences

- `password::Kept`'s written-down cost now holds for this window too: a password that opened the
  window's file is in this process's memory while the window holds the file. This process parses
  no document, which is the property ADR 4444 kept; it holds no decrypted bytes either.
- Tested: `the_card_s_password_is_lent_to_the_conversion_of_the_file_it_opened` (the window), and
  `an_encrypted_document_converts_in_the_worker_under_its_password` (the worker's side).
