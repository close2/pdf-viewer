# 4840 — A brush is stated from the list's shading in its element's space

Session 2579. Status: **accepted**. Corrects ADRs 4509, 4702, 4703 and 4746's composition. ADRs
4428, 4747; ISO 32000-2 §8.7.2; ECMA-388 section 13.

## Context

`pdf_render::Shading::transform` "maps the shading's own coordinates into the space the command is
drawn in", and the oracle reads that as the list's space: `render-cpu` places a shading with the
page's transform alone, and the interpretation sets it to the pattern matrix composed with the page's
base, the same for a glyph and for a path under any `cm` — §8.7.2: "independent of the transformation
in effect at the time the pattern is used". The XPS writer read it as the command's path space: its
gradient and mesh brushes composed the shading with the command's transform, and its reader undid
the same composition. So check 3's read-back was exact while the package itself placed every brush
under a non-identity command transform by that transform once more. CI's `pattern-text.pdf` was a
line whose gradient started at x = 1 800 points, its glyphs transparent: its text extracted and the
whole page's similarity held, so the CI loop passed it. mupdf, drawing the package as evidence of
ECMA-388's reading and not as a definition, painted no pixel of the line; with this change, the
line's green-to-blue ramp from x = 72 to 330 points.

## Decision

1. **The writer carries a list's shading into the element's space** (`markup::in_element_space`):
   section 13 defines a brush "relative to a coordinate space", the space of the element it fills,
   `RenderTransform` included, so a path's brush is the shading moved by the inverse of the path's
   transform and a run's by the inverse of the run's `RenderTransform`; the brush writers keep their
   convention and are handed the moved shading. A singular transform is `Construct::Shading`'s region.
2. **The reader reads a brush into the list's space**: an axial gradient's points taken through the
   element's transform with the shading at the identity, a radial one's brush `Transform` followed by
   the element's, a mesh's triangles under the element's transform, and a run's brush shared by its
   glyphs as it is.
3. **Check 3's read-back cannot see a convention the writer and reader share**, so the tests read
   the markup's own numbers (`gradients.rs` `a_brush_is_stated_in_its_elements_space_from_the_lists_shading`,
   failed first: a path's brush at the list's (30, 50) rather than the path's (10, 15)), and
   `printed_check` fails a page given a `TEXT` line that inks under half the pixels the original inks
   — evidence, as its similarity bound is, and the check CI's `pattern-text.pdf` now makes.
