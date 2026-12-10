# 6009 — An image's and a shading's colour space report their refusals as a `cs` operand's do

Session 2725. Status: **accepted** and **built**. Context: ISO 32000-2 §8.9.5.1 Table 87, §8.7.4.3
Table 77, §8.6.5.5, §8.6.6.4; CLAUDE.md principle 1; review 2495 finding L08; ADR 5958, which left
this. Code: `crates/pdf-colour/src/colour/conversion.rs` (`Conversion::parse_space_reporting`),
`crates/pdf-colour/src/shading.rs` (`Shaded::refused`, `ShadingError::ColourSpace`,
`Cache::space_of`), `crates/pdf-model/src/content/image.rs` (`image_reports`),
`crates/pdf-model/src/content/document_memo.rs` (`ImageReports`),
`crates/pdf-model/src/content/colour.rs` (`note_refused_space`), the shading sites in
`content/pattern.rs`, `content/pattern/colouring.rs`, `content/pattern/shading.rs`. Tests:
`pdf-model` `syntax_suite` `hostile_functions::an_images_profile_refused_at_its_bound_is_reported_with_its_alternate`,
`a_shadings_profile_refused_at_its_bound_is_reported_with_its_alternate`,
`a_shading_whose_space_is_refused_whole_is_reported_as_a_colour_space`.

## Context

ADR 5958 carried the colour layer's `Refusal` from a `cs` operand's parse to
`Unsupported::ColourSpace`. An image's and a shading's `/ColorSpace` were parsed without the
sink, so a profile a bound stopped there was a cut alone, and a shading whose space was refused
whole was `Unsupported::Shading` "unsupported /ColorSpace", naming neither the bound nor the
space.

## Decision

1. **A shading's space is parsed with a sink** (`Conversion::parse_space_reporting`) in
   `shading::Cache` and in the uncached `build`; what it refused leaves on `Shaded::refused`, and
   the cache keeps it beside the space and the built shading, so a second build reports what the
   first did. A space refused whole is `ShadingError::ColourSpace` with the refusals.
2. **An image's refusals are one of its reports**: `image_reports` parses its `/ColorSpace`
   against the resources' entry under a plain reading with a sink. What is refused is a function
   of the objects, not of the intent or group painted into, so it is held in the open document's
   memo beside the other reports and costs one parse per image per document there.
3. Both are noted by `note_refused_space` as `Unsupported::ColourSpace`, under the resource name
   where the entry is one and otherwise under the holder's name.

## Consequences

- An inline image's space (`inline_image.rs`) is still parsed without a sink, and is left.
