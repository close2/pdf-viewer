//! The rows a draw may mark, and the map from page space onto them — ADR 0219.
//!
//! A [`Band`] is a run of page rows, a [`Surface`] the page and the band it is drawn into, and a
//! [`ToDevice`] the page transform with that band's first row — and a window's first column —
//! subtracted last, which is what makes a strip's pixels and a window's the page's.

use pdf_render::{ClipId, Command, DisplayList, MAX_GROUP_DEPTH, TargetSpec, Transform};

use crate::mask_cache::{ChainBounds, chain_bounds};

/// A contiguous run of **page** rows: the only rows a command is allowed to mark.
///
/// A command can only change pixels its clip admits, and a clip usually admits very
/// little of the page. Restricting the drawing surface to those rows is what keeps a
/// command's cost proportional to what it can actually change, and it is not a micro
/// optimisation: on `bug1721218_reduced.pdf` (3576 distinct clips, each covering a
/// mean 1.2% of the page's height) `callgrind` attributed **80% of the whole render**
/// to the raster pipeline's gradient stage, evaluating shadings across the full page
/// only for the clip to discard almost all of it. Bounding the surface removes that
/// work rather than masking it away afterwards.
///
/// Rows and not a rectangle, because a pixmap's rows are contiguous in memory and its
/// columns are not: `tiny_skia::PixmapMut::from_bytes` can borrow a band of a pixmap,
/// and `tiny-skia` exposes no sub-rectangle view. The same constraint applies to the
/// clip mask, which must share the pixmap's row stride, so it is band-tall and
/// page-wide too.
///
/// **Page rows, and a [`Surface`]'s own rows are one of these too.** A strip of a page and
/// the band a clip admits are the same idea at two scales, and counting both from the page's
/// first row is what lets the offset from page space reach the geometry once (ADR 0219).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Band {
    /// First page row this band covers.
    pub(crate) top: u32,
    /// Number of rows.
    pub(crate) height: u32,
}

impl Band {
    /// The band covering `bounds`, clipped to the rows `surface` holds.
    ///
    /// Returns `None` when `bounds` covers no row of the surface.
    ///
    /// `bounds` is widened by a row before rounding outward. Clip bounds are computed
    /// from a path's control points and then transformed, while the mask is built by
    /// transforming the path itself; the two agree to within floating-point rounding
    /// rather than exactly, and a band one row short would erase a row of a shading
    /// that the clip admits. A spare row costs a fraction of a percent of the band and
    /// removes that class of defect entirely.
    pub(crate) fn covering(bounds: tiny_skia::Rect, surface: Surface) -> Option<Self> {
        let rows = bounds.outset(0.0, 1.0)?.round_out()?;
        let first = i32::try_from(surface.rows.top).ok()?;
        let limit = first.checked_add(i32::try_from(surface.rows.height).ok()?)?;
        let top = rows.top().clamp(first, limit);
        let bottom = rows.bottom().clamp(first, limit);
        let rows = u32::try_from(bottom.checked_sub(top)?).ok()?;
        (rows > 0).then_some(Self {
            top: u32::try_from(top).ok()?,
            height: rows,
        })
    }

    /// Borrows this band's rows of `pixmap`, which covers `surface`, as a pixmap of its own.
    ///
    /// `None` only if the band does not lie within the surface, which [`Band::covering`]
    /// does not produce.
    pub(crate) fn rows<'a>(
        self,
        pixmap: &'a mut tiny_skia::PixmapMut<'_>,
        surface: Surface,
    ) -> Option<tiny_skia::PixmapMut<'a>> {
        let width = pixmap.width();
        let stride = (width as usize).checked_mul(4)?;
        let start = (self.top.checked_sub(surface.rows.top)? as usize).checked_mul(stride)?;
        let end = start.checked_add((self.height as usize).checked_mul(stride)?)?;
        let rows = pixmap.data_mut().get_mut(start..end)?;
        tiny_skia::PixmapMut::from_bytes(rows, width, self.height)
    }

    /// Bytes a mask covering this band of a `width`-wide target occupies.
    pub(crate) fn mask_bytes(self, width: u32) -> usize {
        (self.height as usize).saturating_mul(width as usize)
    }

    /// The rows this band and `other` share, or `None` where they share none.
    pub(crate) fn intersection(self, other: Self) -> Option<Self> {
        let top = self.top.max(other.top);
        let bottom = self
            .top
            .saturating_add(self.height)
            .min(other.top.saturating_add(other.height));
        (bottom > top).then(|| Self {
            top,
            height: bottom.saturating_sub(top),
        })
    }
}

