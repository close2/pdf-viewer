//! §10.7.2 and ADR 0044: **how finely a curve becomes chords, and what that costs its ink.**
//!
//! Every case here is a statement about the flatness bound. Two of the three read it out of
//! [`fill`](crate::raster::fill)'s coverage bytes, because ink is the only place a chord
//! that left the curve becomes visible — the bytes are the instrument, the bound is the
//! subject.

use raster_scene::{Point, Segment};

use crate::raster::flatten::{
    DeviceTransform, FLATTEN_TOLERANCE, OutlineHalving, cubic_tolerance, edges_at_most,
    flatten_cubic, halving_depth_bound,
};
use crate::raster::{
    PathEdges, Rule, edges_within, fill_mask, flatten, flatten_within, flattens_within,
    most_edges_of,
};

use super::IDENTITY;

/// `4(√2 − 1)/3`: the control offset, in units of the radius, of the four-cubic
/// circle — the construction the caller's shared crate uses for §8.5.3.2's dot, and
/// the one the tolerance below is stated against.
const CIRCLE_K: f32 = 0.552_284_8;

/// A circle of radius `r` about `(cx, cy)`, as the four cubics a document draws it
/// with.
fn circle_path(cx: f32, cy: f32, r: f32) -> Vec<Segment> {
    let k = CIRCLE_K * r;
    let p = |x: f32, y: f32| Point::new(cx + x, cy + y);
    vec![
        Segment::MoveTo(p(r, 0.0)),
        Segment::CubicTo {
            c1: p(r, k),
            c2: p(k, r),
            to: p(0.0, r),
        },
        Segment::CubicTo {
            c1: p(-k, r),
            c2: p(-r, k),
            to: p(-r, 0.0),
        },
        Segment::CubicTo {
            c1: p(-r, -k),
            c2: p(-k, -r),
            to: p(0.0, -r),
        },
        Segment::CubicTo {
            c1: p(k, -r),
            c2: p(r, -k),
            to: p(r, 0.0),
        },
        Segment::Close,
    ]
}

/// The area a closed path of lines and cubics encloses, in closed form, `f64`: Green's
/// theorem, where a cubic from `p0` contributes `(3/20)·(p1×p2 + p1×p3 + 2·p2×p3)` measured
/// from `p0` plus the triangle `p0×p3 / 2` (ADR 1443).
fn enclosed_area(path: &[Segment], t: DeviceTransform) -> f64 {
    let at = |p: Point| {
        (
            f64::from(t.a) * f64::from(p.x) + f64::from(t.c) * f64::from(p.y) + f64::from(t.e),
            f64::from(t.b) * f64::from(p.x) + f64::from(t.d) * f64::from(p.y) + f64::from(t.f),
        )
    };
    let cross = |a: (f64, f64), b: (f64, f64)| a.0 * b.1 - a.1 * b.0;
    let less = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0, a.1 - b.1);
    let (mut sum, mut start, mut current) = (0.0, (0.0, 0.0), (0.0, 0.0));
    for segment in path {
        match *segment {
            Segment::MoveTo(p) => {
                start = at(p);
                current = start;
            }
            Segment::LineTo(p) => {
                let to = at(p);
                sum += cross(current, to) / 2.0;
                current = to;
            }
            Segment::CubicTo { c1, c2, to } => {
                let (p1, p2, p3) = (at(c1), at(c2), at(to));
                let (a, b, c) = (less(p1, current), less(p2, current), less(p3, current));
                sum += 0.15 * (cross(a, b) + cross(a, c) + 2.0 * cross(b, c))
                    + cross(current, p3) / 2.0;
                current = p3;
            }
            Segment::Close => {
                sum += cross(current, start) / 2.0;
                current = start;
            }
        }
    }
    sum
}

