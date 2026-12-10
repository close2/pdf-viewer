# 5869 — Table 117's CIDToGIDMap is answered by its removal, where every CID selects the same glyph

Session 2708. Status: **accepted**.
Context: ISO 32000-1:2008 9.7.4.1 Table 117 and 9.7.4.2; ISO 32000-2 §9.7.4.2; ISO 19005-2 section
6.2.11.2; ADR 5823 (the row, waiting for this answer); ADR 3446 (the CID-keyed rewrite).

## Context

ADR 5823 wrote `fonts/cid-to-gid-map-only-on-embedded-type2` and kept it out of the tree: with it,
three part 2 conversions (`cid_keyed_by_map`, `type1_under_cid_font`, `cut_program`) turned into
refusals, because the decision table had no answer for the row. Read in this round, they were two
different things:

- `cid_keyed_by_map` and `type1_under_cid_font`: the *source* fails the row (a `CIDFontType0`
  stating a map stream, and one stating `/Identity`), `decide` had no remedy, and its catch-all
  refused.
- `cut_program`: the source meets the row. Under the `as-shown` profile the substitution writes a
  Type 1 face of the machine's into the cut Type 2 `CIDFont`, which makes it a `CIDFontType0`, and
  `fonts/cid-to-gid-map-present`'s rewrite then wrote `/Identity` into it anyway. The conversion
  broke the row and the output check caught it.

## Decision

1. **A remedy, `Rewrite::CidToGidMapRemoved` (`cid-to-gid-map-removed`), mechanical**, which removes
   the entry wherever what every CID selects is the same without it:
   - a `CIDFontType0` whose map is the name `Identity`: `pdf_font`'s glyph selection reads it as it
     reads an absent entry (the charset of a CID-keyed CFF first, otherwise the CID as the glyph
     index, §9.7.4.2);
   - a `CIDFontType0` whose map is a stream, only where `fonts/cidfonttype0-glyphs-selected-by-cid`
     named the same font, so ADR 3446's rewrite writes the program CID-keyed with the map in its
     charset — or that row refuses the conversion;
   - a Type 2 `CIDFont` naming no program, whose map ISO 32000-2 §9.7.4.2 has a reader ignore —
     except where the substitution embeds a TrueType program in it, after which Table 117 permits
     the entry and the substitution's own map stands.
   Any other (a map stream on a `CIDFontType0` the CID-keyed rewrite does not take, a value that is
   neither name nor stream, a `CIDFont` written directly inside another object) is refused by name
   in `sites::cid_to_gid_maps_removed`.
2. **`fonts/cid-to-gid-map-present`'s rewrite writes `/Identity` only into a `CIDFont` that is still
   Type 2 as written**: one the substitution wrote as a `CIDFontType0` is no longer what the row asks
   about, and Table 117 forbids the entry there.
3. **The row lands with this** (the predicate, sentence and test ADR 5823 decision 1 wrote, unchanged),
   and the three tests pass unchanged.

## Consequences

A PDF/A-2 output no longer holds a `/CIDToGIDMap` outside an embedded Type 2 `CIDFont`. The rule binds
part 2 alone (ADR 5823), and the removal is the same at part 4, where nothing asks for it and nothing
is lost by it; it is only performed where the part 2 row failed, so part 4 conversions are unchanged.
