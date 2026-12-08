//! A glyph or another path filled with a tiling pattern (ISO 32000-2 §8.7.3) as the `<Path>` of its
//! outline filled by a tiled `VisualBrush` of the pattern's cell (ECMA-388 sections 13.3 and 13.4),
//! a glyph's beside a run that carries its text (ADRs 4837, 4981, 4982 and 5031).
//!
//! The interpretation states what it expanded in [`TilingMark`]: the cell as it was drawn once,
//! before `fold_repeated_marks`, and the lattice it was copied over. This module turns that into the
//! brush's numbers — ADR 4837's five points — or names why the glyph keeps its tiles:
//!
//! 1. **The lattice.** `Viewbox` = `Viewport` = `(x0, y0, |XStep|, |YStep|)` in pattern space, the
//!    brush's `Transform` the pattern matrix carried into the element's space. A negative step
//!    names the same lattice as its magnitude.
//! 2. **The cell and its `/BBox`.** The `Visual` holds every copy of the cell whose box meets the
//!    viewbox, each clipped to its own box by the clip the interpretation drew it under, so cells
//!    that overlap (a step smaller than the box) and cells with gaps (a step larger) both tile as
//!    §8.7.3.1 places them.
//! 3. **Uncoloured cells** arrive with their colour already poured in.
//! 4. **Transparency** is section 18.7.4's per-tile canvas, which differs from §8.7.3.1's painting
//!    of each copy only where copies overlap — and those are inside one `Visual`.
//! 5. **Small tiles** below [`SMALLEST_TILE`] device pixels keep their tiles.

use std::sync::Arc;

use pdf_render::{Path, TiledPart, TilingMark, Transform};

/// The smallest distance, in device pixels, between the two pairs of opposite sides of a tile that
/// is written as a brush: 2 (ADR 4982).
///
/// ECMA-388 section 18.7.1 lets a consumer average a tile whose width and height are "nearly zero"
/// into one colour \[S11.26], lets implementations differ where one of them is \[O11.21], and asks a
/// producer to "avoid producing such extreme cases" \[S11.27]; it never says how near zero is. A
/// tile is a sampled picture once a consumer renders it to its section 18.7.4 work canvas, and a
/// side sampled by fewer than two pixels cannot hold one change of colour across it (the sampling
/// theorem's two samples a period), so below that the consumer's tile is no longer the cell and the
/// clause's permission to average it is the likely outcome. The oracle draws such a lattice copy by
/// copy, and the list's tiles are what the job then writes.
pub(crate) const SMALLEST_TILE: f32 = 2.0;

/// The most copies of the cell one `Visual` holds: cells that overlap their neighbours by more than
/// this many keep their tiles, a bound on the markup rather than a clause's.
const MOST_COPIES: usize = 64;

/// A glyph or a path the side tables name as filled with a tiling pattern: the region the tiling
/// was cut to, and what it expanded.
#[derive(Debug, Clone)]
pub(crate) struct TiledRegion {
    /// The glyph's or the path's outline, which no command fills.
    pub(crate) outline: Arc<Path>,
    /// The outline's space (glyph space, or the path's user space) to the list's space.
    pub(crate) transform: Transform,
    /// Which painting of the outline the tiling was the colour of: a fill under its rule (a
    /// glyph's is non-zero), or a stroke (ADR 5045).
    pub(crate) part: TiledPart,
    /// Whether the outline is a glyph's, whose text a run carries beside the brush (ADR 4981);
    /// else a path's, which is the brush's element alone (ADR 5031).
    pub(crate) glyph: bool,
    /// What the tiling expanded.
    pub(crate) tiling: Arc<TilingMark>,
}

/// The brush a tiled region is written with.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Brush {
    /// `Viewbox` and `Viewport`: `x, y, width, height` in pattern space.
    pub(crate) viewbox: [f32; 4],
    /// The brush's `Transform`: pattern space to the element's (glyph) space.
    pub(crate) transform: Transform,
    /// Each copy's canvas: the list's space, where the cell's commands are, into the visual's
    /// (pattern) space, moved to the copy's lattice position.
    pub(crate) copies: Vec<Transform>,
}

/// Why a tiled region keeps its tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kept {
    /// Point 5: the tile is narrower than [`SMALLEST_TILE`] device pixels.
    UnderTheBound,
    /// Something section 13.4 cannot place: a singular matrix, no `/BBox` to bound the copies by, a
    /// step that is not finite, or more than [`MOST_COPIES`] copies.
    NotABrush,
}