/// A flattening's own polygon area and perimeter, `f64`, no rasteriser.
fn polygon_area_and_length(path: &[Segment], t: DeviceTransform) -> (f64, f64) {
    let (mut area, mut length) = (0.0, 0.0);
    for polyline in flatten(path, t) {
        let p = &polyline.points;
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            area += (f64::from(a.x) * f64::from(b.y) - f64::from(b.x) * f64::from(a.y)) / 2.0;
            length += (f64::from(b.x) - f64::from(a.x)).hypot(f64::from(b.y) - f64::from(a.y));
        }
    }
    (area, length)
}

/// **A flattened curve encloses its own area** (ADR 1443), summed with no rasteriser.
///
/// §10.7.4: "[t]he area covered by painted pixels shall always be at least as large as the
/// area of the original shape." A chord between two points of a curve lies on its concave
/// side, so an inscribed flattening takes two thirds of each piece's height times its length
/// out of the rim — 2.4 levels of 255 a rim pixel on a circle of radius 0.75 and 19.7 on one
/// of radius 24, at this tolerance. The two chords through the midpoint of each piece's inner
/// controls enclose the piece's own area to second order; the bound held here is **half a
/// coverage level per unit of rim**, `0.5/255` times the perimeter, which is the rounding a
/// coverage byte already costs a rim pixel. Circles from a quarter pixel to 96, a sheared
/// ellipse, and a closed S whose cubic inflects, each drawn both ways round.
#[test]
fn a_flattened_curve_encloses_its_own_area() {
    let sheared = DeviceTransform {
        a: 1.4,
        b: 1.0,
        c: -0.5,
        d: 0.7,
        e: 30.0,
        f: 10.0,
    };
    let s_curve = vec![
        Segment::MoveTo(Point::new(10.0, 10.0)),
        Segment::CubicTo {
            c1: Point::new(30.0, -5.0),
            c2: Point::new(20.0, 35.0),
            to: Point::new(40.0, 20.0),
        },
        Segment::LineTo(Point::new(40.0, 40.0)),
        Segment::Close,
    ];
    let mut cases: Vec<(String, Vec<Segment>, DeviceTransform)> =
        [0.25_f32, 0.75, 1.5, 3.0, 6.0, 24.0, 96.0]
            .iter()
            .map(|&r| {
                (
                    format!("circle of radius {r}"),
                    circle_path(100.3, 100.7, r),
                    IDENTITY,
                )
            })
            .collect();
    cases.push((
        "sheared ellipse".into(),
        circle_path(20.0, 20.0, 3.75),
        sheared,
    ));
    cases.push(("closed S".into(), s_curve, IDENTITY));
    for (what, path, t) in cases {
        for drawn in [path.clone(), super::stroke_set::reversed(&path)] {
            let want = enclosed_area(&drawn, t);
            let (got, rim) = polygon_area_and_length(&drawn, t);
            let per_rim = 255.0 * (got - want) / rim;
            assert!(
                per_rim.abs() <= 0.5,
                "{what}: the flattening encloses {got:.6} against the curve's {want:.6}, \
                 {per_rim:+.3} levels a unit of rim"
            );
        }
    }
}

/// A cubic with collinear control points is a straight line: flattening must not
/// bend it, so the fill equals the `LineTo` version byte for byte.
#[test]
fn collinear_cubic_equals_the_line() {
    let with_cubic = vec![
        Segment::MoveTo(Point::new(0.0, 0.0)),
        Segment::LineTo(Point::new(6.0, 0.0)),
        Segment::CubicTo {
            c1: Point::new(6.0, 2.0),
            c2: Point::new(6.0, 4.0),
            to: Point::new(6.0, 6.0),
        },
        Segment::LineTo(Point::new(0.0, 6.0)),
        Segment::Close,
    ];
    let with_line = vec![
        Segment::MoveTo(Point::new(0.0, 0.0)),
        Segment::LineTo(Point::new(6.0, 0.0)),
        Segment::LineTo(Point::new(6.0, 6.0)),
        Segment::LineTo(Point::new(0.0, 6.0)),
        Segment::Close,
    ];
    let a = fill_mask(&flatten(&with_cubic, IDENTITY), Rule::NonZero, 0, 0, 7, 7);
    let b = fill_mask(&flatten(&with_line, IDENTITY), Rule::NonZero, 0, 0, 7, 7);
    assert_eq!(a.coverage, b.coverage);
}

