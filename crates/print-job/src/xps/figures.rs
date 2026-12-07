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
