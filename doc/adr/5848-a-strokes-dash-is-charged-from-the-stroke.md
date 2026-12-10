# 5848 — A stroke's dash array is charged from the stroke, as the list is given it

Session 2705. Status: **accepted** and **built**. Context: ISO 32000-2 §8.4.3.6, CLAUDE.md
principle 3; review 2491 finding Q11, review 2498's R05; ADR 1507 (charged at the check), ADR 5607
(`commands_pushed`). Code: `crates/pdf-render/src/display_list.rs` (`Pushed`,
`DisplayList::dash_elements_pushed`), `crates/pdf-model/src/content/list_budget.rs`
(`charge_gained`, `charge_copied`, `ListBudget::dash_seen`, `absorb`).
Test: `pdf-model` `syntax_suite`
`hostile_budgets::a_dash_set_and_restored_around_each_stroke_is_charged_for_every_stroke`.

## Context

The check charged every command added since the last one at `COMMAND_BYTES` plus the dash array of
the graphics state *at the check*. `q [65 536 numbers] 0 d … S Q` read sixty-four times kept
sixty-four clones of a 256 KiB array charged as dashless when the check fell after `Q`, and a page
that set a long dash after a thousand fills charged every fill for it.

## Decision

The list counts, beside the commands it is given, the dash elements of every `Stroke` among them
(`dash_elements_pushed`, a record of the building invisible to equality as `commands_pushed` is).
The check charges commands at their size and the dash elements gained since at four bytes each, so
each stroke is charged its own array once and nothing else is charged one. A tiling's copies are
charged in full where they are made and taken as seen for both counts; a joined piece's lengths
are taken as seen for both (ADR 1880). The loop still pays one comparison per operator (ADR 1507).

## Cost

One branch per command pushed. A stroke nested inside a group a piece appends is counted where it
was pushed into the piece's own list, as `commands_pushed` counts it.
