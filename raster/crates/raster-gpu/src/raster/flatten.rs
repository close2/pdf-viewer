//! Flattening: an outline's segments, under a transform, become device-space
//! polylines — and how finely.
//!
//! One thing: the conversion from `raster_scene`'s curves to the straight-line
//! approximation everything downstream in [`raster`](super) works on. Nothing here
//! knows what a coverage byte is; [`fill`](super::fill) does, and it is handed
//! [`Polyline`]s.
//!
//! The bound is ISO 32000-2 §10.7.2's flatness tolerance, read twice — as a distance
//! in device pixels ([`FLATTEN_TOLERANCE`]) and as a fraction of the curve's own size
//! ([`RELATIVE_FLATTEN_TOLERANCE`], ADR 0044) — and the tighter of the two binds.
//! Subdivision is at `t = 1/2`, which is exact in `f32`, so a flattening is the same
//! on every adapter and in every thread (ADR 0008's determinism, brief section 4.6).
//!
//! **Each flat piece is two chords, not one** (ADR 1443): from its start to the midpoint of
//! its two inner control points, and on to its end. A single chord joins two points *on*
//! the curve and so lies wholly on the curve's concave side — an inscribed polygon, which
//! takes two thirds of the piece's height times its length out of every rim pixel. §10.7.4
//! names the side an error may fall on — "\[t]he area covered by painted pixels shall always
//! be at least as large as the area of the original shape" — and §10.7.2's NOTE 2 says the
//! tolerance is "not to draw inscribed polygons". The triangle through the inner controls'
//! midpoint encloses the piece's own area wherever the piece's controls sit at the thirds
//! of its chord (the area of a cubic over its chord is `(3/20)` of a sum of cross products,
//! and at the thirds it is exactly the triangle's), and subdivision drives every piece
//! toward the thirds; ADR 1443 has the arithmetic and the measured residue.
//!
//! **A path's edges are bounded, and not only a curve's** (ADR 6317). The depth cap stops one
//! cubic at 2^16 pieces, and a path of curves each millions of pixels across states that many
//! for every curve: nothing bounded their sum, so the flattening grew with the path until the
//! memory ran out. The edges are counted as they are made, and a path whose flattening passes
//! the caller's bound ([`Options::max_path_edges`](crate::startup::Options::max_path_edges)) is
//! refused by name ([`PathEdges`]) rather than drawn without the mark — a page missing it would
//! be a plausible wrong image. The count costs a comparison per segment, and what a refused
//! flattening has made when it stops is the bound and one curve.

use raster_scene::{Point, Segment};

/// Maximum distance, in device pixels, between a cubic's control points and the chord of
/// each flat piece — the test that ends the subdivision. 0.25 px was chosen with its cost
/// in ADR 0008; the two chords each piece then leaves ([`flatten_cubic`]) lie closer to the
/// curve than that one chord, a third of the piece's height at the most on an arc, and
/// enclose its area (ADR 1443).
///
/// This is the bound ISO 32000-2 §10.7.2 states:
///
/// > The flatness tolerance controls the maximum permitted distance in device pixels
/// > between the mathematically correct path and an approximation constructed from
/// > straight line segments
///
/// — measured in device pixels, which is why it is applied after the transform. The
/// same clause's "PDF processors may choose to ignore any flatness tolerance specified
/// within a PDF file" is why the number is ours and not the document's.
pub(crate) const FLATTEN_TOLERANCE: f32 = 0.25;

/// The same distance as a fraction of the cubic's own device extent — the bound that
/// binds once a whole curve is no bigger than a few [`FLATTEN_TOLERANCE`]s.
///
/// A distance in device pixels says nothing about a shape smaller than itself: at a
/// quarter pixel a circle of diameter 1 flattens to four chords and deposits its
/// **inscribed square**, 36.3 % short of its own area. §10.7.2's NOTE 2 is explicit
/// that this is not what the tolerance is for:
///
/// > the purpose of the flatness tolerance is to control the precision of curve
/// > rendering, not to draw inscribed polygons. If the parameter's value is large
/// > enough to cause visible straight line segments to appear, the result is
/// > unpredictable.
///
/// 1/32 of the curve's own control-polygon diagonal holds any closed curve to at least
/// 16 flat pieces per full turn (ADR 0044 has the arithmetic and the rejected
/// alternative). Each piece is two chords that enclose its own area ([`flatten_cubic`],
/// ADR 1443), so what the bound now holds is the polygon's *shape* — how far a chord may
/// stand from the curve — rather than an inscribed polygon's shortfall. It never loosens
/// the absolute bound and therefore never removes a segment: no circle of radius 2.4
/// device pixels or more changes at all.
pub(crate) const RELATIVE_FLATTEN_TOLERANCE: f32 = 0.031_25;

/// A device-space transform applied during flattening: the composed
/// command-times-viewport affine, as six f32s (kept away from `raster_scene::Affine`
/// only to avoid a needless dependency direction — the arithmetic is §8.3.3's).
#[derive(Debug, Clone, Copy)]
pub(crate) struct DeviceTransform {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
    pub f: f32,
}

impl DeviceTransform {
    fn apply(self, p: Point) -> Point {
        Point::new(
            self.a * p.x + self.c * p.y + self.e,
            self.b * p.x + self.d * p.y + self.f,
        )
    }

    /// The largest factor by which this transform lengthens a vector — the linear
    /// part's larger singular value, mirrored **statement for statement** from the
    /// caller's `Transform::max_stretch` so the width the encode resolves is the width
    /// their own resolution produced, to the bit (ADR 0085).
    pub(crate) fn max_stretch(self) -> f32 {
        let sum = self.a * self.a + self.b * self.b + self.c * self.c + self.d * self.d;
        let determinant = self.a * self.d - self.b * self.c;
        let discriminant = (sum * sum - 4.0 * determinant * determinant).max(0.0);
        f32::midpoint(sum, discriminant.sqrt()).max(0.0).sqrt()
    }
}