/// The rows of a page one call draws into, and the page they belong to.
///
/// # Why the page's transform travels and a strip's does not
///
/// A strip is a run of the page's rows, and the obvious way to hand one to a rasteriser is to
/// give it a target whose transform has been shifted up by the rows above it, and **that makes
/// the picture depend on how the page was divided** (ADR 0219): `Transform::then` folds the
/// shift into the page transform's `f`, so
/// a mark's own translation is then added to a number of a different magnitude and the sum
/// rounds elsewhere. One `ulp` of the composed matrix is one supersample of a glyph's edge,
/// which `tiny-skia` quantises to 16 of 255 — the pixel ADR 0219 was written for.
///
/// So the page's own target is what travels, and where the surface starts is a separate whole
/// number of rows, applied once and last by [`ToDevice`]. Every band, clip mask and group
/// buffer below is measured in page rows for the same reason.
///
/// # And a window is the same thing across
///
/// A window of a page (ADR 1930) is a part of the page's own grid, its corner a whole number of
/// pixels, and §10.7.4 identifies a pixel by the device coordinates of that grid alone. So a
/// window travels as the page's target too, with the part of the page it shows ([`Shown`]), and
/// its first column is composed last beside its first row (ADR 2132). Drawn from a target of its
/// own instead — the page's transform with the corner folded in first — every mark of it was
/// composed at another magnitude, and its rectangles took the converter of a target under 8191
/// pixels where the page took its closed form (ADRs 2058, 2116).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Surface {
    /// The whole page's target: `transform` maps page space onto the *page's* device grid,
    /// however few of its rows this surface holds.
    pub(crate) page: TargetSpec,
    /// The page rows it holds.
    pub(crate) rows: Band,
    /// The part of the page the rasterisation it belongs to draws: the page, or a window of it.
    pub(crate) shown: Shown,
}

/// The rectangle of a page's device grid one rasterisation draws — the page itself, or a window
/// of it — in whole pixels of the page (ADR 2132).
///
/// What [`crate::CpuRasterizer::rasterize_window`] is handed: a window's corner on the page and
/// its extent, each a whole number of the page's pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    /// The page column of its first column.
    pub left: u32,
    /// The page row of its first row.
    pub top: u32,
    /// Pixels across.
    pub width: u32,
    /// Pixels down.
    pub height: u32,
}

impl Shown {
    /// The whole of `page`.
    pub(crate) fn whole(page: TargetSpec) -> Self {
        Self {
            left: 0,
            top: 0,
            width: page.width,
            height: page.height,
        }
    }

    /// What this is to a caller that asks only which commands reach it and where its pixels lie:
    /// a target its own size, under the page's transform with its corner taken off.
    ///
    /// Never the transform a mark is drawn under — that is [`ToDevice`]'s, which takes the corner
    /// off last.
    pub(crate) fn target(self, page: TargetSpec) -> TargetSpec {
        #[expect(
            clippy::cast_precision_loss,
            reason = "`rasterize` refuses a target beyond MAX_EXTENT = 2^24, which f32 holds exactly"
        )]
        let (left, top) = (self.left as f32, self.top as f32);
        if (self.left, self.top) == (0, 0) {
            return TargetSpec {
                width: self.width,
                height: self.height,
                transform: page.transform,
            };
        }
        TargetSpec {
            width: self.width,
            height: self.height,
            transform: page.transform.then(Transform::translate(-left, -top)),
        }
    }
}

impl Surface {
    /// The surface covering a whole page.
    pub(crate) fn whole(page: TargetSpec) -> Self {
        Self::showing(page, Shown::whole(page))
    }

    /// The surface covering `shown` of `page`: every row of it, at its width.
    pub(crate) fn showing(page: TargetSpec, shown: Shown) -> Self {
        Self {
            page,
            rows: Band {
                top: shown.top,
                height: shown.height,
            },
            shown,
        }
    }

    /// Pixels across, which is the width of what is shown: a surface is a run of its whole rows.
    pub(crate) fn width(self) -> u32 {
        self.shown.width
    }

    /// The map onto the device grid of `band`, which must be rows this surface holds.
    pub(crate) fn to_device(self, band: Band) -> ToDevice {
        ToDevice {
            page: self.page.transform,
            extent: (self.page.width, self.page.height),
            top: band.top,
            left: self.shown.left,
        }
    }
}

