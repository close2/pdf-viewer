//! §8.7.4.5.5 to §8.7.4.5.8's mesh shadings as triangles each filled by ECMA-388's
//! `LinearGradientBrush` (section 13.5) or a solid colour, inside a `VisualBrush` whose canvas is
//! drawn without anti-aliasing (ADRs 4702 to 4704).
//!
//! # Why a triangle is a linear gradient
//!
//! §8.7.4.5.5 interpolates linearly within a triangle, so the value it interpolates is an affine
//! function of position. Where a mesh states a `/Function`, that value is one parameter `t`, and
//! the colour is the function of it: every line of constant `t` across a triangle is parallel to
//! every other, which is exactly a linear gradient brush whose offsets are `t` (section 18.3.2
//! step 8 colours a point by "the closest point on the line" between its start and end points).
//! The brush's stops are the mesh's ramp, re-stopped once for the whole mesh within
//! [`STOP_TOLERANCE`] as an axial shading's are (ADR 4509), so the bound is that module's.
//!
//! Where the mesh states colours instead, each channel is its own affine function, and a linear
//! brush states the three only where they vary along one direction: where the triangle's colours
//! lie on one line in colour space. A triangle whose colours lie on a line within
//! [`STOP_TOLERANCE`] is written as a two-stop brush along it; one that does not is cut into four
//! by its edges' midpoints — whose colours are the same affine function's, so the cut changes
//! nothing the clause states — until each piece does. The residual off a line halves with each
//! cut, so the cutting ends; the job's [`MOST_MESH_ELEMENTS`] says where it must have ended.
//!
//! # Why the canvas is aliased
//!
//! The oracle colours a pixel from the triangle containing its centre, and a mesh has no seams:
//! two triangles sharing an edge share every pixel along it between them (`pdf_render`'s
//! `MeshRaster`). Triangles written as anti-aliased paths would each cover an edge pixel in part,
//! and the two partial covers compose to less than one — a seam on every edge. Section 10.2's
//! `RenderOptions.EdgeMode="Aliased"` asks a consumer to "render the contents of the `<Canvas>` and
//! all child and descendant elements without performing anti-aliasing", section 18.1.4 [S11.3] to
//! "turn on each pixel whose center (at x+0.5) is covered by the shape", and section 18.1.7 [S11.5]
//! that "abutting shapes that share the same device coordinates for the end-points ... SHOULD be
//! rendered without overlap and without gaps": the oracle's own rule, stated. The shape the
//! shading fills keeps its anti-aliased edge, since the triangles are the fill of a `VisualBrush`
//! on the shading's own path, as they are the paint of the oracle's.
//!
//! # Patches
//!
//! A type 6 or 7 patch is a mapping, not a polygon, and the oracle tessellates it where it knows
//! the device's pixels (`PatchMesh::tessellate`, ADR 1217). The writer knows the job's pixels and
//! asks the same question, so the triangles written are the ones the oracle drew (ADR 4703).

use std::fmt::Write as _;

use pdf_render::{Color, Corners, Point, Ramp, Shading, ShadingKind, Transform, Triangle};

use super::classify::Construct;
use super::gradient::{self, Brush, STOP_TOLERANCE, Written};
use super::markup::{self, representable};

/// The most elements one mesh may add to its page: a tenth of section 18.2's 1 000 000 elements per
/// page, so that a page of ten such meshes stays a page of markup. Past it the mesh is the
/// oracle's region (ADR 4702 point 4).
pub(crate) const MOST_MESH_ELEMENTS: usize = 100_000;

/// How many times a triangle may be cut into four: past it the colours are not near enough a line
/// for any piece the job's pixels resolve, and the bound above has long been spent.
const DEEPEST_CUT: u32 = 12;

/// The elements a path filled by a solid colour adds.
const SOLID_ELEMENTS: usize = 1;

/// The elements a path filled by a linear gradient adds before its stops: the path, its fill
/// property, the brush and its stops property.
const GRADIENT_ELEMENTS: usize = 4;

