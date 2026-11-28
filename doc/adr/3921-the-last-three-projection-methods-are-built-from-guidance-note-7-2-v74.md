# 3921 — The last three projection methods are built from Guidance Note 7-2 v74, whose numbering the tree now cites

Session 2305. Status: **accepted** and built in `crates/pdf-model/src/geospatial/`. Context: A1095,
A1114 (the July 2026 revision placed at `doc/IOGP-373-07-02-2026-07-v74.pdf`), ADRs 3823, 3922 to
3924, `doc/todo/79`.

## Decision

The three methods the September 2019 revision has no section for are built from v74's own sections,
each with its formulas in both directions and its worked example as the test's expected value:

| method | EPSG | v74 section | example, test |
|---|---|---|---|
| Lambert Conic Conformal (1SP variant B) | 1102 | 3.4.1.3 | LTF2004(C), EPSG 9549, to the printed millimetre |
| Azimuthal Equidistant | 1125 | 3.6.3.3 | WGS 84 / Equi7 Europe, EPSG 27704, to the printed millimetre; Karney 2013's Tables 2 to 6 for the geodesic problems the section names (ADR 3922) |
| Local Orthographic | 1130 | 3.6.6 | its printed parameters (the section names no system), and EPSG 10622 to a decimetre (ADR 3923) |

Variant B's latitude of natural origin (8801) and latitude of false origin (8821) both appeared to
the parameter readers as an origin latitude; for this method alone the natural origin's latitude is
read as `Parameters::parallel_1`, the cone's one standard parallel (`n = sin φO`), by code in
`epsg::projected` and by code or name in `system`'s WKT reader. With them ADR 3823's command counts
no carried projected system whose method is unbuilt, and §12.10.4 is `implemented`.

**v74 is the revision the tree reads.** `doc/md/IOGP-373-07-02.md` is v74 as `tools/spec-md.py`
extracts it (the conversion used for the 2019 text; the 2019 extraction is kept beside it as
`IOGP-373-07-02-2019-09.md`). v74 renumbers every section — the conics are 3.4, the cylindricals
3.5, the azimuthals 3.6, the rest 3.7; the Helmert family moved from 4.2 to 4.3, the geocentric
methods from 4.3.1 to 4.4 — so every citation in `geospatial/`, `viewer-core`'s measuring test and
`tools/epsg-table.py` was renumbered by title, the mapping being the two tables of contents matched.

## What changed between the revisions, for the methods already built

Section by section (whitespace, Greek and page breaks normalised): no formula a built method
evaluates changed. What did:

- 3.4.1.1 (LCC 2SP), 3.4.3 (Albers), 3.4.4 (Bonne): the reverse now *states* that for a negative n
  (Bonne: negative φO) both arguments of θ′'s `atan2` are reversed. The tree already read the
  sections so; the comments now quote the rule. New examples: LCC 2SP's
  southern Vicgrid66 (EPSG 3110) and Albers' Great Lakes (3174) and southern GRS 1967 Modified
  example — Albers had none in 2019 — each now a test.
- 3.6.1.1 (Oblique Stereographic): the conformal longitude is restated as `δΛ`, equivalent; the
  reverse example's input is now the forward's own (196105.283, 557057.739), and the test follows.
- 4.1.1: `q` is corrected to 0.937549875 (2019 printed 0.937546077 in one place); its latitude is
  printed 0.939151102, read in ADR 3924.
- 3.5.4.2 (Laborde) writes its false easting and northing as `EC`, `NC`: notation only. 3.4.1.6
  (Michigan)'s example longitude label is corrected to west, which the test already used. Mercator
  variant C's code moved from 1044 to 1108 (not carried by the table). France geocentric
  interpolation (4.5.6) is restated; the tree does not evaluate it.
- Every example restates its ellipsoid with more digits; no value changed.

## Consequences

The list of `doc/todo/79` is done. A method a later Dataset adds is refused by its number and name
as before, and comes back as a new entry of that list.