/// **A circle deposits its own area at every size, including the sub-pixel ones.**
///
/// The caller's `QUORRA_FEEDBACK.md` section 21.2: at diameters 0.5, 1.0 and 2.0 device
/// pixels this rasteriser deposited 36.1 %, 36.1 % and 10.1 % less ink than
/// `π·r²` — the inscribed square, the inscribed square, and the inscribed octagon,
/// which is what a quarter-pixel flatness bound admits when a whole curve is a
/// pixel across. ISO 32000-2 §10.7.2's NOTE 2 says what the bound is for: "the
/// purpose of the flatness tolerance is to control the precision of curve
/// rendering, not to draw inscribed polygons".
///
/// The area compared against is the four cubics' own, in closed form ([`enclosed_area`]),
/// and the bound is one half of a coverage step for each pixel the circle can touch,
/// either way, because coverage is quantised by `round(cov × 255)` at every one of them:
/// each piece's two chords enclose its own area (ADR 1443), so the flattening leaves no
/// shortfall of its own to allow for.
#[test]
fn a_circle_deposits_its_own_area_at_every_size() {
    // A pixel centre, so a mark of any diameter is centred in the grid rather than
    // straddling it: the touched-pixel count below is then the honest one.
    const C: f32 = 4.5;
    for diameter in [0.5_f32, 1.0, 2.0] {
        let r = diameter / 2.0;
        let mask = fill_mask(
            &flatten(&circle_path(C, C, r), IDENTITY),
            Rule::NonZero,
            0,
            0,
            9,
            9,
        );
        let ink: f32 = mask.coverage.iter().map(|b| f32::from(*b) / 255.0).sum();
        #[expect(clippy::cast_possible_truncation)] // an area of a few pixels
        let area = enclosed_area(&circle_path(C, C, r), IDENTITY) as f32;

        // Only pixels the circle reaches carry a rounding error; the rest are an
        // exact zero. `[floor(c − r), ceil(c + r))` is §10.7.4's half-open pixel
        // rule applied to the mark's own bounds.
        let touched = (C + r).ceil() - (C - r).floor();
        let quantum = touched * touched * 0.5 / 255.0;

        assert!(
            (ink - area).abs() <= quantum,
            "a circle of diameter {diameter} drew {ink:.4} against its area {area:.4}, \
             past the {quantum:.4} rounding allows"
        );
    }
}

/// **The relative bound is inert on anything big, and that is a perf statement.**
///
/// `RELATIVE_FLATTEN_TOLERANCE` enters through a `min`, so it can only ever add
/// segments, and it adds none once `extent/32 ≥ 0.25` — a control polygon 8 device
/// pixels across, which for a circle's quarter-arc cubic (diagonal `r√2`) is a
/// radius of 5.66. The population that pays for ADR 0044 is therefore bounded by
/// arithmetic rather than by hope, and the counts below pin it.
///
/// A quarter-arc of half-angle `α` puts its controls `(4/3)·r·tan(α/2)·sin(α)` from
/// its chord, so at `r = 20` the successive depths are 7.81, 2.03, 0.51 and 0.128
/// device pixels: three splits, eight pieces a quarter, **32 a turn**, each piece two
/// chords (ADR 1443). The polyline carries one point more than its 64 chords because it
/// opens on the `MoveTo` and closes by returning to it.
#[test]
fn a_large_curve_keeps_the_segment_count_it_had() {
    let big = flatten(&circle_path(40.0, 40.0, 20.0), IDENTITY);
    assert_eq!(big.len(), 1, "one subpath");
    assert_eq!(
        big[0].points.len(),
        65,
        "32 pieces a turn at r = 20, two chords each"
    );

    // The `min` is not binding anywhere on that curve: every one of its four cubics
    // spans `r√2 = 28.3` device pixels, and 28.3/32 is past a quarter pixel.
    for segment in circle_path(40.0, 40.0, 20.0) {
        if let Segment::CubicTo { c1, c2, to } = segment {
            let from = Point::new(40.0 + 20.0, 40.0);
            assert!(
                cubic_tolerance(from, c1, c2, to) >= FLATTEN_TOLERANCE,
                "the relative bound must not tighten a 28-pixel cubic"
            );
        }
    }

    // And the small ones are where it does bind: 16 pieces a turn, at every size.
    for diameter in [0.5_f32, 1.0, 2.0, 4.0] {
        let small = flatten(&circle_path(8.0, 8.0, diameter / 2.0), IDENTITY);
        assert_eq!(
            small[0].points.len(),
            33,
            "a circle of diameter {diameter} flattens to 16 pieces, two chords each"
        );
    }
}

