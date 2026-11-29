# 3975 — An intent's missing table falls back to the perceptual one first

Session 2351. Status: **accepted**. Context: review 2344 finding I05; ADR 2757; ISO 32000-2
§8.6.5.8, §10.3.1; ICC.1:2022 clause 8.10.2 and Annex G (cited, not quoted, ADR 0187).

`Profile::route` and `Profile::inverse_for` sent an intent whose tag the profile does not state to
the colorimetric table (`A2B1`, `B2A1`), and grounded that in §8.6.5.8's sentence for an intent a
processor "does not recognise". That sentence is about an unrecognised name. Saturation is
recognised, and §10.3.1 hands CIE-to-CIE conversion to the ICC specification, whose clause 8.10.2
orders the tags for a designated intent: the intent's own `AToB`/`BToA` tag (step b), then
`AToB0`/`BToA0` (step c), then the tone curves and colourants (step d). A profile with `A2B0` and
`A2B1` but no `A2B2` drew Saturation through `A2B1`.

**Decision.** Saturation takes its own table, then the perceptual one, then the colorimetric one;
Perceptual takes its own, then the colorimetric one; a tag this reader cannot parse is passed over
as an absent one is (step a's words for a tag whose element the CMM does not support). Step d is
the colorimetric route wherever a profile states neither table, since `Profile::parse` already
builds it from the curves and colourants then.

**A choice**: a profile stating `A2B1` without `A2B0` answers Perceptual and Saturation with
`A2B1`. Clause 8.10.2 has no step for it, and Annex G requires `A2B0` of every profile carrying the
others, so the profile is outside what the clauses describe; the table it does state is the one
answer that draws its colours.

Tests: `icc::stage_tests::a_missing_intent_table_falls_back_to_the_perceptual_one`,
`a_missing_intent_from_cie_table_falls_back_to_the_perceptual_one`.
