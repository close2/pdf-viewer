//! The figures a path is written as, so that ECMA-388 clause 18's rendering rules draw on paper
//! what ISO 32000-2 §8.5.3 paints (ADRs 4781 to 4783).
//!
//! A `<Path>`'s geometry is drawn by clause 18, and three of its rules part from the PDF painting
//! operators' on a path the list states as it stands. Each is answered here by writing figures
//! clause 18 draws as §8.5.3 paints them, because a producer "MUST generate `OpenXPS` Documents
//! that can be accurately rendered by following the rules described in this clause" (section 18,
//! \[M11.1]):
//!
//! - **A fill that encloses no area.** Section 18.1.4: "By definition, a shape with an area width
//!   of 0 (that is, no included area) does not touch or cover any pixel centers." §10.7.4 paints
//!   the device pixels such a subpath lies on — `x y w 0 re f` is how documents rule a table — and
//!   the oracle's marks are `pdf_render::split_collapsed_fill`'s, so the subpaths that enclose an
//!   area are written as they stand and the collapsed ones as those marks, filled under the
//!   non-zero rule with the command's own paint ([`filled`], ADR 4781).
//! - **A stroked subpath of no length.** Section 18.6.8 draws "a circular dot with a diameter of
//!   the stroke thickness" for a closed one whatever its caps, and an open one's caps where they
//!   are not flat, a square cap as a square; §8.5.3.2 paints a circle under round caps and nothing
//!   under the other two. So such a subpath is never a stroked figure: it is
//!   `pdf_render::split_degenerate`'s circle, filled, under a round cap, and nothing otherwise
//!   ([`stroked`], ADR 4782).
//! - **A stroked segment of no length inside a figure.** Section 18.6.7.3: "the presence of one or
//!   more degenerate line segments between the non-degenerate line segments to be joined results in
//!   a mitered line join of only the two non-degenerate line segments with an implied
//!   `StrokeMiterLimit` attribute value of 1.0", which cuts the mitre §8.4.3.5 draws to its limit.
//!   A closing `Z` after a line back to the figure's start is such a segment — the common
//!   rectangle `m l l l l h` — and section 11.2.2.1 asks that "Line segments and curve segments
//!   SHOULD NOT be specified as zero-length" \[S4.1]. A stroked figure is therefore written without
//!   its zero-length segments, and a line back to its start before a `Z` is left to the `Z`, which
//!   draws the same segment (ADR 4783).

use pdf_render::{CollapsedFill, LineCap, Path, PathCommand, Point, Transform};

/// A fill's subpaths that enclose an area, and §10.7.4's marks for the ones that collapsed, where
/// the path has a collapsed subpath under `to_device` (the command's transform onto the job's
/// pixels); `None` where it has none and the path is written as it stands.
pub(crate) fn filled(path: &Path, to_device: Transform) -> Option<CollapsedFill> {
    if !path.collapses() {
        return None;
    }
    pdf_render::split_collapsed_fill(path, to_device)
}