/// Page space onto the device grid of a surface starting at page row `top` and page column
/// `left`.
///
/// The page's matrix and the corner rather than one matrix, and that is the whole of ADR 0219:
/// the offset is composed **last**, onto the fully composed matrix, where subtracting a whole
/// number of pixels from a device coordinate is exact. Folded in first — as
/// `target.transform.then(offset)` — it changes the magnitude every later composition rounds at,
/// and a page drawn in strips, or a window of it, stops being the page drawn whole (ADR 2132).
#[derive(Debug, Clone, Copy)]
pub(crate) struct ToDevice {
    /// Page space to the whole page's device grid.
    pub(crate) page: Transform,
    /// The whole page's device grid, pixels across and down: what a mark can reach, whichever
    /// band or window of it is drawn (`pdf_render::dashing`'s region).
    pub(crate) extent: (u32, u32),
    /// First page row of the surface being drawn into.
    pub(crate) top: u32,
    /// First page column of the surface being drawn into: a window's, and 0 on a page.
    pub(crate) left: u32,
}

impl ToDevice {
    /// The matrix geometry stated in `transform`'s space is drawn under.
    pub(crate) fn of(self, transform: Transform) -> Transform {
        #[expect(
            clippy::cast_precision_loss,
            reason = "rasterize rejects a target taller than MAX_EXTENT = 2^24, and every \
                      integer below that is exactly representable as f32"
        )]
        let (rows, columns) = (self.top as f32, self.left as f32);
        // `0.0 - columns` rather than `-columns`, so that a page's own surface is handed the
        // translation it always was, positive zero, to the bit.
        transform
            .then(self.page)
            .then(Transform::translate(0.0 - columns, -rows))
    }

    /// The mark stated in `transform`'s space, placed on this surface: [`Self::of`]'s matrix, and
    /// beside it the matrix onto the page's own grid and the surface's corner on it (ADR 2133).
    pub(crate) fn placed(self, transform: Transform) -> Placed {
        Placed {
            at: self.of(transform),
            page: transform.then(self.page),
            corner: (self.left, self.top),
        }
    }
}

/// A mark's matrix onto a surface, and beside it the matrix onto the page's own grid and the
/// surface's corner there, so that a converter can measure the mark where the page drawn whole
/// measures it (ADR 2133).
///
/// # Why the page's matrix as well as the surface's
///
/// [`ToDevice::of`] takes the corner off the composed matrix exactly, but a converter handed that
/// matrix maps each vertex as `x·a + y·c + e` in `f32` with the corner already in `e`, and
/// `crate::area` evaluates each crossing as a sum at the vertices' magnitude: the same real
/// numbers, rounded at the surface's magnitude rather than the page's (ADR 0219). One `ulp` there
/// is a level of a pixel, and on a window of the owner's witness at 1.25¹⁰ of the fit it was four
/// thousand of them. Measured on the page's grid and written at the corner — and handed to the
/// library's converter as the page's own vertices less a whole number of pixels, which is exact,
/// as `tiny-skia`'s own tiler moves a path onto a tile — the surface's pixels are the page's
/// (`scan::Place`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Placed {
    /// The matrix onto the surface, [`ToDevice::of`]'s: what a paint is positioned by.
    pub(crate) at: Transform,
    /// The matrix onto the page's own device grid.
    pub(crate) page: Transform,
    /// The surface's first page column and first page row.
    pub(crate) corner: (u32, u32),
}

/// `path` mapped by `grid` onto a grid on which a surface begins at `corner`, and moved onto that
/// surface: each vertex the grid's own `f32` vertex less a whole number of pixels, which is exact
/// (ADR 2133). `None` where a mapped coordinate is not finite.
pub(crate) fn on_surface(
    path: &tiny_skia::Path,
    grid: tiny_skia::Transform,
    corner: (u32, u32),
) -> Option<tiny_skia::Path> {
    let on_grid = path.clone().transform(grid)?;
    if corner == (0, 0) {
        return Some(on_grid);
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "`rasterize` refuses a corner beyond MAX_EXTENT = 2^24, which f32 holds exactly"
    )]
    let (left, top) = (corner.0 as f32, corner.1 as f32);
    on_grid.transform(tiny_skia::Transform::from_translate(-left, -top))
}

