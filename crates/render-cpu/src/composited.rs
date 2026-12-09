//! What one draw composites, counted as it is spent, and the bound on it.
//!
//! # The cost no other bound sees
//!
//! Every mark this backend draws is composited over a rectangle of the surface: a fill or a stroke
//! over the rows its clip admits and the columns its marks reach, a transparency group's buffer
//! over its band of a strip. That area is the work. `GHOSTSCRIPT-695040-0.zip-99.pdf` states
//! **25 610 strokes whose device width covers the sheet**, so each is composited over all of it:
//! profiled at a tenth of its size with the release `render_at`, 27% of the time is
//! `scan::mask_fill`, 19% `area::read_off`, 10% the accumulator's overlap check and most of the
//! rest `tiny-skia`'s pipeline stages — all of it per pixel, 1.99 G pixels in 67 s. At 1:1 the
//! same page asks for a hundred times that. Nothing else counts it: `pdf-model`'s interpretation
//! budgets count operators and bytes, and the page passes them; `TargetSpec::for_page`'s
//! `max_pixels` bounds the target once; `pdf_render::MAX_GROUP_BLIT_PIXELS` bounds only groups,
//! and this page states none.
//!
//! # What the standard says about a bound like this
//!
//! What it says for `pdf_render::group_cost`'s bound, and in the same words: ISO 32000-2 §C.1 is
//! informative and describes this situation — "a particular PDF processor running on a particular
//! device and in a particular operating environment will always have practical limits", and a
//! computation past one is an error. The number is therefore this project's, sized from a census
//! and documented as a choice (`CLAUDE.md` principle 5's rule for a place the standard defines
//! nothing); the bound itself is principle 3's.
//!
//! # A spend, counted where the work is done
//!
//! [`Composited::charge`] is asked by each command before it is drawn and by each group before its
//! buffer is made, with the rectangle it is about to composite over — so a refusal comes before the
//! work it refuses, never after it. One counter is shared by every strip and every nested mask of
//! one draw (`Arc`, as `MaskCache::reach` is shared), so the bound is the draw's and not a strip's,
//! and a page cut into more strips is not given more.
//!
//! It is a spend rather than a demand read off the list in advance, as the group bound is, because
//! what a mark costs here is decided where it is drawn: the clip's band, the columns the chain
//! admits, the strip. The price is the one `pdf_render::group_cost` names: a page past the bound
//! returns its thread only once the bound is spent. [`COMPOSITED_LIMIT`] says what that costs.
//!
//! The rectangle is a bound, erring upward: the marks' reach is a box around them, grown by a
//! pixel, and a group is charged its band across the whole surface whatever its elements mark.

use std::sync::atomic::{AtomicU64, Ordering};

use crate::CpuRasterError;

/// Most pixels one draw may composite.
///
/// # Where the number comes from
///
/// A census of the first pages this tree's surveys found slow — every `slow:` line of the
/// `safedocs survey` passes over the issue-tracker and `openpreserve` populations and of
/// `batch6/poppler-gitlab`, the witness and `poppler-57-0.pdf` — each drawn alone at 1:1 on a
/// page-sized target by `safedocs composited`, which prints the spend
/// [`crate::CpuRasterizer::composited`] reads and the draw's time (release build, four threads,
/// beside three other rounds' work):
///
/// | first page | composited pixels | drawn in |
/// |---|---|---|
/// | `GHOSTSCRIPT-695040-0.zip-99.pdf`, the witness, at 0.1 / 0.2 | 1.99 G / 7.96 G | 69 s / 363 s |
/// | the witness at 1:1 (the spend grows as the area: 25 × 7.96 G) | ~199 G | refused |
/// | `GHOSTSCRIPT-688696-0.pdf`, the heaviest that is not the witness | 33.00 G | 308 s |
///
/// Every page's line, the population and the commands are ADR 5405's.
///
/// `2^36` — 68.7 G — is the heaviest page that is not the witness with a factor of 2.08 over it,
/// and the witness sits a factor of 2.9 above it, so nothing here is finely balanced between the
/// two; a power of two so that a reader can see no measurement was fitted to. Most of the census's
/// slow pages spend under 0.5 G: what holds them is another cost, not this one.
///
/// # What it is for, and what it is not for
///
/// It stops a page that cannot finish from running to its end — the witness at 1:1 composites for
/// over two hours. It is not a bound on how long a reader waits: a page just under it draws for
/// minutes, and the witness is refused only once the bound is spent — at its own rate, 7.96 G in
/// 363 s, near fifty minutes, which is what a spend costs that a demand would not. A host that no longer wants a draw abandons it with
/// `pdf_render::Interrupt` (ADR 0650).
pub(crate) const COMPOSITED_LIMIT: u64 = 1 << 36;

