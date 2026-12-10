# 6125 — An additional action under a key its holder does not define is removed at no cost

Session 2740. Status: **accepted**, built. Context: ISO 19005-2 section 6.5.2, ISO 19005-4 section
6.6.3; ISO 32000-2 §12.6.3 and Tables 197 to 200, §12.7.4.1; ADRs 1175, 6101; round record 2740.

## Context

`actions/no-additional-actions-dictionary` stopped twelve sources alone, each asking for
`--authorise interactive-behaviour`. The round was asked what each `/AA` is and does, and whether
its removal can lose nothing, for example where its actions can never fire in a conforming reader.

## What the clause says a key is

§12.6.3 gives one table of trigger keys per kind of holder. Table 197 gives an annotation `E`, `X`,
`D`, `U`, `PO`, `PC`, `PV` and `PI`, plus `Fo` and `Bl` for widget annotations only. Table 198 gives
a page `O` and `C`. Table 199 gives a field `K`, `F`, `V` and `C`. Table 200 gives the catalog `WC`,
`WS`, `DS`, `WP` and `DP`. A key outside its holder's table names no event, so no conforming reader
performs the action under it.

The twelve sources, read one by one:

| shape | sources | fires? |
|---|---|---|
| a widget's `/E`, `/Fo` or `/PI` (a `GoTo`) | 7 | yes, Table 197 |
| a page's `/O` (a `GoTo`) | 2 | yes, Table 198 |
| a page's `/X` (`6-6-3-t01-pass-c`) | 1 | no |
| a catalog's `/Bl /D /E /Fo /U /X` (`6-6-3-t01-pass-d`) | 1 | no |
| a non-widget field's `/E` (`6-4-1-t01-pass-b`) | 1 | no |

A `GoTo` that fires changes the view, so it is a behaviour, and its removal is the loss as before.

## Decision

`actions::fires_at` reads the four tables. A widget is read with Table 199 as well, because
§12.7.4.1 may merge a field into it and the holder does not say whether it did. An outline item has
no `/AA` in Table 151, so nothing under one fires. The walk records whether any key it takes from a
forbidden `/AA`, or trims from a restricted one at part 4, fires at its holder.
`actions::met_by_triggers_that_never_fire` makes both entry rows `Mechanical(AdditionalActionsRemoved)`
where none does. The removal and the report's list of entries are the same either way.

**One key that fires keeps the loss**, and so does an `/AA` that is not a dictionary. The reading is
the walk's own record rather than the validator's places, because the validator names a catalog's
`/AA` by the file and not by an object.

## Consequences

Three sources moved: `6-4-1-t01-pass-b` at 2b, 2u and 2a, and `6-6-3-t01-pass-c` and `-pass-d` at
2b and 2u. Our read-back and veraPDF pass every output. None of the seven part-4 sources of the
restricted row moved, because each trims a page's own `/O` or `/C`.
`doc/pdf-a-conversion-limits.md` section 3.3 and the §12.6.3 ledger note name the case.