/// One flattened subpath: device-space points, and whether the source closed it.
#[derive(Debug, Clone)]
pub(crate) struct Polyline {
    pub points: Vec<Point>,
    pub closed: bool,
    /// The source path's own directions at the points where a curve begins or ends, in
    /// the order of `points`; empty for a subpath of straight segments, whose chords are
    /// their own directions. Only the stroker reads them (ADR 1389, ADR 1397).
    pub tangents: Vec<Tangent>,
}

/// The source path's own direction at one point of a subpath where a curve begins or ends
/// (ISO 32000-2 §8.4.3.3, §8.4.3.4).
///
/// §8.4.3.3 squares a butt cap off "at the endpoint of the path", and §8.4.3.4 draws a
/// join "at the corners of paths", where "consecutive segments of a path connect at an
/// angle": both are shaped by the direction the path runs at that point, which at a curve's
/// end is its tangent — the Bézier's derivative at `t = 1` arriving, and at `t = 0`
/// leaving. Flattening keeps the points and loses that direction: the last chord of a
/// quarter arc is turned from the arc's end tangent by half its angle. So the direction is
/// taken from the control points before they are dropped.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Tangent {
    /// The index into the subpath's `points`.
    pub at: usize,
    /// The direction a curve arrives at the point along, not normalised.
    pub arriving: Option<Point>,
    /// The direction a curve leaves the point along, not normalised.
    pub leaving: Option<Point>,
}

impl Polyline {
    /// A closed polygon with no curve behind it, as the stroker and the rectangle paths
    /// build them.
    pub(crate) fn polygon(points: Vec<Point>) -> Self {
        Self {
            points,
            closed: true,
            tangents: Vec::new(),
        }
    }
}

/// Record a curve's direction at point `at`, beside whatever the curve before it recorded
/// there: one curve arrives where the next leaves.
fn record(tangents: &mut Vec<Tangent>, at: usize, arriving: Option<Point>, leaving: Option<Point>) {
    match tangents.last_mut() {
        Some(last) if last.at == at => {
            last.arriving = last.arriving.or(arriving);
            last.leaving = leaving.or(last.leaving);
        }
        _ => tangents.push(Tangent {
            at,
            arriving,
            leaving,
        }),
    }
}

/// The first of `candidates` that is a direction at all: a cubic's derivative at an end
/// is zero where the control point coincides with the end point, and the curve then
/// leaves along the next control point that does not (the derivative's first non-zero
/// order).
fn first_direction(candidates: [Point; 3]) -> Option<Point> {
    candidates
        .into_iter()
        .find(|d| (d.x != 0.0 || d.y != 0.0) && d.x.is_finite() && d.y.is_finite())
}

/// A path whose flattening passed the bound on one path's edges: the frame refuses it as
/// [`RenderError::PathEdges`](crate::error::RenderError::PathEdges), naming the bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PathEdges {
    /// The most edges one path may be flattened into.
    pub(crate) limit: u64,
}

impl From<PathEdges> for crate::error::RenderError {
    fn from(past: PathEdges) -> Self {
        Self::PathEdges { limit: past.limit }
    }
}

/// Flatten an outline under a transform into polylines, one per subpath.
///
/// Curves subdivide at their midpoint until the control points sit within
/// [`cubic_tolerance`] of the chord — the standard flatness bound: for a cubic,
/// the curve deviates from the chord by at most 3/4 of the larger control-point
/// distance, so testing the controls bounds the curve. Subdivision at t = 1/2 is
/// exact f32 arithmetic (halving), keeping flattening deterministic everywhere. Each
/// flat piece then leaves two points, the midpoint of its inner controls and its end
/// ([`flatten_cubic`], ADR 1443).
///
/// # Errors
///
/// [`PathEdges`] where the polylines would hold more than `most` edges, counting each
/// polyline's points after its first and its closing edge (ADR 6317).
pub(crate) fn flatten_within(
    segments: &[Segment],
    transform: DeviceTransform,
    most: u64,
) -> Result<Vec<Polyline>, PathEdges> {
    flatten_keeping(segments, transform, false, most)
}

/// [`flatten_within`] with no bound, for the unit tests' shapes: no count passes `u64::MAX`, so
/// the refusal cannot arise and the default is never taken.
#[cfg(test)]
pub(crate) fn flatten(segments: &[Segment], transform: DeviceTransform) -> Vec<Polyline> {
    flatten_within(segments, transform, u64::MAX).unwrap_or_default()
}

/// [`flatten_within`], keeping each curve's direction where it begins and ends ([`Tangent`]) for
/// the stroker: its caps and joins are square to those directions (ADR 1389, ADR 1397).
///
/// A fill never reads them, and keeping them is an allocation per curved subpath, which a
/// page of glyphs pays in every outline it rasterises — ISO 32000-2's page 101 drew 7% dearer
/// in instructions with every flattening keeping them (ADR 1397) — so only a stroke asks.
///
/// # Errors
///
/// [`PathEdges`], as [`flatten_within`]: the bound is the centre line's, which is the path the
/// stroke states.
pub(crate) fn flatten_stroke_within(
    segments: &[Segment],
    transform: DeviceTransform,
    most: u64,
) -> Result<Vec<Polyline>, PathEdges> {
    flatten_keeping(segments, transform, true, most)
}

/// [`flatten_stroke_within`] with no bound, for the unit tests' shapes, as [`flatten`].
#[cfg(test)]
pub(crate) fn flatten_stroke(segments: &[Segment], transform: DeviceTransform) -> Vec<Polyline> {
    flatten_stroke_within(segments, transform, u64::MAX).unwrap_or_default()
}

