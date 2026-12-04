# 4441 — A window converts to PDF/A in the transform worker

Session 2522. Status: **accepted**, built. Context: `doc/questions/Q1751` and the owner's answer
`A1751` (option 1); review 2500's W01; ADRs 1954 (the window's conversion), 2140 (the transform
worker, whose wire form is the command line), 4040 (a worker's words are escaped).

## Decision

`viewer_host::archiving::Converter` runs a window's conversion in `quorra-transform-worker`, the
program `quorra-transform` already runs every verb in, and every window holds one: `quorra-gtk`,
`quorra-qt` and the C library's window through `NativeWindow`, `quorra` through its own dispatch,
and `quorra-confined` (ADR 4444).

- **The conversion crosses as the command line that states it**, ADR 2140's wire form:
  `archive --to <target> --profile <name>`, or `--config <file>` for an operator's profile, and
  `--password-fd 3` where the document opened with a password. The document is named
  `document.pdf` and the output `archive.pdf`: fixed names, because the person's path could start
  with `-` or hold a `:`, which the grammar reads as a flag and a page range.
- **The window is the worker's world** (`WindowWorld`): the document is the `FileBytes` the window
  opened, the password the one it opened them with, every output is memory, standard output and
  error are lines on the window's channel, and nothing beside the document is read. The fences
  name the document, the operator's profile and its press, the descriptor and the one output, and
  the profile's tools — nothing else the worker asks for is given.
- **The profile is read on the window's side first**, as before, so a profile that departs from
  the standard or names an unreadable press is refused before any worker starts, in the same
  words.
- **Every line the worker writes is escaped** before a window shows it (ADR 4040): the worker
  parsed a hostile document, and its words can be the document's.
- **One conversion at a time per window.** A second asked for while one runs is refused, and the
  sentence names the one running and the key that stops it (ADR 4442).
- The JSON report is not asked for: a window shows lines, and `Converted::json` is `None` on this
  route. The C library's `quorra_archive` session call, which is not a window and hands its caller
  the JSON, still converts on the calling thread (ADR 1954 decision 8); moving it is left owed.

## Consequences

The heaviest reading of a hostile document a window does — two validations and every remedy — is
behind the worker's seccomp-BPF, Landlock and address-space ceiling, and a conversion that hangs or
aborts takes the worker down, not the window. Starting the worker is a process spawn per
conversion, a few milliseconds against a conversion's seconds; nothing here is on the launch or the
turn path.
