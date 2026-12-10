//! A rectangle the surface's edge cuts is drawn as the rows of the rectangle the edge does not cut
//! — ISO 32000-2 §10.7.4, ADR 2084.
//!
//! A strip is a window of the page, and §10.7.4 fixes the pixel it is a window onto as the
//! half-open square `[i, i+1) × [j, j+1)`: a row of a strip and the same row of the page are the
//! same pixels, so a rectangle owes them the same coverage. `tiny-skia`'s rectangle converter
//! clips a rectangle to the surface before it walks it in 8.8 fixed point, and a rectangle with one
//! row left inside the surface goes down its one-row branch, which states that row's coverage as
//! `bottom − top − 1` and its corners as a product shifted down eight bits, where the same row of
//! the rectangle unclipped is `256 − top` and each corner its own overlap — a level apart. So a
//! rectangle a strip cut crossed beside its edge came out a level from the page drawn whole, at
//! every coverage of that row (`tests/rectangle_across_a_cut.rs` prints them), and a page drawn in
//! one strip and in four differed at 144 pixels of an ordinary 368 × 542 page.
//!
//! ADR 0139 measured a cut across an axis-aligned edge exact, on the library's *path* converter,
//! and the planner has divided pages on that since; ADR 0476 moved rectangles to this converter,
//! and this is that claim measured again on it.
//!
//! What closes it is to hand the converter the rows a surface's edge leaves few of in a surface
//! with a row beyond that edge: the rectangle is then unclipped at the rows the strip holds, and
//! the converter states them as it states them on the page, by its own arithmetic. Neither of the
//! two other constructions does that. The closed form `scan` writes past 8191 states §10.7.4's exact
//! area, which is neither the page's value nor the cut row's — 191.25 against the page's 192 —
//! and keeping the cuts off a rectangle's edge rows, measured, forbids rows on enough pages that 35
//! more of the corpus's first pages lose `Underway::in_strips`' drawing ahead, whose cuts are even
//! and fixed before the page is read (ADR 2084).
//!
//! The page drawn in one strip takes the same road at its own edges, where it meets a rectangle
//! with a row or two inside the page and the rest outside it, so every division of a page states
//! each of its rows the same way.
//!
//! **A column is the same claim across, and a window has one** (ADR 5983). A window of a page
//! (ADR 1930) cuts the page at a column as a strip cuts it at a row, and the converter's narrow
//! branch for a rectangle with one column inside states that column's coverage from the clipped
//! left edge rather than the right edge's own fraction: `poppler-57-0.pdf`'s map frame, whose right
//! edge is at device x 210.4725, drew column 210 at 134 on the page and 135 in a window whose
//! first column it is (`tests/all/a_clip_edge_in_a_window_s_first_column.rs`). So the scratch
//! surface has a column beyond an edge that leaves few columns, as it has a row beyond one that
//! leaves few rows, and an axis the edge leaves many of is copied as it stands.

/// The most rows or columns of a rectangle a surface may hold for its edge to be the reason it is
/// clipped there: the converter's narrow branch is taken for a rectangle with one row or column
/// inside, stated to 1/256, and a second is the margin over that rounding.
const FEW: f32 = 2.0;

/// One axis of the surface a rectangle reaches: the pixels reached, and whether the surface's edge
/// leaves the rectangle few of them on a side it reaches past.
#[derive(Clone, Copy, Debug)]
struct Reach {
    /// The first pixel of the surface the rectangle reaches along this axis.
    from: u32,
    /// The pixel after the last.
    until: u32,
    /// Whether the scratch surface holds a pixel before the first reached: the rectangle reaches
    /// past the surface's first pixel and the edge leaves it few.
    before: bool,
    /// Whether it holds one after the last, on the same condition at the far edge.
    after: bool,
}

impl Reach {
    /// The pixels of an axis of `extent` pixels that `low..high` reaches.
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a surface the rectangle converter reaches is at most 8191 pixels an axis, exact \
                  in f32, and both ends are clamped to it before the casts"
    )]
    fn of(low: f32, high: f32, extent: u32) -> Self {
        let pixels = extent as f32;
        let (start, end) = (low.max(0.0), high.min(pixels));
        let few = end > start && end - start <= FEW;
        Self {
            from: (start.floor().max(0.0) as u32).min(extent),
            until: (end.ceil().max(0.0) as u32).min(extent),
            before: few && low < 0.0,
            after: few && high > pixels,
        }
    }

    /// Whether the surface's edge is the reason this axis is clipped to few pixels.
    fn cut_short(self) -> bool {
        self.before || self.after
    }

    /// How many pixels the scratch surface holds along this axis.
    fn scratch(self) -> u32 {
        self.until
            .saturating_sub(self.from)
            .saturating_add(u32::from(self.before))
            .saturating_add(u32::from(self.after))
    }

    /// The surface pixel the scratch surface's first pixel stands for.
    fn first(self) -> f32 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a pixel of a surface of at most 8191, exact in f32"
        )]
        let from = self.from as f32;
        from - f32::from(u8::from(self.before))
    }

    /// How many pixels are reached.
    fn reached(self) -> usize {
        self.until.saturating_sub(self.from) as usize
    }
}

/// The part of a surface a rectangle reaches where the surface's edge leaves it few rows or few
/// columns, which [`beyond_the_edge`] draws again in a scratch surface.
#[derive(Clone, Copy, Debug)]
struct EdgeReach {
    /// Its columns.
    across: Reach,
    /// Its rows.
    down: Reach,
}