/// [`flatten_within`], keeping the curves' [`Tangent`]s where `keep` asks for them, and refusing a
/// path whose edges pass `most`.
fn flatten_keeping(
    segments: &[Segment],
    transform: DeviceTransform,
    keep: bool,
    most: u64,
) -> Result<Vec<Polyline>, PathEdges> {
    let mut made = Made::default();
    let mut current: Vec<Point> = Vec::new();
    let mut tangents: Vec<Tangent> = Vec::new();
    for segment in segments {
        match *segment {
            Segment::MoveTo(p) => {
                made.push(&mut current, &mut tangents, false);
                current.push(transform.apply(p));
            }
            // A line is its own chord, which the stroker already has: it records nothing.
            Segment::LineTo(p) => {
                if !current.is_empty() {
                    current.push(transform.apply(p));
                }
            }
            Segment::CubicTo { c1, c2, to } => {
                if let Some(&from) = current.last() {
                    let (c1, c2, to) = (
                        transform.apply(c1),
                        transform.apply(c2),
                        transform.apply(to),
                    );
                    // A cubic whose points all coincide goes nowhere and decides nothing.
                    let leaving = keep
                        .then(|| first_direction([c1, c2, to].map(|q| difference(from, q))))
                        .flatten();
                    #[expect(clippy::arithmetic_side_effects)] // `current` is not empty
                    let start = current.len() - 1;
                    if leaving.is_some() {
                        record(&mut tangents, start, None, leaving);
                    }
                    // Measured once for the whole cubic and carried down the
                    // subdivision, not recomputed per half: the bound is "within a
                    // fraction of *this curve*", and a bound that shrank with every
                    // split would be a fixed chord angle applied to shapes of every
                    // size. Per cubic rather than per outline for the opposite reason —
                    // one path can hold a page border and a one-pixel dot, and the dot
                    // must not inherit the border's extent.
                    let tolerance = cubic_tolerance(from, c1, c2, to);
                    flatten_cubic(from, c1, c2, to, tolerance, 0, &mut current);
                    if leaving.is_some() {
                        let arriving = first_direction([c2, c1, from].map(|q| difference(q, to)));
                        #[expect(clippy::arithmetic_side_effects)] // `current` is not empty
                        let end = current.len() - 1;
                        record(&mut tangents, end, arriving, None);
                    }
                }
            }
            Segment::Close => made.push(&mut current, &mut tangents, true),
        }
        // Checked per segment rather than per point: one curve adds at most 2^17 points, so
        // a refused flattening has made the bound and one curve when it stops.
        let open = current.len().saturating_sub(1) as u64;
        if made.edges.saturating_add(open) > most {
            return Err(PathEdges { limit: most });
        }
    }
    made.push(&mut current, &mut tangents, false);
    if made.edges > most {
        return Err(PathEdges { limit: most });
    }
    Ok(made.subpaths)
}

/// The polylines a flattening has finished, and their edges: each polyline's points after its
/// first, and its closing edge where it closes.
#[derive(Default)]
struct Made {
    subpaths: Vec<Polyline>,
    edges: u64,
}

impl Made {
    /// `current` as a finished polyline, where it has an edge at all.
    fn push(&mut self, current: &mut Vec<Point>, tangents: &mut Vec<Tangent>, closed: bool) {
        if current.len() > 1 {
            self.edges = self
                .edges
                .saturating_add(edges_of(current.len() as u64, closed));
            self.subpaths.push(Polyline {
                points: std::mem::take(current),
                closed,
                tangents: std::mem::take(tangents),
            });
        } else {
            current.clear();
            tangents.clear();
        }
    }
}

/// One polyline's edges, as a flattening counts them against its bound: its points after its
/// first, and its closing edge where it closes — none where it has a single point.
fn edges_of(points: u64, closed: bool) -> u64 {
    if points > 1 {
        points.saturating_sub(1).saturating_add(u64::from(closed))
    } else {
        0
    }
}

/// The most edges `segments` can flatten into under any transform: a curve is halved at most
/// [`MOST_DEPTH`] times and each flat piece leaves two points, a line leaves one, and a close adds
/// its edge. Exact as a bound because the cap is; [`OutlineHalving::edges_at_most`] answers it
/// for a stored outline without the walk.
#[cfg(test)]
pub(crate) fn most_edges_of(segments: &[Segment]) -> u64 {
    let a_curve = 2u64 << MOST_DEPTH;
    segments.iter().fold(0u64, |most, segment| {
        most.saturating_add(match segment {
            Segment::MoveTo(_) => 0,
            Segment::LineTo(_) | Segment::Close => 1,
            Segment::CubicTo { .. } => a_curve,
        })
    })
}

/// Whether `segments` flatten under `transform` into at most `most` edges: the question both
/// edge bounds ask (below), answered by three figures in turn, each a bound on the next — the
/// outline's own ([`OutlineHalving::edges_at_most`], which `halving` holds for these segments), each
/// curve's halving depth ([`edges_at_most`]), and the count ([`edges_within`]). The first two only
/// ever answer yes, and only where the count would, so the verdict is the count's on every path;
/// they decide what it costs (ADRs 6518, 6861).
pub(crate) fn flattens_within(
    halving: &OutlineHalving,
    segments: &[Segment],
    transform: DeviceTransform,
    most: u64,
) -> bool {
    halving.edges_at_most(transform) <= most
        || edges_at_most(segments, transform, most).is_some()
        || edges_within(segments, transform, most).is_some()
}

