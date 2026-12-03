# 4342 — A stored value whose appearance shows no text is constructed from `/V`, and said

Session 2506. Status: **accepted**, built. Builds ADR 4338 point 3. Context: Table 224's
`NeedAppearances` row; `appearance::regenerates`; `CLAUDE.md`'s robustness question.

## Context

ISO 32000-2 §12.7.3, Table 224, of `NeedAppearances`: "A PDF writer shall include this key, with a
value of true , if it has not provided appearance streams for all visible widget annotations present
in the document." `appearance::regenerates` constructs a text or choice widget's appearance when the
flag is true or when this program replaced the value. A file whose writer stored `/V`, left the flag
out, and stored a stream that shows none of the value printed that field blank, silently: the
defect `doc/rfc/0017` §0 records in three other readers. The fixture
`a_stored_value_over_an_empty_tx_sequence_is_repaired_and_named` measured it before this decision:
check 1 found `printed: ""`, `verdict: Missing`.

## Decision

1. `appearance::repairs` asks, where `regenerates` said no: a widget of a text or choice field, the
   value the file's own (`FieldValue::Stored`), a `/V` that is a non-empty string or a non-empty
   array, and a stream that shows no text where §12.7.4.3 puts the value. Then the stream is spliced
   exactly as the flag would have had it (`appearance::regenerate`).
2. **The questions go cheapest first** (ADR 4341 point 5), because they are asked of every
   stored widget appearance on every page. A stream `/AS` selected from Table 170's state
   subdictionary is a button's (§12.7.5.2.3, §12.7.5.2.4) and is never asked. Then come the
   widget's own `/FT` and `/V`, then the stream. Only last is the `/Parent` chain walked for the
   inherited `/FT` and `/V`, and a chain that returns on itself is no hierarchy.
3. **"Shows no text" is read off the operators, and only certainty repairs.** Inside the stream's
   `/Tx` marked-content sequence where it has one, over the whole stream where it has none, any of
   `Tj`, `TJ`, `'`, `"` (§9.4.3) or a `Do`, which may show text of its own, is text, and the stream is
   left as stored. A stream that shows text other than the value is ADR 4338 point 5's, drawn as it
   is and named by check 1.
4. **Never silent.** The page carries `Unsupported::AppearanceRepaired` with the widget's object, and
   the viewer words it "an annotation (object *n*) was drawn from its field's value instead of its
   appearance: …"; a printed page puts its page number before it (ADR 4343).

## Consequences

- A stream that hides the value behind a `Do` of an empty form is not repaired; check 1 then names
  the field as printed without its value, so the case is said, not lost.
- The corpus's classification names the repair the file's (`whose_defect`).
