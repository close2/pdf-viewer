# 2377 — Measurement and geospatial features audited against §12.9 and §12.10

A read-only round on main at `0554e750a`, worked in the worktree `pdf-viewer-audit3`. It built
nothing. It audited §12.9's measuring (viewport selection, Table 267's conversions, §12.9.2's
number-format walk) and §12.10's geospatial reading (`/GCS` and `/DCS` by WKT and EPSG, the
`/GPTS`–`/LPTS` registration, `/PCSM`, datum shifts and prime meridians, `/PDU`, `/PtData`).
It also checked what the viewer writes for a person. The review is
`doc/reviews/2377-measurement-and-geospatial-audit.md`. Its findings are in
`doc/reviews/2377-measurement-and-geospatial-audit/findings.json`: 7 findings, 0 high, 4 medium
and 3 low.

- **M02.** A geographic map across the antimeridian reads its midpoint as longitude 0, with a
  departure of zero.
- **M03.** A Paris or Ferro longitude is written as if counted from Greenwich.
- **M01.** A carry across number-format units is lost ("2 ft 12 in").
- **M05.** A map states no distance and no area, although `/PDU` names units for both.
- **M04, M06, M07.** Low: datum identity by spelling refuses the clause's own NAD83; `/PtData`
  is half read; two comments narrate history.

A Sonnet subagent took the census of the projection tests. Every method with a worked example in
Guidance Note 7-2 is tested against the printed numbers in both directions, and no number
differs. Reviews 2239 and 2271 were checked for overlap and nothing was filed again. No owner
question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