/// A stroke whose mitres §8.4.3.5 keeps at some joins and bevels at others, as one outline to
/// fill under the non-zero rule (ADRs 4894 and 4966); `None` where this does not state it.
///
/// ECMA-388 section 18.6.7.3 clips a mitre past `StrokeMiterLimit` rather than bevelling it, so no
/// pen draws the two kinds of join on one path. The outline written is the one the oracle fills,
/// built by the same calls at the same resolution scale, so the geometry is the oracle's and only
/// its scan conversion is the consumer's:
///
/// - **Undashed, no curve bending more tightly than the half-width.** A mitre join is a bevel join
///   and one triangle, `(A, tip, B)`, whose base is the bevel's outer edge
///   (`pdf_render::mitre_wedges`, asked here for every kept mitre by naming 1 as the sharpest ratio
///   the caller draws itself). Drawn as two elements the stroke and the triangles would each
///   anti-alias that base and every pixel where their edges meet, and the coverages would composite
///   rather than add; so the stroker's bevelled outline and the triangles are one path, filled
///   once, the construction the oracle draws a mitre its library will not with (`render-cpu`'s
///   `draw_long_mitres`). A curve's join takes its tangent there, as the stroker's does.
/// - **A curve that may bend more tightly than the half-width.** The oracle does not offset it:
///   it fills `render_cpu::folding_stroke_outline`'s pieces, whose joins are §8.4.3.5's mitre or
///   bevel by the limit, and so does this.
/// - **A dash.** §8.4.3.6's pattern decides which joins exist, so it is cut first: the oracle's
///   dasher (`tiny_skia::Path::dash`) at the stroke's resolution scale, after
///   `pdf_render::opened_where_a_dash_ends_at_the_close`, and the dashes are stroked as the oracle
///   strokes them (`draw_stroked_outline`): the folding pieces where a curve may fold, and
///   otherwise the stroker's own outline with §8.4.3.5's limit, which bevels a join past it.
///
/// Declined, and left to the oracle's region: a subpath or segment of no length, which the oracle
/// draws as §8.5.3.2's marks apart from the outline; a width at or under the one the oracle
/// substitutes §10.7.4's marks for; a pattern with a dash of no length, whose marks are §8.5.3.2's
/// too; and a pattern past `pdf_render::dashing`'s bound, which the oracle cuts over the page's
/// grid or draws solid at its coverage.
pub(crate) fn mitred_outline(
    path: &Path,
    stroke: &pdf_render::Stroke,
    to_device: Transform,
) -> Option<Path> {
    if stroked(path, stroke.cap, stroke.width).is_some()
        || pdf_render::unmeasurable_width(to_device).is_none_or(|floor| stroke.width <= floor)
    {
        return None;
    }
    let line_cap = match stroke.cap {
        LineCap::Butt => tiny_skia::LineCap::Butt,
        LineCap::Round => tiny_skia::LineCap::Round,
        LineCap::Square => tiny_skia::LineCap::Square,
    };
    let mitred = tiny_skia::Stroke {
        width: stroke.width,
        miter_limit: stroke.miter_limit,
        line_cap,
        line_join: tiny_skia::LineJoin::Miter,
        dash: None,
    };
    let Transform { a, b, c, d, e, f } = to_device;
    let scale = tiny_skia::PathStroker::compute_resolution_scale(&tiny_skia::Transform::from_row(
        a, b, c, d, e, f,
    ));
    if !stroke.dash_array.is_empty() {
        return dashed_outline(path, stroke, &mitred, scale);
    }
    let source = to_skia(path)?;
    if let Some(pieces) = render_cpu::folding_stroke_outline(&source, &mitred, scale) {
        return Some(from_skia(&pieces));
    }
    let wedges = pdf_render::mitre_wedges(path, stroke, stroke.width / 2.0, 1.0)?;
    let bevelled = tiny_skia::Stroke {
        line_join: tiny_skia::LineJoin::Bevel,
        ..mitred
    };
    let mut out = from_skia(&source.stroke(&bevelled, scale)?);
    for command in wedges.commands() {
        out.push(*command);
    }
    Some(out)
}

