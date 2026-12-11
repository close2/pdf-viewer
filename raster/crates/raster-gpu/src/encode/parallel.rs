//! The coverage a run of marks can make off the walk's thread, and the seam that lets
//! it (the caller's `doc/QUORRA_ENCODE_THREADS.md`).
//!
//! # What is parallel, and why exactly that
//!
//! [`raster::fill_mask`] and [`raster::flatten_within`] are **pure functions** of one mark's
//! own geometry: no `&mut self`, no shared table, nothing read that another mark wrote.
//! Every other part of the walk is order-dependent and stays on the walk's thread —
//! the frame budget's running total, the scratch sheet's shelf cursors (whose encounter
//! order ADR 0034 made load-bearing and declined to sort), the atlas allocator, and the
//! instance stream. So the phase splits in three:
//!
//! 1. **the walk**, serial: resolve the clip, choose the lane, and record a [`Job`] —
//!    everything needed to rasterise one mark, and nothing about where it will land;
//! 2. **the fan-out**, parallel: [`rasterise`], once per job, into the job's own
//!    [`CoverageMask`];
//! 3. **the commit**, serial and in encounter order: charge the budget, offer the tile
//!    to the atlas or pack it on the sheet, and append the instance.
//!
//! Because step 3 runs in the order step 1 queued, **every order-dependent number is
//! the number a one-threaded frame produces**: the same charges in the same sequence,
//! the same shelves, the same instances, and therefore the same refusals.
//! `tests/encode_threads.rs` holds that to byte equality across thread counts rather
//! than arguing it.
//!
//! # The one place the queue can be observed, and the rule that closes it
//!
//! A queued job has not charged, not packed and not drawn. Anything that reads or
//! advances the frame's order therefore drains the queue first —
//! [`Encoder::drain_queue`] is called from `charge`, `pack_scratch`, `push_op`, the quad
//! appender and `plan_child`, which between them are every route to an order-dependent
//! effect. Draining empties the queue *before* committing, so the commit reaches those
//! same methods and finds nothing to drain: there is one set of call sites rather than a
//! shadow set that must be kept in step.
//!
//! **A mark whose host work needs no geometry queues rather than drains** (ADR 1409): a
//! rectangle instance or a compute-lane tile behind a queued mark is a job of its own,
//! written or seated at its commit. A drain costs the fan-out everything queued before it,
//! and on a page of text and rules, or a zoom step of strokes between filled shapes, no
//! drain reached the floor.
//!
//! The other observation is the atlas: a queued job has not inserted its key, so a
//! repeat of that key would read `entry: None` from an atlas the first has not reached
//! and both would rasterise and insert. Where the walk's answer for the repeat turns on
//! that entry alone, the repeat is queued behind the first and reads the entry at its
//! commit ([`Encoder::follow_queued`], ADR 1409); everywhere else
//! [`Encoder::prospect_for`] drains before the answer is given rather than before the job
//! is queued, because the lane is chosen on that answer and a drain after the choice comes
//! too late. Nothing else about [`AtlasStore::prospect`](crate::atlas::AtlasStore::prospect)
//! depends on what is queued — ADR 0029 kept "has the atlas room?" out of that answer
//! deliberately, so occupancy cannot change a lane.
//!
//! # Why a scope and not a pool
//!
//! ADR 0023 recorded the caller's answer to "should raster build a thread pool?" as
//! **no — take one rather than make one**, for three reasons that are still true: their
//! `rayon` would be oversubscribed, their confined worker's seccomp filter kills the
//! `/sys` read `glibc` sizes its arenas from, and a pool built at construction is on
//! their time-to-first-page. Their `doc/QUORRA_ENCODE_THREADS.md` section 4 asks for the shape
//! that satisfies all three: a frame that enters threads inside `Device::render` and has
//! left them before the call returns. [`std::thread::scope`] is exactly that, and needs
//! no dependency, no `unsafe`, and nothing alive between frames.
//!
//! **The host names the number**
//! ([`Options::encode_threads`](crate::startup::Options::encode_threads)), and one is
//! the default: a host that has not asked for threads runs the walk it ran before, and
//! a host whose process cannot spawn one is not made to.
//!
//! # Why this is one file, having been looked at as two
//!
//! It is past the length CLAUDE.md's file-scale rule calls a smell (`wc -l` counts it),
//! and it has already given up the seam it had: `commit` is step 3, in its own module.
//! The division proposed for what is left — the [`Job`] record in one module and the
//! fan-out (`rasterise_all`, `fan_out`) in another — was looked for and is not there:
//!
//! - **[`rasterise`] is the join, not a member of either half.** It is the pure function
//!   of a [`Job`] that the whole design rests on, and it would have to be filed with the
//!   record or with the threads while being the reason both exist.
//! - **The fan-out's floor is a sum of [`Job::weight`] and its queue is bounded by
//!   [`Job::held`]**, so a module holding `fan_out` without the record holds arithmetic
//!   over fields it cannot see. The two constants are the same: `IN_FLIGHT_BUDGET_SHARE` bounds what
//!   jobs may sit queued and `PARALLEL_FLOOR_SEGMENTS` decides whether any go off-thread
//!   at all, and neither means anything without the other side.
//! - **The tests do not divide.** They are statements about the claiming, the floor, a
//!   job's weight and the queue's bound — none is a statement about a `Job` on its own,
//!   which is the tell that the record is not a subject.
//!
//! What is not code is mostly this comment, which is the design argument the caller's
//! `doc/QUORRA_ENCODE_THREADS.md` asked for and the reason a reader can check the
//! determinism claim at all.
//!
//! [`Encoder::drain_queue`]: super::Encoder::drain_queue
//! [`Encoder::follow_queued`]: super::Encoder::follow_queued
//! [`Encoder::prospect_for`]: super::Encoder::prospect_for

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use raster_scene::{Color, OutlineId, Rect, Segment, Stroke};

