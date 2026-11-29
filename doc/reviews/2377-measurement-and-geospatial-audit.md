# 2377 — Measurement and geospatial features audited against §12.9 and §12.10

A read-only round over main at `0554e750a`, worked in the worktree `pdf-viewer-audit3`. It built
nothing and fixed nothing. It read `pdf-model`'s `measurement.rs` and `geospatial/` (`mod.rs`,
`registration.rs`, `system.rs`, `datum.rs`, `ellipsoid.rs`, the method list and the EPSG unit
reading), `viewer-core`'s `located.rs` and the measured-path query in `viewer/geometry.rs`,
`viewer-host`'s `measuring.rs` and `viewer-confined`'s measurement encoding. It read them against
ISO 32000-2 §12.9 (Tables 265 to 268, the §12.9.2 algorithm) and §12.10 (Tables 269 to 272) in
`doc/md/`, and against IOGP Guidance Note 7-2 for the projection methods. The findings are in
[`2377-measurement-and-geospatial-audit/findings.json`](2377-measurement-and-geospatial-audit/findings.json),
in review 2038's schema: **7 findings: 0 high, 4 medium, 3 low.**

Earlier work was checked so that none of it is filed again. Review 2239 (B01, the carry inside
one decimal unit; B02, the empty /RD; B03, the slope's axes) is fixed in the tree. Review 2271
(D01, EPSG by code; D02, /PDU unused) is answered by ADRs 3821 and 3799. M01 is the cross-unit
case that 2239-B01's fix did not reach.

## What holds

- **Viewport selection is §12.9.1's.** `Viewports::at` searches the `/VP` array in reverse, so
  the last viewport wins. Distances, paths, areas, angles and slopes all use the first point's
  viewport. Each point is taken along the measuring axes that the `/BBox` corner order sets
  before any quantity is computed.
- **Table 267's arithmetic is in the clause's order.** `/X`, `/Y` and `/CYX` are applied before
  the distance, area and angle functions. Distance, area and angle are refused where `/Y` is
  stated with no `/CYX`. Slope uses `/Y` over `/X` without `/CYX`, which the clause allows.
  `/T` starts from degrees.
- **Table 268's defaults are read as stated**, including `/RD`'s empty string, the `/D`
  defaults of 100 and 16, and `/O`'s prefix.
- **`/PCSM`'s layout** follows Errata Collection 3 Issue #534: twelve numbers in row order, with
  translation in elements 9 to 11. A geographic `/GCS` ignores the matrix, as the table says.
- **The projection methods match the Guidance Note's worked examples.** A Sonnet census
  checked every method's tests. Every method for which Guidance Note 7-2 prints an example is
  tested against those printed numbers, forward and inverse, with no number differing. Forward
  tolerances are 1.5 cm or tighter, and inverse tolerances are 0.001" or tighter, except
  Jamaica's inverse at 0.005". The Guidance Note prints no example for LCC West Orientated,
  Equidistant Cylindrical (Spherical) or the zoned Transverse Mercator. Those methods are
  tested by a round trip and a check of the formula by hand. Polyconic, Bonne, the
  Lambert cylindrical forms and spherical LAEA are tested against USGS PP 1395, the work the
  Guidance Note names for them. Tunisia Mining Grid's forward direction is tested by round
  trip only.
- **Units.** EPSG sexagesimal DMS is converted where it is read. WKT1 parameters use the base
  system's angular unit and the projected system's linear unit, which is ADR 1587's documented
  choice. ISO 19162 parameters use their own units.
- **Datum shifts** follow Guidance Note 7-2 section 4.4: geocentric conversion, then a Position
  Vector Helmert transformation, then the reverse conversion. Coordinate Frame parameters are
  negated, and prime meridians are added before the earth-centred step.

## Findings, in order of what a person reads

- **M02 (medium).** A geographic map that crosses the antimeridian is located through an affine
  map of raw degrees. Midway between longitudes 179 and -179 reads as 0°, and the departure
  shown beside it is zero.
- **M03 (medium).** A position on a Paris or Ferro system is written as "° E" counted from that
  meridian. On MGI (Ferro) with no `/DCS`, this is 17.7 degrees from the true longitude.
- **M01 (medium).** §12.9.2's walk does not carry a rounding into the units before it, so
  "2 ft 12 in" can appear. Float noise can also leave "528 ft 0 in" where the result is whole.
- **M05 (medium).** A geospatial viewport and a GEO annotation measure state no distance and no
  area. Table 269's `/PDU` names units "for user displays of positions, distances and areas".
- **M04 (low).** One datum spelled ESRI's way and the Dataset's way is treated as two datums. The
  clause's own NAD83 example, displayed in `/DCS` EPSG 4269, is refused.
- **M06 (low).** `/PtData` is flagged only in its dictionary form, its altitude is never shown,
  and the field's comment says it is not read when it is.
- **M07 (low).** Two comments in `measurement.rs` narrate the module's history.

## Fix groups, in order

1. **G2 the position a person reads**: M02, M03, M04.
2. **G1 the number format walk**: M01.
3. **G3 quantities on a map**: M05, M06. M05 is the larger build. It needs the geodesic inverse,
   now `pub(super)` in `projection/geodesic.rs`, and an ellipsoidal polygon area.
4. **G4 comments**: M07.

## Not read

Each projection's formulas, term by term. The census of worked-example tests stands in for
that reading. Also not read: `wkt.rs`'s tokenizer, `epsg/dataset.rs`'s rows, the bound-CRS
reader (`system.rs` 160 to 365), and the `viewer-ffi` and `viewer-ui` measuring surfaces.
