# 4781 — A fill of no area is written as the pixels the oracle paints

Session 2572. Status: **accepted**. ADRs 2330, 4422, 4428; review 2572 finding 1.

## Context

ISO 32000-2 §10.7.4 paints every device pixel a shape touches, and `pdf_render::collapsed` reads it,
with §8.5.3.3.1, as the device pixels under a subpath that encloses no area: `x y w 0 re f` is how
documents rule a table, and the oracle draws the rule. ECMA-388 section 18.1.4 says the opposite of
the same shape: "By definition, a shape with an area width of 0 (that is, no included area) does not
touch or cover any pixel centers." The writer wrote the subpath as it stands, so a consumer that
follows clause 18 printed no rule, and check 3 could not see it: it renders the read-back with the
oracle, which paints the collapsed figure again. Section 18's "Producers MUST generate `OpenXPS`
Documents that can be accurately rendered by following the rules described in this clause" [M11.1]
is the clause the package broke.

## Decision

A fill whose path has a collapsed subpath under the job's pixels is written as two `<Path>`
elements with the command's paint, opacity and transform: the subpaths that enclose an area under
the command's rule, and `pdf_render::split_collapsed_fill`'s marks — one device pixel thick, as long
as the subpath — under the non-zero rule (`xps::figures::filled`). The marks are the oracle's own,
so the read-back still draws within the level, and no figure of the package encloses no area.

## Cost

The mark is a pixel of the job's resolution, not the printer's: a 150 dpi job prints a 600 dpi
printer's rule four device pixels thick. That is the width the oracle drew and check 3 compares, and
it is visible where the alternative is nothing. A path drawn twice that collapses is written inline
each time rather than shared (section 14.2), since its figures depend on its placement.
