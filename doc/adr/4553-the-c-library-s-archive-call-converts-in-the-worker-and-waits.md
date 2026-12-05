# 4553 — The C library's archive call converts in the worker, and waits for it

Session 2539. Status: **accepted**, built. Context: `doc/questions/A1751` (every conversion in
`quorra-transform-worker`); ADRs 0247 (an owned handle, an owned result, no callbacks), 1954 (the
session's conversion), 4441 and 4443; `QUORRA_ABI_VERSION`'s rule in `abi/layouts.rs`.

## Context

`quorra_archive`, and `quorra_answer` where it releases the ask level's grant, ran
`archiving::convert` on the calling thread in the C caller's process: the one conversion left
that parsed a document outside the worker every window converts in.

## Decision

1. `Converter::convert_and_wait` starts the worker as `Converter::start` does — the same fences,
   the same window-side `World`, the document as the bytes the session holds, the password the
   session kept on descriptor 3 — and waits for it on the calling thread. The session calls it
   where it called `convert`. The ABI's shape does not change: the call still returns after the
   conversion, and `quorra_archived`, `_copy`, `_line` and `_json` read the same owned result.
2. **The JSON report comes from the worker**, asked with `--report=json`: its standard output is
   the JSON (with its `profile` field) and its standard error the lines. For that,
   `quorra-transform` now writes the conversion's human report to standard error under
   `--report=json` too, where before it wrote it only without; standard output is unchanged.
3. **A missing worker converts nothing.** The report's last line names the worker, how to build
   it and `$QUORRA_TRANSFORM_WORKER`. ADR 4443's in-process yes is a person's answer to a
   question, and a library has a caller rather than a person; the C window built on this library
   still asks its person.
4. `QUORRA_ABI_VERSION` stays 2: its rule moves it only for a struct passed by value, and this is
   a change of behaviour behind unchanged symbols. The header's two comments say where it runs.

## Consequences

- A caller's archive call now costs a process start and the broker's round trips; it was already
  a blocking call, and the caller that wants the wait elsewhere calls from elsewhere.
- The C test program names the worker with `$QUORRA_TRANSFORM_WORKER`, being in no place the
  search looks, and checks that a file and a JSON report came back.