/// The band's own pixels, as a range into a buffer the size of the whole surface.
///
/// Every buffer in this module is surface-sized and every band is a run of its rows
/// (`groups::initial_backdrop`'s own slice arithmetic), so one range indexes all of them alike.
pub(crate) fn band_pixels(surface: Surface, band: Band) -> core::ops::Range<usize> {
    let width = surface.width() as usize;
    let first = (band.top.saturating_sub(surface.rows.top) as usize).saturating_mul(width);
    let last = first.saturating_add((band.height as usize).saturating_mul(width));
    first..last
}

/// The pixel ranges of each row of `window` in a buffer covering `surface`, whose rows are the
/// surface's and whose columns are its shown ones, `window` lying inside both.
///
/// The one place a window's rows are found in a buffer: a group's window is cut out of the
/// band and the buffer and put back by these ranges, and a computed mode's layer is cleared and
/// composited over them (ADRs 5461, 6382).
pub(crate) fn window_pixels(
    surface: Surface,
    window: Shown,
) -> impl Iterator<Item = core::ops::Range<usize>> {
    let stride = surface.width() as usize;
    let across = window.width as usize;
    let first = window.left.saturating_sub(surface.shown.left) as usize;
    let top = window.top.saturating_sub(surface.rows.top) as usize;
    (0..window.height as usize).map(move |row| {
        let from = top
            .saturating_add(row)
            .saturating_mul(stride)
            .saturating_add(first);
        from..from.saturating_add(across)
    })
}

/// Accumulates the device rectangle the leaves of `commands` can mark, on the page's own grid.
///
/// `true` when every leaf answered; `false` the moment one cannot — an extent
/// [`Command::device_bounds`] does not state, one that overflowed past `f32`, or nesting
/// past [`MAX_GROUP_DEPTH`] — at which point the caller must read the answer as
/// "anywhere". The depth bound mirrors [`crate::CpuRasterizer::encode`]'s rather than trusting
/// it: a group whose clip admits nothing is skipped there without its elements ever being
/// walked, so this walk can meet nesting the draw never did.
///
/// The extents are the ones [`misses_surface`] culls by, so a caller that takes the same margin
/// it takes reads a pixel outside the answer as a pixel no command of the list can mark. Each
/// is narrowed by its command's clip ([`within_clip`]), because what a clipped command marks is
/// its intersection with the clipping path — ISO 32000-2 §8.5.4, "\[t]he effective shape is the
/// intersection of the object's intrinsic shape with the clipping path" — and a group's
/// elements are walked with the group's own clip applied to what they reach (ADR 6381).
pub(crate) fn marks_extent(
    list: &DisplayList,
    commands: &[Command],
    to_device: Transform,
    extent: &mut Option<pdf_render::Rect>,
    depth: usize,
) -> bool {
    if depth > MAX_GROUP_DEPTH {
        return false;
    }
    for command in commands {
        let marked = if let Command::Group { commands, .. } = command {
            // A group's own extent is its elements' — the documented `None` of
            // `device_bounds` — so the elements are what get asked.
            let mut elements = None;
            if !marks_extent(
                list,
                commands,
                to_device,
                &mut elements,
                depth.saturating_add(1),
            ) {
                return false;
            }
            elements
        } else {
            let Some(bounds) = command.device_bounds(to_device) else {
                return false;
            };
            let finite = [bounds.min.x, bounds.min.y, bounds.max.x, bounds.max.y]
                .iter()
                .all(|edge| edge.is_finite());
            if !finite {
                return false;
            }
            Some(bounds)
        };
        let Some(marked) =
            marked.and_then(|marked| within_clip(list, command.clip(), marked, to_device))
        else {
            continue;
        };
        *extent = Some(extent.map_or(marked, |extent| extent.union(marked)));
    }
    true
}

/// `marked`, a command's device extent, narrowed to the rectangle its clip chain's mask is
/// banded by, or `None` where the chain admits no pixel and the command is not drawn at all.
///
/// The rectangle is [`chain_bounds`]' — [`crate::mask_cache::MaskCache::build`]'s own — so that
/// "admits nothing" here is the draw's own answer and not a second reading of it, and the mask is
/// zero outside it with the margin every caller takes. **The narrowing keeps that margin exact**:
/// each caller rounds a rectangle outward and widens it by a pixel, and rounding outward is
/// monotone, so the pixels of the intersection so widened are the intersection of the two widened
/// rectangles' pixels. Where the rectangles do not meet that equality fails — two marks a pixel
/// apart can share their margins' pixel — and the command's own extent is kept, as it is where the
/// chain cannot be measured: both are a bound, and the wider one is the safe direction.
fn within_clip(
    list: &DisplayList,
    clip: Option<ClipId>,
    marked: pdf_render::Rect,
    to_device: Transform,
) -> Option<pdf_render::Rect> {
    let Some(id) = clip else {
        return Some(marked);
    };
    match chain_bounds(list, id, to_device) {
        ChainBounds::Nothing => None,
        ChainBounds::Unmeasured => Some(marked),
        ChainBounds::Within(region) => Some(
            pdf_render::Rect {
                min: pdf_render::Point::new(region.left(), region.top()),
                max: pdf_render::Point::new(region.right(), region.bottom()),
            }
            .intersection(marked)
            .unwrap_or(marked),
        ),
    }
}

