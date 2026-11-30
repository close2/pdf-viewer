# 4091 — Every projection method Guidance Note 7-2 v74 prints formulas for is built, and two codes are excluded by name

Session 2414. Status: **accepted** and built in `crates/pdf-model/src/geospatial/`. Context: review
2391 findings Y02 and Y15, A1095, ADRs 3823, 3921, 4092 to 4094.

## Context

§12.10.4's `/WKT` names a projection method, and the row was closed on the denominator "every method
a carried EPSG projected system states". A WKT string can name any method, and Guidance Note 7-2 v74
prints formulas, and for most a worked example, for six that no carried system states and that the
program refused: Mercator (variant C) 1108 (section 3.5.1), Equidistant Conic 1119 (3.4.5), Pseudo
Plate Carrée 9825 (3.5.5.2), Vertical Perspective 9838 and its orthographic case 9839 (3.6.4.2-3),
and Orthographic 9840 (3.6.5). ADR 3921's "a method a later Dataset adds" did not cover them: they are
in the current Dataset and the current Note.

## Decision

The six are built from their v74 sections in both directions and read by EPSG identifier and by
name, from a WKT string and from the carried table's method mapping:

| method | EPSG | section | test |
|---|---|---|---|
| Mercator (variant C) | 1108 | 3.5.1 | its printed example, to the cent and 0.001″ |
| Equidistant Conic | 1119 | 3.4.5 | its printed example, by identifier and by ESRI's `Equidistant_Conic`; the southern mirror by hand |
| Pseudo Plate Carrée | 9825 | 3.5.5.2 | none printed: `X = λ`, `Y = φ` by hand, in degrees and radians, and the round trip |
| Vertical Perspective | 9838 | 3.6.4.2 | its printed U, V, W, E, N at the point's 73 m; at `h = 0` the origin by hand and the round trip |
| Vertical Perspective (orthographic case) | 9839 | 3.6.4.3 | its printed E, N at 73 m; the round trip at `h = 0` |
| Orthographic | 9840 | 3.6.5 | its printed example both ways, by identifier and by ESRI's name, and its printed final iterate |

The ESRI names `Equidistant_Conic` and `Orthographic` are read because the name table compares
names with case and punctuation removed, and these normalise to the Dataset's own names. ESRI may
evaluate its `Orthographic` on a sphere; a string that means that is read on its ellipsoid here, which
is the Dataset's method of that name. The Pseudo Plate Carrée's coordinates are angles, so its system
unit is read from an `ANGLEUNIT` (or the older form's `UNIT`) and a system stating none, or a length,
is refused rather than assumed.

Two codes stay refused, each by its number and its name, decided on 2026-11-30:

- **9814**, the Swiss oblique Mercator. The Note names it only in a footnote to section 3.5.4.1, as
  Bolliger's formulas, which it does not print, "replaced by method 9815" in the Dataset since 1997.
  Evaluating 9815 for it would be the Note's approximation, not its method.
- **9821**, Lambert Azimuthal Equal Area (Spherical) under its deprecated code. The Note does not name
  it; the Dataset's three conversions stating it point to an outside "information source for
  equations", with "spherical" parameters (8828, 8829) the replacing method 1027 does not use, and no
  carried system states it.

The Dataset's other conversion methods that no reader evaluates — 1068, 1104, 9602, 9659, 9836, 9837,
9843, 9844 — are axis, unit and coordinate-type conversions, not map projections, and a projected
system's `/WKT` does not name them as its method.

**Reopened when** the Note prints formulas for either code, or a document or a carried system states
one.

## Consequences

§12.10.4 is `implemented` on the denominator "every method the Note prints formulas for", the two
exclusions named in its row. A method a later Dataset or Note adds comes back as ADR 3921 says.
`Method` and `Parameters` are public and grew (six variants; `viewpoint_height`); no crate outside
`pdf-model` names either.
