//! §8.7.4.5.5 to §8.7.4.5.8's mesh shadings as triangles and bands each filled by ECMA-388's
//! `LinearGradientBrush` (section 13.5) or a solid colour, inside a `VisualBrush` whose canvas is
//! drawn without anti-aliasing (ADRs 4702 to 4704 and 4846).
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
//! [`STOP_TOLERANCE`] is written as a two-stop brush along it.
//!
//! # Bands, for three colours off a line
//!
//! Section 17's composition is source-over alone, so no stack of brushes sums two directions of
//! change without averaging them: a triangle whose corners are red, green and blue has no exact
//! statement (ADR 4846). It is cut instead into bands across the direction `u` in which its
//! channels change least — the direction minimising the largest `|g · u|` over the channels'
//! gradients `g` — each band a two-stop brush along its own middle line, coloured by the clause's
//! function there. A point of a band is then off the clause's colour by at most half the band's
//! width times that rate, and holding the brush's ends to `0.0..=1.0` moves them toward colours
//! the triangle holds by at most as much again; bands `STOP_TOLERANCE / rate` wide spend the
//! tolerance exactly. Their number is the change across the triangle in quarter levels, whatever
//! its size — at most about a thousand for a triangle of primaries — where cutting by midpoints
//! grew as the square of the fineness. The job's [`MOST_MESH_ELEMENTS`] still says where a mesh
//! must have ended.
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

/// The most elements one mesh may add to its page: all of section 18.2's Table 18–1 "Total number
/// of elements per page", since a mesh past it is markup no page holds. Past it the mesh is the
/// oracle's region; a page whose meshes together pass it gives up its largest meshes as their
/// regions until it holds (`write`, ADR 4878, which replaces ADR 4702 point 4's tenth).
pub(crate) const MOST_MESH_ELEMENTS: usize = markup::MOST_ELEMENTS;

/// The elements a path filled by a solid colour adds.
const SOLID_ELEMENTS: usize = 1;

/// The elements a path filled by a linear gradient adds before its stops: the path, its fill
/// property, the brush and its stops property.
const GRADIENT_ELEMENTS: usize = 4;

/// The elements a band adds: [`GRADIENT_ELEMENTS`] and its two stops.
const BAND_ELEMENTS: usize = GRADIENT_ELEMENTS + 2;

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
    let mut canvas = MeshCanvas::new(onto_list, undo);
    canvas.ramp = ramp.as_ref().zip(ramp_stops.as_deref());
    for triangle in triangles {
        canvas.triangle(triangle)?;
    }
    canvas.finish(alpha)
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

