# 5607 — The list budget counts what the list was given, and asks inside a show

Session 2675. Status: **accepted** and **built**. Context: ISO 32000-2 §9.4.3 Table 107 (`Tj`,
`TJ`), §9.3.6 Table 104 (rendering modes 4 to 7), §8.5.2.1 and §8.5.3.1 (path construction, `n`),
§11.6.6 (transparency groups), CLAUDE.md principle 3; review 2491 findings Q01, Q02 and Q03, review
2498's C3 and R14; ADRs 1507, 1810, 1880. Code: `crates/pdf-render/src/display_list.rs`
(`DisplayList::commands_pushed`, `DisplayList::put_back`), `crates/pdf-model/src/content/list_budget.rs`
(`charge_gained`, `list_spent`, `held_bytes`, `ListBudget::glyph_due`, `ListBound`),
`crates/pdf-model/src/content/text/show.rs` (the glyph loop), `crates/pdf-model/src/content/run.rs`
(the loop's check). Tests: `pdf-model` `syntax_suite`'s `hostile_budgets::{
one_show_string_is_stopped_by_the_list_bound_inside_the_operator,
a_path_never_painted_is_asked_of_the_list_bound_as_it_grows,
a_text_clip_under_construction_is_asked_of_the_list_bound_as_it_grows,
the_elements_of_a_group_are_charged_as_drawn}`.

## Context

ADR 1507's budget charges the list at a check every 64 operators, from the list's top-level length.
Three routes passed it. **Q01**: one `TJ` shows any number of glyphs, each a command, all made
before the next check. **Q02**: a path under construction and a text object's clip under modes 4 to
7 grow by an operator or a glyph and are charged only when painted or at `ET` — an operator that may
never come, and `n` never charges. **Q03**: a run wrapped into one group, soft mask or knockout
replaces N commands by one at the top level, so N drawn between two checks were never charged.

## Decision

1. **The list counts every command it is given** (`commands_pushed`: `push` and `append` add, a
   wrap never subtracts, a clone — a checkpoint — carries it), and the budget charges from that count
   rather than from the top level. A command a builder takes back and restates in place is returned
   by `put_back`, which does not count it again. The divided read's join takes the joined list's count
   as seen, as it took its length.
2. **A show asks the bound every 64 glyphs**, counted across its strings (`glyph_due`), with the
   person's stop beside it, and stops where the bound is spent; a later string of the same `TJ` then
   draws nothing.
3. **What the run holds outside the list is asked at every check, as bytes about to be added**: the
   path under construction and the text object's clip in segments (outline bytes, R14's unit, since a
   clip copies each glyph's whole transformed outline), and one entry per composited glyph. Asked, not
   charged: a path ended by `n` is freed, and charging it would refuse a page for memory it no longer
   holds.

## Consequences

- One operator can pass the bound by at most 64 glyphs, and a run by at most 64 operators' path or
  clip growth.
- A page's charge rises by the elements of groups that no check used to see; the refusal stays
  `Unsupported::ListBytes` with its charge.
- **A caller may lower the bound for its own thread** (`pdf_model::content::ListBound::during`,
  shaped as `Division::during`), never raise it: a value above `MAX_LIST_BYTES` is that bound. The
  tests read the bound's edge at 32 MiB with it, so their fixtures are megabytes. A divided read's
  share was not a seam for this: a piece its share stops declines the division, and the page is read
  whole under the full bound.
