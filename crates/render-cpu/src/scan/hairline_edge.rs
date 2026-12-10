//! A hairline is drawn on the page's grid and where no edge of a surface is near it — ISO 32000-2
//! §10.7.4, ADR 5565.
//!
//! A strip or a window is a part of the page, and §10.7.4 fixes the pixel it shows as the half-open
//! square `[i, i+1) × [j, j+1)` of the page's own grid, so a hairline owes each pixel of a surface
//! what it owes the same pixel of the page. `tiny-skia`'s anti-aliased hairline does not keep that
//! at a surface's first row or first column. Each step of it writes a pair of pixels across the
//! line, and its blitters clamp the pair into the surface before writing it: the position is taken
//! as `fy.max(0)` and the pair's first row as `lower_y.max(1) - 1`, so a pair whose first row is the
//! row above the surface is written one row lower, at the coverage of a clamped position. A
//! hairline within a pixel and a half above a strip's or a window's first row was drawn a row lower
//! in it, or, on a surface of one row, not at all; and the library's scalar clipper chops a segment
//! at the surface's edge besides, which moves the start its fixed-point walk is stepped from. On
//! `poppler-57-0.pdf` at 0.25 the first mark it reached was the round dot of a stroke under
//! `/SA`, which §10.7.5 draws one pixel wide: 170 and 174 on the page in rows 319 and 320, nothing
//! in a one-row window of row 320, and 171 and 160 in rows 320 and 321 of a three-row one.
//!
//! What closes it is to hand the library a surface whose edges are not near the hairline: where the
//! hairline's reach crosses the surface's edge, it is drawn on a scratch surface holding all of
//! that reach, at a corner fixed on the page's grid, with the surface's pixels copied in and the
//! ones inside the surface copied back. Every division of the page then draws the same hairline at
//! the same place in the same scratch surface, by the library's own arithmetic, and the page drawn
//! whole takes the same road where the page's own edge is near the hairline.
//!
//! The vertices are the page's own, less a whole number of pixels (`surface::on_surface`, ADR
//! 2133), wherever a surface is not the page: the hairline is the stroke the library draws after
//! mapping the path, so the library is handed it mapped, and §8.4.3.2's thinnest line is the same
//! width under either. A dashed hairline is cut into its dashes first, as the library cuts them in
//! the path's own space, and its dashes take the same road (ADR 5701). A stroke the library would
//! not draw as a hairline is left to the library's own call.

use super::Place;

/// How far past its vertices the library's hairline can mark, or ask its clip about, in pixels:
/// its round or square cap's half pixel, the anti-aliased pair's second pixel, and the pixel of
/// margin its own culling takes, rounded up.
const REACH: f32 = 4.0;

/// The most pixels a scratch surface may hold. A hairline across a page whose reach passes this
/// is drawn by the library's own call, as it was before ADR 5565.
const SCRATCH_LIMIT: u64 = 1 << 22;

/// The widest and tallest scratch surface: past it the library draws through its own tiler, whose
/// tiles have edges of their own.
const SCRATCH_SIDE: i64 = 8191;

/// The library's own test for a stroke it draws as a hairline (`tiny-skia`'s `treat_as_hairline`),
/// and the coverage it draws it at: a width of zero at full coverage, and an anti-aliased stroke
/// whose width under `at` is at most a pixel each way at the mean of the two.
fn hairline_coverage(
    paint: &tiny_skia::Paint<'_>,
    style: &tiny_skia::Stroke,
    at: tiny_skia::Transform,
) -> Option<f32> {
    // The library's own approximate length, which decides its own test.
    fn fast_len(x: f32, y: f32) -> f32 {
        let (x, y) = (x.abs(), y.abs());
        let (long, short) = if x < y { (y, x) } else { (x, y) };
        long + short * 0.5
    }
    if style.width == 0.0 {
        return Some(1.0);
    }
    if !paint.anti_alias {
        return None;
    }
    let along = fast_len(at.sx * style.width, at.ky * style.width);
    let across = fast_len(at.kx * style.width, at.sy * style.width);
    // The library's `ave`, `(a + b) * 0.5`: halving the rounded sum is exact, so it is the
    // rounded midpoint this computes, to the bit.
    (along <= 1.0 && across <= 1.0).then_some(f32::midpoint(along, across))
}

/// A rectangle of the page's grid, in whole pixels, as `[left, right) × [top, bottom)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pixels {
    left: i64,
    top: i64,
    right: i64,
    bottom: i64,
}

