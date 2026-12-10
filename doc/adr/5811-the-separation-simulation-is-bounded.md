# 5811 — §10.8.3's simulation combines at most 32 colourants, each entry parsed once and unsimulated

Session 2700. Status: **accepted** and **built**. Context: ISO 32000-2 §8.6.6.4, §8.6.6.5,
§10.8.3, Annex C, CLAUDE.md principle 3; review 2495 finding L06, review 2498's R01.
Code: `crates/pdf-colour/src/colour/separation.rs` (`nchannel_separations`,
`MAX_SIMULATED_COLOURANTS`, `is_special`).
Tests: `pdf-model` `colour_suite` `spot_colourants::an_nchannel_past_the_simulations_bound_is_drawn_through_its_alternate`,
`spot_colourants::a_colorants_entry_whose_alternate_is_special_is_not_separated`.

## Context

Under `Separations::Simulated` every `/Colorants` entry was parsed under the simulation, once per
name naming it, and its alternate may be a `DeviceN` that fans out again: K^4 parses within
`MAX_DEPTH`.

## Decision

1. **An `NChannel` space naming more than 32 colourants is not simulated**; it keeps its tint
   transform, as a space whose §8.6.6.5 conditions fail does, so no picture is lost. Annex C
   records 32 as earlier versions' recommendation; this version states none, and the figure is
   this reader's.
2. **Each entry is parsed once per distinct name, under `Separations::Alternate`**: an entry is
   one `Separation` space, and nothing in it is simulated.
3. **An entry whose alternate is a special family reverts the space** (§8.6.6.4: the alternate
   "may not be another special colour space"), as a missing entry does (ADR 1338). Outside the
   simulation a `Separation` with a special alternate is parsed as before: whether it is refused
   is review 2333's K04.
