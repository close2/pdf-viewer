# 4742 — `displayed_values` takes the field tree's names, and makes text only for a script it runs

Session 2565. Status: **accepted**. Review 2496's B01; the owner's A1744; ADRs 1604, 4693; ISO
32000-2 Table 199.

## Context

`ViewState::displayed_values` answered Table 199's `/F` for several fields at once and took their
names as text, so viewer-core's `geometry::displayed` and `as_displayed` wrote out every formatted
field's qualified name on every repaint, and the call looked each up by comparing that text with the
table's links: on B01's chain, `d²/2` partial names a page.

## Decision

`displayed_values` takes `&QualifiedName`s and finds each by `FieldTable::widgets_of`, which climbs
two names only to the link they share. The name's text is made inside the branch that runs a format
script — `event.target` names the field, so the script is told it — and nowhere else.
`displayed_value(&str)`, a single question, parses its text as §12.7.4.2 spells it.

## Consequences

A page none of whose fields runs a format script makes no name text at all; one whose fields each
state `AFNumber_Format` (a `Site::Library` call) makes none either.