/// What one outline's curves state about their halving, read once in the outline's own space, so
/// that a view answers [`halving_depth_bound`]'s question for all of them without transforming a
/// control (ADR 6861).
///
/// **Why it is kept.** A glyph is uploaded once and replayed at every view, and the walk that
/// bounds each curve's depth at a view is the transform of every control of every glyph: what was
/// left of the count's cost on a zoom step after ADR 6717. Second differences are linear in the
/// controls, so under a view they lengthen by at most the transform's norm, and the translation
/// drops out of them. Four figures over the curves bound what the walk would read at any view:
/// the longest second difference, the shortest span (the largest distance between one curve's
/// controls), the largest ratio of the two within one curve, and the largest coordinate on each
/// axis, from which the guard of `f32`'s spacing is taken.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct OutlineHalving {
    /// The curves that have a current point, which are the ones a flattening halves.
    curves: u64,
    /// The lines and closes, each at most one edge.
    straight: u64,
    /// The longest second difference of any curve, `max(|D1|, |D2|)`, in outline units.
    reach: f64,
    /// The least span of a curve whose controls are not one point: the largest distance between
    /// two of its controls. Infinite where every curve's controls are one point.
    least_span: f64,
    /// The largest ratio of a curve's longest second difference to its span.
    bend: f64,
    /// The largest `|x|` and `|y|` of any point of the outline.
    extent: (f64, f64),
}

impl OutlineHalving {
    /// The figures of `segments`, walked once as [`walk_edges`] walks them: a curve with no current
    /// point makes no points there, and is not read here either.
    pub(crate) fn of(segments: &[Segment]) -> Self {
        let mut halving = Self {
            curves: 0,
            straight: 0,
            reach: 0.0,
            least_span: f64::INFINITY,
            bend: 0.0,
            extent: (0.0, 0.0),
        };
        // Kept as squares while the curves are read, so that a root is taken three times an
        // outline rather than three times a curve.
        let (mut reach_squared, mut span_squared, mut bend_squared) =
            (0.0_f64, f64::INFINITY, 0.0_f64);
        let mut last: Option<Point> = None;
        for segment in segments {
            match *segment {
                Segment::MoveTo(p) => {
                    extend(p, &mut halving.extent);
                    last = Some(p);
                }
                Segment::LineTo(p) => {
                    extend(p, &mut halving.extent);
                    halving.straight = halving.straight.saturating_add(1);
                    if last.is_some() {
                        last = Some(p);
                    }
                }
                Segment::CubicTo { c1, c2, to } => {
                    for p in [c1, c2, to] {
                        extend(p, &mut halving.extent);
                    }
                    if let Some(from) = last {
                        halving.curves = halving.curves.saturating_add(1);
                        let controls = [from, c1, c2, to];
                        let span = spread_squared(controls);
                        // A curve whose controls are one point is one flat piece of two points at
                        // any view, inside every depth's bound: it asks nothing of the figures.
                        if span > 0.0 {
                            let reach = second_difference_squared(from, c1, c2)
                                .max(second_difference_squared(c1, c2, to));
                            reach_squared = reach_squared.max(reach);
                            span_squared = span_squared.min(span);
                            bend_squared = bend_squared.max(reach / span);
                        }
                        last = Some(to);
                    }
                }
                Segment::Close => {
                    halving.straight = halving.straight.saturating_add(1);
                    last = None;
                }
            }
        }
        halving.reach = reach_squared.sqrt();
        halving.least_span = span_squared.sqrt();
        halving.bend = bend_squared.sqrt();
        halving
    }

    /// A bound on the edges the outline flattens into under `transform`, never below
    /// [`edges_at_most`]'s and so never below the count: every curve's points bounded by one depth,
    /// [`Self::depth_at`]'s, where the figures answer, and by the depth cap where they do not.
    pub(crate) fn edges_at_most(&self, transform: DeviceTransform) -> u64 {
        let depth = self
            .depth_at(transform)
            .map_or(MOST_DEPTH, |depth| depth.min(MOST_DEPTH));
        // Each flat piece writes two points, and there are at most 2^depth pieces of a curve.
        self.curves
            .saturating_mul(2_u64 << depth)
            .saturating_add(self.straight)
    }