/// The pieces written so far — triangles and their bands — and what they need to be written.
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
    /// An empty canvas whose pieces are stated in the list's space and written in the path's.
    fn new(onto_list: Transform, undo: Transform) -> Self {
        Self {
            onto_list,
            undo,
            ramp: None,
            out: String::new(),
            elements: 0,
            bounds: None,
        }
    }

    /// The `VisualBrush` whose aliased canvas holds every piece written, under the shading's one
    /// `alpha`.
    fn finish(self, alpha: f32) -> Result<Brush, Construct> {
        let Some([x0, y0, x1, y1]) = self.bounds.filter(|[x0, y0, x1, y1]| x1 > x0 && y1 > y0)
        else {
            return Err(Construct::Shading);
        };
        let (width, height) = (x1 - x0, y1 - y0);
        if ![width, height].into_iter().all(representable) {
            return Err(Construct::Shading);
        }
        let box_ = format!("{x0},{y0},{width},{height}");
        let markup = format!(
            "<VisualBrush Viewbox=\"{box_}\" ViewboxUnits=\"Absolute\" Viewport=\"{box_}\" \
             ViewportUnits=\"Absolute\" TileMode=\"None\"><VisualBrush.Visual>\
             <Canvas RenderOptions.EdgeMode=\"Aliased\">{}</Canvas></VisualBrush.Visual></VisualBrush>",
            self.out
        );
        Ok(Brush {
            markup,
            alpha,
            // The fill property, the brush, its visual property and the canvas.
            elements: self.elements.saturating_add(4),
        })
    }

    /// Writes `triangle`.
    fn triangle(&mut self, triangle: &Triangle) -> Result<(), Construct> {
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
                    return self.solid(&list, ramp.colour_at(values[0]));
                }
                self.gradient(list, values, area, stops)
            }
            Corners::Colours(colours) => match on_a_line(colours) {
                Some(Line::Point(colour)) => self.solid(&list, colour),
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
                None => self.bands(list, colours, area),
            },
        }
    }

    /// A colour triangle whose colours lie on no line, as bands across the direction its colour
    /// varies least in, each a two-stop brush along its own middle (the module's comment): every
    /// point is then within [`STOP_TOLERANCE`] of §8.7.4.5.5's colour.
    fn bands(&mut self, list: [Point; 3], colours: [Color; 3], area: f32) -> Result<(), Construct> {
        let gouraud = Gouraud::new(list, colours, area).ok_or(Construct::Shading)?;
        let (across, slope) = least_varying(&gouraud.gradients).ok_or(Construct::Shading)?;
        let along = Point::new(-across.y, across.x);
        let reach = |point: Point| dot(point, across);
        let (low, high) = list
            .iter()
            .map(|point| reach(*point))
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), s| {
                (low.min(s), high.max(s))
            });
        // Half the band's width times the slope across it is the most its middle differs from any
        // point of it, and the clamping of the ends at most as much again: so a width of
        // `STOP_TOLERANCE / slope` spends the tolerance exactly.
        let count = ((high - low) * slope / STOP_TOLERANCE).ceil().max(1.0);
        if !count.is_finite() {
            return Err(Construct::Shading);
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss,
            reason = "a positive whole number, held under the element bound before the cast"
        )]
        let count = count.min(MOST_MESH_ELEMENTS as f32) as usize;
        if count
            .saturating_mul(BAND_ELEMENTS)
            .saturating_add(self.elements)
            > MOST_MESH_ELEMENTS
        {
            return Err(Construct::Shading);
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "a count under the element bound"
        )]
        let width = (high - low) / count as f32;
        // The bands' edges, the last on the triangle's far reach exactly.
        #[expect(
            clippy::cast_precision_loss,
            reason = "an index under the element bound"
        )]
        let edges: Vec<f32> = (0..count)
            .map(|band| (band as f32).mul_add(width, low))
            .chain([high])
            .collect();
        for edge in edges.windows(2) {
            let (from, to) = (edge[0], edge[1]);
            let polygon = within_band(&list, across, from, to);
            if polygon.len() < 3 {
                continue;
            }
            let middle = f32::midpoint(from, to);
            let (least, most) = polygon
                .iter()
                .map(|point| dot(*point, along))
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), t| {
                    (low.min(t), high.max(t))
                });
            let at = |t: f32| {
                Point::new(
                    middle.mul_add(across.x, t * along.x),
                    middle.mul_add(across.y, t * along.y),
                )
            };
            let (start, end) = (at(least), at(most));
            if start == end {
                self.solid(&polygon, gouraud.clamped(start))?;
            } else {
                self.band(
                    &polygon,
                    (start, gouraud.clamped(start)),
                    (end, gouraud.clamped(end)),
                )?;
            }
        }
        Ok(())
    }

    /// A convex polygon of the list's space filled by a two-stop brush from `start` to `end`, each
    /// a point of the list's space and its colour; section 18.3.2 step 8 measures the brush in the
    /// list's space, where `end - start` is perpendicular to its lines of one colour.
    fn band(
        &mut self,
        polygon: &[Point],
        (start, from): (Point, Color),
        (end, to): (Point, Color),
    ) -> Result<(), Construct> {
        self.spend(BAND_ELEMENTS)?;
        let (start, end) = (self.undo.apply(start), self.undo.apply(end));
        if start == end
            || ![start.x, start.y, end.x, end.y]
                .into_iter()
                .all(representable)
        {
            return Err(Construct::Shading);
        }
        let data = self.data(polygon)?;
        let _ = write!(
            self.out,
            "<Path Data=\"{data}\"><Path.Fill><LinearGradientBrush MappingMode=\"Absolute\" \
             StartPoint=\"{},{}\" EndPoint=\"{},{}\" SpreadMethod=\"Pad\" \
             ColorInterpolationMode=\"SRgbLinearInterpolation\"><LinearGradientBrush.GradientStops>",
            start.x, start.y, end.x, end.y
        );
        let stop = |offset: f32, colour: Color| Written {
            offset,
            colour,
            opaque: true,
        };
        gradient::write_stops(&mut self.out, &[stop(0.0, from), stop(1.0, to)]);
        self.out.push_str(
            "</LinearGradientBrush.GradientStops></LinearGradientBrush></Path.Fill></Path>",
        );
        Ok(())
    }

    /// A convex polygon of the list's space in one colour.
    fn solid(&mut self, list: &[Point], colour: Color) -> Result<(), Construct> {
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
        let data = self.data(&list)?;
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

    /// A convex polygon's geometry in the path's own space, its points added to the box.
    fn data(&mut self, list: &[Point]) -> Result<String, Construct> {
        let mut data = String::new();
        for (index, point) in list.iter().enumerate() {
            let point = self.undo.apply(*point);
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
            let _ = write!(
                data,
                "{}{},{} ",
                if index == 0 { "M" } else { "L" },
                point.x,
                point.y
            );
        }
        data.push('Z');
        Ok(data)
    }
}

