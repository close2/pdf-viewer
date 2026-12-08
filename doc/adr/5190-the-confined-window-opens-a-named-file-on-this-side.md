# 5190 — A file the document names is opened on this side and only its bytes cross

Session 2623. Status: **accepted**. ADRs 1227, 1239, 1263, 1335, 3991, 5102; `doc/todo/15` row 1.

## Context

`Event::NeedsFile` is the core asking its host for a file a document named — §12.6.4.3's remote
go-to, §12.6.4.6's launch, §12.6.4.7's thread, §12.7.8's named page, §12.7.6.4's import. The
confined window named it as unserved. The worker has no filesystem and must never be given a path.

## Decision

- **The in-process window's decision, on the broker's side**: `viewer_host::under_remote_documents`
  routes it, `viewer_host::remote` decides a second PDF at the reader's `--remote-documents` level
  and `viewer_host::policy::importing` an import at its level, both resolved against the
  document's own directory by `resolve_import`'s rule; the questions are `question_window` with
  `Asked`'s titles. `Confining` gained both levels.
- **This process reads, the worker gets bytes** as `Command::Supply`; a refusal, a `no` or an
  unreadable file is said and supplied as nothing, so the worker's viewer says the action declined.
- **No `Command::Beside`.** A tab is a worker with one document, so the second document replaces
  the first in that worker — what `Command::Beside` says a host that offers no name gets, said
  aloud by the core where `/NewWindow true` asked otherwise. The tab then names the file it shows,
  so a save and a restart read it.
- An import naming a server (Annex O.4's `fdf` URL) is declined out loud: the fetch is not on this
  window yet.

## Consequences

A launched file that is not a PDF is not handed to this machine's handler from this window, and
an import is not fetched; both are in `doc/todo/15`. Tests: at `open`, a remote go-to's file is
shown at its page two of three and the tab names it; at `refuse`, the in-process sentence is said
and nothing changes. Planted: the bytes not supplied failed the first.
