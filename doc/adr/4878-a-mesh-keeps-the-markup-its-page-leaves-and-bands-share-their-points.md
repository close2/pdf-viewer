# 4878 — A mesh keeps the markup its page leaves it, and bands share their points to the bit

Session 2584. Status: **accepted**. Replaces ADR 4702 point 4's tenth of a page; corrects ADR
4846's band construction; ADRs 4709, 4427, 4845. ECMA-388 sections 18.1.7 and 18.2 (Table 18–1);
ISO 32000-2 §8.7.4.5.5 to §8.7.4.5.8.

## Context

`MOST_MESH_ELEMENTS` was 100 000, "a tenth of section 18.2's 1 000 000 per page … A choice, not a
derivation" (ADR 4702 point 4). ADR 4846 made a three-coloured triangle about a thousand bands of
six elements whatever its size, so a mesh of some seventeen strongly coloured triangles passed the
tenth and became the oracle's region, on a page that held a million.

Two things bound a mesh's markup, and neither is a tenth:

- **The consumer's.** Table 18–1's "Total number of elements per page", 1 000 000, is what a
  consumer "SHOULD be able to process" [S11.8], and past its limits it "MUST instantiate an error
  condition" [M11.5]. That is a page's count, shared by everything on the page.
- **The spool's.** ADR 4709 holds the package as written to `--max-spool` (512 MB by default) and
  refuses a job past it, naming the bytes its regions carry. A page's million elements of bands is
  about 80 bytes an element before the package's deflate, well inside it; the spool is the job's
  budget and stays the job's, counted once, on the package.

## Decision

1. **A mesh may take the page's whole count**: `MOST_MESH_ELEMENTS` is Table 18–1's 1 000 000,
   since a mesh past it is markup no page holds; past it the mesh is its region, as before.
2. **A page that passes the count gives up its largest meshes.** The writer writes the page; where
   its elements pass 1 000 000 and its meshes carry the excess, the meshes are taken largest first
   until the rest holds, each becomes its region (`Construct::Shading`), and the page is written
   again. Each mesh then keeps what the rest of its page leaves it. Where the page passes the count
   without its meshes, or its regions then cover more than half of it, the page is one raster
   (ADR 4427 point 1), as before.
3. **No coarser band.** ADR 4846's bands spend ADR 4509's quarter level, which with section 15.2's
   half level at a stop is all of the level check 3 allows; a band twice as wide prints a colour past
   it. So a mesh past its budget is the region, never coarser bands.
4. **A band's points are computed on the triangle's own edges.** `within_band` clipped against the
   band's lower edge and then against its upper edge on the clipped polygon, so a crossing two
   neighbouring bands share was computed from different endpoints and differed by a unit in the last
   place (91.125 against 91.12501). Section 18.1.7 asks for no gap only between shapes "that share
   the same device coordinates for the end-points" [S11.5]; on the aliased canvas a pixel centre
   between the two was no band's — a white pixel in a forty-triangle mesh, read back 237 levels off
   (`meshes.rs`, failed first). Every crossing is now computed once from the triangle's own corners,
   so neighbours share it to the bit.
5. **The reader holds a band's corners to their own rounding**: within a ten-thousandth of the
   brush's ends, or eight units in the last place of the largest coordinate over the band's length,
   whichever is wider, since a band a fraction of a unit long in a triangle's corner is off its ends
   by its points' rounding alone.

## Consequences

Large strongly coloured meshes are markup up to a page's count. A page of several large meshes
loses its largest to regions rather than all of them. Triangles of one mesh meet along their shared
sides with T-junctions — each side cut at its own triangle's band crossings — which [S11.5] does not
cover; a pixel centre on such a side within a unit in the last place of both is the remaining risk,
and check 3's read-back is where it would show.