/// §8.7.4.5.5's colour across one triangle: each channel an affine function of the list's space.
struct Gouraud {
    /// The first corner and its colour, where the functions are anchored.
    corner: Point,
    colour: [f32; 3],
    /// Each channel's gradient in the list's space.
    gradients: [Point; 3],
}

impl Gouraud {
    /// The functions taking `colours` at `list`'s corners, `area` twice the triangle's signed area.
    fn new(list: [Point; 3], colours: [Color; 3], area: f32) -> Option<Self> {
        let [a, b, c] = list;
        let channels = colours.map(|colour| [colour.r, colour.g, colour.b]);
        let gradients = std::array::from_fn(|k| {
            let (d1, d2) = (
                channels[1][k] - channels[0][k],
                channels[2][k] - channels[0][k],
            );
            Point::new(
                d1.mul_add(c.y - a.y, -(d2 * (b.y - a.y))) / area,
                d2.mul_add(b.x - a.x, -(d1 * (c.x - a.x))) / area,
            )
        });
        let finite = |point: &Point| point.x.is_finite() && point.y.is_finite();
        gradients.iter().all(finite).then_some(Self {
            corner: a,
            colour: channels[0],
            gradients,
        })
    }

    /// The colour at `point`, each channel held to `0.0..=1.0`: the clause's colour inside the
    /// triangle lies there already, so the hold moves a value toward it and never away.
    fn clamped(&self, point: Point) -> Color {
        let offset = Point::new(point.x - self.corner.x, point.y - self.corner.y);
        let [r, g, b] = std::array::from_fn(|k| {
            (self.colour[k] + dot(offset, self.gradients[k])).clamp(0.0, 1.0)
        });
        Color::rgb(r, g, b)
    }
}

fn dot(p: Point, q: Point) -> f32 {
    p.x.mul_add(q.x, p.y * q.y)
}

