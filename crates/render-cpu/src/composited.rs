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

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use pdf_render::{ClipId, Command, DisplayList, MAX_GROUP_DEPTH, Selection};

use crate::CpuRasterError;
use crate::surface::Surface;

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
/// | `GHOSTSCRIPT-695040-0.zip-37.pdf`, the heaviest that is not the witness | 22.15 G | 142 s |
///
/// The population and the commands are ADR 5405's; every page's line as it spends today is ADR
/// 5509's.
///
/// `2^36` — 68.7 G — is the heaviest page that is not the witness with a factor of 3.1 over it,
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

/// A number of pixels the draw of `drawn` onto `whole` cannot composite fewer than, read off the
/// list before anything is drawn (ADR 5462).
///
/// # A lower bound, so that it refuses nothing the spend would let finish
///
/// What [`Composited::charge`] is asked for a mark is a rectangle decided as the mark is drawn —
/// its clip's band, the columns the chain admits, the strip — and those are what a list cannot say
/// without building every clip. What it can say is a part of that rectangle each mark is certainly
/// charged: the whole pixels inside its device reach, inside the rectangle its clip chain admits
/// wholly ([`pdf_render::DisplayList::clip_admits`]), inside the part of the page drawn. A pixel
/// the clip admits wholly is one its mask holds at full coverage, so it lies in the clip's band
/// and its admitted columns; a pixel inside the mark's reach lies in the rectangle the charge
/// grows that reach to and in the bound every strip culls by (`crate::surface::misses_surface`);
/// so each strip that holds the pixel draws the mark and charges it. Summed, that is at most the
/// spend, and a draw whose sum is past [`COMPOSITED_LIMIT`] would be refused by the spend too —
/// only after spending it.
///
/// Everything this cannot bound that cheaply counts nothing, which is the safe side of a lower
/// bound: a mark under a soft mask (its band is the mask's), a clip with no wholly admitted
/// rectangle or a page turned off the axes (the rectangle's image is then not a rectangle of
/// pixels), §11.4.6's shaped elements and the elements of a knockout group or of a group
/// composited in a colour space of its own (each drawn by constructions of their own), a group's
/// own buffer, and the soft masks' own lists.
///
/// # What it is for
///
/// `GHOSTSCRIPT-695040-0.zip-99.pdf`'s 25 610 sheet-wide strokes were refused only once the spend
/// passed the bound, near fifty minutes in at its own rate (ADR 5405); the list says the same in
/// the time one walk of it takes.
///
/// The walk stops once its sum passes `limit`, so what a refused draw is told is a sum past the
/// limit and not the list's whole least.
pub(crate) fn least_spend(drawn: Selection<'_>, whole: Surface, limit: u64) -> u64 {
    let mut walk = Least {
        list: drawn.list(),
        whole,
        limit,
        admitted: HashMap::new(),
    };
    walk.sum(drawn.commands(), None, 0)
}

/// Whether [`least_spend`] could pass `limit` on this draw at all: each leaf it counts, it counts
/// at most the part of the page drawn, so a list whose leaves times that area is within the limit
/// cannot be refused by it, and is not walked.
///
/// The walk measures every mark's reach and asks every clip its rectangle, which on
/// `poppler-57-0.pdf`'s 562 896 commands is 0.42 s; counting them is a fraction of that, and an
/// ordinary page — a few thousand marks on a screen — is a hundred times inside the limit, so the
/// launch path pays only the count (ADR 5462).
pub(crate) fn may_pass(drawn: Selection<'_>, whole: Surface, limit: u64) -> bool {
    let area = Pixels::shown(whole).count();
    let mut leaves = 0_u64;
    let mut pending: Vec<&[Command]> = Vec::new();
    for command in drawn.commands() {
        match command {
            Command::Group { commands, .. } => pending.push(commands),
            _ => leaves = leaves.saturating_add(1),
        }
    }
    while let Some(commands) = pending.pop() {
        for command in commands {
            match command {
                Command::Group { commands, .. } => pending.push(commands),
                _ => leaves = leaves.saturating_add(1),
            }
        }
        if leaves.saturating_mul(area) > limit {
            return true;
        }
    }
    leaves.saturating_mul(area) > limit
}