use crate::atlas::{AtlasEntry, GlyphKey};
use crate::raster::{self, CoverageMask, DeviceTransform, Polyline, RowEdges, Rule};

use super::DrawStyle;
use super::clips::ResolvedClip;
use super::expansion::{self, Expansion, Slot};
use super::fill::SolidFill;
use super::meet::Lent;

mod commit;

/// The share of the caller's stated `max_frame_bytes` that may sit in the queue as
/// coverage the commit has not reached yet.
///
/// Derived from the host's own number rather than picked, for the reason `residue.rs`
/// gives about its own share: a caller who lowers `max_frame_bytes` is describing a
/// machine, up to the 256 MiB it was measured at ([`crate::startup::working_budget`]). A
/// sixty-fourth of that is 4 MiB, which is about twenty thousand
/// of the caller's three-pixel marks or two full-page tiles — enough work to divide
/// twenty-four ways many times over, and small next to a budget the frame may spend in
/// full.
///
/// It is a **batching granularity and never a capacity**: a single job larger than this
/// is queued alone and drained straight after, so no frame is refused by it and every
/// tile is still charged exactly once, in encounter order, at the commit.
const IN_FLIGHT_BUDGET_SHARE: u64 = 64;

/// What a frame's queue may hold in coverage the commit has not reached, given the
/// frame's own budget.
pub(super) fn in_flight_limit(frame_budget_bytes: u64) -> u64 {
    crate::startup::working_budget(frame_budget_bytes).saturating_div(IN_FLIGHT_BUDGET_SHARE)
}

/// The queued weight below which a frame rasterises on the walk's thread, in a filled
/// outline's segments ([`weight_of`]).
///
/// A weight rather than a job count, because six 40 000-segment fills are more work
/// than six thousand triangles and the fan-out should take the first. The measurement
/// that set it is in `raster/doc/notes-encode-threads.md`; the median corpus page (twelve
/// marks, ninety-six segments) is two orders of magnitude below it, which is the
/// property the caller's section 4 asks for by name.
const PARALLEL_FLOOR_SEGMENTS: u64 = 4_096;

/// One mark's rasterisation, lifted out of the walk.
///
/// Borrowed, never owned: the segments are the resource store's, which outlives the
/// frame. What a job may **not** hold is anything the frame's order decides — a sheet
/// position, a budget total, an instance index — because that is the whole of what
/// makes [`rasterise`] a pure function.
pub(super) struct Job<'a> {
    /// The outline as the caller uploaded it.
    segments: &'a [Segment],
    /// Into device space; into *tile* space for a glyph, whose tile is rasterised at the
    /// quantised phase and drawn at the integer origin.
    transform: DeviceTransform,
    /// A stroke expands the flattened outline before it is filled (§8.4.3); `None` is a
    /// fill.
    stroke: Option<Stroke>,
    rule: Rule,
    extent: Extent,
    place: Place<'a>,
    draw: Draw,
    /// What this job is expected to cost, in outline segments — the only size known
    /// before the geometry exists, and the one [`fan_out`]'s floor is stated in.
    weight: u64,
    /// An **upper bound** on the host memory this job holds between the walk and the
    /// commit: the widest its coverage tile can be, plus the job record itself.
    ///
    /// A bound rather than the truth, because the truth is the flattened geometry and
    /// that is what the job exists to defer. It is a bound because a Bézier lies inside
    /// the convex hull of its control points, so the box `hull.rs` already computed for
    /// culling contains every flattened point — and both lanes then cut that box by the
    /// same clip and the same target the rasteriser will.
    ///
    /// [`Encoder::enqueue`] keeps the sum of these under
    /// [`Encoder::in_flight_limit`], which is what stops a queue from being a way to
    /// hold a thousand full-page tiles at once where the walk held one (principle 3).
    ///
    /// [`Encoder::enqueue`]: super::Encoder::enqueue
    /// [`Encoder::in_flight_limit`]: super::Encoder::in_flight_limit
    held: u64,
    /// The stored outline a fill's segments are, when the job is one: it answers once,
    /// for every placement, whether the outline winds two neighbouring values, and a fill
    /// that does keeps its integral without asking again (ADR 1389). `None` for a stroke,
    /// whose pieces are not the outline.
    outline: Option<&'a crate::resources::StoredOutline>,
    /// Where a stroke the scene places more than once finds its expansion, made by
    /// whichever placement asks first (ADR 1445); `None` for a fill and for a stroke placed
    /// once.
    expansion: Option<Arc<Slot>>,
}

/// The transform a job with no geometry carries, which nothing reads.
const IDENTITY: DeviceTransform = DeviceTransform {
    a: 1.0,
    b: 0.0,
    c: 0.0,
    d: 1.0,
    e: 0.0,
    f: 0.0,
};

/// Which rectangle a job's coverage is rasterised over: the two lanes' own arithmetic,
/// moved here so that one reading of it serves the serial and the parallel path alike.
enum Extent {
    /// The glyph lane: the shape's own device bounds, rounded out. The tile is the
    /// cached picture, so nothing about one placement may narrow it.
    Own,
    /// The path lane: shape ∩ clip ∩ target, rounded out.
    ///
    /// The clip and the target are folded together at enqueue time, which is the same
    /// bound to the bit: `max(max(x0, clip), 0)` and `max(x0, max(clip, 0))` agree for
    /// every pair of floats, NaN included, because `f32::max` is associative and returns
    /// its non-NaN operand.
    Visible {
        /// `[left, top, right, bottom]`, already held to the target.
        rect: [f32; 4],
    },
}

