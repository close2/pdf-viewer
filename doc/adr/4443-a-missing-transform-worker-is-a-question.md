# 4443 — A missing transform worker is a question, and only its yes converts in the window

Session 2522. Status: **accepted**, built. Context: `doc/questions/A1751` ("falling back to
in-process only if the worker is missing and the user explicitly accepts that warning"); ADR 2140
(the command line's `--in-process`, said aloud); ADR 4441.

## Decision

Where `quorra-transform-worker` is not where it is looked for (`$QUORRA_TRANSFORM_WORKER`, then
beside the executable), `Converter::start` holds the conversion and answers
`NotStarted::WorkerMissing` with a question: what is missing, how to build or name it, and that the
conversion would run in the window's own process, unconfined, with the window's files and network,
and could not be stopped. The windows put it at `CLAUDE.md`'s *ask* level — `Asked::Unconfined`
in the three `NativeWindow` windows, `Pending::Unconfined` on `quorra`'s card — and
`Converter::answer_unconfined` carries out the answer: a no converts nothing and says so; a yes runs
`archiving::convert` on a thread of this process, once, and says that it is unconfined. No level
remembers the answer: the next conversion asks again.

The confined window does not offer the yes (ADR 4444): its process is the one that parses no
document, and it says so beside the missing worker's sentence.