    /// A depth at or above every depth [`halving_depth_bound`] returns for this outline's curves
    /// under `transform`, with that bound answering for each of them — or `None` where the figures
    /// cannot show it, and the caller walks.
    ///
    /// **The view's figures.** With `F` the linear part's largest singular value, rounded up, and
    /// `|det| / F` its smallest, rounded down, an exact second difference lengthens by at most `F`
    /// and a span shortens by at most `|det| / F`. Each device coordinate is computed by
    /// [`DeviceTransform::apply`] in three roundings, so it errs by at most `η = 2^-22·L` per axis,
    /// with `L` the largest `|a·x| + |c·y| + |e|` (or its `y` row) the extent allows. A second
    /// difference, weighed one, two and one, then errs by at most `4√2·η < 6η` as a length; a
    /// distance between two controls by `2√2·η < 3η`. A curve's box diagonal, which its tolerance
    /// reads, is at least its span. So under the view every curve's second difference is at most
    /// `R = F·reach + 6η`, its tolerance at least `T = min(¼, 2^-5·(least_span·|det|/F − 3η))`, and
    /// its second difference over its diagonal at most `(F·bend·least_span + 6η) / (least_span·|det|/F
    /// − 3η)` (the ratio falls as the span grows, so the least span is its worst) — or 2, because
    /// a second difference is two differences of controls.
    ///
    /// **The depth.** [`halving_depth_bound`] returns the first depth at which a curve's second
    /// difference is at most its tolerance times `4^(d−1)`. Its tolerance is the least of a quarter
    /// pixel and `2^-5` of its diagonal, so the depth below asks both: `R ≤ ¼·4^(d−1)` and the
    /// ratio `≤ 2^-5·4^(d−1)`. Its guard, `18·d·s ≤ tolerance` with `s` the spacing at twice the
    /// curve's largest coordinate and the tolerance at least `2^-10`, is asked here at the largest
    /// coordinate the extent allows and at `T`: a guard that holds there holds at every curve's own
    /// smaller depth, spacing and larger tolerance. Every product here rounds in `f64`, a few parts
    /// in `2^53`; [`HALVING_SLACK`] takes `2^-16` off every figure's favour to cover them and the
    /// `2^-20` that [`tolerance_squared_at_least`] takes away.
    pub(crate) fn depth_at(&self, transform: DeviceTransform) -> Option<u8> {
        if self.least_span.is_infinite() {
            return Some(0);
        }
        let [m11, m12, m21, m22, dx, dy] = [
            transform.a,
            transform.b,
            transform.c,
            transform.d,
            transform.e,
            transform.f,
        ]
        .map(f64::from);
        let up = 1.0 + HALVING_SLACK;
        let down = 1.0 - HALVING_SLACK;
        // The linear part's singular values, from the sum of its squares and its determinant. Near
        // a conformal view the root of the discriminant cancels, and errs by `√ε` of the sum: a
        // part in `2^26`, inside the slack.
        let sum = m11 * m11 + m12 * m12 + m21 * m21 + m22 * m22;
        let determinant = (m11 * m22 - m12 * m21).abs();
        let discriminant = (sum * sum - 4.0 * determinant * determinant).max(0.0);
        let stretch = (f64::midpoint(sum, discriminant.sqrt()).sqrt() * up).max(f64::MIN_POSITIVE);
        let shrink = determinant / stretch * down;
        let (far_x, far_y) = self.extent;
        let largest = (m11.abs() * far_x + m21.abs() * far_y + dx.abs())
            .max(m12.abs() * far_x + m22.abs() * far_y + dy.abs())
            * up
            + f64::MIN_POSITIVE;
        if !largest.is_finite() || largest >= f64::from(f32::MAX) / 4.0 {
            return None;
        }
        let error = largest * COORDINATE_ROUNDING + f64::MIN_POSITIVE;
        let span = self.least_span * shrink - 3.0 * error;
        let absolute = f64::from(FLATTEN_TOLERANCE);
        let relative = f64::from(RELATIVE_FLATTEN_TOLERANCE);
        let tolerance = absolute.min(relative * span) * down;
        if tolerance.is_nan() || tolerance < LEAST_BOUNDED_TOLERANCE {
            return None;
        }
        let reach = (stretch * self.reach + 6.0 * error) * up;
        let bend = ((stretch * self.bend * self.least_span + 6.0 * error) / span).min(2.0) * up;
        // Both sides at `4^(d−1)`, written as the targets times `4^d`: a quarter of a quarter pixel,
        // and a quarter of `2^-5`.
        let (mut reach_target, mut bend_target) = (absolute / 4.0 * down, relative / 4.0 * down);
        let mut depth = 0_u8;
        while reach > reach_target || bend > bend_target {
            if depth >= MOST_DEPTH {
                return Some(MOST_DEPTH);
            }
            reach_target *= 4.0;
            bend_target *= 4.0;
            depth = depth.saturating_add(1);
        }
        // The spacing of `f32` at twice the largest coordinate, rounded up to an `f32` at or past it
        // so that the spacing read is never below the one any curve's own guard reads.
        #[expect(clippy::cast_possible_truncation)] // below `f32::MAX / 2`, checked above
        let twice = ((2.0 * (largest + error)) as f32).next_up();
        let rounding = ROUNDING_PER_LEVEL * f64::from(depth) * f64::from(twice.next_up() - twice);
        (rounding <= tolerance).then_some(depth)
    }
}

/// `extent` widened to hold `p`'s `|x|` and `|y|`.
fn extend(p: Point, extent: &mut (f64, f64)) {
    extent.0 = extent.0.max(f64::from(p.x.abs()));
    extent.1 = extent.1.max(f64::from(p.y.abs()));
}

/// The square of the largest distance between two of `controls`.
fn spread_squared(controls: [Point; 4]) -> f64 {
    let mut largest = 0.0_f64;
    for (i, p) in controls.iter().enumerate() {
        for q in controls.iter().skip(i.saturating_add(1)) {
            let x = f64::from(p.x) - f64::from(q.x);
            let y = f64::from(p.y) - f64::from(q.y);
            largest = largest.max(x * x + y * y);
        }
    }
    largest
}

/// The square of the second difference `a − 2b + c`'s length, as [`halving_depth_bound`] reads it.
fn second_difference_squared(a: Point, b: Point, c: Point) -> f64 {
    let along_x = f64::from(a.x) - 2.0 * f64::from(b.x) + f64::from(c.x);
    let along_y = f64::from(a.y) - 2.0 * f64::from(b.y) + f64::from(c.y);
    along_x * along_x + along_y * along_y
}

/// What [`OutlineHalving::depth_at`] takes off each figure's favour: `2^-16`, against the few parts
/// in `2^53` its own `f64` products round by, the `2^-20` [`tolerance_squared_at_least`] takes
/// away, and the part in `2^23` an `f32` box width rounds by.
const HALVING_SLACK: f64 = 1.0 / 65_536.0;

/// The most a device coordinate [`DeviceTransform::apply`] computes errs by, as a fraction of the
/// largest `|a·x| + |c·y| + |e|`: three roundings of half a part in `2^23` each, taken as `2^-22`.
const COORDINATE_ROUNDING: f64 = 1.0 / 4_194_304.0;