/// [`least_spend`]'s walk: the list whose clip table the commands name, the part of the page drawn,
/// and each chain's wholly admitted rectangle on the device grid, memoised.
struct Least<'a> {
    list: &'a DisplayList,
    whole: Surface,
    /// Where the walk may stop: past it, the draw is refused whatever the rest adds.
    limit: u64,
    /// `None` where the chain admits no rectangle wholly that this walk can use.
    admitted: HashMap<ClipId, Option<Pixels>>,
}

/// A rectangle of whole device pixels on the page's grid, columns `left..right` by rows
/// `top..bottom`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pixels {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Pixels {
    /// The whole pixels inside `rect`, a rectangle on the device grid.
    fn inside(rect: pdf_render::Rect) -> Self {
        Self {
            left: f64::from(rect.min.x).ceil(),
            top: f64::from(rect.min.y).ceil(),
            right: f64::from(rect.max.x).floor(),
            bottom: f64::from(rect.max.y).floor(),
        }
    }

    /// The part of the page `surface` shows.
    fn shown(surface: Surface) -> Self {
        let shown = surface.shown;
        Self {
            left: f64::from(shown.left),
            top: f64::from(shown.top),
            right: f64::from(shown.left.saturating_add(shown.width)),
            bottom: f64::from(shown.top.saturating_add(shown.height)),
        }
    }

    fn intersection(self, other: Self) -> Self {
        Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        }
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a product of two non-negative whole numbers each at most MAX_EXTENT = 2^24, \
                  which f64 holds exactly"
    )]
    fn count(self) -> u64 {
        ((self.right - self.left).max(0.0) * (self.bottom - self.top).max(0.0)) as u64
    }
}