/// The brush that fills a path, drawn under `command`, with the mesh `shading`; `device` maps the
/// list's space onto the job's pixels, where a patch's fineness is decided.
pub(crate) fn brush(
    shading: &Shading,
    command: Transform,
    device: Transform,
) -> Result<Brush, Construct> {
    let ShadingKind::Mesh {
        triangles,
        patches,
        ramp,
    } = shading.kind.as_ref()
    else {
        return Err(Construct::Shading);
    };
    let onto_list = shading.transform.then(command);
    let tessellated;
    let triangles: &[Triangle] = match patches {
        Some(mesh) => {
            tessellated = mesh.tessellate(onto_list.then(device));
            &tessellated
        }
        None => triangles,
    };
    let undo = command.invert().ok_or(Construct::Shading)?;
    let alpha = one_alpha(triangles, ramp.as_ref())?;
    let ramp_stops = match ramp {
        Some(ramp) => Some(gradient::stops(ramp, (0.0, 1.0), (true, true), false)?.0),
        None => None,
    };
    let mut canvas = MeshCanvas {
        onto_list,
        undo,
        ramp: ramp.as_ref().zip(ramp_stops.as_deref()),
        out: String::new(),
        elements: 0,
        bounds: None,
    };
    for triangle in triangles {
        canvas.triangle(triangle, 0)?;
    }
    let Some([x0, y0, x1, y1]) = canvas.bounds.filter(|[x0, y0, x1, y1]| x1 > x0 && y1 > y0) else {
        return Err(Construct::Shading);
    };
    let (width, height) = (x1 - x0, y1 - y0);
    if ![width, height].into_iter().all(representable) {
        return Err(Construct::Shading);
    }
    let box_ = format!("{x0},{y0},{width},{height}");
    let markup = format!(
        "<Path.Fill><VisualBrush Viewbox=\"{box_}\" ViewboxUnits=\"Absolute\" Viewport=\"{box_}\" \
         ViewportUnits=\"Absolute\" TileMode=\"None\"><VisualBrush.Visual>\
         <Canvas RenderOptions.EdgeMode=\"Aliased\">{}</Canvas></VisualBrush.Visual></VisualBrush>\
         </Path.Fill>",
        canvas.out
    );
    Ok(Brush {
        markup,
        alpha,
        // The fill property, the brush, its visual property and the canvas.
        elements: canvas.elements.saturating_add(4),
    })
}

/// The mesh's one alpha, which crosses as the path's `Opacity`: every corner colour's and every
/// stop's of a ramp a corner names, exactly. A mesh whose alpha varies is the oracle's region, as
/// a ramp's is (`super::gradient`'s module comment).
fn one_alpha(triangles: &[Triangle], ramp: Option<&Ramp>) -> Result<f32, Construct> {
    let mut alpha: Option<f32> = None;
    let mut agree = |value: f32| -> bool {
        if let Some(held) = alpha {
            return held.to_bits() == value.to_bits();
        }
        alpha = Some(value);
        true
    };
    let mut parametric = false;
    for triangle in triangles {
        match triangle.corners {
            Corners::Colours(colours) => {
                if !colours.iter().all(|colour| agree(colour.a)) {
                    return Err(Construct::Shading);
                }
            }
            Corners::Parameters(_) => parametric = true,
        }
    }
    if parametric {
        let ramp = ramp.ok_or(Construct::Shading)?;
        if !ramp.stops.iter().all(|stop| agree(stop.colour.a)) {
            return Err(Construct::Shading);
        }
    }
    alpha
        .filter(|alpha| (0.0..=1.0).contains(alpha))
        .ok_or(Construct::Shading)
}

/// The triangles written so far, and what they need to be written.
struct MeshCanvas<'a> {
    /// The mesh's coordinates onto the list's space.
    onto_list: Transform,
    /// The list's space onto the path's own, where the markup states its points.
    undo: Transform,
    /// The mesh's ramp and its stops as written, where it has a `/Function`.
    ramp: Option<(&'a Ramp, &'a [Written])>,
    out: String,
    elements: usize,
    /// The path-space box of every point written, as `[x0, y0, x1, y1]`.
    bounds: Option<[f32; 4]>,
}