/// Where a job's tile goes once the commit reaches it.
enum Place<'a> {
    /// The atlas already holds this placement: nothing to rasterise, one quad to draw.
    Resident {
        key: GlyphKey,
        origin: [f32; 2],
        entry: AtlasEntry,
    },
    /// Offer the tile to the atlas under this key, and fall through to the sheet when
    /// the atlas will not take it.
    Atlas { key: GlyphKey, origin: [f32; 2] },
    /// A repeat of a key a queued [`Place::Atlas`] job will insert: nothing to rasterise,
    /// and the entry is read at the commit, where the one-threaded walk would have read
    /// it (ADR 1409).
    ///
    /// The fill rides along for the one case where the atlas still lacks the key at the
    /// commit — the first placement made no geometry or found the atlas full — and there
    /// the fill is walked again, at the point in the order where the walk asked.
    Follows {
        key: GlyphKey,
        origin: [f32; 2],
        fill: SolidFill<'a>,
        clip: ResolvedClip,
    },
    /// Pack the tile onto the frame's scratch sheet.
    Sheet,
    /// An instance of the analytic rectangle lane (ADR 0007): no geometry, only a place
    /// in the draw order (ADR 1409).
    Rect { rect: Rect },
    /// A run of consecutive line instances (ADR 0097) under one style and one soft mask, likewise
    /// geometry-free: the instances from `start` to `end` of the line stream, written when the
    /// walk met them, whose draw is placed at this commit (ADR 1884). One job for the run rather
    /// than one each, because a job record is several hundred bytes copied three times between
    /// the walk and the commit, and a page of millions of lines between its other marks paid that
    /// for every one of them (ADR 1878).
    Lines { start: u32, end: u32 },
    /// A tile of the compute lane (ADR 0080): the device flattens and fills it, so the
    /// host's part is a seat and a record, taken at the commit (ADR 1409).
    Compute {
        outline: OutlineId,
        to_device: DeviceTransform,
        bounds: (f32, f32, f32, f32),
        even_odd: bool,
        clip: ResolvedClip,
    },
}

/// The instance a committed job appends.
pub(super) struct Draw {
    color: Color,
    clip: Rect,
    style: DrawStyle,
    mask: Option<u32>,
    /// The chain whose residue the commit meets the tile with, where the mark's clip
    /// has a non-rectangular link (ADR 1395).
    ///
    /// Carried to the commit rather than applied in [`rasterise`], because the residue is
    /// read out of a cache the frame decides about in encounter order
    /// (`super::residue`): the fan-out makes the mark's coverage, which is a pure function
    /// of its geometry, and the commit multiplies the clip in, in the order the walk would
    /// have.
    residue: Option<ResolvedClip>,
}

impl Draw {
    pub(super) fn new(color: Color, clip: Rect, style: DrawStyle, mask: Option<u32>) -> Self {
        Self {
            color,
            clip,
            style,
            mask,
            residue: None,
        }
    }

    /// This draw under `resolved`, whose residue the commit meets the tile with when the chain
    /// has one; a chain of rectangles alone leaves the draw as it was.
    pub(super) fn under(self, resolved: &ResolvedClip) -> Self {
        Self {
            residue: resolved.residues.is_some().then(|| resolved.clone()),
            ..self
        }
    }
}

/// What one job's geometry came to: `None` when the mark reaches no pixel, which is a
/// command that legitimately draws nothing rather than an error.
type Rasterised = Option<Made>;

/// What rasterising one job answered: its geometry, or the refusal of a path whose flattening
/// passed the bound on its edges, which the commit raises in the job's place (ADR 6317).
type Answer = Result<Rasterised, raster::PathEdges>;

/// One job's coverage, and the polylines it was filled from where its commit meets a
/// residue — the mark's half of the exact meet (ADR 1467), carried to the one site that
/// meets it so that the walk's tiles and the fan-out's are met by the same arithmetic —
/// with those polylines' edges bucketed over the tile's rows, built here on the job's thread
/// rather than on the walk's (ADR 1513).
pub(super) struct Made {
    mask: CoverageMask,
    polylines: Option<Vec<Polyline>>,
    edges: Option<RowEdges>,
}

impl<'a> Job<'a> {
    /// A glyph-lane job: the tile is the shape's own bounds at the quantised phase.
    #[expect(clippy::too_many_arguments)] // one placement's parameters, gathered once at
    // its one call site, where the walk already holds each of them for its own reasons
    pub(super) fn glyph(
        segments: &'a [Segment],
        transform: DeviceTransform,
        rule: Rule,
        key: GlyphKey,
        origin: [f32; 2],
        resident: Option<AtlasEntry>,
        tile_bound: u64,
        draw: Draw,
    ) -> Self {
        let resident_already = resident.is_some();
        Self {
            segments,
            transform,
            stroke: None,
            rule,
            extent: Extent::Own,
            place: match resident {
                Some(entry) => Place::Resident { key, origin, entry },
                None => Place::Atlas { key, origin },
            },
            draw,
            weight: weight_of(segments, resident_already, false),
            held: held_by(tile_bound, resident_already),
            outline: None,
            expansion: None,
        }
    }

    /// A path-lane job: the tile is the mark held to its clip and to the target.
    pub(super) fn sheet(
        segments: &'a [Segment],
        transform: DeviceTransform,
        stroke: Option<Stroke>,
        rule: Rule,
        rect: [f32; 4],
        tile_bound: u64,
        draw: Draw,
    ) -> Self {
        Self {
            segments,
            transform,
            stroke,
            rule,
            extent: Extent::Visible { rect },
            place: Place::Sheet,
            draw,
            weight: weight_of(segments, false, stroke.is_some()),
            held: held_by(tile_bound, false),
            outline: None,
            expansion: None,
        }
    }

    /// This fill's segments as the stored outline they are, whose answer to the
    /// two-values question is asked once for all its placements (ADR 1389).
    pub(super) fn of_outline(self, outline: &'a crate::resources::StoredOutline) -> Self {
        Self {
            outline: Some(outline),
            ..self
        }
    }