/// A dashed stroke's outline as the oracle builds it: the pattern cut by its dasher at `scale`,
/// then the folding pieces where a dash's curve may fold (ADR 4966), and otherwise the dashes'
/// bevelled outline with the wedges of every mitre the limit keeps at the dashes' own joins, in one
/// path — §8.4.3.6 treats "corners within dashes" with the join style, and the oracle's
/// `draw_long_mitres` walks the same dashes.
fn dashed_outline(
    path: &Path,
    stroke: &pdf_render::Stroke,
    mitred: &tiny_skia::Stroke,
    scale: f32,
) -> Option<Path> {
    if stroke.dash_array.contains(&0.0)
        || pdf_render::dashing(path, stroke, stroke.width, None) != pdf_render::Dashing::AsStated
    {
        return None;
    }
    let opened = pdf_render::opened_where_a_dash_ends_at_the_close(
        path,
        &stroke.dash_array,
        stroke.dash_phase,
    );
    let source = to_skia(opened.as_ref().unwrap_or(path))?;
    let pattern = tiny_skia::StrokeDash::new(stroke.dash_array.clone(), stroke.dash_phase)?;
    let dashed = source.dash(&pattern, scale)?;
    if let Some(pieces) = render_cpu::folding_stroke_outline(&dashed, mitred, scale) {
        return Some(from_skia(&pieces));
    }
    let spent = pdf_render::Stroke {
        dash_array: Vec::new(),
        dash_phase: 0.0,
        ..stroke.clone()
    };
    let walked = from_skia(&dashed);
    // Every kept mitre as its wedge, as for an undashed stroke above: a dash's mitre past the
    // stroker's ratio of 90.51 would otherwise be bevelled whatever the limit says.
    let Some(wedges) = pdf_render::mitre_wedges(&walked, &spent, stroke.width / 2.0, 1.0) else {
        return dashed
            .stroke(mitred, scale)
            .map(|outline| from_skia(&outline));
    };
    let bevelled = tiny_skia::Stroke {
        line_join: tiny_skia::LineJoin::Bevel,
        ..mitred.clone()
    };
    let mut out = from_skia(&dashed.stroke(&bevelled, scale)?);
    for command in wedges.commands() {
        out.push(*command);
    }
    Some(out)
}

/// `path` as the oracle's library holds it.
fn to_skia(path: &Path) -> Option<tiny_skia::Path> {
    let mut builder = tiny_skia::PathBuilder::new();
    for command in path.commands() {
        match *command {
            PathCommand::MoveTo(Point { x, y }) => builder.move_to(x, y),
            PathCommand::LineTo(Point { x, y }) => builder.line_to(x, y),
            PathCommand::CurveTo(c1, c2, Point { x, y }) => {
                builder.cubic_to(c1.x, c1.y, c2.x, c2.y, x, y);
            }
            PathCommand::Close => builder.close(),
        }
    }
    builder.finish()
}

/// An outline of the oracle's library as a path of the list.
fn from_skia(outline: &tiny_skia::Path) -> Path {
    let mut out = Path::new();
    let mut current = Point::new(0.0, 0.0);
    let point = |p: tiny_skia::Point| Point::new(p.x, p.y);
    for segment in outline.segments() {
        match segment {
            tiny_skia::PathSegment::MoveTo(p) => {
                current = point(p);
                out.push(PathCommand::MoveTo(current));
            }
            tiny_skia::PathSegment::LineTo(p) => {
                current = point(p);
                out.push(PathCommand::LineTo(current));
            }
            // A quadratic is the cubic whose control points lie two thirds of the way to its own
            // control point from each end, exactly.
            tiny_skia::PathSegment::QuadTo(control, end) => {
                let (q, end) = (point(control), point(end));
                let third = |from: Point| {
                    Point::new(
                        from.x + (q.x - from.x) * 2.0 / 3.0,
                        from.y + (q.y - from.y) * 2.0 / 3.0,
                    )
                };
                out.push(PathCommand::CurveTo(third(current), third(end), end));
                current = end;
            }
            tiny_skia::PathSegment::CubicTo(c1, c2, end) => {
                current = point(end);
                out.push(PathCommand::CurveTo(point(c1), point(c2), current));
            }
            tiny_skia::PathSegment::Close => out.push(PathCommand::Close),
        }
    }
    out
}

/// What a stroke is written as where its path is not written as it stands.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Stroked {
    /// The figures stroked with the command's pen; empty where none has a length.
    pub figures: Path,
    /// §8.5.3.2's circles, filled under the non-zero rule with the stroking paint; empty under a
    /// butt or a projecting square cap.
    pub dots: Path,
}