/// The edges `segments` flatten into under `transform`, counted as [`flatten_within`] counts them
/// without keeping the path's points — `None` once the count passes `most`, where it stops.
///
/// **Two bounds ask it, and the count is the one figure both decide on.** The device's reroute
/// asks it before it takes a fill off the processor (`encode/fill.rs`'s `assisted`): the reroute
/// changes a frame's time and never its verdict (ADR 0090), so a fill whose flattening
/// [`flatten_within`] would refuse stays on the processor and is refused there by name, on every
/// adapter (ADR 6317). The compute lane's price asks it with the most edges one tile may hold
/// inside the bound on its time (ADR 6469). Both ask through [`flattens_within`], where a
/// cheaper bound answers first. The segment walk is [`flatten_keeping`]'s with its polylines kept
/// as two numbers, and one curve at a time is cut into a buffer that is reused, so the question
/// costs the halving and one curve's points, never the path's.
pub(crate) fn edges_within(
    segments: &[Segment],
    transform: DeviceTransform,
    most: u64,
) -> Option<u64> {
    let mut curve: Vec<Point> = Vec::new();
    walk_edges(segments, transform, most, |p0, p1, p2, p3| {
        curve.clear();
        flatten_cubic(
            p0,
            p1,
            p2,
            p3,
            cubic_tolerance(p0, p1, p2, p3),
            0,
            &mut curve,
        );
        curve.len() as u64
    })
}

/// A bound on the edges `segments` flatten into under `transform`, never below
/// [`edges_within`]'s count — `None` once it passes `most`. Each curve's points are bounded by
/// [`halving_depth_bound`] where that bound is sound, and counted as [`edges_within`] counts them
/// where it is not, so a path pays the halving only for the curves the bound cannot answer.
pub(crate) fn edges_at_most(
    segments: &[Segment],
    transform: DeviceTransform,
    most: u64,
) -> Option<u64> {
    let mut curve: Vec<Point> = Vec::new();
    walk_edges(segments, transform, most, |p0, p1, p2, p3| {
        if let Some(depth) = halving_depth_bound(p0, p1, p2, p3) {
            // Each flat piece writes two points, and there are at most 2^depth pieces.
            2_u64 << depth
        } else {
            curve.clear();
            let tolerance = cubic_tolerance(p0, p1, p2, p3);
            flatten_cubic(p0, p1, p2, p3, tolerance, 0, &mut curve);
            curve.len() as u64
        }
    })
}

/// [`flatten_keeping`]'s segment walk with its polylines kept as two counts, each curve's points
/// supplied by `curve_points` from its four device-space controls — `None` once the edges pass
/// `most`, where the walk stops.
fn walk_edges(
    segments: &[Segment],
    transform: DeviceTransform,
    most: u64,
    mut curve_points: impl FnMut(Point, Point, Point, Point) -> u64,
) -> Option<u64> {
    // `flatten_keeping`'s `Made::edges` and `current`, as counts: the edges of the polylines
    // finished, the points of the one being made, and its last point, where a curve starts.
    let mut finished = 0u64;
    let mut points = 0u64;
    let mut last: Option<Point> = None;
    for segment in segments {
        match *segment {
            Segment::MoveTo(p) => {
                finished = finished.saturating_add(edges_of(points, false));
                points = 1;
                last = Some(transform.apply(p));
            }
            Segment::LineTo(p) => {
                if last.is_some() {
                    points = points.saturating_add(1);
                    last = Some(transform.apply(p));
                }
            }
            Segment::CubicTo { c1, c2, to } => {
                if let Some(from) = last {
                    let to = transform.apply(to);
                    let made = curve_points(from, transform.apply(c1), transform.apply(c2), to);
                    points = points.saturating_add(made);
                    // The last half keeps the curve's end unhalved, so the last point is `to`.
                    last = Some(to);
                }
            }
            Segment::Close => {
                finished = finished.saturating_add(edges_of(points, true));
                points = 0;
                last = None;
            }
        }
        if finished.saturating_add(points.saturating_sub(1)) > most {
            return None;
        }
    }
    Some(finished.saturating_add(edges_of(points, false))).filter(|&edges| edges <= most)
}