/// `cubics` curves each `9e8` across, alternating either side of the axis: at a quarter pixel each
/// is halved to most of the flattening's depth, about 10^5 edges.
fn wide_curves(cubics: usize) -> Vec<Segment> {
    let reach = 9e8;
    let mut segments = vec![Segment::MoveTo(Point::new(0.0, 0.0))];
    for curve in 0..cubics {
        segments.push(if curve % 2 == 0 {
            Segment::CubicTo {
                c1: Point::new(reach, 0.0),
                c2: Point::new(reach, reach),
                to: Point::new(0.0, reach),
            }
        } else {
            Segment::CubicTo {
                c1: Point::new(-reach, reach),
                c2: Point::new(-reach, 0.0),
                to: Point::new(0.0, 0.0),
            }
        });
    }
    segments.push(Segment::Close);
    segments
}

/// **A path's edges are bounded, and a curve's depth is not the bound** (ADR 6317): two curves
/// halved to most of the depth are more edges than one curve may be cut into, and the path is
/// refused at a bound one edge below its count and flattened at its count.
#[test]
fn a_path_is_refused_past_the_bound_on_its_edges_and_flattened_at_it() {
    let path = wide_curves(2);
    let edges = flatten(&path, IDENTITY)
        .iter()
        .map(|polyline| polyline.points.len() as u64 - 1 + u64::from(polyline.closed))
        .sum::<u64>();
    assert!(
        edges > 1 << 17,
        "two curves past one curve's most pieces: {edges}"
    );
    assert_eq!(
        flatten_within(&path, IDENTITY, edges - 1).map(|_| ()),
        Err(PathEdges { limit: edges - 1 }),
        "one edge past the bound is refused, naming it"
    );
    assert!(
        flatten_within(&path, IDENTITY, edges).is_ok(),
        "a path at the bound is flattened"
    );
}

/// The reroute's count is the flattening's own (ADR 6317): asked of the path the flattening keeps,
/// it answers yes at the flattening's edges and no one edge below them — over a closed subpath of
/// curves, an open one of a line and a curve, and a segment after a close that starts nothing —
/// and the bound read from the depth cap is never below either.
#[test]
fn the_edge_count_without_the_points_is_the_flattening_s_own() {
    let mut path = wide_curves(2);
    path.extend([
        Segment::LineTo(Point::new(5.0, 5.0)),
        Segment::MoveTo(Point::new(10.0, 10.0)),
        Segment::LineTo(Point::new(4000.0, 10.0)),
        Segment::CubicTo {
            c1: Point::new(4000.0, 3000.0),
            c2: Point::new(10.0, 3000.0),
            to: Point::new(10.0, 2000.0),
        },
    ]);
    let edges = flatten(&path, IDENTITY)
        .iter()
        .map(|polyline| polyline.points.len() as u64 - 1 + u64::from(polyline.closed))
        .sum::<u64>();
    assert_eq!(
        edges_within(&path, IDENTITY, edges),
        Some(edges),
        "at the flattening's count, the count"
    );
    assert_eq!(
        edges_within(&path, IDENTITY, edges - 1),
        None,
        "one edge below the flattening's count"
    );
    assert!(
        flatten_within(&path, IDENTITY, edges - 1).is_err(),
        "the flattening refuses where the count says no"
    );
    assert!(most_edges_of(&path) >= edges, "the cap's bound is a bound");
}