impl Pixels {
    /// The pixels `bounds` reaches, grown by [`REACH`]; `None` past what `f32` states a whole
    /// pixel of.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "each value is floored or ceiled and checked to lie within ±2^24 before the cast"
    )]
    fn reached(bounds: tiny_skia::Rect) -> Option<Self> {
        let whole =
            |value: f32| (value.is_finite() && value.abs() < 16_777_216.0).then_some(value as i64);
        Some(Self {
            left: whole((bounds.left() - REACH).floor())?,
            top: whole((bounds.top() - REACH).floor())?,
            right: whole((bounds.right() + REACH).ceil())?,
            bottom: whole((bounds.bottom() + REACH).ceil())?,
        })
    }

    fn width(self) -> i64 {
        self.right.saturating_sub(self.left)
    }

    fn height(self) -> i64 {
        self.bottom.saturating_sub(self.top)
    }

    fn contains(self, other: Self) -> bool {
        self.left <= other.left
            && self.top <= other.top
            && self.right >= other.right
            && self.bottom >= other.bottom
    }

    fn intersect(self, other: Self) -> Option<Self> {
        let met = Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        };
        (met.width() > 0 && met.height() > 0).then_some(met)
    }
}

/// Strokes `path` under `style` in `paint` onto `pixmap` through `mask` as a hairline drawn where
/// no surface's edge is near it, and returns whether it did. `false`, with nothing drawn, where the
/// library would not draw the stroke as a hairline, where its dashes cannot be cut, where the
/// surface is the page and the hairline is clear of its edges — the library's own call is then this
/// one — and where a scratch surface cannot be made; the caller then makes the library's own call.
pub(super) fn stroke(
    pixmap: &mut tiny_skia::PixmapMut<'_>,
    path: &tiny_skia::Path,
    paint: &tiny_skia::Paint<'_>,
    style: &tiny_skia::Stroke,
    place: Place,
    mask: Option<&tiny_skia::Mask>,
) -> bool {
    let Some(coverage) = hairline_coverage(paint, style, place.at) else {
        return false;
    };
    // A dashed hairline is cut into its dashes where the library cuts them, in the path's own
    // space at the resolution the mark's matrix states, which every surface's matrix states alike:
    // the dashes are then the same path on every surface, and each is the undashed hairline the
    // library would draw.
    let dashed;
    let undashed;
    let (path, style) = match &style.dash {
        None => (path, style),
        Some(dash) => {
            let scale = tiny_skia::PathStroker::compute_resolution_scale(&place.at);
            let Some(cut) = path.dash(dash, scale) else {
                return false;
            };
            dashed = cut;
            undashed = tiny_skia::Stroke {
                dash: None,
                ..style.clone()
            };
            (&dashed, &undashed)
        }
    };
    let (width, height) = (pixmap.width(), pixmap.height());
    if mask.is_some_and(|mask| mask.width() != width || mask.height() != height) {
        return false;
    }
    let Some(on_grid) = path.clone().transform(place.grid) else {
        return false;
    };
    let Some(reach) = Pixels::reached(on_grid.bounds()) else {
        return false;
    };
    let surface = Pixels {
        left: i64::from(place.corner.0),
        top: i64::from(place.corner.1),
        right: i64::from(place.corner.0).saturating_add(i64::from(width)),
        bottom: i64::from(place.corner.1).saturating_add(i64::from(height)),
    };
    // A hairline that reaches nothing of the surface is the library's to cull.
    if surface.intersect(reach).is_none() {
        return false;
    }
    // The paint as `stroke_path` positions it under the surface's matrix, and the stroke as the
    // library draws the mapped hairline: the width is the coverage, which the library's own test
    // returns unchanged for a width under no matrix.
    let mut paint = paint.clone();
    paint.shader.transform(place.paint);
    let style = tiny_skia::Stroke {
        width: if style.width == 0.0 { 0.0 } else { coverage },
        ..style.clone()
    };
    if surface.contains(reach) {
        if place.corner == (0, 0) && place.paint == place.at {
            return false;
        }
        return on_the_surface(pixmap, &on_grid, &paint, &style, surface, mask);
    }
    beyond_the_edge(pixmap, (&on_grid, &paint, &style), (surface, reach), mask)
}

/// The hairline `on_grid`, the page's vertices, drawn on `pixmap`, which shows `surface` of the
/// page, with the surface's corner taken off.
fn on_the_surface(
    pixmap: &mut tiny_skia::PixmapMut<'_>,
    on_grid: &tiny_skia::Path,
    paint: &tiny_skia::Paint<'_>,
    style: &tiny_skia::Stroke,
    surface: Pixels,
    mask: Option<&tiny_skia::Mask>,
) -> bool {
    let Some(stated) = moved(on_grid, surface) else {
        return false;
    };
    pixmap.stroke_path(
        &stated,
        paint,
        style,
        tiny_skia::Transform::identity(),
        mask,
    );
    true
}