/// The unit direction across which the three channels vary least — the one minimising the
/// largest of `|g · u|` over the channels' gradients `g` — and that largest rate.
///
/// The largest of three such functions of the direction is least where one of them is zero or
/// where two are equal in size, so the candidates are the directions perpendicular to each
/// gradient and to each pair's sum and difference; the least of those is the least overall.
fn least_varying(gradients: &[Point; 3]) -> Option<(Point, f32)> {
    let mut normals = Vec::with_capacity(9);
    for (i, gi) in gradients.iter().enumerate() {
        normals.push(*gi);
        for gj in gradients.iter().skip(i.saturating_add(1)) {
            normals.push(Point::new(gi.x - gj.x, gi.y - gj.y));
            normals.push(Point::new(gi.x + gj.x, gi.y + gj.y));
        }
    }
    normals
        .into_iter()
        .filter_map(|normal| {
            let length = normal.x.hypot(normal.y);
            (length.is_finite() && length > 0.0)
                .then(|| Point::new(-normal.y / length, normal.x / length))
        })
        .map(|across| {
            let rate = gradients
                .iter()
                .map(|gradient| dot(*gradient, across).abs())
                .fold(0.0_f32, f32::max);
            (across, rate)
        })
        .min_by(|x, y| x.1.total_cmp(&y.1))
}

/// The part of the convex polygon `points` whose reach along the unit `across` lies within
/// `from..=to`, which is convex: each corner inside, and each crossing of an edge value in the order
/// the polygon's own edge meets it.
///
/// Every crossing is computed on one of the polygon's own edges from that edge's two corners, never
/// on an edge an earlier clip made, so two bands that share an edge value share each point on it to
/// the bit. Section 18.1.7 asks a consumer to draw abutting shapes "that share the same device
/// coordinates for the end-points" without gaps [S11.5], and on the aliased canvas a pixel whose
/// centre fell between two points a unit in the last place apart was no band's (ADR 4878).
fn within_band(points: &[Point], across: Point, from: f32, to: f32) -> Vec<Point> {
    let mut out = Vec::with_capacity(points.len().saturating_mul(2));
    let Some(mut previous) = points.last().copied() else {
        return out;
    };
    for current in points {
        let (s0, s1) = (dot(previous, across), dot(*current, across));
        let mut crossings = [from, to];
        if s1 < s0 {
            crossings.reverse();
        }
        for edge in crossings {
            if (s0 < edge && edge < s1) || (s1 < edge && edge < s0) {
                let fraction = (edge - s0) / (s1 - s0);
                out.push(Point::new(
                    fraction.mul_add(current.x - previous.x, previous.x),
                    fraction.mul_add(current.y - previous.y, previous.y),
                ));
            }
        }
        if (from..=to).contains(&s1) {
            out.push(*current);
        }
        previous = *current;
    }
    out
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

    /// Red changing along x and green along y with blue still: the least change is along the
    /// diagonal where the two rates are equal and opposite, at their size over the square root of
    /// two, which no axis reaches.
    #[test]
    fn the_least_varying_direction_balances_two_channels() {
        let gradients = [
            Point::new(1.0, 0.0),
            Point::new(0.0, 1.0),
            Point::new(0.0, 0.0),
        ];
        let (across, rate) = least_varying(&gradients).expect("two gradients have a direction");
        assert!(
            (rate - std::f32::consts::FRAC_1_SQRT_2).abs() < 1.0e-6,
            "{rate}"
        );
        assert!(
            (across.x.abs() - across.y.abs()).abs() < 1.0e-6,
            "{across:?}"
        );
    }

    /// A band of a triangle is the part between two lines across it, convex.
    #[test]
    fn a_band_clips_a_triangle_between_its_two_lines() {
        let triangle = [
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(0.0, 4.0),
        ];
        let band = within_band(&triangle, Point::new(0.0, 1.0), 1.0, 2.0);
        assert_eq!(
            band,
            [
                Point::new(0.0, 2.0),
                Point::new(0.0, 1.0),
                Point::new(3.0, 1.0),
                Point::new(2.0, 2.0),
            ]
        );
    }
}