impl MeshCanvas<'_> {
    /// Writes `triangle`, cut `depth` times already.
    fn triangle(&mut self, triangle: &Triangle, depth: u32) -> Result<(), Construct> {
        let list = triangle.points.map(|point| self.onto_list.apply(point));
        let [a, b, c] = list;
        let area = (b.x - a.x).mul_add(c.y - a.y, -((c.x - a.x) * (b.y - a.y)));
        if !area.is_finite() {
            return Err(Construct::Shading);
        }
        // Collinear corners cover no pixel centre, and the oracle paints nothing for them.
        if area == 0.0 {
            return Ok(());
        }
        match triangle.corners {
            Corners::Parameters(values) => {
                let (ramp, stops) = self.ramp.ok_or(Construct::Shading)?;
                if values
                    .iter()
                    .all(|value| value.to_bits() == values[0].to_bits())
                {
                    return self.solid(list, ramp.colour_at(values[0]));
                }
                self.gradient(list, values, area, stops)
            }
            Corners::Colours(colours) => match on_a_line(colours) {
                Some(Line::Point(colour)) => self.solid(list, colour),
                Some(Line::Between { from, to, at }) => {
                    let stops = [
                        Written {
                            offset: 0.0,
                            colour: from,
                            opaque: true,
                        },
                        Written {
                            offset: 1.0,
                            colour: to,
                            opaque: true,
                        },
                    ];
                    self.gradient(list, at, area, &stops)
                }
                None if depth < DEEPEST_CUT => {
                    for piece in quarters(triangle.points, colours) {
                        self.triangle(&piece, depth.saturating_add(1))?;
                    }
                    Ok(())
                }
                None => Err(Construct::Shading),
            },
        }
    }

    fn solid(&mut self, list: [Point; 3], colour: Color) -> Result<(), Construct> {
        self.spend(SOLID_ELEMENTS)?;
        let data = self.data(list)?;
        // Opaque: the mesh's one alpha is the path's `Opacity`.
        let (fill, _) = markup::colour(Color { a: 1.0, ..colour });
        let _ = write!(self.out, "<Path Data=\"{data}\" Fill=\"{fill}\"/>");
        Ok(())
    }

    /// A triangle whose offsets at its corners are `values`, `area` twice its signed area in the
    /// list's space: the brush's line runs along the gradient of the affine function taking those
    /// values, measured in the list's space as section 18.3.2 step 8 measures it, from where the
    /// function is 0 to where it is 1.
    fn gradient(
        &mut self,
        list: [Point; 3],
        values: [f32; 3],
        area: f32,
        stops: &[Written],
    ) -> Result<(), Construct> {
        self.spend(GRADIENT_ELEMENTS.saturating_add(stops.len()))?;
        let [a, b, c] = list;
        let [ta, tb, tc] = values;
        let (dt1, dt2) = (tb - ta, tc - ta);
        let along = Point::new(
            dt1.mul_add(c.y - a.y, -(dt2 * (b.y - a.y))) / area,
            dt2.mul_add(b.x - a.x, -(dt1 * (c.x - a.x))) / area,
        );
        let length = along.x.mul_add(along.x, along.y * along.y);
        if !(length.is_finite() && length > 0.0) {
            return Err(Construct::Shading);
        }
        // The step that raises the function by one: `along` over its squared length.
        let step = Point::new(along.x / length, along.y / length);
        let start = Point::new((-ta).mul_add(step.x, a.x), (-ta).mul_add(step.y, a.y));
        let end = Point::new(start.x + step.x, start.y + step.y);
        let (from, to) = (self.undo.apply(start), self.undo.apply(end));
        if from == to || ![from.x, from.y, to.x, to.y].into_iter().all(representable) {
            return Err(Construct::Shading);
        }
        let data = self.data(list)?;
        let _ = write!(
            self.out,
            "<Path Data=\"{data}\"><Path.Fill><LinearGradientBrush MappingMode=\"Absolute\" \
             StartPoint=\"{},{}\" EndPoint=\"{},{}\" SpreadMethod=\"Pad\" \
             ColorInterpolationMode=\"SRgbLinearInterpolation\"><LinearGradientBrush.GradientStops>",
            from.x, from.y, to.x, to.y
        );
        gradient::write_stops(&mut self.out, stops);
        self.out.push_str(
            "</LinearGradientBrush.GradientStops></LinearGradientBrush></Path.Fill></Path>",
        );
        Ok(())
    }

    fn spend(&mut self, elements: usize) -> Result<(), Construct> {
        self.elements = self.elements.saturating_add(elements);
        if self.elements > MOST_MESH_ELEMENTS {
            return Err(Construct::Shading);
        }
        Ok(())
    }

    /// The triangle's geometry in the path's own space, its points added to the box.
    fn data(&mut self, list: [Point; 3]) -> Result<String, Construct> {
        let [a, b, c] = list.map(|point| self.undo.apply(point));
        for point in [a, b, c] {
            if !(representable(point.x) && representable(point.y)) {
                return Err(Construct::Shading);
            }
            let [x0, y0, x1, y1] = self
                .bounds
                .get_or_insert([point.x, point.y, point.x, point.y]);
            *x0 = x0.min(point.x);
            *y0 = y0.min(point.y);
            *x1 = x1.max(point.x);
            *y1 = y1.max(point.y);
        }
        Ok(format!(
            "M{},{} L{},{} L{},{} Z",
            a.x, a.y, b.x, b.y, c.x, c.y
        ))
    }
}

/// Where three corner colours lie, as far as a linear brush is concerned.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Line {
    /// All three within [`STOP_TOLERANCE`] of one colour.
    Point(Color),
    /// Each within [`STOP_TOLERANCE`] of the segment from `from` to `to`, at `at` along it.
    Between {
        from: Color,
        to: Color,
        at: [f32; 3],
    },
}