/// The pixels one draw has composited so far, against the most it may.
#[derive(Debug)]
pub(crate) struct Composited {
    /// Pixels charged so far by every strip and every nested mask of the draw.
    spent: AtomicU64,
    /// The most the draw may charge.
    limit: u64,
}

impl Composited {
    /// A draw that has composited nothing yet, bounded by `limit` pixels.
    pub(crate) const fn new(limit: u64) -> Self {
        Self {
            spent: AtomicU64::new(0),
            limit,
        }
    }

    /// Charges `pixels` about to be composited, and refuses the draw if that passes the limit.
    ///
    /// Relaxed, because the count orders nothing: each strip only needs the sum to be exact once
    /// every strip has charged, and a strip that reads a sum one charge stale refuses one command
    /// later.
    ///
    /// # Errors
    ///
    /// [`CpuRasterError::CompositedArea`] with what has been spent, this charge included, once it
    /// exceeds the limit.
    pub(crate) fn charge(&self, pixels: u64) -> Result<(), CpuRasterError> {
        let spent = self
            .spent
            .fetch_add(pixels, Ordering::Relaxed)
            .saturating_add(pixels);
        if spent > self.limit {
            return Err(CpuRasterError::CompositedArea {
                spent,
                limit: self.limit,
            });
        }
        Ok(())
    }

    /// The pixels charged so far.
    pub(crate) fn spent(&self) -> u64 {
        self.spent.load(Ordering::Relaxed)
    }

