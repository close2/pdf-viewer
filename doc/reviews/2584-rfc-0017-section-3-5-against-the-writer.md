# 2584 — RFC 0017 section 3.5 against the XPS writer as it is

2026-12-07, `pdf-viewer-lane5` on main at `80cace3f7`. Section 3.5 states ISO 32000-2's imaging model in
ECMA-388 construct by construct; it was written as a plan (ADRs 4421 to 4426) and the writer has since
been built and corrected by ADRs 4469 to 4848. This review reads each row against
`crates/print-job/src/xps/classify.rs` (which row a construct is) and the writers (`write.rs`,
`runs.rs`, `gradient.rs`, `mesh.rs`, `figures.rs`, `native.rs`, `passthrough.rs`), and names what
is written: markup, a region (`Construct`, the oracle's pixels, ADR 4427), or the whole page as one
raster. A region is exact by construction; what it costs is the spool and the text layer.

## Rows that are right

| row | what the writer does | held by |
|---|---|---|
| fill, nonzero and even-odd | `<Path>` with `FillRule`; a subpath that collapses under the job's pixels is its §10.7.4 marks (ADR 4781); no segment of no length is stated (ADR 4809) | 4421, 4781, 4809; `rendering_rules.rs` |
| clip and text clip | a `<Canvas>` per link of the clip chain, rectangle runs merged (ADR 4472); past 16 canvases `NestedTooDeep` | 4423, 4472; `read_back.rs` |
| stroke width, caps, dashes | the pen; a dash array drawing no dash is `DegenerateDashes`, a dash past ±10¹² in thicknesses `PastTheLimits` (ADR 4805) | 4423, 4805; `rendering_rules.rs` |
| function-based shading | `Construct::Shading`'s region (ADRs 4701, 4847) | `function_shading.rs` |
| tiling patterns | the cells the interpretation replayed, as commands; a tiling-filled glyph is its tiles (ADR 4837) | 4837 |
| constant alpha | `Opacity` on the element | 4425 |
| isolated, non-knockout `Normal` group | `<Canvas Opacity>`, written even at 1; a clipped alpha-is-shape group with an element outside its clip is `AlphaIsShapeClipped` (ADRs 4450, 4469) | 4425, 4469 |
| alpha soft mask without `/TR` | `OpacityMask` with a `VisualBrush` of the mask's commands | 4425 |
| blend modes, knockout groups | regions (`BlendMode`, `Knockout`); a knockout shape outside a knockout group is drawn as its object | 4425 |
| halftones | not sent | — |
| spot colours | the alternate the oracle drew | 4426 |

## Rows that are stale

| row | the RFC says | the writer does |
|---|---|---|
| zero-width line | a path one device pixel thick, constructed | `ThinnestLine`'s region for a width of zero or a line thinner than a pixel |
| miter limit | `StrokeMiterLimit`, `Bevel`, or the oracle's outline filled where both occur | the first two; mixed mitres are `MitreLimit`'s region |
| solid colour | sRGB alone | sRGB, or under `--native-colour` the colour's own profile as `ContextColor` (ADRs 4625 to 4627, 4705); a run's colour stays sRGB (ADR 4725) |
| image | a PNG at native resolution capped at the job's | the oracle's reduction where finer than the job (ADR 4471); the document's own JPEG where asked and it qualifies (ADR 4493) |
| image, `/Interpolate false`, magnified | the PNG enlarged by a whole factor | the pixels the oracle draws by §10.7.4's centres, at whole job pixels, under the image's square as a clip (ADR 4470); an image on the device's grid is `DeviceGridImage`'s region |
| glyphs, fill | runs over a rebuilt font | runs in a solid colour (ADRs 4422, 4477 to 4480, 4784, 4838); a shaded glyph is its path with the brush beside a run with no `Fill` (ADR 4877) |
| Type 3 glyphs | the commands in a `<Canvas>` | the commands as elements; a glyph of one fill is a glyph of a run (ADR 4570) |
| axial shading | ADR 4424, 1/255 a channel; no `Extend` a clip to the band | ADR 4509: at most 100 stops within a quarter level, else `GradientStops`; an end not extended is a transparent stop |
| radial shading | equal radii and different centres is fallback | a cone, or equal radii, is `Construct::Shading` (ADR 4509) |
| meshes | flat triangles subdivided under a per-element bound | linear brushes on an aliased `VisualBrush` canvas (ADR 4702), patches tessellated at the job's pixels (ADR 4703), three-coloured triangles as bands (ADR 4846), within the page's element count (ADR 4878); an alpha that varies is the region (ADR 4845) |
| non-isolated group | the same canvas, constructed | `NonIsolatedGroup`'s region: ADR 4425 point 2 was not built |
| luminosity mask, mask with `/TR` | an `ImageBrush` mask, constructed | `MaskNotAlpha`'s region, also for an alpha mask that carries a luminance or a black stage of the list's soft mask: ADR 4425 point 3 was not built |
| blending colour space | the group's region | a group's region; a page-level blending space, grey curve or colour cube is the whole page |
| overprint | the region | a command in the `Overprint` mode is its region; a page whose list overprints is the whole page |
| transfer functions | colours rewritten where every mark is opaque, else the page | the whole page, always: the condition was not built |

## Constructs the section omits

- **Stroke adjustment** (§10.7.5): `StrokeAdjustment`'s region.
- **A shading as a stroke's paint**, a shading with `/Background` or `/AntiAlias`, one that paints
  nothing: `Construct::Shading`'s region.
- **Coordinates and counts past Table 18–1** — ±10¹², 100 000 points a geometry, a page's 1 000 000
  elements: `PastTheLimits` for the command, the whole page past the element count (ADRs 4805, 4878).
- **Separations and press conversion** (§8.6.6.4, §14.11.5): the whole page (`Separation`).
- **A page whose regions cover more than half of it**: one raster (ADR 4427 point 1).
- **Annotations' appearance forms** (§12.5.5): drawn into the list by the interpretation, with
  Table 167's print flag decided; the writer sees their commands, and no row is theirs.
- **The page's boundaries and ticket**: `ContentBox` and the print pair (ADRs 4807, 4839), one
  shared empty ticket (ADR 4806), resources and fonts (ADR 4811).

## Constructs printed wrong, and fixed here

1. **A shaded glyph printed nothing on Windows** (CI run 47771875350: none of 1 389 inked pixels).
   ADR 4877; `gradients.rs`, failed first.
2. **Bands of one triangle could leave a pixel no band's.** Neighbouring bands computed their shared
   crossing from different endpoints; ADR 4878 point 4; `meshes.rs`, failed first at 237 levels.

No construct is silently dropped: every command the classification does not admit is a named region,
and an unknown one is `Unknown`'s.