/// The figures a stroke of `width` under `cap` is written as, or `None` where `path` has no
/// subpath and no segment of zero length and is written as it stands.
pub(crate) fn stroked(path: &Path, cap: LineCap, width: f32) -> Option<Stroked> {
    let split = pdf_render::split_degenerate(path, cap, width, None);
    let (with_length, dots) = match &split {
        Some(split) => (&split.stroked, split.dots.clone()),
        None => (path, Path::new()),
    };
    let figures = without_zero_length(with_length);
    if split.is_none() && figures.is_none() {
        return None;
    }
    Some(Stroked {
        figures: figures.unwrap_or_else(|| with_length.clone()),
        dots,
    })
}

/// `path` without its zero-length segments, and without a line back to a figure's start that a
/// `Close` follows; `None` where there is neither.
///
/// Each removal leaves the set §8.4.3.2 strokes unchanged: a segment of no length adds no point
/// to it and turns no join, and the `Close` appends the line it replaces (§8.5.2.1's `h`). It
/// leaves the area §8.5.3.3 fills unchanged too: a segment of no length bounds nothing, and the
/// line back is the one §8.5.3.1 closes an open subpath with before it fills (ADR 4809).
pub(crate) fn without_zero_length(path: &Path) -> Option<Path> {
    let commands = path.commands();
    let mut kept = Path::new();
    let mut removed = false;
    let mut current: Option<Point> = None;
    let mut start: Option<Point> = None;
    for (index, command) in commands.iter().enumerate() {
        let closes_next = matches!(
            commands.get(index.saturating_add(1)),
            Some(PathCommand::Close)
        );
        let drop = match *command {
            PathCommand::MoveTo(p) => {
                current = Some(p);
                start = Some(p);
                false
            }
            PathCommand::LineTo(p) => {
                let drop = current == Some(p) || (closes_next && start == Some(p));
                current = Some(p);
                drop
            }
            PathCommand::CurveTo(a, b, p) => {
                let drop = current.is_some_and(|at| [a, b, p].iter().all(|q| *q == at));
                current = Some(p);
                drop
            }
            PathCommand::Close => {
                current = start;
                false
            }
        };
        if drop {
            removed = true;
        } else {
            kept.push(*command);
        }
    }
    removed.then_some(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(commands: &[PathCommand]) -> Path {
        let mut path = Path::new();
        for command in commands {
            path.push(*command);
        }
        path
    }

    fn at(x: f32, y: f32) -> Point {
        Point::new(x, y)
    }

    /// ADR 4966's three routes, told apart by the outline's own shape: the gentle curve of
    /// `stated_constructions.rs` is offset by the stroker, so its outline carries curves and the
    /// bevelled join's wedges; the loop of about 2 units under a width of 8 folds, and is the
    /// oracle's pieces, which are polygons, flattened; a dashed path is the dashes' outline,
    /// one closed figure per dash at least.
    #[test]
    fn each_mixed_mitre_takes_the_oracles_route() {
        use PathCommand::{Close, CurveTo, LineTo, MoveTo};
        let stroke = pdf_render::Stroke {
            width: 8.0,
            adjust: false,
            cap: LineCap::Butt,
            join: pdf_render::LineJoin::Miter,
            miter_limit: 10.0,
            dash_array: vec![],
            dash_phase: 0.0,
        };
        let device = Transform {
            a: 150.0 / 72.0,
            b: 0.0,
            c: 0.0,
            d: 150.0 / 72.0,
            e: 0.0,
            f: 0.0,
        };
        let curves = |outline: &Path| {
            outline
                .commands()
                .iter()
                .filter(|command| matches!(command, CurveTo(..)))
                .count()
        };
        let closes = |outline: &Path| {
            outline
                .commands()
                .iter()
                .filter(|command| matches!(command, Close))
                .count()
        };
        let gentle = path(&[
            MoveTo(at(20.0, 20.0)),
            LineTo(at(80.0, 20.0)),
            CurveTo(at(80.0, 40.0), at(85.0, 60.0), at(80.0, 80.0)),
            LineTo(at(90.0, 20.0)),
        ]);
        let outline = mitred_outline(&gentle, &stroke, device).expect("stated");
        assert!(curves(&outline) > 0, "{outline:?}");
        let folding = path(&[
            MoveTo(at(20.0, 20.0)),
            LineTo(at(80.0, 20.0)),
            LineTo(at(80.0, 80.0)),
            CurveTo(at(83.0, 83.0), at(77.0, 83.0), at(80.0, 80.0)),
            LineTo(at(70.0, 91.0)),
        ]);
        let outline = mitred_outline(&folding, &stroke, device).expect("stated");
        assert_eq!(curves(&outline), 0, "{outline:?}");
        let lines = path(&[
            MoveTo(at(20.0, 20.0)),
            LineTo(at(80.0, 20.0)),
            LineTo(at(80.0, 80.0)),
            LineTo(at(90.0, 20.0)),
        ]);
        let dashed = pdf_render::Stroke {
            dash_array: vec![45.0, 10.0],
            ..stroke.clone()
        };
        let outline = mitred_outline(&lines, &dashed, device).expect("stated");
        assert!(closes(&outline) >= 4, "{outline:?}");
        let zero = pdf_render::Stroke {
            dash_array: vec![0.0, 10.0],
            ..stroke
        };
        assert_eq!(mitred_outline(&lines, &zero, device), None);
    }

    /// The rectangle closed by a line back to its start, with a repeated corner: the line and the
    /// repetition go, the `Close` stays.
    #[test]
    fn a_figures_zero_length_segments_and_its_line_back_before_a_close_are_left_out() {
        use PathCommand::{Close, CurveTo, LineTo, MoveTo};
        let drawn = path(&[
            MoveTo(at(0.0, 0.0)),
            LineTo(at(10.0, 0.0)),
            LineTo(at(10.0, 0.0)),
            CurveTo(at(10.0, 0.0), at(10.0, 0.0), at(10.0, 0.0)),
            LineTo(at(10.0, 10.0)),
            LineTo(at(0.0, 0.0)),
            Close,
            LineTo(at(5.0, 5.0)),
        ]);
        let expected = path(&[
            MoveTo(at(0.0, 0.0)),
            LineTo(at(10.0, 0.0)),
            LineTo(at(10.0, 10.0)),
            Close,
            LineTo(at(5.0, 5.0)),
        ]);
        assert_eq!(without_zero_length(&drawn), Some(expected));
        let open = path(&[
            MoveTo(at(0.0, 0.0)),
            LineTo(at(1.0, 0.0)),
            LineTo(at(0.0, 0.0)),
        ]);
        assert_eq!(
            without_zero_length(&open),
            None,
            "an open figure keeps its way back"
        );
    }

    /// §8.5.3.2: a subpath of no length is a circle under a round cap and nothing under the
    /// others, never a figure clause 18 would stroke.
    #[test]
    fn a_subpath_of_no_length_is_a_dot_under_a_round_cap_and_nothing_otherwise() {
        use PathCommand::{Close, LineTo, MoveTo};
        let drawn = path(&[
            MoveTo(at(0.0, 0.0)),
            LineTo(at(10.0, 0.0)),
            MoveTo(at(5.0, 5.0)),
            Close,
        ]);
        let line = path(&[MoveTo(at(0.0, 0.0)), LineTo(at(10.0, 0.0))]);
        for cap in [LineCap::Butt, LineCap::Square] {
            let written = stroked(&drawn, cap, 2.0).expect("a subpath of no length");
            assert_eq!(written.figures, line);
            assert!(written.dots.is_empty(), "{cap:?}");
        }
        let round = stroked(&drawn, LineCap::Round, 2.0).expect("a subpath of no length");
        assert_eq!(round.figures, line);
        assert!(!round.dots.is_empty());
        assert_eq!(stroked(&line, LineCap::Square, 2.0), None);
    }
}