impl Least<'_> {
    /// The least `commands` charge, each inside `within` where a group's clip holds them to it.
    fn sum<'c>(
        &mut self,
        commands: impl IntoIterator<Item = &'c Command>,
        within: Option<Pixels>,
        depth: usize,
    ) -> u64 {
        let mut least = 0_u64;
        for command in commands {
            if command.mask().is_some() {
                continue;
            }
            let region = match command.clip() {
                None => within,
                Some(clip) => match self.admitted(clip) {
                    Some(admitted) => {
                        Some(within.map_or(admitted, |within| within.intersection(admitted)))
                    }
                    None => continue,
                },
            };
            let pixels = match command {
                Command::Group {
                    commands,
                    knockout,
                    blending,
                    ..
                } => {
                    if *knockout || blending.is_some() || depth >= MAX_GROUP_DEPTH {
                        continue;
                    }
                    self.sum(commands, region, depth.saturating_add(1))
                }
                Command::Fill { .. } | Command::Stroke { .. } | Command::Image { .. } => {
                    self.mark(command, region)
                }
                // §11.4.6's shaped element is drawn as two stages of its own, and a variant this
                // walk does not know is one it cannot say anything about: nothing, either way.
                _ => 0,
            };
            least = least.saturating_add(pixels);
            if least > self.limit {
                break;
            }
        }
        least
    }

    /// The pixels `command` is certainly charged: inside its reach on the device grid, as the
    /// charge reads it and as a strip culls it, and inside `region` and the part drawn.
    fn mark(&self, command: &Command, region: Option<Pixels>) -> u64 {
        // A mark refused for its matrix is drawn as nothing and charged nothing (ADR 5509).
        if crate::encode::refuses_mark(command) {
            return 0;
        }
        let page = self.whole.page.transform;
        let (Some(reach), Some(culled)) = (
            crate::encode::marks_reach(command, page).map(|reach| reach.mapped(page)),
            command.device_bounds(page),
        ) else {
            return 0;
        };
        let mut pixels = Pixels::inside(reach)
            .intersection(Pixels::inside(culled))
            .intersection(Pixels::shown(self.whole));
        if let Some(region) = region {
            pixels = pixels.intersection(region);
        }
        pixels.count()
    }

    /// The whole device pixels chain `clip` admits wholly, or `None` where it states no rectangle
    /// this can use.
    fn admitted(&mut self, clip: ClipId) -> Option<Pixels> {
        let page = self.whole.page.transform;
        let list = self.list;
        *self.admitted.entry(clip).or_insert_with(|| {
            // A page drawn on the axes maps a rectangle onto a rectangle; turned off them, the
            // rectangle's image is a rotated one, and its bounding box holds pixels it does not.
            let on_axes = (page.b == 0.0 && page.c == 0.0) || (page.a == 0.0 && page.d == 0.0);
            let admits = list.clip_admits(clip).filter(|_| on_axes)?;
            let finite = [admits.min.x, admits.min.y, admits.max.x, admits.max.y]
                .iter()
                .all(|edge| edge.is_finite());
            finite.then(|| Pixels::inside(admits.mapped(page)))
        })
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
    ///
    /// `hidden` puts them under a triangle holding the sheet, which clips nothing away but states
    /// no rectangle it admits wholly, so that the list says nothing of what they will cost
    /// ([`super::least_spend`]) and only the spend can refuse them.
    fn sheet_wide_strokes(count: u16, hidden: bool) -> DisplayList {
        let mut list = DisplayList::new(PAGE);
        let clip = hidden.then(|| {
            let mut triangle = line((-500.0, -500.0), (1000.0, -500.0));
            triangle.push(PathCommand::LineTo(Point::new(-500.0, 1000.0)));
            triangle.push(PathCommand::Close);
            list.add_clip(pdf_render::Clip {
                path: triangle,
                transform: Transform::IDENTITY,
                fill_rule: pdf_render::FillRule::NonZero,
                parent: None,
            })
            .expect("under the clip limit")
        });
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
                clip,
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
        let wide = sheet_wide_strokes(50, false);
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
    /// under a limit one pixel smaller is refused, naming what it spent and the limit. On a list
    /// whose cost only the spend can see, so that the spend is what refuses it.
    #[test]
    fn a_draw_at_its_limit_finishes_and_one_pixel_under_it_is_refused() {
        let list = sheet_wide_strokes(30, true);
        assert_eq!(
            CpuRasterizer::new().least_composited(&list, target(&list)),
            0
        );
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

    /// The witness's shape, which the list foresees: thirty strokes each certainly composited over
    /// the whole sheet. Under a limit one pixel short of that, the draw is refused before a pixel
    /// of it is composited, naming the demand — the spend would have refused the same draw only
    /// at its last stroke (ADR 5462). At the limit, it is drawn.
    #[test]
    fn a_draw_its_list_puts_past_the_limit_is_refused_before_it_draws() {
        let list = sheet_wide_strokes(30, false);
        let sheet = 30 * 100 * 100;
        assert_eq!(
            CpuRasterizer::new().least_composited(&list, target(&list)),
            sheet
        );

        let mut at_limit = CpuRasterizer::new().with_composited_limit(sheet);
        assert!(at_limit.rasterize(&list, target(&list)).is_ok());
        assert_eq!(at_limit.composited(), sheet);

        let mut under = CpuRasterizer::new().with_composited_limit(sheet - 1);
        match under.rasterize(&list, target(&list)) {
            Err(CpuRasterError::CompositedDemand { demanded, limit }) => {
                assert_eq!(limit, sheet - 1);
                assert!(demanded > limit, "{demanded} is not past {limit}");
            }
            other => panic!("expected the demand's refusal, got {other:?}"),
        }
        assert_eq!(under.composited(), 0, "a refused draw composited pixels");
    }

    /// What the list foresees is never more than what the draw spends — the one property that
    /// lets it refuse a draw before drawing it — on a page drawn whole and in strips, for marks
    /// unclipped, under a rectangle that cuts them, under one that holds them, and in groups
    /// under such a rectangle, nested and not (ADR 5462).
    #[test]
    fn the_least_a_list_foresees_is_never_more_than_the_draw_spends() {
        let mut list = DisplayList::new(PAGE);
        let rectangle = |list: &mut DisplayList, corner: (f32, f32), side: f32| {
            list.add_clip(pdf_render::Clip {
                path: square(corner, side),
                transform: Transform::IDENTITY,
                fill_rule: pdf_render::FillRule::NonZero,
                parent: None,
            })
            .expect("under the clip limit")
        };
        let cutting = rectangle(&mut list, (20.3, 30.6), 41.2);
        let holding = rectangle(&mut list, (2.0, 2.0), 96.0);
        let mark = |corner: (f32, f32), side: f32, clip| Command::Fill {
            path: Arc::new(square(corner, side)),
            transform: Transform::IDENTITY,
            paint: Paint::Solid(Color::BLACK),
            fill_rule: pdf_render::FillRule::NonZero,
            clip,
            mask: None,
            blend: BlendMode::Normal,
        };
        let group = |commands, clip| Command::Group {
            commands,
            alpha: 0.5,
            clip,
            mask: None,
            blend: BlendMode::Multiply,
            isolated: true,
            knockout: false,
            alpha_is_shape: false,
            blending: None,
        };
        for index in 0..12_u8 {
            let at = 3.7 + 7.1 * f32::from(index);
            list.push(mark((at, at * 0.8), 9.4, None));
            list.push(mark((at * 0.9, 50.0 - at * 0.4), 13.1, Some(cutting)));
            list.push(mark((at, 90.0 - at), 5.3, Some(holding)));
            list.push(group(
                vec![
                    mark((at, 40.2), 6.6, None),
                    group(vec![mark((at + 1.3, 44.0), 3.2, None)], None),
                ],
                Some(cutting),
            ));
        }
        let least = CpuRasterizer::new().least_composited(&list, target(&list));
        for strips in [1, 4] {
            let mut drawing = CpuRasterizer::new().with_strips(strips);
            drawing.rasterize(&list, target(&list)).expect("drawn");
            let spent = drawing.composited();
            assert!(
                least <= spent,
                "the list foresaw {least} pixels where {strips} strip(s) spent {spent}"
            );
            // A small mark is charged a pixel round its box and foreseen only its whole pixels,
            // and a group's own buffer not at all, so a quarter is what reading the marks gives.
            assert!(
                least * 4 > spent,
                "the list foresaw {least} of {spent}: too little to have read the marks"
            );
        }
    }

    /// `GHOSTSCRIPT-695040-0.zip-19.pdf`'s shape: thousands of marks placed by a matrix with no
    /// inverse — not finite, as that page's 49 696 are — which ISO 32000-2 §8.3.4 NOTE 3 has
    /// refused before any geometry is built, beside one mark that is drawn. The refused marks are
    /// composited over nothing, so neither the list's demand nor the draw's spend counts them, and
    /// a limit that holds the one square holds the page; the pixels are the square's alone.
    #[test]
    fn a_mark_refused_for_its_matrix_is_charged_nothing() {
        let square_alone = |list: &mut DisplayList| {
            list.push(Command::Fill {
                path: Arc::new(square((40.0, 40.0), 8.0)),
                transform: Transform::IDENTITY,
                paint: Paint::Solid(Color::BLACK),
                fill_rule: pdf_render::FillRule::NonZero,
                clip: None,
                mask: None,
                blend: BlendMode::Normal,
            });
        };
        let unplaced = Transform {
            a: f32::NAN,
            b: f32::NAN,
            c: f32::INFINITY,
            d: f32::NAN,
            e: f32::INFINITY,
            f: f32::NAN,
        };
        let mut list = DisplayList::new(PAGE);
        square_alone(&mut list);
        for _ in 0..1000 {
            list.push(Command::Stroke {
                path: Arc::new(line((0.0, 0.0), (100.0, 100.0))),
                transform: unplaced,
                stroke: Stroke {
                    width: 27.0,
                    ..Stroke::default()
                },
                paint: Paint::Solid(Color::BLACK),
                clip: None,
                mask: None,
                blend: BlendMode::Normal,
            });
            list.push(Command::Fill {
                path: Arc::new(square((10.0, 10.0), 80.0)),
                transform: unplaced,
                paint: Paint::Solid(Color::BLACK),
                fill_rule: pdf_render::FillRule::NonZero,
                clip: None,
                // A computed blend mode draws onto a layer of its own first: refused, there is
                // no layer either.
                mask: None,
                blend: BlendMode::Difference,
            });
        }
        // The 8 × 8 square's whole pixels foreseen, and 10 × 10 spent: its box and a pixel round it.
        assert_eq!(
            CpuRasterizer::new().least_composited(&list, target(&list)),
            8 * 8
        );
        let mut drawing = CpuRasterizer::new().with_composited_limit(10 * 10);
        let drawn = drawing
            .rasterize(&list, target(&list))
            .expect("the refused marks cost nothing");
        assert_eq!(drawing.composited(), 10 * 10);

        let mut alone = DisplayList::new(PAGE);
        square_alone(&mut alone);
        let expected = CpuRasterizer::new()
            .rasterize(&alone, target(&alone))
            .expect("drawn");
        assert!(drawn == expected, "a refused mark changed a pixel");
    }

    /// The bound is the draw's: the same page cut into four strips spends what it spends in one,
    /// so a draw is not given more of the bound by being cut more finely.
    #[test]
    fn a_draw_in_strips_spends_what_it_spends_whole() {
        let list = sheet_wide_strokes(20, false);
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