/// The points [`flatten_cubic`] writes for one curve, and the points its halving-depth bound
/// promises at most, where the bound answers.
fn counted_and_bounded(p0: Point, p1: Point, p2: Point, p3: Point) -> (u64, Option<u64>) {
    let tolerance = cubic_tolerance(p0, p1, p2, p3);
    let mut out = Vec::new();
    flatten_cubic(p0, p1, p2, p3, tolerance, 0, &mut out);
    let bound = halving_depth_bound(p0, p1, p2, p3).map(|depth| 2_u64 << depth);
    (out.len() as u64, bound)
}

/// A deterministic stream of numbers in `[0, 1)`: the property sweep below needs many curves and
/// the same ones on every run, and a 64-bit linear congruential generator is enough for that.
struct Stream(u64);

impl Stream {
    #[expect(clippy::cast_precision_loss)] // 24 bits, exact in f32
    fn next(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 40) as f32 / (1_u64 << 24) as f32
    }
}

/// **The halving-depth bound is never below the count** (ADR 6518's point 2): over curves of every
/// shape — open, looped (`p3 = p0`), cusped and collinear — at sizes from a thousandth of a pixel to
/// a million pixels and placed from the origin to past `f32`'s whole-pixel spacing, wherever the
/// bound answers, `flatten_cubic`'s own points are at most the ones it promises. The sweep also
/// states that the bound answers on most curves at a page's coordinates and declines at the far
/// ones, so the property is not true merely because it is never asked.
#[test]
fn the_halving_depth_bound_is_never_below_the_count() {
    let mut stream = Stream(0x2814);
    let (mut answered_near, mut asked_near, mut declined_far) = (0_u32, 0_u32, 0_u32);
    for &scale in &[1e-3_f32, 0.03, 0.3, 1.0, 4.0, 17.0, 100.0, 1e3, 1e4, 1e6] {
        for &offset in &[0.0_f32, 3.0, 700.0, 1_900.0, 8_000.0, 6e4, 1e6, 2e7] {
            for shape in 0..240 {
                let mut point = || {
                    Point::new(
                        offset + scale * (stream.next() - 0.5),
                        offset + scale * (stream.next() - 0.5),
                    )
                };
                let (p0, mut p1, p2, mut p3) = (point(), point(), point(), point());
                match shape % 4 {
                    1 => p3 = p0,
                    2 => p1 = p2,
                    3 => {
                        p1 = Point::new(f32::midpoint(p0.x, p2.x), f32::midpoint(p0.y, p2.y));
                        p3 = Point::new(2.0 * p2.x - p1.x, 2.0 * p2.y - p1.y);
                    }
                    _ => {}
                }
                let (counted, bound) = counted_and_bounded(p0, p1, p2, p3);
                if let Some(bound) = bound {
                    assert!(
                        bound >= counted,
                        "the bound {bound} is below the count {counted}: \
                         {p0:?} {p1:?} {p2:?} {p3:?}"
                    );
                }
                if offset <= 1_900.0 && (0.3..=100.0).contains(&scale) {
                    asked_near += 1;
                    answered_near += u32::from(bound.is_some());
                }
                if offset >= 1e6 && scale <= 1.0 {
                    declined_far += u32::from(bound.is_none());
                }
            }
        }
    }
    assert!(
        answered_near * 10 >= asked_near * 9,
        "the bound answers {answered_near} of {asked_near} curves at a page's coordinates"
    );
    assert!(
        declined_far > 0,
        "and declines where the spacing passes the tolerance"
    );
}

