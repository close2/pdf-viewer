# 5837 — A note's quotations are read against both extractions, and a status it states is the row's

Session 2704. Status: **accepted**.
Context: ADRs 0249, 0253, 1249, 1437; ISO 32000-2 §7.4.7, §11.7, §11.7.5, §7.7.2, §12.11.1.

## Context

Rounds 2694 and 2701, rereading the oldest settled rows, each wrote a quotation checker in a
scratchpad: `--bin quotations` reports only a quotation that matches the standard for five words and
then diverges, and the misses those rounds found were the other shapes — a sentence attributed to the
wrong clause, a letter's case changed without brackets, a quotation `doc/md/` cannot hold because the
conversion broke it. Both scripts made the same four repairs: hyphens, apostrophes, a bracketed
letter's case, and the page furniture and table cells between the words.

Separately, three family notes said a subclause "is `departed`" (§11.7 of §11.7.2, §11.7.5 and §11.7 of
§11.7.5.3) or "is `inapplicable`" (§7.7.2 of §14.5) or "is `out-of-scope`" (§12.11.1 of §12.11.5)
after the subclause's row had moved; `--bin last_sentences` reads a note's word about its *own* row.

## Decision

1. **`conformance::verbatim` and `--bin verbatim`.** Every quotation of four words or more in every
   note, against every `doc/md/` conversion and against `pdftotext` over the printed ISO 32000-2 with
   its header, footer and licence lines taken out (kept beside the binary, made once). Folded as
   `prose::folded` folds, plus a table's `|`; **case kept outside square brackets**. Verdicts:
   verbatim, `case`, `diverges` (ADR 0249's five words and half), `absent`. A quotation is verbatim
   only where one extraction holds every segment in order. `--self-test` plants a swapped pair, a
   dropped inner word and a capitalised inner letter into verbatim quotations of the ledger's own and
   requires each to be found, and a bracketed first letter of the other case to pass.
2. **A ledger gate, `Problem::StatusMisstated`**: a note's `§N is \`status\`` (or `'s row is`, `are`,
   `stays`, `remains`) for a row the ledger carries must be that row's status. The four were fixed;
   the gate failed on the ledger before them.

## Consequences

`cargo run -q -p conformance --bin verbatim` prints the count for the rows not yet read; a finding is
a question, not a failure. Reopened by a miss the folds hide (a quotation the program calls verbatim
that is not), or by a status sentence in a shape the gate does not read.
