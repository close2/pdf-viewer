# 4075 — A form that can leave nothing is decided once from its bytes, and not read

Session 2410. Status: **accepted and built**. The owner's amended answer `doc/questions/A1135`
(2026-11-29), its first point; review 2307's S04 and review 2391's Y01. Code: `pdf-model`'s
`content/markless.rs` (`FormVerdicts`, `Interpreter::reads_nothing`, `Question::Markless`),
`content/xobject.rs` (`draw_shown_xobject`), `content/resources.rs`
(`Interpreter::resource_entry_quietly`). Tests: `tests/hostile_budgets.rs`
(`a_fan_out_of_forms_that_mark_nothing_is_decided_once_per_form`,
`a_fan_out_whose_leaf_is_long_and_marks_nothing_lexes_its_leaf_once`,
`a_fan_out_of_forms_that_only_set_state_is_decided_once_per_form`). ADR 4076 is its companion and
ADR 4077 removes the cutoff these two replace.

## Context

Forty levels of forms, each `/F Do /F Do` and the last empty, are 2^40 - 1 readings in a few
kilobytes. ADR 3929 ended them with a count of the operators such readings dispatched, cut at 2^20.
The owner did not want an arbitrary number standing in for knowing (A1135), and review 2391 showed
the count measured the wrong quantity: white space dispatches no operator, so a leaf of eight
mebibytes of it was charged nothing and lexed 2^19 times.

## Decision

ISO 32000-2 §8.10.1's `Do` on a form "a) Saves the current graphics state, as if by invoking the q
operator" and "e) Restores the saved graphics state, as if by invoking the Q operator". So nothing a
form *sets* outlives it, and a form whose content sets state and nothing else leaves nothing in any
state it is invoked in. That is decided **from the form's bytes**, never from one reading of it, so
the answer is the same at every `Do` and is held for the rest of the interpretation, keyed by the
stream's allocation and the page resources it falls back to (both held, so neither address is
reused). A form so decided has its dictionary read by its `Do` as always — its `/BBox` clip, its
`/Measure`, its repairs are that `Do`'s — and its content is not read.

**What a form may state and still be decided to leave nothing**, each operator with exactly the
operands Table 50's own table gives it, because the interpreter reports any other, and a report is
something a reading leaves:

| operators | why they leave nothing past the restore |
|---|---|
| `q`, `Q` balanced, `cm` (§8.4.4) | graphics state, restored by step e) |
| `w`, `J`, `j`, `M`, `i` (Table 56) | graphics state |
| `m`, `l`, `c`, `v`, `y`, `h`, `re` (Table 58), ended by `n` (Table 59) | a path object that paints nothing |
| `W`, `W*` (Table 60) | §8.5.4: the clip applies to what is painted after it, and nothing is |
| `Do` of a form of which all of this is true | by induction, bottom-up over the forms it reaches |

Left out, and read: every painting operator; text, which a reader sees without ink; marked
content, which is structure and optional content; `gs`, `d`, `ri` and the colour operators, whose
reading can report in some state (a named resource, a dash array's elements, §8.6.8's uncoloured
contexts); `BI`, `BX`/`EX` and any keyword Table 50 does not list. A form *reached* is also held to
what its own `Do` reads without a report: `/Matrix` absent or six numbers, `/BBox` four, `/Resources`
absent or a dictionary, and no `/Group`, `/Measure`, `/OC`, `/Ref`, `/StructParent` or
`/StructParents`. A stream that does not decode whole, met a bound, was lexed with a repair, or
reaches a cycle is read. A form at a depth where reading it would have reached `MAX_FORM_DEPTH` is
read, because that reading reports. A group form is read, because §11.6.6 composites it whatever it
holds. Where a ledger is kept nothing is decided: ADR 1055's ledger asks for every route's lookups.

## What it costs, and what it does not

A form is scanned at most once per interpretation and the scan stops at the first operator it does
not admit, which on a page that draws is almost always the first painting operator — so a page
pays one lexing of a form's head, once, beside a reading of the whole form at each `Do`. A form
decided to leave nothing is never read again; the fan-out of S04 is forty scans. The display list
differs from a reading in one way only: the clip table lacks the regions such a form's `W` and its
nested forms' boxes would have added, which no command names, so no pixel can see them.