/// The brush for `region` printed through `to_device` (the list's space to the job's pixels).
pub(crate) fn brush(region: &TiledRegion, to_device: Transform) -> Result<Brush, Kept> {
    let tiling = &region.tiling;
    let (width, height) = (tiling.step.0.abs(), tiling.step.1.abs());
    if !(width.is_normal() && height.is_normal()) {
        return Err(Kept::NotABrush);
    }
    // §8.7.3.1 requires `/BBox`; a cell without one is not clipped, so nothing bounds which copies
    // reach a tile.
    let Some(corners) = tiling.bbox else {
        return Err(Kept::NotABrush);
    };
    let (x0, x1) = (corners[0].min(corners[2]), corners[0].max(corners[2]));
    let (y0, y1) = (corners[1].min(corners[3]), corners[1].max(corners[3]));

    // Point 5: the tile's two altitudes in device pixels, the parallelogram's area over each side.
    let placed = tiling.matrix.then(to_device);
    let along = f64::from(placed.a.hypot(placed.b)) * f64::from(width);
    let across = f64::from(placed.c.hypot(placed.d)) * f64::from(height);
    let area = f64::from(placed.determinant()).abs() * f64::from(width) * f64::from(height);
    if !(along.is_normal() && across.is_normal() && area.is_normal()) {
        return Err(Kept::NotABrush);
    }
    let smallest = f64::from(SMALLEST_TILE);
    if area / along < smallest || area / across < smallest {
        return Err(Kept::UnderTheBound);
    }

    let into_element = invert_wide(region.transform).ok_or(Kept::NotABrush)?;
    let into_pattern = invert_wide(then_wide(
        Transform::translate(tiling.site.0, tiling.site.1),
        tiling.matrix,
    ))
    .ok_or(Kept::NotABrush)?;
    // Point 2: the copies at lattice offsets `(i·width, j·height)` whose box `[x0, x1] × [y0, y1]`,
    // so moved, meets the viewbox `[x0, x0 + width] × [y0, y0 + height]` in more than an edge.
    let columns = offsets(x1 - x0, width).ok_or(Kept::NotABrush)?;
    let rows = offsets(y1 - y0, height).ok_or(Kept::NotABrush)?;
    if columns.len().saturating_mul(rows.len()) > MOST_COPIES {
        return Err(Kept::NotABrush);
    }
    let mut copies = Vec::with_capacity(columns.len().saturating_mul(rows.len()));
    for row in &rows {
        for column in &columns {
            copies.push(then_wide(into_pattern, Transform::translate(*column, *row)));
        }
    }
    Ok(Brush {
        viewbox: [x0, y0, width, height],
        transform: then_wide(tiling.matrix, into_element),
        copies,
    })
}

/// `first` then `second`, multiplied in `f64` and rounded to `f32` once.
///
/// A brush's tile is the cell carried through four maps and back — the copy's, the lattice's, the
/// brush's and the element's — whose product, for a tile's own marks, is a translation of the
/// list's space. Each `f32` product rounds again; a consumer that rasterises to a position quantum
/// turns the accumulated ulps into a different level on an edge pixel, which a mark the list states
/// once does not have (ADR 4981). Multiplied wide, every map a tile is placed by is one rounding
/// from its exact value.
#[expect(
    clippy::many_single_char_names,
    reason = "a matrix's six entries, named as `Transform` names them"
)]
pub(crate) fn then_wide(first: Transform, second: Transform) -> Transform {
    let [a, b, c, d, e, f] = wide(first);
    let [p, q, r, s, t, u] = wide(second);
    narrow([
        a.mul_add(p, b * r),
        a.mul_add(q, b * s),
        c.mul_add(p, d * r),
        c.mul_add(q, d * s),
        e.mul_add(p, f.mul_add(r, t)),
        e.mul_add(q, f.mul_add(s, u)),
    ])
}

/// The inverse of `transform`, computed in `f64` and rounded once; `None` where it is singular.
#[expect(
    clippy::many_single_char_names,
    reason = "a matrix's six entries, named as `Transform` names them"
)]
pub(crate) fn invert_wide(transform: Transform) -> Option<Transform> {
    let [a, b, c, d, e, f] = wide(transform);
    let det = a.mul_add(d, -(b * c));
    if !det.is_normal() {
        return None;
    }
    let inverse = narrow([
        d / det,
        -b / det,
        -c / det,
        a / det,
        c.mul_add(f, -(d * e)) / det,
        b.mul_add(e, -(a * f)) / det,
    ]);
    [
        inverse.a, inverse.b, inverse.c, inverse.d, inverse.e, inverse.f,
    ]
    .iter()
    .all(|value| value.is_finite())
    .then_some(inverse)
}

fn wide(transform: Transform) -> [f64; 6] {
    let Transform { a, b, c, d, e, f } = transform;
    [a, b, c, d, e, f].map(f64::from)
}

#[expect(
    clippy::many_single_char_names,
    reason = "a matrix's six entries, named as `Transform` names them"
)]
fn narrow([a, b, c, d, e, f]: [f64; 6]) -> Transform {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the one rounding to f32 this construction makes"
    )]
    let [a, b, c, d, e, f] = [a, b, c, d, e, f].map(|value| value as f32);
    Transform::new(a, b, c, d, e, f)
}

/// The lattice offsets `k·step` along one axis, `k` an integer, at which a box `extent` long that
/// starts where the tile starts still overlaps the tile `[0, step]`: `k·step < step` and
/// `extent + k·step > 0`, so `k` runs from the first above `−extent/step` up to zero. `None` past
/// [`MOST_COPIES`] or for an extent that is not finite.
fn offsets(extent: f32, step: f32) -> Option<Vec<f32>> {
    if !extent.is_finite() || extent < 0.0 {
        return None;
    }
    let mut out = Vec::new();
    let mut k = 0_i32;
    loop {
        // An integer of at most `MOST_COPIES` in magnitude, exact in f32.
        #[expect(
            clippy::cast_precision_loss,
            reason = "at most MOST_COPIES in magnitude"
        )]
        let at = k as f32 * step;
        if extent + at <= 0.0 {
            break;
        }
        out.push(at);
        if out.len() > MOST_COPIES {
            return None;
        }
        k = k.checked_sub(1)?;
    }
    out.reverse();
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_one_step_wide_is_one_copy_and_two_steps_wide_is_two() {
        assert_eq!(offsets(10.0, 10.0), Some(vec![0.0]));
        assert_eq!(offsets(6.0, 10.0), Some(vec![0.0]));
        assert_eq!(offsets(20.0, 10.0), Some(vec![-10.0, 0.0]));
        assert_eq!(offsets(25.0, 10.0), Some(vec![-20.0, -10.0, 0.0]));
    }

    #[test]
    fn a_box_past_the_bound_on_copies_is_no_brush() {
        assert_eq!(offsets(1_000.0, 1.0), None);
    }
}
