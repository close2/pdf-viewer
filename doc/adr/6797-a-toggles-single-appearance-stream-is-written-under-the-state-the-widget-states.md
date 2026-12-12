# 6797 — A toggle's single appearance stream is written under the state the widget states

Session 2824. Status: **accepted**. Context: ADR 2319 (a push button's single stream, whose refusal
of the toggle half this replaces), ADR 0955, ADR 3340, ADR 3461, `doc/questions/A48`, the
relocation amendment in `doc/scope-ratifications.md`. Clauses: ISO 32000-2 §12.5.2 (Table 166),
§12.5.5, §12.7.4.1, §12.7.5.2.3, §12.7.5.2.4; ISO 19005-2 and ISO 19005-4 section 6.3.3. Code:
`crates/pdf-archive-convert/src/sites.rs` (`toggle_state`, `AppearanceStates::wrapped`),
`rewrite/appearance_states.rs`. Tests: `tests/archive/toggle_streams.rs`.

## Context

Both parts' section 6.3.3 require a button widget's `N` to be a subdictionary of appearance states.
ADR 2319 wrapped a push button's single stream and refused a check box's or a radio button's,
because there a state's name is the field's value and the file stated no appearance for a value.
Isartor `6-3-4-t01-fail-f`, the last refusal on its route (ADR 6773), is a check box stating
`/V /on` and `/AS /on` over one `N` stream.

## The reading

§12.5.5 draws a single stream whatever state the annotation is in. §12.7.5.2.3 makes the off
state's appearance optional, makes `/V` the name that selects the appearance, and makes `/AS` win
where the two differ. So where the widget states its state, a subdictionary holding the producer's
stream under that name, selected by that `/AS`, draws on the page exactly what was drawn. No name is
chosen and no mark is invented. The producer's appearance moves under a name the file already
states, which is the relocation amendment's two-part test: a clause asks for the move, and the
clauses fix everything a reader sees.

ADR 2319's objection was that the one name says which value the field has. That holds only where
the conversion picks the name. Where the file names it, the subdictionary restates the file.

## Decision

- **The state is the widget's own `/AS`**, a name. Where the widget states none, it is the `/V` the
  widget holds itself, the value of a field that is this widget alone (§12.7.4.1), and the `/AS`
  naming it is written as Table 166 requires.
- **A `/V` inherited from a parent names no state of this widget's.** §12.7.5.2.4 gives each radio
  button widget an on state of its own, and the parent's value names one of them. That kid keeps
  the refusal, in a sentence that now names both ways a widget can state its state.
- An `/AS` of `Off` is written as it is: §12.7.5.2.3 stores the off appearance under that name.
- `Stated`, under `NormalAppearanceFromState` and the row's existing sentence. The shapes the row
  splits into for a configuration are unchanged.

## Consequences

Re-run over round 2817's census sources: of the four refused on this row, one reached the toggle
half. Isartor `6-3-4-t01-fail-f` is now written at 2b and at 4. Our validator holds both, and veraPDF
1.30.3 passes both. So does a copy with its `/AS` taken out, written through the `/V` route. The
other three stay refused for a subdictionary stating no `/AS` (two Isartor `6-5-3-t04` files and one
PDF/UA-2 attachment file), unchanged. What would reopen it: a clause or resolution that makes a
toggle's appearance state something other than its `/AS` or its own value.
