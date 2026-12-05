# 4665 — A print sends `DeviceCMYK` under the output intent the oracle drew it through

Session 2554. Status: **accepted**. Builds ADR 4621 under ADRs 4618 and 4625; ISO 32000-2
§8.6.5.6, §10.4.2.5, §14.11.5 (Table 401); ECMA-388 sections 15.1.8 and 15.2.

## Context

ADR 4621 point 2 sends a `DeviceCMYK` colour's four components under "the output intent's"
`/DestOutputProfile`. A document can state several: §14.11.5 lets the catalog and a page each hold
"an array of output intent dictionaries, each describing the colour reproduction characteristics
of a possible output device", and its NOTE 1 declines to choose between them: "The choice of which
output intent to use in a given workflow is outside the scope of ISO 32000-2 and therefore PDF
intentionally does not include a selector for choosing a particular output intent from within the
PDF file." The clause binds one thing, once a processor respects output intents at all: "when
processing a page that has an associated (page-level) output intent, that page-level output intent
shall be used."

This tree already chose, for drawing: `pdf_model::output_intent::selected` takes the page's array
where the page has one (the `shall`), else the catalog's, and in either the first intent whose
profile parses (NOTE 1 leaves the choice open, and the first is the one choice that needs no other
information). The oracle draws `DeviceCMYK` through that intent's profile where it has four
components (`content::colour::device_cmyk_at`).

## Decision

1. **The intent a print sends under is the one the oracle drew through**, the interpreter's own
   `output_intent`, and no second selection is made. The spool states a colour and check 3 reads it
   back through the oracle's conversion (ADR 4626); an intent other than the one drawn would print
   a colour the screen never showed, and a print-only choice among intents NOTE 1 leaves open would
   be a second answer to one question. The page-level `shall` binds both alike.
2. **Only a four-component intent is a route.** An 'RGB ' or 'GRAY' intent says nothing about
   `DeviceCMYK` (the oracle draws it by §10.4.2.5 there), so such a colour is neither marked nor
   counted, as with no intent. A page-level intent with no parseable profile is still the page's
   intent, so the catalog's is not borrowed (`selected`'s rule), and the colour stays sRGB.
3. **The mark is ADR 4625's**, under the same conditions and counts: a `DeviceCMYK` source under a
   CMYK intent is marked with the intent's profile wherever an `ICCBased` one would be, and counted
   by the same first failing reason where it would not. Inside an `ICCBased` CMYK group §11.7.2
   makes `DeviceCMYK` the group's space, which is `blending_space`, as before.
4. **The intent's profile keeps its bytes** (`icc::Profile::with_source`, shared with the decoded
   stream), as an `ICCBased` space's do; the document memo keeps the parsed intent across pages, so
   one decoded profile stays held while the document is open, outside the memo's byte charge, as
   ADR 4625 point 2's already do.
5. **`DefaultCMYK` needs nothing here** (ADR 4621 point 1): §8.6.5.6 resolves the family to the
   default's `ICCBased` space at the selection, which ADR 4625 marks under the default's profile.

## Consequences

A PDF/X page prints its process colours as themselves under its press's profile, on the writer's
version 2 rule ([M8.58], ADR 4625 point 3): a version 4 press profile stays sRGB, counted
`ProfileVersion`. `tests/colour_suite`'s `print_colour_marks` holds the catalog and page homes, the
`DefaultCMYK` case and the case with no intent; `print-windows`' `devicecmyk-intent` and
`defaultcmyk-colour` fixtures carry them to Windows.