/// The line the corners' colours lie on, or `None` where none passes within [`STOP_TOLERANCE`]
/// of all three.
///
/// The segment's ends are the two corners farthest apart in their largest channel; the third is
/// placed at its nearest point of the segment and held to the tolerance in every channel. The
/// colour the brush paints is then within the tolerance of the clause's at each corner, and so,
/// both being affine across the triangle, everywhere in it.
fn on_a_line(colours: [Color; 3]) -> Option<Line> {
    let channels = |colour: Color| [colour.r, colour.g, colour.b];
    let apart = |i: usize, j: usize| {
        let (p, q) = (channels(colours[i]), channels(colours[j]));
        (0..3).map(|k| (p[k] - q[k]).abs()).fold(0.0_f32, f32::max)
    };
    let pairs = [(0, 1, 2), (0, 2, 1), (1, 2, 0)];
    let (from, to, other) = pairs
        .into_iter()
        .max_by(|x, y| apart(x.0, x.1).total_cmp(&apart(y.0, y.1)))?;
    if apart(from, to) <= STOP_TOLERANCE && apart(from, other) <= STOP_TOLERANCE {
        return Some(Line::Point(colours[from]));
    }
    let (p, q, r) = (
        channels(colours[from]),
        channels(colours[to]),
        channels(colours[other]),
    );
    let span: [f32; 3] = std::array::from_fn(|k| q[k] - p[k]);
    let length = span.iter().map(|d| d * d).sum::<f32>();
    if !(length.is_finite() && length > 0.0) {
        return None;
    }
    let at_other = ((0..3).map(|k| (r[k] - p[k]) * span[k]).sum::<f32>() / length).clamp(0.0, 1.0);
    let near = (0..3).all(|k| (at_other.mul_add(span[k], p[k]) - r[k]).abs() <= STOP_TOLERANCE);
    if !near {
        return None;
    }
    let mut at = [0.0_f32; 3];
    at[to] = 1.0;
    at[other] = at_other;
    Some(Line::Between {
        from: colours[from],
        to: colours[to],
        at,
    })
}

/// The four triangles a triangle's edges' midpoints cut it into, each corner's colour the
/// triangle's own affine function there.
fn quarters(points: [Point; 3], colours: [Color; 3]) -> [Triangle; 4] {
    let mid = |i: usize, j: usize| {
        (
            Point::new(
                f32::midpoint(points[i].x, points[j].x),
                f32::midpoint(points[i].y, points[j].y),
            ),
            Color {
                r: f32::midpoint(colours[i].r, colours[j].r),
                g: f32::midpoint(colours[i].g, colours[j].g),
                b: f32::midpoint(colours[i].b, colours[j].b),
                a: colours[i].a,
            },
        )
    };
    let (ab, ab_colour) = mid(0, 1);
    let (bc, bc_colour) = mid(1, 2);
    let (ca, ca_colour) = mid(2, 0);
    let piece = |points: [Point; 3], colours: [Color; 3]| Triangle {
        points,
        corners: Corners::Colours(colours),
    };
    [
        piece([points[0], ab, ca], [colours[0], ab_colour, ca_colour]),
        piece([ab, points[1], bc], [ab_colour, colours[1], bc_colour]),
        piece([ca, bc, points[2]], [ca_colour, bc_colour, colours[2]]),
        piece([ab, bc, ca], [ab_colour, bc_colour, ca_colour]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grey(value: f32) -> Color {
        Color::grey(value)
    }

    #[test]
    fn three_greys_lie_on_a_line_and_three_primaries_do_not() {
        let Some(Line::Between { at, .. }) = on_a_line([grey(0.0), grey(1.0), grey(0.25)]) else {
            panic!("three greys are on the grey axis");
        };
        assert_eq!(at, [0.0, 1.0, 0.25]);
        let primaries = [
            Color::rgba(1.0, 0.0, 0.0, 1.0),
            Color::rgba(0.0, 1.0, 0.0, 1.0),
            Color::rgba(0.0, 0.0, 1.0, 1.0),
        ];
        assert_eq!(on_a_line(primaries), None);
        assert_eq!(
            on_a_line([grey(0.5); 3]),
            Some(Line::Point(grey(0.5))),
            "one colour is a point"
        );
    }

    /// A quarter's corners are the parent's affine colour at them, so a cut states nothing new.
    #[test]
    fn a_cut_keeps_the_affine_colour() {
        let points = [
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(0.0, 4.0),
        ];
        let colours = [grey(0.0), grey(1.0), grey(0.5)];
        let [first, ..] = quarters(points, colours);
        let Corners::Colours([_, ab, ca]) = first.corners else {
            panic!("a colour triangle cuts into colour triangles");
        };
        assert_eq!((ab.r, ca.r), (0.5, 0.25));
    }
}