/// **A tiny curve at large coordinates is counted** (ADR 6469's reason, ADR 6518's planted case).
/// At `2^23` the spacing of `f32` is one pixel, four times the tolerance. This curve's second
/// differences, a few pixels long, promise 32 points with the bound's level of slack. But its
/// midpoints round to the spacing, the pieces stay bent, and `flatten_cubic` writes 128. The bound
/// declines it, and the edges bounded for a path of it are the count's.
#[test]
fn a_tiny_curve_at_large_coordinates_is_counted() {
    let [p0, p1, p2, p3] = planted_far_curve();
    let (counted, bound) = counted_and_bounded(p0, p1, p2, p3);
    assert_eq!(
        counted, 128,
        "the midpoints round to the spacing and the halving goes on"
    );
    assert_eq!(
        bound, None,
        "the bound declines a curve whose spacing passes its tolerance"
    );
    let path = [
        Segment::MoveTo(p0),
        Segment::CubicTo {
            c1: p1,
            c2: p2,
            to: p3,
        },
        Segment::Close,
    ];
    let edges = edges_within(&path, IDENTITY, u64::MAX).expect("a count");
    assert_eq!(edges_at_most(&path, IDENTITY, u64::MAX), Some(edges));
}

/// The planted curve: four controls a few pixels apart at `2^23`, where `f32`'s spacing is a pixel.
fn planted_far_curve() -> [Point; 4] {
    let at = |dx: f32, dy: f32| Point::new(8_388_608.0 + dx, 8_388_608.0 + dy);
    [at(1.0, -3.0), at(-3.0, 4.0), at(4.0, 0.0), at(-1.0, -2.0)]
}

/// **The arches 9e8 units across still reach the cap** (ADR 6518): each curve's second
/// differences ask for more levels than the cap allows, so its bound is the cap's, and the path's
/// bounded edges are never below its counted ones.
#[test]
fn the_wide_arches_are_bounded_at_the_cap() {
    let path = wide_curves(4);
    let counted = edges_within(&path, IDENTITY, u64::MAX).expect("a count");
    let bounded = edges_at_most(&path, IDENTITY, u64::MAX).expect("a bound");
    assert!(
        bounded >= counted,
        "bounded {bounded} against counted {counted}"
    );
    assert!(
        bounded <= most_edges_of(&path),
        "and never past the cap's own bound"
    );
}

/// **The three answers decide as the count alone does** (ADR 6518's point 2): over glyph-sized
/// circles at a page's coordinates, a looped curve, a far tiny one and the arches, each asked one
/// edge below its count, at it and past it, [`flattens_within`] says yes exactly where
/// [`edges_within`] does — the cheaper answers only ever answer yes, and only where the count would.
#[test]
fn the_cheaper_answers_decide_as_the_count_does() {
    let [p0, p1, p2, p3] = planted_far_curve();
    let mut paths = vec![
        circle_path(812.0, 1_430.0, 6.0),
        circle_path(40.0, 40.0, 0.4),
        circle_path(1_500.0, 900.0, 300.0),
        wide_curves(2),
        vec![
            Segment::MoveTo(p0),
            Segment::CubicTo {
                c1: p1,
                c2: p2,
                to: p3,
            },
        ],
    ];
    paths.push(vec![
        Segment::MoveTo(Point::new(100.0, 100.0)),
        Segment::CubicTo {
            c1: Point::new(140.0, 60.0),
            c2: Point::new(60.0, 60.0),
            to: Point::new(100.0, 100.0),
        },
        Segment::Close,
    ]);
    for path in &paths {
        let count = edges_within(path, IDENTITY, u64::MAX).expect("a count");
        for most in [count - 1, count, count + 1, count.saturating_mul(3)] {
            assert_eq!(
                flattens_within(&OutlineHalving::of(path), path, IDENTITY, most),
                edges_within(path, IDENTITY, most).is_some(),
                "at most {most} edges, against a count of {count}"
            );
        }
    }
}