/// A depth by which [`flatten_cubic`] has found every piece of this curve flat under
/// [`cubic_tolerance`], read from its controls without halving it — or `None` where `f32`'s spacing
/// at the curve's coordinates could stall the halving, and only the count is sound (ADR 6518).
/// Every tolerance below is [`tolerance_squared_at_least`]'s, never above the one the halving
/// tests against, so each inequality that holds for it holds for that one.
///
/// **The arithmetic.** With the second differences `D1 = p0 − 2p1 + p2` and `D2 = p1 − 2p2 + p3`,
/// each inner control stands from the chord by at most `|2D1 + D2| / 3` and `|D1 + 2D2| / 3`
/// (`p1 − (2p0 + p3)/3 = −(2D1 + D2)/3`), so by at most `M = max(|D1|, |D2|)`. A halving at
/// `t = ½` gives the left half `D1/4` and `(D1 + D2)/8`, and the right half their mirror, so `M`
/// falls by four a level. The depth returned is the first at which `M` has fallen to a quarter of
/// the tolerance: one level of slack, which leaves three quarters of the tolerance for rounding.
/// At the depth cap the cap's own bound holds whatever the curve, and is returned as it is.
///
/// **Where it is sound in `f32`.** Every coordinate a halving makes lies in the controls' hull,
/// and a midpoint rounds by at most half the spacing `s` of `f32` there (taken at twice the largest
/// coordinate, so that a coordinate rounded past a power of two is still covered). Three nested
/// midpoints make a level, and an average never grows an error it is handed, so a control at depth
/// `d` is within `1.5·d·s` of its exact place on each axis; a second difference, weighed one, two
/// and one, within `6·d·s`, or `8.5·d·s` as a length. Asking `18·d·s` to stay within the tolerance
/// keeps that under half of it, and a computed piece's own `M` under three quarters. The test of a
/// piece whose chord is shorter than `√ε` reads the inner controls' distance from its start,
/// which adds a third of that chord, `1.2·10⁻⁴`: an eighth of the tolerance where the tolerance is
/// at least [`LEAST_BOUNDED_TOLERANCE`]. The eighth left over is far more than the flat test's own
/// rounding, which is relative to the quantities it compares. Past these conditions — a tiny curve
/// at large coordinates, whose midpoints round to the spacing so that its pieces stay bent past
/// the depth its second differences promise (ADR 6469) — the answer is `None`, and the caller
/// counts.
pub(super) fn halving_depth_bound(p0: Point, p1: Point, p2: Point, p3: Point) -> Option<u8> {
    let controls = [p0, p1, p2, p3];
    let largest = controls
        .iter()
        .fold(0.0_f32, |largest, p| largest.max(p.x.abs()).max(p.y.abs()));
    if !largest.is_finite() {
        return None;
    }
    let tolerance_squared = tolerance_squared_at_least(p0, p1, p2, p3);
    if tolerance_squared < LEAST_BOUNDED_TOLERANCE * LEAST_BOUNDED_TOLERANCE {
        return None;
    }
    let mut reach_squared =
        second_difference_squared(p0, p1, p2).max(second_difference_squared(p1, p2, p3));
    // `M` falls by four a level, so its square by sixteen; the target is a quarter of the
    // tolerance, so a sixteenth of its square.
    let target = tolerance_squared / 16.0;
    let mut depth = 0_u8;
    while reach_squared > target {
        if depth >= MOST_DEPTH {
            return Some(MOST_DEPTH);
        }
        reach_squared /= 16.0;
        depth = depth.saturating_add(1);
    }
    let twice = 2.0 * largest;
    let rounding = ROUNDING_PER_LEVEL * f64::from(depth) * f64::from(twice.next_up() - twice);
    (rounding * rounding <= tolerance_squared).then_some(depth)
}

/// The square of a figure never above [`cubic_tolerance`] for the same controls, without its
/// square root. `cubic_tolerance` is the least of a quarter pixel and `2^-5` of a length that
/// `f32`'s `hypot` rounds by a unit or two in its last place, a few parts in `2^24`. Taking `2^-20`
/// of the square away allows eight such parts in the length.
///
/// **Why no root.** Under the turn gate's text page, the halving at a glyph's size is one to three
/// levels, and the libm `hypot` of the tolerance and of two second differences per curve weighed
/// more in a profile than the walk round them. A bound that took them cost as much as the count it
/// replaces. Compared as squares, the bound is a few multiplications.
fn tolerance_squared_at_least(p0: Point, p1: Point, p2: Point, p3: Point) -> f64 {
    let width = f64::from(p0.x.max(p1.x).max(p2.x).max(p3.x) - p0.x.min(p1.x).min(p2.x).min(p3.x));
    let height = f64::from(p0.y.max(p1.y).max(p2.y).max(p3.y) - p0.y.min(p1.y).min(p2.y).min(p3.y));
    let absolute = f64::from(FLATTEN_TOLERANCE);
    let relative = f64::from(RELATIVE_FLATTEN_TOLERANCE);
    let squared =
        (absolute * absolute).min(relative * relative * (width * width + height * height));
    squared * (1.0 - 1.0 / f64::from(1_u32 << 20))
}

/// The multiple of `f32`'s spacing that each level of halving may cost [`halving_depth_bound`]'s
/// reading of a piece's second differences: `8.5` as derived there, doubled so that the rounding
/// keeps under half the tolerance, and rounded up.
const ROUNDING_PER_LEVEL: f64 = 18.0;

/// The least tolerance [`halving_depth_bound`] answers for: `2^-10` pixels, eight times the third of
/// a chord `√ε` long that [`flatten_cubic`]'s test of a degenerate chord adds to a control's
/// distance. A curve whose tolerance is smaller is a few thousandths of a pixel across, and its
/// count costs three or four levels.
const LEAST_BOUNDED_TOLERANCE: f64 = 0.000_976_562_5;

/// Whether a closed polyline's `points` are convex and go round once: every turn the same
/// way (or straight on), and each coordinate changing direction at most twice round the
/// loop — which a five-pointed star, turning one way throughout but going round twice,
/// fails. Such a polygon crosses itself nowhere, which both the fill's question and the
/// stroker's rest on (ADR 1389, ADR 1397).
#[expect(clippy::arithmetic_side_effects)] // indices below the length
#[expect(clippy::float_cmp)] // signs are exactly `−1`, `0` or `+1`
pub(crate) fn convex(points: &[Point]) -> bool {
    let n = points.len();
    let steps = (0..n).filter_map(|i| {
        let (p, q) = (points[i], points[(i + 1) % n]);
        let d = (q.x - p.x, q.y - p.y);
        (d.0 != 0.0 || d.1 != 0.0).then_some(d)
    });
    let (mut first, mut previous) = (None, None::<(f32, f32)>);
    let (mut turn, mut flips) = (0.0_f32, [0_usize; 2]);
    let (mut sign_x, mut sign_y) = (0.0_f32, 0.0_f32);
    let mut look = |d: (f32, f32), turn: &mut f32, flips: &mut [usize; 2]| -> bool {
        if let Some(p) = previous {
            let cross = p.0 * d.1 - p.1 * d.0;
            if cross != 0.0 {
                if *turn != 0.0 && cross.signum() != *turn {
                    return false;
                }
                *turn = cross.signum();
            }
        }
        for (axis, (value, sign)) in [(d.0, &mut sign_x), (d.1, &mut sign_y)]
            .into_iter()
            .enumerate()
        {
            if value != 0.0 {
                if *sign != 0.0 && value.signum() != *sign {
                    flips[axis] += 1;
                }
                *sign = value.signum();
            }
        }
        previous = Some(d);
        true
    };
    for d in steps {
        first.get_or_insert(d);
        if !look(d, &mut turn, &mut flips) {
            return false;
        }
    }
    // Round the corner back to the start, so the last turn and flips are counted too.
    match first {
        Some(d) => look(d, &mut turn, &mut flips) && flips[0] <= 2 && flips[1] <= 2,
        None => true,
    }
}

