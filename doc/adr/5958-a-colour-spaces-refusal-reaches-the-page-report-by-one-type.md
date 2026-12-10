# 5958 — A colour space's refusal reaches the page's report as one type, its bound as a cut

Session 2719. Status: **accepted** and **built**. Context: ISO 32000-2 §8.6.5.5 (Table 65's
`/Alternate` and `/N`), §8.6.6.4, §8.6.6.5; CLAUDE.md principles 1 and 3; review 2495 finding L08;
`doc/questions/A1746`; ADR 5753. Code: `crates/pdf-colour/src/refusal.rs` (`Refusal`, `Refused`,
`Fallback`, `Refusals`), `crates/pdf-colour/src/icc.rs` (`Overrun`, `Profile::parse_reporting`, the
four `colour/icc-*` bounds), `crates/pdf-colour/src/function.rs` (`FunctionError::Cut`),
`crates/pdf-colour/src/colour.rs` (`Reading::reporting_to`), `crates/pdf-model/src/content/colour.rs`
(`set_colour_space`), `crates/pdf-model/src/content/report.rs` (`Unsupported::ColourSpace`),
`crates/pdf-archive/src/repairs.rs` (`CUTS`). Tests: `pdf-model` `syntax_suite`
`hostile_functions::a_profile_refused_at_its_table_bound_is_reported_with_its_alternate`,
`a_tint_transform_refused_at_the_function_budget_is_reported_by_its_bound`.

## Context

`Profile::parse` returned `None` alike for its size, tag, table and curve bounds, for a
version-5 header off D50 and for a shape it does not read; the space then took Table 65's
`/Alternate` or `/N`'s device space and the page reported itself complete. A tint transform
refused by the function budget was dropped by `.ok()?`, and the interpreter noted the space as
`Unsupported::Shading`, naming neither the bound nor that it was a colour space. A reader of the
report could not tell a hostile file from a feature this reader lacks.

## Decision

1. **One reason type, `pdf_colour::refusal::Refusal`**: what was refused (a profile, a tint
   transform), the bound's stable name where a bound refused it and `None` where the file states
   what this reader does not read, and what stood in (`/Alternate`, `/N`'s device space, or the
   space refused whole). Built where the colour layer refuses, carried unchanged into
   `Unsupported::ColourSpace`, worded by `viewer-core`.
2. **A bound is a cut on the document's channel**, as A1746 made every bound: the profile's four
   bounds are declared as `colour/icc-profile-bytes`, `-tags`, `-clut-entries` and `-curve-points`,
   recorded at the profile's stream, and listed in the validator's `CUTS`. The function budget's
   up-front refusal of a `/Functions` array wider than what is left is a cut now as well, and
   `FunctionError::Cut` carries the bound out. A tone curve past its bound still reads as the
   identity and is a cut without a refusal.
3. **The reason travels on the `Reading`**, which every recursive parse already threads, as a
   shared sink the interpreter supplies for a `CS`/`cs` parse and drains after it. The parse keeps
   returning only the space; the report's set keeps one entry per resource and reason.

## Consequences

- `Unsupported::Shading` no longer stands for a colour space.
- **A profile this reader does not support is not reported**, only one a bound refused. Table 65
  makes `/Alternate`, or `/N`'s device space, the space "used in case the one specified in the
  stream data is not supported", so a page drawn through it is drawn as specified; the owner's
  `icc_alternate_range_spec_audit` holds such a page complete, and it stays so. A bound is
  different: the profile was supported and this reader stopped reading it. `Refusal::bound` is
  therefore always named for a profile, and `None` only for a tint transform this reader does not
  build, where the space is refused whole and `DeviceGray` drawn.
- Left: an image's or a shading's colour space parses without a sink, so its refusals are still
  cut-only; the type 4 program's instruction bound (L05) refuses as `Malformed` with no bound class.
