# 3895 — Spot planes are set only beside a press, and the matte route is removed

Session 2298. Status: **accepted and built** in `pdf-render` (`DisplayList::set_spot_planes`,
`separation`), `render-cpu`, `render-raster` (`finish`), `pdf-model` (`content::separate`) and
`viewer-confined` (the display list's codec). Answers record 2289's question; amends ADR 1329 and
completes ADR 3857. Clauses: ISO 32000-2 §10.8.3, §11.7.3, §11.7.4.2.

## The callers

`separation::matte` and `separation::resolve_over_device` were called by `render-cpu`'s and
`render-raster`'s finishing pass for a list carrying spot planes with neither §11.4.7's pair nor
ADR 3857's press conversion. The one interpreter route that sets spot planes on a list of one or
three components (`pdf_model::content::separate`, `ProcessPlanes::Own`) sets the press conversion
first and gives the separation up if it cannot; the pair route sets `set_separated`. So no
document reached the matte route: only the codec's round-trip test and `separation`'s own unit
tests built such a list, and a hostile worker's message could.

## Decision

1. `DisplayList::set_spot_planes` takes the press conversion with the separation, so the state is
   not constructible; `matte` and `resolve_over_device` and the backends' branch for them are gone,
   and `resolve` is the one route for steps b) to d).
2. The codec refuses a page whose shape carries spot planes and no press conversion
   (`ProtocolError::Unbuildable`), as it refuses a companion list stating a space.
3. The tests: `separation`'s matte test is held by `a_half_covered_pixel_prints_on_the_matte`, and
   its device-colour multiply by `a_full_spot_multiplies_the_process_colour` and
   `an_unpainted_pixel_is_left_alone`, each on `resolve`; the codec's three ways out are tested
   with the press conversion, with and without the spot planes, and the refusal is tested.