/// `to − from`.
fn difference(from: Point, to: Point) -> Point {
    Point::new(to.x - from.x, to.y - from.y)
}

/// The flatness bound for one cubic: the tighter of the device tolerance and
/// [`RELATIVE_FLATTEN_TOLERANCE`] of the curve's own control-polygon diagonal
/// (ADR 0044).
///
/// The diagonal rather than the chord, because a cubic's chord can be zero while the
/// curve is not (a closed loop), and the control polygon contains the curve. Non-finite
/// coordinates cannot reach here — `Resources::upload_outline` refuses them and
/// `SceneBuilder` refuses a non-finite transform — but `min` would fall back to the
/// absolute bound if one ever did, which is the behaviour this had before.
pub(super) fn cubic_tolerance(p0: Point, p1: Point, p2: Point, p3: Point) -> f32 {
    let width = p0.x.max(p1.x).max(p2.x).max(p3.x) - p0.x.min(p1.x).min(p2.x).min(p3.x);
    let height = p0.y.max(p1.y).max(p2.y).max(p3.y) - p0.y.min(p1.y).min(p2.y).min(p3.y);
    FLATTEN_TOLERANCE.min(RELATIVE_FLATTEN_TOLERANCE * width.hypot(height))
}

/// One cubic's points, after its start, onto `out`: halved at `t = 1/2` until each piece is
/// flat to `tolerance`, and each flat piece then written as the midpoint of its two inner
/// control points followed by its end (ADR 1443).
///
/// **Why the midpoint of the inner controls.** Measured from the piece's start `p0`, the
/// region between a cubic and its chord has the signed area
/// `(3/20)·(p1×p2 + p1×p3 + 2·p2×p3)`; writing the controls as `p1 = c/3 + a·n` and
/// `p2 = 2c/3 + b·n` (`c` the chord, `n` its unit normal) that is `−(a + b)·|c|/4`, which is
/// the triangle `p0, (p1 + p2)/2, p3` exactly. So the two chords enclose the piece's own area
/// where the controls sit at the thirds of the chord, and with the controls at `α·c` and
/// `β·c` along it they miss it by `|c|·((3α − 1)·b − (3β − 2)·a)/20` — a second-order term
/// that each halving shrinks. The point is a halving of a sum, so it is
/// the same bits on every adapter, and it costs no division.
pub(super) fn flatten_cubic(
    p0: Point,
    p1: Point,
    p2: Point,
    p3: Point,
    tolerance: f32,
    depth: u8,
    out: &mut Vec<Point>,
) {
    // Flat when both controls are within tolerance of the chord: the curve is
    // bounded by the control polygon's deviation.
    let flat = {
        let dx = p3.x - p0.x;
        let dy = p3.y - p0.y;
        let d1 = ((p1.x - p0.x) * dy - (p1.y - p0.y) * dx).abs();
        let d2 = ((p2.x - p0.x) * dy - (p2.y - p0.y) * dx).abs();
        let len_sq = dx * dx + dy * dy;
        // Degenerate chord: fall back to control-point distance from p0.
        if len_sq <= f32::EPSILON {
            let c1 = (p1.x - p0.x).abs().max((p1.y - p0.y).abs());
            let c2 = (p2.x - p0.x).abs().max((p2.y - p0.y).abs());
            c1.max(c2) <= tolerance
        } else {
            (d1.max(d2)) * (d1.max(d2)) <= tolerance * tolerance * len_sq
        }
    };
    // The depth cap bounds work on hostile geometry; at 16 the segments are 2^-16 of
    // the curve and far below any tolerance a finite target can observe. The relative
    // bound cannot approach it from below: a control point is never further from the
    // chord than the control polygon's diagonal, and each split divides that distance
    // by about four, so 1/32 of the diagonal is reached in three levels whatever the
    // curve's size.
    let mid = |a: Point, b: Point| Point::new(f32::midpoint(a.x, b.x), f32::midpoint(a.y, b.y));
    let q1 = mid(p1, p2);
    if flat || depth >= MOST_DEPTH {
        out.push(q1);
        out.push(p3);
        return;
    }
    let q0 = mid(p0, p1);
    let q2 = mid(p2, p3);
    let r0 = mid(q0, q1);
    let r1 = mid(q1, q2);
    let split = mid(r0, r1);
    flatten_cubic(p0, q0, r0, split, tolerance, depth.saturating_add(1), out);
    flatten_cubic(split, r1, q2, p3, tolerance, depth.saturating_add(1), out);
}

/// The deepest [`flatten_cubic`] halves a curve: `2^MOST_DEPTH` pieces at most, each leaving two
/// points, which is what [`OutlineHalving::edges_at_most`] reads where its figures decline.
const MOST_DEPTH: u8 = 16;

/// The integer-pixel bounding box of a set of polylines, or `None` when empty.
pub(crate) fn polyline_bounds(polylines: &[Polyline]) -> Option<(f32, f32, f32, f32)> {
    let mut bounds: Option<(f32, f32, f32, f32)> = None;
    for polyline in polylines {
        for p in &polyline.points {
            bounds = Some(match bounds {
                None => (p.x, p.y, p.x, p.y),
                Some((x0, y0, x1, y1)) => (x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y)),
            });
        }
    }
    bounds
}