impl EdgeReach {
    /// The part of a `width` × `height` surface `rect` reaches, where its edge leaves it few rows
    /// or few columns; `None` where it leaves many of both, which the converter states unclipped.
    fn of(rect: tiny_skia::Rect, (width, height): (u32, u32)) -> Option<Self> {
        let across = Reach::of(rect.left(), rect.right(), width);
        let down = Reach::of(rect.top(), rect.bottom(), height);
        (across.cut_short() || down.cut_short()).then_some(Self { across, down })
    }

    /// For each reached row, its span in a surface of `stride` pixels a row of `unit` units each,
    /// and the same pixels' span in the scratch surface.
    fn rows(
        self,
        stride: usize,
        unit: usize,
    ) -> impl Iterator<Item = (std::ops::Range<usize>, std::ops::Range<usize>)> {
        let scratch_stride = (self.across.scratch() as usize).saturating_mul(unit);
        let length = self.across.reached().saturating_mul(unit);
        let column = (self.across.from as usize).saturating_mul(unit);
        let inset = usize::from(self.across.before).saturating_mul(unit);
        (0..self.down.reached()).map(move |row| {
            let on_surface = (self.down.from as usize)
                .saturating_add(row)
                .saturating_mul(stride.saturating_mul(unit))
                .saturating_add(column);
            let in_scratch = row
                .saturating_add(usize::from(self.down.before))
                .saturating_mul(scratch_stride)
                .saturating_add(inset);
            (
                on_surface..on_surface.saturating_add(length),
                in_scratch..in_scratch.saturating_add(length),
            )
        })
    }
}

/// Fills `rect`, in the surface's own pixels, through `tiny-skia`'s rectangle converter, every row
/// and column of it inside the surface stated as the rectangle the surface's edge does not clip
/// states it.
///
/// `paint`'s shader already carries the device transform, as [`super::fill_rectangles`] moved it.
/// Where the surface's edges leave the rectangle more than [`FEW`] rows and columns, or do not cut
/// it at all, the converter states every pixel of it unclipped already and is asked directly.
pub(super) fn fill_rect(
    pixmap: &mut tiny_skia::PixmapMut<'_>,
    rect: tiny_skia::Rect,
    paint: &tiny_skia::Paint<'_>,
    mask: Option<&tiny_skia::Mask>,
) {
    let identity = tiny_skia::Transform::identity();
    let Some(reach) = EdgeReach::of(rect, (pixmap.width(), pixmap.height())) else {
        pixmap.fill_rect(rect, paint, identity, mask);
        return;
    };
    if !beyond_the_edge(pixmap, rect, paint, mask, reach) {
        // A scratch surface that cannot be made, or a mask of another size, which the converter
        // answers by drawing nothing: the rectangle is drawn as the surface clips it, which is a
        // level at most from the page in the pixels reached.
        pixmap.fill_rect(rect, paint, identity, mask);
    }
}

/// [`fill_rect`]'s construction: the pixels reached copied into a surface with a row or a column
/// beyond each edge that leaves the rectangle few, the rectangle drawn there, and the pixels copied
/// back. Returns `false` where it could not be made, before anything was drawn.
fn beyond_the_edge(
    pixmap: &mut tiny_skia::PixmapMut<'_>,
    rect: tiny_skia::Rect,
    paint: &tiny_skia::Paint<'_>,
    mask: Option<&tiny_skia::Mask>,
    reach: EdgeReach,
) -> bool {
    let (width, height) = (pixmap.width(), pixmap.height());
    if mask.is_some_and(|mask| mask.width() != width || mask.height() != height) {
        return false;
    }
    let Some(mut scratch) = tiny_skia::Pixmap::new(reach.across.scratch(), reach.down.scratch())
    else {
        return false;
    };
    for (on_surface, in_scratch) in reach.rows(width as usize, 4) {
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
            let Some(mut part) = tiny_skia::Mask::new(reach.across.scratch(), reach.down.scratch())
            else {
                return false;
            };
            for (on_mask, in_part) in reach.rows(width as usize, 1) {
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
    // The scratch surface's first pixel is the surface's (`first column`, `first row`), so
    // everything drawn there is moved by it — whole pixels, as a strip's own origin is (ADR 0219).
    let (left, top) = (reach.across.first(), reach.down.first());
    let Some(moved) = tiny_skia::Rect::from_ltrb(
        rect.left() - left,
        rect.top() - top,
        rect.right() - left,
        rect.bottom() - top,
    ) else {
        return false;
    };
    let mut paint = paint.clone();
    paint
        .shader
        .transform(tiny_skia::Transform::from_translate(-left, -top));
    scratch.fill_rect(
        moved,
        &paint,
        tiny_skia::Transform::identity(),
        scratch_mask.as_ref(),
    );
    for (on_surface, in_scratch) in reach.rows(width as usize, 4) {
        let (Some(from), Some(into)) = (
            scratch.data().get(in_scratch),
            pixmap.data_mut().get_mut(on_surface),
        ) else {
            // Every span was read above from the same two surfaces, so this is unreachable; the
            // rows before it are already the scratch surface's, which are the rectangle drawn.
            return false;
        };
        into.copy_from_slice(from);
    }
    true
}