    /// This stroke's expansion as the placements of its shape share it (ADR 1445).
    pub(super) fn sharing(self, expansion: Option<Arc<Slot>>) -> Self {
        Self { expansion, ..self }
    }

    fn weight(&self) -> u64 {
        self.weight
    }

    fn held(&self) -> u64 {
        self.held
    }

    /// A repeat of `key`, which a queued job will insert: drawn from the entry the commit
    /// finds, and walked again from `fill` where it finds none (ADR 1409).
    pub(super) fn follows(
        key: GlyphKey,
        origin: [f32; 2],
        fill: SolidFill<'a>,
        clip: ResolvedClip,
    ) -> Self {
        Self {
            segments: &[],
            transform: IDENTITY,
            stroke: None,
            rule: fill.rule,
            extent: Extent::Own,
            draw: Draw::new(fill.color, clip.rect, fill.style, fill.mask),
            place: Place::Follows {
                key,
                origin,
                fill,
                clip,
            },
            weight: 0,
            held: held_by(0, true),
            outline: None,
            expansion: None,
        }
    }

    /// A compute-lane tile, queued behind the marks before it (ADR 1409).
    pub(super) fn compute(
        outline: OutlineId,
        to_device: DeviceTransform,
        bounds: (f32, f32, f32, f32),
        even_odd: bool,
        clip: ResolvedClip,
        draw: Draw,
    ) -> Self {
        Self {
            segments: &[],
            transform: IDENTITY,
            stroke: None,
            rule: Rule::NonZero,
            extent: Extent::Own,
            place: Place::Compute {
                outline,
                to_device,
                bounds,
                even_odd,
                clip,
            },
            draw,
            weight: 0,
            held: held_by(0, true),
            outline: None,
            expansion: None,
        }
    }

    /// An analytic rectangle instance, queued behind the marks before it (ADR 1409).
    pub(super) fn rect(rect: Rect, draw: Draw) -> Self {
        Self {
            segments: &[],
            transform: IDENTITY,
            stroke: None,
            rule: Rule::NonZero,
            extent: Extent::Own,
            place: Place::Rect { rect },
            draw,
            weight: 0,
            held: held_by(0, true),
            outline: None,
            expansion: None,
        }
    }

    /// A run of lines beginning with the instance at `start`, queued behind the marks before it
    /// as a rectangle is (ADR 1409, ADR 1884): its draw's style and mask are the run's, and its
    /// colour and clip, which no commit of a run reads, are a transparent nothing.
    pub(super) fn lines(start: u32, style: DrawStyle, mask: Option<u32>) -> Self {
        let nowhere = Rect::new(
            raster_scene::Point::new(0.0, 0.0),
            raster_scene::Point::new(0.0, 0.0),
        );
        Self {
            place: Place::Lines {
                start,
                end: start.saturating_add(1),
            },
            ..Self::rect(
                nowhere,
                Draw::new(Color::new(0.0, 0.0, 0.0, 0.0), nowhere, style, mask),
            )
        }
    }

    /// Extends this job's run by the line instance at `index`, where it is a run that ends there
    /// under the same style and mask.
    pub(super) fn extend_lines(&mut self, index: u32, style: DrawStyle, mask: Option<u32>) -> bool {
        let same = self.draw.style == style && self.draw.mask == mask;
        match &mut self.place {
            Place::Lines { end, .. } if same && *end == index => {
                *end = index.saturating_add(1);
                true
            }
            _ => false,
        }
    }

    /// Whether this job has any geometry to make: a placement the atlas already holds, a
    /// repeat of a queued key and a rectangle cost an instance and nothing else, and the
    /// instrument must not time the nothing (a second interpretation of one page is
    /// `tests/two_rasters.rs`'s whole subject).
    fn rasterises(&self) -> bool {
        matches!(self.place, Place::Atlas { .. } | Place::Sheet)
    }

    /// The atlas key this job would write, for the guard in
    /// [`Encoder::enqueue`](super::Encoder::enqueue).
    fn key_written(&self) -> Option<GlyphKey> {
        match self.place {
            Place::Atlas { key, .. } => Some(key),
            Place::Resident { .. }
            | Place::Follows { .. }
            | Place::Sheet
            | Place::Rect { .. }
            | Place::Lines { .. }
            | Place::Compute { .. } => None,
        }
    }
}

/// What one segment of a stroke weighs, in a filled outline's segments.
///
/// **A stroke's segment is not a fill's.** The stroke is expanded into a piece per segment
/// and a join per vertex, the pieces at a tight bend are tiled (ADR 1375), and the fill of
/// that expansion asks whether it winds more than two values (ADR 1389) — so the same count
/// of outline segments is many times the work. Measured over the pdf.js corpus's first
/// pages at 1×, every job timed on one pinned performance core (ADR 1395, re-taken by ADR
/// 1407 after ADR 1397 made a stroke cheaper): 166 726 glyph fills averaged 0.138 µs per
/// segment and 57 118 strokes 3.012, a ratio of 21.9. Counted
/// as one each, a page of strokes weighed a twenty-second of its work, stayed under
/// [`PARALLEL_FLOOR_SEGMENTS`] in every drain and drew on the walk's thread alone: 35 ms
/// of a 40 ms page turn on `issue14415.pdf`, 14 ms with this weight.
///
/// Rounded down, so the floor is reached no earlier than the measured costs say it should
/// be. The number moves only where a job runs on which thread, never what it makes: the
/// fan-out's bytes are the one-threaded frame's (`tests/encode_threads.rs`).
const STROKE_SEGMENT_WEIGHT: u64 = 21;

