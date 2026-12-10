# Q2239 — May a host with no person to stop it bound a fan-out of forms that keeps nothing?

Source: round 2738 (ADR 6109), from round 2731's redaction plant.
Status: **open** — answered when `A2239-may-a-host-with-no-person-to-stop-it-bound-a-fan-out-of-forms-that-keeps-nothing.md` exists beside this file.

## What was found

k forms each placing the next twice are 2^k placements. Where the forms only set state the
once-reading of ADR 4075 does not admit (`0 g`, a `gs`, an empty marked section), the interpreter
enters every placement: 2.7 µs each, memory flat (about 130 KB at sixteen levels). Forty levels is
a file of a few kilobytes and about 34 days of processor time. The forms that end inside an
unpainted path are now read once (ADR 6109); this class is not.

## Why it needs the owner

ADR 1809 §4 is your ruling: a run that keeps nothing is the person's to stop, and "a nesting
fan-out of streams that keep nothing runs for as long as its author chose" — in the viewer, which
shows a progress bar, and in `quorra-transform` and `pdf-vfs`, which have no stop. CLAUDE.md
principle 3 asks for "explicit memory and time budgets" against pathological content. A bound here
is a budget of work, not of memory, so it is your call.

## Options

1. **Keep ADR 1809 as it is.** The viewer's person stops it; a redaction or a render of such a file
   runs until the command is killed.
2. **A work allowance a host sets, off by default** (recommended): a host with no person —
   `pdf_transform`'s redaction and render — passes an allowance of form entries charged per
   placement, and past it the page is refused by name; the viewer passes none and keeps ADR 1809.
3. **Read more forms once**: extend ADR 4075's admitted set to state operators whose reports do not
   depend on the invocation. It narrows the class and does not close it.
