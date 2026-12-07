# 4958 — A typed value and a retyped note state their language where the text is

Session 2594. Status: **accepted**, built in `pdf-model` (`view::writing`, `pdfua::spoken`).
Context: ADR 4941's "What is not here"; ISO 32000-2 §14.9.2.1 and §14.9.2.3; ISO 14289-1
section 7.2.

## Reading

ISO 14289-1 section 7.2: "Changes in natural language shall be declared." §14.9.2.1 gives three
places a language is specified below the catalog: a structure element's `/Lang`, which "shall
apply to any content within content streams enclosed or referenced by the respective structure
elements, to any ActualText, Alt, or E properties"; a marked-content sequence "that \[is] not in
the structure hierarchy" with a `Span` tag and a `/Lang` property; and a text string's escape.
§14.9.2.3 orders them: within a structure element, "a language specification for a nested
structure element or marked-content sequence" overrides the element's.

A field's value a person typed is drawn by the widget's appearance stream, which the widget's
`Form` element references; a producer's free text a person retyped is drawn by its new appearance;
a producer's text note's retyped `/Contents` is shown in a popup and drawn by nothing.

## Decision

Only in a document claiming ISO 14289, where the host stated a language (ADR 4957) and the
annotation's text inherits another or none (`pdfua::spoken`: its element's `/Lang`, its ancestors',
the catalog's):

1. **A typed field value and a retyped free text**: the appearance the save writes is wrapped in
   `/Span <</Lang (tag)>> BDC … EMC`, outside §12.7.4.3's `/Tx` sequence, which stays whole. The
   sequence carries no `/MCID`, so the producer's element and the structure tree are untouched.
2. **A retyped producer's note** (either subtype): the producer's element states `/Lang` where it
   holds that annotation alone — its `/K` the one object reference, and no `/Alt`, `/ActualText` or
   `/E` of its own — because then every text §14.9.2.1 makes the entry the language of is the
   person's.

Tests: `pdfua::tests::a_typed_field_value_states_its_language_around_its_appearance`,
`…_note_states_its_language_on_an_element_it_holds_alone`, `…_free_text_states_its_language_
around_its_appearance`; each failed with the decision disabled.

## Cost, and what is not done

- **The field's `/V` states no language.** §7.9.2.2.2's escape carries a two-letter language and
  territory and not every BCP 47 tag, and `/V` is data a submission (§12.7.6.2) and a script read
  byte for byte; an escape there would change what the form submits.
- **A retyped note's `/Contents` under an element that holds more than the note** keeps the
  element's language: stating it there would mislabel the producer's other text. A free text's
  appearance still states the change; a text note's popup text does not.
- A document that claims no part gets neither: §14.9.2 makes the specification optional, and it
  is ISO 14289 that makes a change a requirement.