/// A view of `scale`, turned by `turn` radians and sheared by `shear`, then moved by `(at, at)`.
fn view(scale: f32, turn: f32, shear: f32, at: f32) -> DeviceTransform {
    let (sin, cos) = turn.sin_cos();
    DeviceTransform {
        a: scale * cos,
        b: scale * sin,
        c: scale * (shear * cos - sin),
        d: scale * (shear * sin + cos),
        e: at,
        f: at * 0.75,
    }
}

/// An outline of a few curves about the origin, `size` across, of the shapes the halving-depth
/// sweep reads — open, looped, cusped, collinear — with a line, a close and a curve whose controls
/// are one point among them.
fn sweep_outline(stream: &mut Stream, size: f32) -> Vec<Segment> {
    let mut point = || Point::new(size * (stream.next() - 0.5), size * (stream.next() - 0.5));
    let start = point();
    let mut path = vec![Segment::MoveTo(start)];
    let mut from = start;
    for curve in 0..6 {
        let (mut c1, c2, mut to) = (point(), point(), point());
        match curve % 6 {
            1 => to = from,
            2 => c1 = c2,
            3 => {
                c1 = Point::new(f32::midpoint(from.x, c2.x), f32::midpoint(from.y, c2.y));
                to = Point::new(2.0 * c2.x - c1.x, 2.0 * c2.y - c1.y);
            }
            4 => {
                path.push(Segment::LineTo(to));
                from = to;
                path.push(Segment::CubicTo {
                    c1: from,
                    c2: from,
                    to: from,
                });
                continue;
            }
            _ => {}
        }
        path.push(Segment::CubicTo { c1, c2, to });
        from = to;
    }
    path.push(Segment::Close);
    path
}

/// **An outline's own figures bound every curve's depth at every view** (ADR 6861): over outlines
/// from a thousandth of a unit to a thousand units across, under views that scale, turn, shear and
/// move them from the origin to past `f32`'s whole-pixel spacing, wherever
/// [`OutlineHalving::depth_at`] answers below the cap, every curve's own [`halving_depth_bound`]
/// answers at or below it, and [`OutlineHalving::edges_at_most`] is never below the count. The
/// sweep also states that the figures answer on most outlines a page draws, and decline at the far
/// views, so the property is not true merely because it is never asked.
#[test]
fn the_outline_bound_is_never_below_the_count() {
    let mut stream = Stream(0x2832);
    let (mut answered_near, mut asked_near, mut declined_far) = (0_u32, 0_u32, 0_u32);
    for &size in &[1e-3_f32, 0.7, 1.0, 12.0, 1_000.0] {
        for _ in 0..12 {
            let path = sweep_outline(&mut stream, size);
            let halving = OutlineHalving::of(&path);
            for &scale in &[1e-3_f32, 0.012, 0.25, 2.08, 9.0, 300.0] {
                for &(turn, shear) in &[(0.0_f32, 0.0_f32), (0.4, 0.0), (2.5, 0.3), (1.0, -1.7)] {
                    for &at in &[0.0_f32, 412.0, 1_900.0, 6e4, 2e6, 8.4e6] {
                        let device = view(scale, turn, shear, at);
                        let counted = edges_within(&path, device, u64::MAX).expect("a count");
                        let bounded = halving.edges_at_most(device);
                        assert!(
                            bounded >= counted,
                            "the outline's bound {bounded} is below the count {counted} \
                             under {device:?}: {path:?}"
                        );
                        let depth = halving.depth_at(device);
                        if let Some(depth) = depth.filter(|&depth| depth < 16) {
                            each_curve_within(&path, device, depth);
                        }
                        let across = size * scale;
                        if at <= 1_900.0 && (1.0..=400.0).contains(&across) {
                            asked_near += 1;
                            answered_near += u32::from(depth.is_some_and(|depth| depth < 16));
                        }
                        if at >= 2e6 && across <= 10.0 {
                            declined_far += u32::from(depth.is_none());
                        }
                    }
                }
            }
        }
    }
    assert!(
        answered_near * 10 >= asked_near * 9,
        "the figures answer {answered_near} of {asked_near} outlines at a page's coordinates"
    );
    assert!(
        declined_far > 0,
        "and decline where the spacing passes the tolerance"
    );
}

