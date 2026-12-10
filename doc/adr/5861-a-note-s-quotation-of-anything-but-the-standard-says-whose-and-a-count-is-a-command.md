# 5861 — A note's quotation of anything but the standard says whose, and a count in it is a command

Session 2707. Status: **accepted**.
Context: ADRs 0281, 1023, 5837; ISO 32000-2 §11.7.2, §7.10.5.2, §8.6.5.9.

## Context

ADR 5837's `--bin verbatim` read 3187 quotations in the ledger's notes and called 38 `case`, 3
`diverges` and 182 `absent`. The `case` findings were one shape: a sentence quoted from its first
word with that word's capital lowered (or raised) and no bracket saying so. The `absent` ones are
of several kinds, and only some are a wrong quotation of the standard: many are the owner's words
(`CLAUDE.md`, an answer under `doc/questions/`), another row's note, a message this program prints,
an erratum's inserted words, or the note writer's own phrase in quotation marks.

Rereading the settled rows from §11.7.2 also found the other decay ADR 0281 names: corpus counts
("292 of the 65 944 web documents", "1514 of 1545 date-shaped strings") and other renderers' figures
written into notes as facts, a removed variant (`Unsupported::BlackGeneration`) named as live in
§11.7.2's note after ADR 2549 implemented the clause, a function renamed under a note
(`ordering_reaches_a_boolean` for `provable_error`), and §8.6.5.9's "shall be treated as OFF"
described as *forbidding* a pair where the clause folds one pair into another.

## Decision

1. **A first letter whose case differs from the printed one is bracketed**, `\"[t]he …\"`, in every
   shape of quotation mark the note uses (double, single, curly); the bracket holds the writer's
   letter.
2. **A quotation of anything but the standard names its source in the sentence that carries it**
   (the owner's, another row's, a program's message, an erratum's words), or loses its quotation
   marks. An erratum's inserted words are set in italics, as the erratum prints them, not quoted
   as the standard's.
3. **A count of a corpus is not written into a note**; the note names the census that prints it
   (`examples/…_census`) and the ADR that recorded what it found. Another renderer's figure is not
   written into a note at all: it is evidence for an ADR, never a row's claim (principle 5).
4. **A measured cost is not written into a note either** — an instruction count or a share of one
   under callgrind, a clock's time, a peak of memory (the owner's `doc/questions/A2215`, ADR 6191).
   The note keeps the claim the figure supports, names the ADR that measured it and the example
   that measures it again (`examples/callgrind_rasterise`, `examples/callgrind_interpret`,
   `pdf-syntax`'s `examples/callgrind_open`, or the instrument the ADR names); a figure no ADR holds
   is recorded in one first. `ledger_notes::no_ledger_note_states_a_measured_cost` holds the count
   at zero.

## Consequences

`cargo run -q -p conformance --bin verbatim` keeps printing an attributed quotation as `absent`,
because it reads only the standard; the count to read down is the unattributed ones. Reopened if
the program learns to read a quotation against the source the note names.