/// Whether a command's own extent lies wholly above or below `surface`'s rows.
///
/// A group answers `false`: its elements carry the extents and each is asked in turn.
///
/// Measured on the *page's* grid, so a strip asks the same question of the same numbers the
/// whole page asks — only over a different run of rows.
pub(crate) fn misses_surface(command: &Command, surface: Surface) -> bool {
    let Some(bounds) = command.device_bounds(surface.page.transform) else {
        return false;
    };
    #[expect(
        clippy::cast_precision_loss,
        reason = "a target height below MAX_EXTENT = 2^24 is exact in f32"
    )]
    let (top, bottom) = (
        surface.rows.top as f32,
        surface.rows.top.saturating_add(surface.rows.height) as f32,
    );
    bounds.max.y < top - 1.0 || bounds.min.y > bottom + 1.0
}

#[cfg(test)]
mod tests {

    use super::ToDevice;

    use pdf_render::Transform;

    /// A strip's matrix is the page's matrix with a whole number of rows taken off, exactly.
    ///
    /// This is the whole of ADR 0219 in one assertion, and it is stated in `f64` so that it is
    /// about the arithmetic rather than about itself: recomputing the subtraction in `f32`
    /// would round the same way twice and prove nothing. Every component but `f` must be the
    /// page's own bits, and `f` must be the page's `f` minus the offset with no rounding at all
    /// — which is what makes composing the offset *last* different from folding it into the
    /// page transform first, where the mark's own translation is then added at another
    /// magnitude and rounds elsewhere.
    #[test]
    fn the_offset_is_composed_last_and_costs_nothing() {
        // A page transform of the shape `TargetSpec::for_page` builds, and mark transforms of
        // the shapes a content stream states: a glyph at 8 and at 20 points, and a form's.
        let pages = [
            Transform::new(1.0, 0.0, 0.0, -1.0, 0.0, 841.89),
            Transform::new(0.838_926_2, 0.0, 0.0, -0.838_926_2, 0.0, 706.283_57),
            Transform::new(2.019_7, 0.0, 0.0, -2.019_7, 0.0, 1_683.783_4),
        ];
        let marks = [
            Transform::IDENTITY,
            Transform::new(8.0, 0.0, 0.0, 8.0, 488.387_54, 51.023_6),
            Transform::new(20.0, 0.0, 0.0, 20.0, 51.023_6, 51.023_6),
            Transform::new(0.5, 0.25, -0.25, 0.5, 133.777, 642.101),
        ];

        for page in pages {
            for mark in marks {
                let whole = ToDevice {
                    page,
                    extent: (0, 0),
                    top: 0,
                    left: 0,
                }
                .of(mark);
                for top in [1_u32, 8, 64, 236, 512, 887, 1024] {
                    let strip = ToDevice {
                        page,
                        extent: (0, 0),
                        top,
                        left: 0,
                    }
                    .of(mark);
                    assert_eq!(
                        (
                            strip.a.to_bits(),
                            strip.b.to_bits(),
                            strip.c.to_bits(),
                            strip.d.to_bits(),
                            strip.e.to_bits()
                        ),
                        (
                            whole.a.to_bits(),
                            whole.b.to_bits(),
                            whole.c.to_bits(),
                            whole.d.to_bits(),
                            whole.e.to_bits()
                        ),
                        "a row offset moved something other than the vertical translation"
                    );
                    #[expect(
                        clippy::float_cmp,
                        reason = "exactly what is asserted: the subtraction of a whole number \
                                  of rows from a device coordinate rounds not at all, so an \
                                  epsilon here would assert nothing"
                    )]
                    let exact = (f64::from(whole.f) - f64::from(top)) == f64::from(strip.f);
                    assert!(
                        exact,
                        "{top} rows off {whole:?} gave {strip:?}, which is not the page's \
                         translation minus {top}: the subtraction rounded"
                    );
                }
            }
        }
    }
}
