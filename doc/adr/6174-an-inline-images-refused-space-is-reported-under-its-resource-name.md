# 6174 — An inline image's refused space is reported under its resource name

Session 2746. Status: **accepted** and **built**. Context: ISO 32000-2 §8.9.7, Table 91, Table 92;
review 2495 finding L08; ADR 6009, which left this. Code: `crates/pdf-model/src/inline_image.rs`
(`Scan::colour_space_resource`, `expand_names`), `crates/pdf-model/src/content/image.rs`
(`draw_image`), `crates/pdf-model/src/content/colour.rs` (`note_refused_image_space`,
`note_refused_named`), `content/run/xobject_ops.rs`. Test: `pdf-model` `syntax_suite`
`hostile_functions::an_inline_images_profile_refused_at_its_bound_is_reported_with_its_alternate`.

## Context

ADR 6009 left "an inline image's space … parsed without a sink". Re-verified on this base, the
refusal was carried — `draw_image` reaches `image_reports` for an inline image as for an `XObject`
— but under `<inline>'s /ColorSpace`: `expand_names` puts the resource's entry in place of the
name `/CS` gave, so `note_refused_space` found no name to report. ADR 6009 section 3 names a
refusal by its resource where the entry is one. Plant: `BI … /CS /Cs1 ID … EI` over a profile
refused at `MAX_CLUT` reported nothing under `/Cs1`.

## Decision

1. `scan` answers the name `/CS` gave where it named a found entry of the resources' `/ColorSpace`
   subdictionary (`Scan::colour_space_resource`), since the dictionary no longer states it.
2. `draw_image` takes that name beside its label, and an image's refusals are noted under it;
   an image `XObject` passes none and is named from its own dictionary as before.

## Consequences

- `Scan` gains a public field (fuzz checked). A device name or an array keeps the label's form.