/// Every curve of `path` under `device`, as the walk transforms it, bounded by its own
/// [`halving_depth_bound`] at or below `depth`, or its controls one point and its two points made.
fn each_curve_within(path: &[Segment], device: DeviceTransform, depth: u8) {
    let apply = |p: Point| {
        Point::new(
            device.a * p.x + device.c * p.y + device.e,
            device.b * p.x + device.d * p.y + device.f,
        )
    };
    let mut last = None;
    for segment in path {
        match *segment {
            Segment::MoveTo(p) => last = Some(p),
            Segment::LineTo(p) => last = last.map(|_| p),
            Segment::CubicTo { c1, c2, to } => {
                if let Some(from) = last {
                    let one_point = [c1, c2, to].iter().all(|&q| q == from);
                    let own = halving_depth_bound(apply(from), apply(c1), apply(c2), apply(to));
                    assert!(
                        one_point || own.is_some_and(|own| own <= depth),
                        "a curve's own depth {own:?} against the outline's {depth} under \
                         {device:?}: {from:?} {c1:?} {c2:?} {to:?}"
                    );
                    last = Some(to);
                }
            }
            Segment::Close => last = None,
        }
    }
}

/// **A glyph moved to large coordinates by its view is counted** (ADR 6861, ADR 6469's reason): the
/// planted curve's controls stored about the origin and placed at `2^23` by the view's translation,
/// where `f32`'s spacing is a pixel. The guard is read from the stored extent and the view's
/// transform, so the figures decline, the outline's bound is the cap's, and the verdict at the
/// count and one edge below it is the count's.
#[test]
fn a_glyph_moved_far_by_its_view_reaches_the_count() {
    let far = 8_388_608.0;
    let [p0, p1, p2, p3] = planted_far_curve().map(|p| Point::new(p.x - far, p.y - far));
    let path = [
        Segment::MoveTo(p0),
        Segment::CubicTo {
            c1: p1,
            c2: p2,
            to: p3,
        },
        Segment::Close,
    ];
    let device = DeviceTransform {
        e: far,
        f: far,
        ..IDENTITY
    };
    let halving = OutlineHalving::of(&path);
    let own = halving_depth_bound(p0, p1, p2, p3).expect("about the origin the curve answers");
    assert!(
        halving.depth_at(IDENTITY).is_some_and(|depth| depth >= own),
        "and so do the outline's figures"
    );
    assert_eq!(halving.depth_at(device), None, "at 2^23 it declines");
    assert_eq!(halving.edges_at_most(device), most_edges_of(&path));
    let count = edges_within(&path, device, u64::MAX).expect("a count");
    assert_eq!(count, 129, "the planted curve's 128 points and its close");
    for most in [count - 1, count] {
        assert_eq!(
            flattens_within(&halving, &path, device, most),
            edges_within(&path, device, most).is_some(),
            "at most {most} edges, against a count of {count}"
        );
    }
    let stored_far = [
        Segment::MoveTo(planted_far_curve()[0]),
        Segment::CubicTo {
            c1: planted_far_curve()[1],
            c2: planted_far_curve()[2],
            to: planted_far_curve()[3],
        },
    ];
    assert_eq!(
        OutlineHalving::of(&stored_far).depth_at(IDENTITY),
        None,
        "stored at 2^23 and drawn where it is, it declines too"
    );
}