/// A job's weight towards the fan-out's floor ([`fan_out`]): a filled outline's segments,
/// with a stroke's counted at [`STROKE_SEGMENT_WEIGHT`].
///
/// Segments rather than tile area, because the tile does not exist until the job has run
/// and the floor is decided before it. A resident tile rasterises nothing and weighs
/// nothing.
fn weight_of(segments: &[Segment], resident: bool, stroked: bool) -> u64 {
    let segments = segments.len() as u64;
    match (resident, stroked) {
        (true, _) => 0,
        (false, false) => segments,
        (false, true) => segments.saturating_mul(STROKE_SEGMENT_WEIGHT),
    }
}

/// The host memory one queued job can hold: its tile's upper bound, or none at all for a
/// placement the atlas already has, plus the record itself either way.
fn held_by(tile_bound: u64, resident: bool) -> u64 {
    let tile = if resident { 0 } else { tile_bound };
    tile.saturating_add(size_of::<Job<'_>>() as u64)
}

/// One job's coverage: flatten, expand it if it is a stroke, and run the scanline pass
/// over the rectangle its lane chose — keeping the polylines where the commit meets a
/// residue with them.
///
/// **This is the whole of the parallel phase.** It takes `&Job` and returns an owned
/// mask; it reads no frame state, writes no frame state, and allocates only what it
/// returns. That is what makes a frame on twenty-four threads the same bytes as a frame
/// on one, rather than a frame that merely usually is.
pub(super) fn rasterise(job: &Job<'_>, most_edges: u64) -> Answer {
    if !job.rasterises() {
        return Ok(None);
    }
    // A stroke whose pieces tile its set by construction winds two values and keeps its
    // integral (ADR 1397); a fill of an outline known to, likewise — that question is asked
    // once per outline, of the outline's own flattening whoever asks first (ADR 1389,
    // ADR 1419). A stroke is expanded under its linear part and placed, once for every
    // placement of its shape (ADR 1445).
    let (polylines, tiles) = match job.stroke {
        Some(stroke) => Expansion::placed(
            expansion::expansion(
                job.expansion.as_deref(),
                job.segments,
                job.transform,
                stroke,
                most_edges,
            )?,
            job.transform,
        ),
        None => (
            raster::flatten_within(job.segments, job.transform, most_edges)?,
            false,
        ),
    };
    Ok(cover(job, polylines, tiles, most_edges))
}

/// [`rasterise`]'s scanline pass, over the polylines the job's flattening made.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
#[expect(clippy::arithmetic_side_effects)] // the same bounded corner arithmetic the two
// lanes did in place, moved here unchanged
fn cover(job: &Job<'_>, polylines: Vec<Polyline>, tiles: bool, most_edges: u64) -> Rasterised {
    let (x0, y0, x1, y1) = raster::polyline_bounds(&polylines)?;
    let (vx0, vy0, vx1, vy1) = match job.extent {
        Extent::Own => (x0, y0, x1, y1),
        Extent::Visible { rect } => (
            x0.max(rect[0]),
            y0.max(rect[1]),
            x1.min(rect[2]),
            y1.min(rect[3]),
        ),
    };
    if vx0 >= vx1 || vy0 >= vy1 {
        return None;
    }
    let left = vx0.floor() as i32;
    let top = vy0.floor() as i32;
    let width = (vx1.ceil() as i32 - left).max(0) as u32;
    let height = (vy1.ceil() as i32 - top).max(0) as u32;
    if width == 0 || height == 0 {
        return None;
    }
    let settled = tiles
        || (job.stroke.is_none()
            && job
                .outline
                .is_some_and(|outline| outline.winds_two_values(most_edges)));
    let mask = raster::fill_mask_settled(&polylines, job.rule, (left, top, width, height), settled);
    if job.draw.residue.is_none() {
        return Some(Made {
            mask,
            polylines: None,
            edges: None,
        });
    }
    let point_rows = polylines
        .iter()
        .map(|polyline| polyline.points.len())
        .sum::<usize>()
        .saturating_mul(height as usize);
    let edges = (point_rows >= super::meet::JOB_EDGE_WORK)
        .then(|| {
            RowEdges::of_charged(
                &polylines,
                job.rule,
                top,
                height,
                super::meet::job_edge_limit(&mask),
            )
        })
        .flatten();
    Some(Made {
        mask,
        polylines: Some(polylines),
        edges,
    })
}

/// Rasterise every job, on `threads` threads.
///
/// The caller has already decided that the fan-out is worth taking; this decides only
/// how the work is divided. One thread is a plain loop with no scope at all, which is
/// what a page below the floor and a host that never asked both take.
///
/// **Each thread claims the next job not yet claimed**, in the order [`makers_first`] gives,
/// and the masks are put back in job order when every thread has finished: [`rasterise`] is a
/// pure function of its job, so which thread made a mask, and when, is no part of its bytes,
/// and `tests/encode_threads.rs` holds the frame to the one-threaded frame's bytes at every
/// count. A share fixed in advance by [`Job::weight`] could not be balanced where it
/// mattered most: a tight bend's tiling is quadratic in its pieces (ADR 1375), so a stroke's
/// work is not its segments times a constant — on `bug1743245.pdf` eight fixed shares of equal
/// weight finished up to twice apart — and an equal share is not an equal time on this
/// machine's two classes of core either (`doc/habits/measuring.md` 48). A claim is one atomic
/// addition, against a job that costs microseconds for a glyph and milliseconds for a tight
/// stroke (ADR 1505).
#[cfg(test)]
pub(super) fn rasterise_all(jobs: &[Job<'_>], threads: usize) -> Vec<Rasterised> {
    // No flattening passes `u64::MAX` edges, so no answer is a refusal and none is dropped.
    rasterise_then(jobs, threads, (None, false), u64::MAX, |masks| {
        masks.into_iter().map(Result::unwrap_or_default).collect()
    })
}

/// `rasterise_all`'s masks, handed to `then` — the drain's commit — and, where `lent` is
/// given, with the fan-out's threads lent to the frame's exact meets for as long as `then`
/// runs (ADR 1692), and after it until nothing is given where `last` says the walk has nothing
/// left to do but settle them ([`Lent::finish`]).
///
/// **Why the commit runs inside the fan-out's scope.** The commit is where a mark under a
/// residue clip meets it, and it records each meet whose exact pixels are still to be made
/// (`meet::deferred`); the frame's helpers make those beside the walk. Committed after the
/// scope had joined its threads, a drain's meets found none of them alive, and a frame whose
/// meets were all recorded in one drain's commit started a second set of threads to make them
/// — the stroked Type 3 page started 46 a frame, 23 of them for a few hundred pixels (ADR 1686
/// section 5). Committed inside it, each fan-out thread that finds no job left claims meets
/// instead ([`Lent::help`]) until `then` returns, so the frame starts one set.
///
/// The masks reach `then` only when every thread has handed its own back, so what `then` reads
/// is what it read after the join; a thread that panicked while rasterising hands back none,
/// and its panic is the scope's, as it was. However `then` leaves — an error or a panic among
/// the ways — the lent threads are let go before the scope joins them.
pub(super) fn rasterise_then<R>(
    jobs: &[Job<'_>],
    threads: usize,
    (lent, last): (Option<&Lent>, bool),
    most_edges: u64,
    then: impl FnOnce(Vec<Answer>) -> R,
) -> R {
    if threads <= 1 || jobs.len() < 2 {
        return then(jobs.iter().map(|job| rasterise(job, most_edges)).collect());
    }
    let order = makers_first(
        jobs.iter()
            .map(|job| job.expansion.as_ref().map(Arc::as_ptr)),
    );
    let next = AtomicUsize::new(0);
    let handed = Handed::default();
    let claim_jobs = || {
        let mut mine = HandBack {
            handed: &handed,
            made: Vec::new(),
        };
        loop {
            let claimed = next.fetch_add(1, Ordering::Relaxed);
            let Some((index, job)) = order
                .get(claimed)
                .and_then(|&index| Some((index, jobs.get(index)?)))
            else {
                break;
            };
            mine.made.push((index, rasterise(job, most_edges)));
        }
    };
    // Every thread but this one is spawned and this one claims jobs too, so `threads`
    // threads is `threads - 1` spawns and the calling thread is not left waiting.
    let spawns = threads.min(jobs.len()).saturating_sub(1);
    crate::threads::count(spawns);
    if let Some(lent) = lent {
        lent.count_in(spawns);
    }
    thread::scope(|scope| {
        // First, so that a panic on this thread lets the lent threads go as well.
        let release = Release(lent);
        for _ in 0..spawns {
            scope.spawn(|| {
                claim_jobs();
                if let Some(lent) = lent {
                    lent.help();
                }
            });
        }
        claim_jobs();
        let made = handed.all(spawns.saturating_add(1));
        let mut results: Vec<Answer> = (0..jobs.len()).map(|_| Ok(None)).collect();
        for (index, mask) in made.into_iter().flatten() {
            if let Some(slot) = results.get_mut(index) {
                *slot = mask;
            }
        }
        let result = then(results);
        if let Some(lent) = lent.filter(|_| last) {
            lent.finish();
        }
        drop(release);
        result
    })
}

/// One thread's masks, each beside its job's place in the drain.
type ThreadMasks = Vec<(usize, Answer)>;

/// The masks each fan-out thread has handed back, and how many threads have.
#[derive(Default)]
struct Handed {
    made: Mutex<(Vec<ThreadMasks>, usize)>,
    changed: Condvar,
}

impl Handed {
    /// Every thread's masks, once `threads` of them have handed theirs back.
    fn all(&self, threads: usize) -> Vec<ThreadMasks> {
        let mut made = self
            .made
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while made.1 < threads {
            made = self
                .changed
                .wait(made)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        std::mem::take(&mut made.0)
    }
}

/// One thread's masks, handed back when it has no job left to claim — or when a panic in
/// [`rasterise`] ends its claiming, so that the drain's thread is never left waiting for a
/// thread that has stopped.
struct HandBack<'h> {
    handed: &'h Handed,
    made: ThreadMasks,
}

impl Drop for HandBack<'_> {
    fn drop(&mut self) {
        let mut handed = self
            .handed
            .made
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        handed.0.push(std::mem::take(&mut self.made));
        handed.1 = handed.1.saturating_add(1);
        drop(handed);
        self.handed.changed.notify_all();
    }
}

/// Lets a drain's lent threads go however the commit leaves the scope, so that the scope's
/// join never waits on a thread waiting for a meet.
struct Release<'l>(Option<&'l Lent>);

impl Drop for Release<'_> {
    fn drop(&mut self) {
        if let Some(lent) = self.0 {
            lent.release();
        }
    }
}