/// `on_grid` less `corner`'s first column and row, a whole number of pixels, which is exact for
/// every vertex of a page `f32` states (`surface::on_surface`).
#[expect(
    clippy::cast_precision_loss,
    reason = "`Pixels::reached` and a surface's corner are within ±2^24, which f32 holds exactly"
)]
fn moved(on_grid: &tiny_skia::Path, corner: Pixels) -> Option<tiny_skia::Path> {
    on_grid
        .clone()
        .transform(tiny_skia::Transform::from_translate(
            -(corner.left as f32),
            -(corner.top as f32),
        ))
}

/// The byte ranges of `overlap`'s rows: in a buffer of `bytes` a pixel showing `from`, and in one
/// showing `into`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`overlap` lies inside both rectangles, so every offset is non-negative and within a \
              buffer that exists"
)]
fn rows(
    overlap: Pixels,
    (from, into): (Pixels, Pixels),
    bytes: usize,
) -> impl Iterator<Item = (std::ops::Range<usize>, std::ops::Range<usize>)> {
    let across = (overlap.width() as usize).saturating_mul(bytes);
    let span = move |of: Pixels, row: i64| {
        let start = (row.saturating_sub(of.top) as usize)
            .saturating_mul(of.width() as usize)
            .saturating_add(overlap.left.saturating_sub(of.left) as usize)
            .saturating_mul(bytes);
        start..start.saturating_add(across)
    };
    (overlap.top..overlap.bottom).map(move |row| (span(from, row), span(into, row)))
}

/// [`stroke`]'s construction where the hairline's reach crosses the surface's edge: the reach drawn
/// on a scratch surface whose corner is the reach's own on the page, the surface's pixels and
/// mask copied in where the two meet, and copied back after. Returns `false` where the scratch
/// surface cannot be made, before anything is drawn.
fn beyond_the_edge(
    pixmap: &mut tiny_skia::PixmapMut<'_>,
    (on_grid, paint, style): (&tiny_skia::Path, &tiny_skia::Paint<'_>, &tiny_skia::Stroke),
    (surface, reach): (Pixels, Pixels),
    mask: Option<&tiny_skia::Mask>,
) -> bool {
    let (Ok(across), Ok(down)) = (u32::try_from(reach.width()), u32::try_from(reach.height()))
    else {
        return false;
    };
    if reach.width() > SCRATCH_SIDE
        || reach.height() > SCRATCH_SIDE
        || u64::from(across).saturating_mul(u64::from(down)) > SCRATCH_LIMIT
    {
        return false;
    }
    let (Some(overlap), Some(stated), Some(mut scratch)) = (
        surface.intersect(reach),
        moved(on_grid, reach),
        tiny_skia::Pixmap::new(across, down),
    ) else {
        return false;
    };
    for (on_surface, in_scratch) in rows(overlap, (surface, reach), 4) {
        let (Some(from), Some(into)) = (
            pixmap.data_mut().get(on_surface),
            scratch.data_mut().get_mut(in_scratch),
        ) else {
            return false;
        };
        into.copy_from_slice(from);
    }
    let scratch_mask = match mask {
        None => None,
        Some(mask) => {
            let Some(mut part) = tiny_skia::Mask::new(across, down) else {
                return false;
            };
            for (on_mask, in_part) in rows(overlap, (surface, reach), 1) {
                let (Some(from), Some(into)) =
                    (mask.data().get(on_mask), part.data_mut().get_mut(in_part))
                else {
                    return false;
                };
                into.copy_from_slice(from);
            }
            Some(part)
        }
    };
    // The paint is positioned on the surface, and the scratch surface's first pixel is the
    // surface's pixel at the reach's corner less the surface's: a whole number of pixels.
    #[expect(
        clippy::cast_precision_loss,
        reason = "both corners are within ±2^24, which f32 holds exactly"
    )]
    let shift = tiny_skia::Transform::from_translate(
        -(reach.left.saturating_sub(surface.left) as f32),
        -(reach.top.saturating_sub(surface.top) as f32),
    );
    let mut paint = paint.clone();
    paint.shader.transform(shift);
    scratch.stroke_path(
        &stated,
        &paint,
        style,
        tiny_skia::Transform::identity(),
        scratch_mask.as_ref(),
    );
    for (on_surface, in_scratch) in rows(overlap, (surface, reach), 4) {
        let (Some(from), Some(into)) = (
            scratch.data().get(in_scratch),
            pixmap.data_mut().get_mut(on_surface),
        ) else {
            // Every span was read above from the same two surfaces, so this is unreachable.
            return true;
        };
        into.copy_from_slice(from);
    }
    true
}