    /// The most the draw may charge.
    pub(crate) const fn limit(&self) -> u64 {
        self.limit
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use pdf_render::{
        BlendMode, Color, Command, DisplayList, Paint, Path, PathCommand, Point, Rasterizer as _,
        Size, Stroke, TargetSpec, Transform,
    };

    use super::Composited;
    use crate::{CpuRasterError, CpuRasterizer};

    /// A 100 × 100 page at 1:1: ten thousand pixels.
    const PAGE: Size = Size {
        width: 100.0,
        height: 100.0,
    };

    fn line(from: (f32, f32), to: (f32, f32)) -> Path {
        let mut path = Path::new();
        path.push(PathCommand::MoveTo(Point::new(from.0, from.1)));
        path.push(PathCommand::LineTo(Point::new(to.0, to.1)));
        path
    }

    fn square(corner: (f32, f32), side: f32) -> Path {
        let (x, y) = corner;
        let mut path = line((x, y), (x + side, y));
        path.push(PathCommand::LineTo(Point::new(x + side, y + side)));
        path.push(PathCommand::LineTo(Point::new(x, y + side)));
        path.push(PathCommand::Close);
        path
    }

    /// The witness's shape on a small sheet: `count` strokes of a short line whose width covers
    /// the page, so each is composited over all of it.
    fn sheet_wide_strokes(count: u16) -> DisplayList {
        let mut list = DisplayList::new(PAGE);
        for index in 0..count {
            let at = 40.0 + f32::from(index % 20);
            list.push(Command::Stroke {
                path: Arc::new(line((at, 50.0), (at + 1.0, 50.0))),
                transform: Transform::IDENTITY,
                // Round caps reach half the width from each end in every direction, so the
                // stroke covers the sheet whichever way it runs.
                stroke: Stroke {
                    width: 400.0,
                    cap: pdf_render::LineCap::Round,
                    ..Stroke::default()
                },
                paint: Paint::Solid(Color::BLACK),
                clip: None,
                mask: None,
                blend: BlendMode::Normal,
            });
        }
        list
    }

    fn target(list: &DisplayList) -> TargetSpec {
        TargetSpec::for_page(list, 1.0, 1 << 20).expect("a 100 × 100 target")
    }

    /// The witness's measure, held to what it is: a stroke whose width covers the sheet is charged
    /// the sheet, however short its path, and a small fill is charged its own box and a pixel round
    /// it, not the sheet.
    #[test]
    fn a_mark_is_charged_the_area_it_is_composited_over() {
        let wide = sheet_wide_strokes(50);
        let mut rasterizer = CpuRasterizer::new().with_strips(1);
        rasterizer
            .rasterize(&wide, target(&wide))
            .expect("drawn within the bound");
        assert_eq!(rasterizer.composited(), 50 * 100 * 100);

        let mut small = DisplayList::new(PAGE);
        for index in 0..10_u8 {
            small.push(Command::Fill {
                path: Arc::new(square((5.0 + 9.0 * f32::from(index), 5.0), 8.0)),
                transform: Transform::IDENTITY,
                paint: Paint::Solid(Color::BLACK),
                fill_rule: pdf_render::FillRule::NonZero,
                clip: None,
                mask: None,
                blend: BlendMode::Normal,
            });
        }
        rasterizer
            .rasterize(&small, target(&small))
            .expect("drawn within the bound");
        // Each 8 × 8 square, grown by a pixel on every side: 10 × 10.
        assert_eq!(rasterizer.composited(), 10 * 10 * 10);
    }

    /// Either side of the bound: a draw that spends exactly its limit finishes, and the same draw
    /// under a limit one pixel smaller is refused, naming what it spent and the limit.
    #[test]
    fn a_draw_at_its_limit_finishes_and_one_pixel_under_it_is_refused() {
        let list = sheet_wide_strokes(30);
        let mut measuring = CpuRasterizer::new();
        measuring
            .rasterize(&list, target(&list))
            .expect("drawn within the backend's own bound");
        let spent = measuring.composited();
        assert_eq!(spent, 30 * 100 * 100);

        let mut at_limit = CpuRasterizer::new().with_composited_limit(spent);
        assert!(at_limit.rasterize(&list, target(&list)).is_ok());

        let mut under = CpuRasterizer::new()
            .with_strips(1)
            .with_composited_limit(spent - 1);
        match under.rasterize(&list, target(&list)) {
            Err(CpuRasterError::CompositedArea { spent, limit }) => {
                assert_eq!(limit, 30 * 100 * 100 - 1);
                // Refused at the charge that passed it, the last stroke's, before it was drawn.
                assert_eq!(spent, 30 * 100 * 100);
            }
            other => panic!("expected the bound's refusal, got {other:?}"),
        }
    }

    /// The bound is the draw's: the same page cut into four strips spends what it spends in one,
    /// so a draw is not given more of the bound by being cut more finely.
    #[test]
    fn a_draw_in_strips_spends_what_it_spends_whole() {
        let list = sheet_wide_strokes(20);
        let mut whole = CpuRasterizer::new().with_strips(1);
        let mut cut = CpuRasterizer::new().with_strips(4);
        whole.rasterize(&list, target(&list)).expect("drawn");
        cut.rasterize(&list, target(&list)).expect("drawn");
        assert_eq!(whole.composited(), 20 * 100 * 100);
        assert_eq!(cut.composited(), whole.composited());
    }

    /// A charge that reaches the limit is drawn, and one pixel past it is refused by name.
    #[test]
    fn a_charge_up_to_the_limit_is_drawn_and_one_past_it_is_refused() {
        let budget = Composited::new(100);
        assert_eq!(budget.charge(60), Ok(()));
        assert_eq!(budget.charge(40), Ok(()));
        assert_eq!(
            budget.charge(1),
            Err(CpuRasterError::CompositedArea {
                spent: 101,
                limit: 100
            })
        );
    }
}