/// The order the jobs are claimed in, given beside each job the expansion it shares, if any:
/// each shared expansion's first placement and every job with none, in job order, and then the
/// later placements, in job order.
///
/// A placement whose expansion another thread is still making waits for it
/// ([`expansion::expansion`], ADR 1445), so claiming in job order alone would let the threads
/// pile up behind the few that are making: on the Type 3 page every fourth job is the next
/// placement of one of two glyph strokes, and a turn claimed that way took half again as long
/// as the fixed shares did. Claimed makers first, the later placements find their expansion
/// made or nearly so (ADR 1505).
fn makers_first<K: PartialEq>(shared: impl Iterator<Item = Option<K>>) -> Vec<usize> {
    let mut seen: Vec<K> = Vec::new();
    let (mut first, mut later) = (Vec::new(), Vec::new());
    for (index, key) in shared.enumerate() {
        match key {
            Some(key) if seen.contains(&key) => later.push(index),
            Some(key) => {
                seen.push(key);
                first.push(index);
            }
            None => first.push(index),
        }
    }
    first.extend(later);
    first
}

/// How many threads a run of this weight takes: what the host allowed, or one when the
/// run is too small to pay for a spawn.
///
/// The caller's section 4 asks for this by name — *"anything on the frame path that a small page
/// pays for"* is the one thing they excluded, and their own ADR 0228 had to put a
/// measured floor under a `rayon` image resampler for the same reason. Ours is
/// [`PARALLEL_FLOOR_SEGMENTS`].
fn fan_out(weight: u64, allowed: usize) -> usize {
    if weight >= PARALLEL_FLOOR_SEGMENTS {
        allowed
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Draw, IN_FLIGHT_BUDGET_SHARE, Job, PARALLEL_FLOOR_SEGMENTS, STROKE_SEGMENT_WEIGHT, fan_out,
        in_flight_limit, rasterise_all,
    };
    use crate::atlas::{GlyphKey, PhaseKey};
    use crate::encode::DrawStyle;
    use crate::raster::{DeviceTransform, Rule};
    use raster_scene::{Color, Point, Rect, Segment};

    /// A glyph job of `segments`, drawn where it lies.
    fn job(segments: &[Segment]) -> Job<'_> {
        Job::glyph(
            segments,
            DeviceTransform {
                a: 1.0,
                b: 0.0,
                c: 0.0,
                d: 1.0,
                e: 0.0,
                f: 0.0,
            },
            Rule::NonZero,
            GlyphKey {
                outline: 0,
                linear: [0; 4],
                phase: PhaseKey::Quantised(0, 0),
                rule: Rule::NonZero,
            },
            [0.0, 0.0],
            None,
            9,
            Draw::new(
                Color::new(0.0, 0.0, 0.0, 1.0),
                Rect::new(Point::new(0.0, 0.0), Point::new(1.0, 1.0)),
                DrawStyle::Over,
                None,
            ),
        )
    }

    fn segments(count: usize) -> Vec<Segment> {
        vec![Segment::MoveTo(Point::new(0.0, 0.0)); count]
    }

    /// A mask as its corner, its size and its bytes, which is everything a commit reads of it.
    type Shape = Option<(i32, i32, u32, u32, Vec<u8>)>;

    /// A triangle of side `side` at `(at, at)`, closed, so that each job's mask is its own.
    fn triangle(side: f32, at: f32) -> Vec<Segment> {
        vec![
            Segment::MoveTo(Point::new(at, at)),
            Segment::LineTo(Point::new(at + side, at)),
            Segment::LineTo(Point::new(at, at + side * 0.75)),
            Segment::Close,
        ]
    }

    /// **Every job's mask comes back at its own place, whatever the count**: the threads
    /// claim jobs as they come free, and the masks are put back in job order, so the run on
    /// any number of threads is the run on one — a heavy job among light ones included,
    /// which is what a claim is for (ADR 1505).
    #[test]
    fn every_mask_is_its_own_jobs_at_every_thread_count() {
        let held: Vec<Vec<Segment>> = [3.0_f32, 40.0, 1.5, 300.0, 7.0, 7.5, 8.0, 90.0, 2.0]
            .iter()
            .zip([0.0_f32, 0.37, 0.74, 1.11, 1.48, 1.85, 2.22, 2.59, 2.96])
            .map(|(side, at)| triangle(*side, at))
            .collect();
        let jobs: Vec<Job<'_>> = held.iter().map(|s| job(s)).collect();
        let shape = |run: &[super::Rasterised]| -> Vec<Shape> {
            run.iter()
                .map(|made| {
                    made.as_ref().map(|made| {
                        let mask = &made.mask;
                        (
                            mask.left,
                            mask.top,
                            mask.width,
                            mask.height,
                            mask.coverage.clone(),
                        )
                    })
                })
                .collect()
        };
        let alone = shape(&rasterise_all(&jobs, 1));
        assert!(
            alone.iter().all(Option::is_some),
            "every triangle reaches a pixel"
        );
        for threads in [2, 3, 7, 12, 64] {
            assert_eq!(
                shape(&rasterise_all(&jobs, threads)),
                alone,
                "{threads} threads"
            );
        }
    }

    /// **The placements that make a shared expansion are claimed before the ones that read it**,
    /// each half in job order: the Type 3 page's shape, two glyph strokes placed alternately.
    #[test]
    fn a_shared_expansion_is_made_before_its_later_placements_are_claimed() {
        let shared = [
            None,
            Some('a'),
            None,
            Some('b'),
            None,
            Some('a'),
            None,
            Some('b'),
        ];
        assert_eq!(
            super::makers_first(shared.into_iter()),
            vec![0, 1, 2, 3, 4, 6, 5, 7]
        );
        assert_eq!(
            super::makers_first([None::<char>, None].into_iter()),
            vec![0, 1]
        );
    }

    /// **A stroke weighs what it costs** (ADR 1395): a stroke's outline counts each of its
    /// segments [`STROKE_SEGMENT_WEIGHT`] times, so a run of strokes reaches the floor at
    /// the work a run of fills reaches it at — and a fill of the same outline still counts
    /// it once.
    #[test]
    fn a_stroke_weighs_its_segments_at_their_measured_cost() {
        let outline = segments(200);
        let draw = || {
            Draw::new(
                Color::new(0.0, 0.0, 0.0, 1.0),
                Rect::new(Point::new(0.0, 0.0), Point::new(1.0, 1.0)),
                DrawStyle::Over,
                None,
            )
        };
        let identity = DeviceTransform {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            e: 0.0,
            f: 0.0,
        };
        let sheet = |stroke| {
            Job::sheet(
                &outline,
                identity,
                stroke,
                Rule::NonZero,
                [0.0, 0.0, 1.0, 1.0],
                1,
                draw(),
            )
        };
        let stroke = raster_scene::Stroke {
            width: 1.0,
            adjust: false,
            cap: raster_scene::LineCap::Butt,
            join: raster_scene::LineJoin::Miter,
            miter_limit: 10.0,
        };
        assert_eq!(sheet(None).weight(), 200);
        assert_eq!(sheet(Some(stroke)).weight(), 200 * STROKE_SEGMENT_WEIGHT);
        assert_eq!(
            fan_out(sheet(Some(stroke)).weight(), 24),
            24,
            "two hundred stroked segments are past the floor that four thousand filled ones reach"
        );
        assert_eq!(fan_out(sheet(None).weight(), 24), 1);
    }

    /// **The queue is a batching granularity and never a capacity.** A frame's in-flight
    /// limit is a share of the budget the host stated, and a single job larger than it is
    /// still queued — alone — so no frame is refused for being made of large marks.
    #[test]
    fn the_in_flight_limit_follows_the_frame_budget_and_refuses_nothing() {
        assert_eq!(
            in_flight_limit(200 * 1024 * 1024),
            200 * 1024 * 1024 / IN_FLIGHT_BUDGET_SHARE,
            "a sixty-fourth of a budget below the one it was measured at"
        );
        assert_eq!(
            in_flight_limit(crate::startup::DEFAULT_MAX_FRAME_BYTES),
            256 * 1024 * 1024 / IN_FLIGHT_BUDGET_SHARE,
            "and a sixty-fourth of the measured 256 MiB above it, so admission is all a raise buys"
        );
        assert_eq!(
            in_flight_limit(0),
            0,
            "and a budget of nothing is not a panic"
        );
    }

    /// **No small page pays for a large one's lane** (the caller's section 4). The median corpus
    /// page's twelve marks carry 120 segments between them — `tests/archetypes.rs` and
    /// `examples/encode_threads.rs` both read that number off it — and the floor is
    /// thirty-four times higher, so a page that size never enters a scope at all.
    #[test]
    fn a_page_below_the_floor_does_not_fan_out() {
        assert_eq!(fan_out(120, 24), 1, "the median corpus page");
        assert_eq!(fan_out(PARALLEL_FLOOR_SEGMENTS - 1, 24), 1);
        assert_eq!(fan_out(PARALLEL_FLOOR_SEGMENTS, 24), 24);
        assert_eq!(
            fan_out(u64::MAX, 1),
            1,
            "and a host that asked for one thread gets one at any size"
        );
    }

    /// An outline whose topology its flattening decides: a rectangle closed by an arc that
    /// bulges 1.5 units past the chord, and a small rectangle wound the same way inside that
    /// bulge. Flattened finely the small one is nested and the plane winds 0, 1 and 2; at a
    /// tenth of its size the arc's control points are 0.2 pixels off the chord, inside
    /// §10.7.2's quarter-pixel tolerance, so it flattens to the chord and the small
    /// rectangle falls outside — 0 and 1.
    fn nested_inside_a_bulge() -> Vec<Segment> {
        vec![
            Segment::MoveTo(Point::new(0.0, 0.0)),
            Segment::LineTo(Point::new(0.0, 50.0)),
            Segment::LineTo(Point::new(100.0, 50.0)),
            Segment::LineTo(Point::new(100.0, 0.0)),
            Segment::CubicTo {
                c1: Point::new(66.0, -2.0),
                c2: Point::new(34.0, -2.0),
                to: Point::new(0.0, 0.0),
            },
            Segment::Close,
            Segment::MoveTo(Point::new(45.0, -1.0)),
            Segment::LineTo(Point::new(45.0, -0.4)),
            Segment::LineTo(Point::new(55.0, -0.4)),
            Segment::LineTo(Point::new(55.0, -1.0)),
            Segment::Close,
        ]
    }

    /// **An outline's two-values answer is the same whichever caller asks first** (ADR 1419).
    ///
    /// The compute route asks
    /// [`StoredOutline::winds_two_values`](crate::resources::StoredOutline::winds_two_values) on
    /// the walk's thread and a path-lane job asks it on a worker, and which arrives first
    /// depends on the thread count and on which frame placed the outline first. So the answer
    /// is taken of one flattening, the outline's own, whoever asks — and this outline, whose
    /// topology a coarse placement changes, is asked in both orders.
    #[test]
    fn an_outlines_two_values_answer_does_not_depend_on_who_asks_first() {
        let mut store = crate::resources::ResourceStore::new(u64::MAX);
        let path = nested_inside_a_bulge();
        let first = store.upload_outline(&path).expect("valid outline");
        let second = store.upload_outline(&path).expect("valid outline");
        let tenth = DeviceTransform {
            a: 0.1,
            b: 0.0,
            c: 0.0,
            d: 0.1,
            e: 4.0,
            f: 4.0,
        };
        let job_of = |stored| {
            Job::sheet(
                &path,
                tenth,
                None,
                Rule::NonZero,
                [0.0, 0.0, 64.0, 64.0],
                64 * 64,
                Draw::new(
                    Color::new(0.0, 0.0, 0.0, 1.0),
                    Rect::new(Point::new(0.0, 0.0), Point::new(64.0, 64.0)),
                    DrawStyle::Over,
                    None,
                ),
            )
            .of_outline(stored)
        };
        let asked_first = store.outline(first).expect("resident");
        let answer_first = asked_first.winds_two_values(u64::MAX);
        let placed_after = super::rasterise(&job_of(asked_first), u64::MAX)
            .ok()
            .flatten()
            .expect("a tile");
        let placed_first = store.outline(second).expect("resident");
        let tile_first = super::rasterise(&job_of(placed_first), u64::MAX)
            .ok()
            .flatten()
            .expect("a tile");
        assert!(
            !answer_first,
            "flattened in its own space, the small rectangle is nested and winds 2"
        );
        assert_eq!(
            placed_first.winds_two_values(u64::MAX),
            answer_first,
            "a placement that asked first fixed a different answer"
        );
        assert_eq!(
            tile_first.mask.coverage, placed_after.mask.coverage,
            "and the tile drawn is the same whichever asked first"
        );
    }
}
