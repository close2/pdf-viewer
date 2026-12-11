//! Phase 1 of a frame: classify into lanes, rasterise coverage, count, then lay out
//! instance data.
//!
//! One CPU walk over the scene's commands (PLAN.md Part 1 brief section 1.2), sorting each into
//! the cheapest lane that draws it exactly:
//!
//! - **rectangle** — axis-aligned rect, axis-preserving transform, fully rectangular
//!   clip: analytic coverage in the shader, clip applied by intersection here
//!   (ADR 0007), zero per-pixel clip cost. A [`Command::Rect`] reaches it, and so does
//!   a fill whose *outline* is four axis-aligned edges, which is the only form a
//!   document rectangle actually arrives in (ADR 0047);
//! - **glyph** — a fill whose device size fits an atlas tile: coverage rasterised
//!   once per `(outline, linear part, quantised phase)` key (ADR 0008/0009) and drawn
//!   as a quad over the persistent R8 atlas;
//! - **path** — everything else that is drawable today: large fills, strokes,
//!   rect-with-residue-clip: coverage rasterised into the frame's scratch image and
//!   drawn as a quad. Non-rectangular clip links multiply into the mask here, which
//!   is M5's residue — the R8 mask the brief said a *rectangular* clip must never
//!   become, applied exactly where it must.
//!
//! **Counting precedes allocation** (brief section 5's first preference): instance buffers are
//! sized from the command count and every rasterised mask is charged against the
//! frame budget before its bytes exist, so there is no fixed-size table for a scene
//! to overflow.
//!
//! Since M6 the walk also builds the **layer tree**: a group becomes a child
//! [`LayerPlan`] composited once under its spec (ISO 32000-2 §11.4.5); an element
//! with a non-`Normal` blend becomes an implicit single-element child, so §11.3.5
//! runs through one compositor; knockout groups and `Compose::Src` elements mark
//! their draws [`DrawStyle::Knockout`] for the two-pass erase/add of ADR 0010; and a
//! used soft mask's group is planned like any layer, for reduction before the frame
//! draws.
//!
//! M7 completes the vocabulary with the **rare-case lanes** (ADR 0011): an image, a
//! ramp shading or a mesh becomes a single uniform-driven quad ([`ImageOp`],
//! [`ShadedOp`]) rather than a fourth instance stream — the brief's section 0 premise is
//! that most of a page is glyphs and rectangles, and the encoding matches it.
//!
//! # This file, and the sixteen modules under it
//!
//! What is left in *this* file is the walk itself: the encoder's working state, the one
//! pass over the scene's commands, the dispatch that sends each to its arm, and the two
//! things every arm goes through — the clip resolver and the frame budget.
//!
//! Each part is private, which is ADR 0051's rule read for a module that is already
//! private to the crate: nothing outside `encode` can name one, so this layout stays
//! ours to change. The names below are not links for the same reason — a private module
//! is not in the published documentation, and this list is the only place the structure
//! survives into it.
//!
//! **One arm per command**, in the order the dispatch takes them:
//!
//! - `rect` — ADR 0007's analytic lane, and the device rectangle both commands that
//!   reach it are held to.
//! - `line` — a one-segment stroke's exact area in the shader, and the stroke road for the
//!   lines the closed form does not reach (ADR 0097).
//! - `fill` — which of three lanes draws a fill, and the description all three are
//!   handed.
//! - `stroke` — a width brief section 4.5 resolved before it reached us, expanded into a fill, plus
//!   the reach that expansion adds to every visibility test.
//! - `rare` — the image and shading lanes: the quads the brief's section 0 calls the rare case
//!   (ADR 0011).
//! - `layer` — a child layer: the group that becomes one, and the composite that puts
//!   it back (ISO 32000-2 §11.4.5).
//!
//! **What an arm draws through:**
//!
//! - `device_space` — where a scene coordinate lands, and whether it lands on the
//!   target at all.
//! - `clips` — a chain of clip ids as a rectangle and a residue (ADR 0007, ADR 0030).
//! - `residue` — a chain's residue region, kept so that it is rasterised once rather
//!   than once per mark (ADR 0049).
//! - `coverage` — where a mark's coverage comes from, and the conditions that choose
//!   between the two ways of making one.
//! - `meet` — where a mark meets its residue: `min`, and the exact area where both sets
//!   cut a pixel (ADR 1467).
//! - `thin` — how thin a mark is, and the width below which the device lane can no
//!   longer promise ISO 32000-2 §10.7.4 (ADR 0070).
//! - `scratch` — the frame's coverage sheet, and the shelf packing that fills it
//!   (ADR 0021, ADR 0034).
//! - `hull` — the memo that bounds a placement by translating its neighbour's box
//!   rather than transforming the outline again (ADR 0045).
//! - `parallel` — the seam that lets a run of marks rasterise off this thread when the
//!   host asked for that (ADR 0054).
//! - `function` — the quad a §7.10.5 program paints, and the reports an empty operand
//!   stack owes (ADR 0053).
//!
//! **What the walk writes into, and what it hands back:**
//!
//! - `instance` — one mark's instance bytes, and the run of consecutive marks it joins.
//! - `kept_lines` — the line lane's runs, kept for the encode of the next view of the same
//!   scene, which takes each run in one step (ADR 2056).
//! - `plan` — the ops one layer draws, in order, and the box that has to hold them.
//! - `encoded` — what one walk hands back, and what the walk cost.

mod clips;
mod coverage;
mod device_space;
mod encoded;
mod expansion;
mod fill;
mod function;
mod hull;
mod instance;
mod kept_lines;
mod layer;
mod line;
mod line_blocks;
mod lines_ahead;
mod meet;
mod opacity;
mod overprint;
mod parallel;
mod plan;
mod rare;
mod rect;
mod replay;
mod residue;
mod scratch;
mod stroke;
mod thin;

#[cfg(test)]
mod tests;

use std::collections::HashSet;

use raster_scene::{ClipId, Command, Rect, Scene};

use clips::{ClipResolver, ResolvedClip, open_clip};
use device_space::target_rect;
use encoded::finish;
use instance::instance_reserve;
use parallel::Job;
pub(crate) use replay::{ReplayList, ReplayRecord};

use crate::atlas::{AtlasStore, GlyphKey};
use crate::census::Census;
use crate::compute::price::TilePrice;
use crate::error::RenderError;
use crate::frame::LaneCounts;
use crate::instrument::EncodeClock;
use crate::keyhash::FastSet;
use crate::resources::ResourceStore;
use crate::startup::Coverage;
use crate::viewport::Viewport;

pub(crate) use encoded::Encoded;
pub(crate) use function::{FunctionOp, empty_stack_reports};
pub(crate) use instance::{
    Batch, BatchKind, DrawStyle, GLOBALS_BYTES, LINE_INSTANCE_STRIDE, LineView,
    QUAD_INSTANCE_STRIDE, RECT_INSTANCE_STRIDE,
};
pub(crate) use kept_lines::KeptLines;
pub(crate) use layer::{ChildOp, MaskPlan};
pub(crate) use meet::KeptMeets;
pub(crate) use plan::{LayerPlan, Op};
pub(crate) use rare::{ImageOp, PaintSource, ShadedOp};
use residue::ResidueRegions;
pub(crate) use scratch::Scratch;
use scratch::ScratchPacker;

/// The encoder's working state for one frame walk.
struct Encoder<'a> {
    scene: &'a Scene,
    viewport: &'a Viewport<'a>,
    /// [`target_rect`] of `viewport`, computed once: every command is tested against
    /// it before its geometry is built.
    visible: Rect,
    /// Which lane makes coverage bytes (ADR 0016).
    coverage: Coverage,
    /// ADR 0090: under [`Coverage::Cpu`], tiles the atlas will not hold flatten on
    /// the device instead of the processor.
    compute_assist: bool,
    /// The compute lane's price and the bound on one tile's time (ADR 6469).
    tile_price: TilePrice,
    /// The narrowest mark the device lane's sample lattice cannot lose, in device pixels,
    /// from the frame's own sample count — the width ADR 0070's fifth lane condition
    /// compares a mark's thin axis against (ADR 2296).
    ///
    /// Computed once here rather than per mark: it is a search over the lattice's corners,
    /// and the condition it feeds is asked at both of [`Encoder::take_gpu_lane`]'s call
    /// sites for every solid fill and every stroke on a page.
    vanishing_width: f32,
    /// The GPU lane's triangles and tiles, empty under [`Coverage::Cpu`].
    winding: crate::winding::Sheet,
    /// The compute lane's edges and tiles, empty except under [`Coverage::Compute`]
    /// (ADR 0080).
    compute: crate::compute::ComputeSheet,
    /// How often the scene places each shape, taken before the walk (ADR 0029).
    census: Census,
    resources: &'a ResourceStore,
    atlas: &'a mut AtlasStore,
    /// The meets the render before this one made, and this render's, kept by what each was
    /// computed from (ADR 1517).
    kept: &'a mut KeptMeets,
    quantum: Option<u16>,
    clips: ClipResolver,
    /// A clip chain's residue coverage, rasterised once over the chain's own region
    /// wherever that is worth more than the tiles it replaces (ADR 0049).
    ///
    /// Counted before the walk, like [`Census`] above and for the same reason: what a
    /// chain's region is worth depends on how many commands will ask for it, which is not
    /// knowable from the one that asks first. Unlike the census this is two integer passes
    /// with no hashing, and every lane reads it.
    residue: ResidueRegions,
    scratch: ScratchPacker,
    rect_instances: Vec<u8>,
    quad_instances: Vec<u8>,
    line_instances: Vec<u8>,
    /// The same instances as runs of the page's plan, for the next view's encode (ADR 2056).
    kept_build: kept_lines::KeptBuilder,
    /// The encode of an earlier view of this scene whose line runs this walk takes instead of
    /// walking their lines (`kept_lines`, ADR 2056).
    before: kept_lines::Before<'a>,
    /// Line instances taken in `previous`'s runs (`Counters::lines_kept`).
    lines_kept: u32,
    /// Resident instances excluded from draw ranges by conservative block bounds.
    line_instances_omitted: u32,
    /// Optional bounds tables declined by the frame budget.
    line_bounds_refused: u32,
    /// The walk's viewport-free half, recorded as it goes (`replay.rs`, ADR 0087):
    /// `Some` while every structure met so far can be replayed per record, `None` the
    /// moment one cannot. Attempted only under [`Coverage::Compute`].
    replay: Option<ReplayList>,
    /// The scene index of the command being encoded, for [`Encoder::record_slow`].
    current_command: usize,
    /// Where the current command's records begin, so a downgrade replaces exactly them.
    command_records_start: usize,
    /// Counters seeded by a replay, which skips the probes that count them.
    seeded_counts: Option<(u32, u32)>,
    /// The plan under construction: `usize::MAX` is the root, anything else an
    /// index into `layers`.
    current_plan: usize,
    root: LayerPlan,
    layers: Vec<LayerPlan>,
    mask_plans: Vec<Option<MaskPlan>>,
    /// The active drawing style, set by the enclosing knockout group.
    style: DrawStyle,
    /// Whether the walk is drawing §11.4.4's **second accumulator** — Table 140's group
    /// alpha for an enclosing non-isolated group under a blend mode of its own — whose
    /// colour nothing reads. §11.3.7.3 accumulates alpha by the union whatever the blend
    /// mode and whatever the initial backdrop, so a group met inside this walk is drawn
    /// isolated and under Normal: the same alpha, one layer rather than two, and no
    /// accumulator of its own however deep the nesting (`layer.rs`).
    group_alpha_walk: bool,
    /// Which lane made each mark's coverage (brief section 1.1, `Counters::lanes`). Accumulated at
    /// the two seams a mark becomes drawable at — `instance` and `plan`'s `append_op` —
    /// rather than at the arms that *choose* a lane, because a choice can still change
    /// afterwards: a glyph tile the atlas refuses falls through to the sheet at commit.
    lanes: LaneCounts,
    budget: u64,
    spent: u64,
    /// The `distinct_outlines` counter's working set. [`FastSet`] and not the standard
    /// library's, because this is asked **once per fill** — the same position as the
    /// atlas key maps, and for the same reason `keyhash` exists: a `u32` an encoder
    /// produced is not an adversary's key, and `SipHash`'s per-process seed is a
    /// liability rather than a defence here. Only `len()` is ever read, so the iteration
    /// order this changes reaches nothing. Measured on the dense-text archetype (4 320
    /// fills, callgrind, `raster/doc/PLAN.md` 2026-08-14): 1.65 M of a 19.70 M-instruction
    /// encode was `SipHash` on this one set, and swapping the hasher took **0.56 M**
    /// of it — the remainder is the probing, which is `hashbrown`'s either way.
    distinct_outlines: FastSet<u32>,
    atlas_keys: FastSet<GlyphKey>,
    used_images: HashSet<u32>,
    /// Reduced image variants this frame draws, as `(image, x factor, y factor)`
    /// (ADR 0089) — realised by the device beside [`Self::used_images`].
    used_reductions: HashSet<(u32, u32, u32)>,
    used_ramps: HashSet<u32>,
    used_meshes: HashSet<u32>,
    used_functions: HashSet<u32>,
    segments: u64,
    /// Commands that could reach no pixel of the target, and so were never built.
    culled: u32,
    /// Child layers whose clip left them no pixel to contribute, and so were never
    /// composited (ADR 0041).
    culled_layers: u32,
    atlas_pressure: bool,
    /// See `Encoded::atlas_requested_bytes`.
    atlas_requested_bytes: u64,
    /// See `Encoded::atlas_entries_used`.
    atlas_entries_used: u32,
    /// See `Encoded::atlas_overflow_tiles`.
    atlas_overflow_tiles: u32,
    /// Sheet bytes already charged tile by tile, so the sheet's own extent can be
    /// charged once at the end without paying twice (ADR 0021).
    scratch_charged: u64,
    /// What encode spent its time on, when the caller asked (ADR 0023).
    clock: EncodeClock,
    /// How many threads the *host* said the frame's geometry may use
    /// ([`crate::startup::Options::encode_threads`]). One is the default and takes the
    /// walk this encoder has always taken, with no queue and no allocation.
    threads: usize,
    /// Marks whose coverage has not been made yet, in encounter order ([`parallel`]).
    /// Always empty when `threads` is one.
    queue: Vec<Job<'a>>,
    /// The atlas keys the queue will write, so that two queued jobs cannot rasterise
    /// one key against an atlas neither has reached (`parallel`'s guard).
    queued_keys: FastSet<GlyphKey>,
    /// The queue's atlas inserts, each by an upper bound on its tile, against which the room
    /// probe asks whether it can answer before they are committed (ADR 1407).
    queued_inserts: crate::atlas::PendingInserts,
    /// The queue's weight in outline segments, against which the fan-out's floor is
    /// tested. A `u64` because it is a sum of scene-derived counts.
    queued_weight: u64,
    /// Host memory the queue holds, bounded above (`Job::held`), against which
    /// `in_flight_limit` is tested.
    queued_bytes: u64,
    /// What that sum may reach before the queue is drained (`parallel::in_flight_limit`).
    in_flight_limit: u64,
    /// Meets whose exact pixels are made when the frame settles them, each beside the place
    /// on the sheet its tile was packed at, in encounter order (`meet::ExactMeet`, ADR 1541).
    exact_meets: Vec<((u32, u32), meet::ExactMeet)>,
    /// Host memory those meets hold, settled before it passes `in_flight_limit`.
    exact_held: u64,
    /// Pixels both sets cut, over every meet this frame recorded, against the floor at which
    /// helpers are started.
    exact_pixels: usize,
    /// The threads making the recorded meets' areas while the walk goes on, once started.
    exact_helpers: Option<meet::Helpers>,
    /// One control-hull box per `(outline, linear part)`, so the 3 502 repeats of a
    /// dense page's 818 letterforms add a translation instead of transforming 37 control
    /// points again — 21 % of the encode, and [`hull`] carries the benchmark and the
    /// argument that it changes no bit of any box.
    hulls: hull::HullMemo,
    /// One expansion per stroked shape the scene places more than once, shared by its
    /// placements (ADR 1445).
    expansions: expansion::Expansions,
    /// The most edges one path is flattened into on the processor
    /// ([`Limits::max_path_edges`](crate::device::Limits::max_path_edges), ADR 6317).
    max_path_edges: u64,
}

/// Walk the scene once: classify, count, rasterise, check the budget, lay out
/// instances.
#[expect(clippy::too_many_arguments)] // the frame's inputs, named once at the one call
pub(crate) fn encode(
    scene: &Scene,
    viewport: &Viewport<'_>,
    frame_budget_bytes: u64,
    max_dimension: u32,
    max_path_edges: u64,
    resources: &ResourceStore,
    atlas: &mut AtlasStore,
    kept: &mut KeptMeets,
    quantum: Option<u16>,
    coverage: Coverage,
    compute_assist: bool,
    tile_price: TilePrice,
    // The device's *effective* sample count — already rounded to a square and clamped by
    // construction, so this is what the grid really is rather than what was asked for.
    coverage_samples: u32,
    instrument: bool,
    threads: usize,
) -> Result<Encoded, RenderError> {
    walk_scene(
        scene,
        viewport,
        frame_budget_bytes,
        max_dimension,
        max_path_edges,
        resources,
        atlas,
        kept,
        quantum,
        (coverage, compute_assist, coverage_samples, tile_price),
        instrument,
        threads,
        kept_lines::Before::Nothing,
    )
}

/// The idle build's walk (viewer ADR 2134): [`encode`]'s, except that no line is culled, so the
/// line stream is the page's and the encode keeps it as runs for every later view of the scene
/// (`kept_lines`). The frame it draws is [`encode`]'s to the pixel — a line the view admits
/// nothing of is collapsed by the vertex stage — and what it costs over that walk is the stream:
/// on the owner's witness at a window opened at 2.4 times the fit, 264 MB where the window's are 26.
#[expect(clippy::too_many_arguments)] // encode()'s own signature
pub(crate) fn encode_whole(
    scene: &Scene,
    viewport: &Viewport<'_>,
    frame_budget_bytes: u64,
    max_dimension: u32,
    max_path_edges: u64,
    resources: &ResourceStore,
    atlas: &mut AtlasStore,
    kept: &mut KeptMeets,
    quantum: Option<u16>,
    coverage: Coverage,
    compute_assist: bool,
    tile_price: TilePrice,
    coverage_samples: u32,
    instrument: bool,
    threads: usize,
) -> Result<Encoded, RenderError> {
    walk_scene(
        scene,
        viewport,
        frame_budget_bytes,
        max_dimension,
        max_path_edges,
        resources,
        atlas,
        kept,
        quantum,
        (coverage, compute_assist, coverage_samples, tile_price),
        instrument,
        threads,
        kept_lines::Before::Whole,
    )
}

/// [`encode`] and [`encode_whole`]: the walk, culling lines or not as `before` says.
#[expect(clippy::too_many_arguments)] // the frame's inputs, named once at the two calls
fn walk_scene(
    scene: &Scene,
    viewport: &Viewport<'_>,
    frame_budget_bytes: u64,
    max_dimension: u32,
    max_path_edges: u64,
    resources: &ResourceStore,
    atlas: &mut AtlasStore,
    kept: &mut KeptMeets,
    quantum: Option<u16>,
    (coverage, compute_assist, coverage_samples, tile_price): (Coverage, bool, u32, TilePrice),
    instrument: bool,
    threads: usize,
    before: kept_lines::Before<'static>,
) -> Result<Encoded, RenderError> {
    let commands = scene.commands();

    // Count, check against the stated budget, then allocate — in that order.
    let (needed, lines) = instance_precount(commands);
    if needed > frame_budget_bytes {
        return Err(RenderError::FrameBudgetExceeded {
            needed,
            budget: frame_budget_bytes,
        });
    }

    let mut encoder = encoder_for(
        scene,
        viewport,
        frame_budget_bytes,
        max_dimension,
        max_path_edges,
        resources,
        atlas,
        kept,
        quantum,
        coverage,
        compute_assist,
        tile_price,
        coverage_samples,
        instrument,
        threads,
        (needed, lines),
        match coverage {
            // The lane the caller moves views on; the other lanes' encodes name atlas
            // and winding tiles, which are frame-wide state no record replays.
            Coverage::Compute => Some(ReplayList::default()),
            Coverage::Cpu | Coverage::Gpu => None,
        },
        None,
        before,
    );

    // The line commands' closed forms are made on other threads ahead of the walk where the
    // page is mostly lines (`lines_ahead`, ADR 1884); every other step is the walk's.
    encoder.walk_lines_ahead(
        commands.len(),
        lines,
        move |at| commands.get(at).map(|command| (at, command)),
        |encoder, at| {
            commands
                .get(at)
                .map_or(Ok(()), |command| encoder.command(at, command))
        },
    )?;
    // The last run of marks, which no later command drained. Everything below reads the
    // sheet, the budget and the plans, and every one of those is what the queue has yet
    // to touch.
    encoder.drain_last()?;

    finish(encoder, commands.len())
}

/// What a frame's instance streams can need before any command is walked, and how many of
/// the top-level commands are lines.
///
/// A line writes one line instance and nothing else, or — off a device axis or under a
/// residue clip — the one coverage quad a stroke writes; every other command at most one
/// rectangle and one quad instance. So a line is charged the larger of its two roads and
/// every other command both of the others: what is charged here is an upper bound on what
/// the walk writes, which is what lets the streams be reserved from it (brief section 5:
/// count, then allocate). A page of millions of one-segment strokes is charged 64 bytes a
/// mark rather than 96 (ADR 0097).
fn instance_precount(commands: &[Command]) -> (u64, usize) {
    let lines = commands
        .iter()
        .filter(|command| matches!(command, Command::Line { .. }))
        .count();
    let others = commands.len().saturating_sub(lines) as u64;
    let per_line = LINE_INSTANCE_STRIDE.max(QUAD_INSTANCE_STRIDE);
    let per_command = RECT_INSTANCE_STRIDE.saturating_add(QUAD_INSTANCE_STRIDE);
    let needed = others
        .saturating_mul(per_command)
        .saturating_add((lines as u64).saturating_mul(per_line));
    (needed, lines)
}

/// The walk at a new view of a scene `previous` encoded at another, taking each of `previous`'s
/// kept line runs in one step and walking every other command (`kept_lines`, ADR 2056) — or
/// `None` where `previous` kept no runs, the view turns the axes, or the runs turned out not to be
/// this view's, and the caller walks the scene whole.
///
/// The same construction as [`encode`], so the frame is the walk's to the byte where it is
/// `Some`: every command outside a run is walked as the walk walks it, and a run places the
/// instances, batch, count and box its lines would have placed one by one.
#[expect(clippy::too_many_arguments)] // encode()'s own signature plus the encode before
pub(crate) fn encode_kept(
    scene: &Scene,
    viewport: &Viewport<'_>,
    frame_budget_bytes: u64,
    max_dimension: u32,
    max_path_edges: u64,
    resources: &ResourceStore,
    atlas: &mut AtlasStore,
    kept: &mut KeptMeets,
    quantum: Option<u16>,
    coverage: Coverage,
    compute_assist: bool,
    tile_price: TilePrice,
    coverage_samples: u32,
    instrument: bool,
    threads: usize,
    previous: &Encoded,
) -> Result<Option<Encoded>, RenderError> {
    let Some(runs) = previous.kept_lines.as_ref() else {
        return Ok(None);
    };
    // A view that turns the axes sends every line down the stroke road (`line.rs`).
    if !device_space::transform_preserves_axes(&device_space::unviewed(viewport.transform)) {
        return Ok(None);
    }
    let commands = scene.commands();
    let (needed, lines) = instance_precount(commands);
    if needed > frame_budget_bytes {
        return Err(RenderError::FrameBudgetExceeded {
            needed,
            budget: frame_budget_bytes,
        });
    }
    let mut encoder = encoder_for(
        scene,
        viewport,
        frame_budget_bytes,
        max_dimension,
        max_path_edges,
        resources,
        atlas,
        kept,
        quantum,
        coverage,
        compute_assist,
        tile_price,
        coverage_samples,
        instrument,
        threads,
        (needed, lines),
        match coverage {
            Coverage::Compute => Some(ReplayList::default()),
            Coverage::Cpu | Coverage::Gpu => None,
        },
        None,
        kept_lines::Before::Kept(previous),
    );
    // The lines the runs do not hold take the stroke road, a handful on a page of lines, so no
    // thread makes them ahead.
    encoder.walk_kept(commands, runs)?;
    if encoder.before.diverged() {
        return Ok(None);
    }
    encoder.drain_last()?;
    finish(encoder, commands.len()).map(Some)
}

/// The walk, replayed from its records at a new viewport (`replay.rs`, ADR 0087).
///
/// Same construction as [`encode`], then the record list drives instead of the scene:
/// a [`ReplayRecord::Rect`] goes back through `encode_rect` (already probe-free), a
/// [`ReplayRecord::SolidFill`] through the trimmed three-step arm, and a
/// [`ReplayRecord::Slow`] re-dispatches its scene command through the ordinary walk.
/// Encounter order is the records' order, which is the walk's, so the ops and both
/// instance streams come out in draw order exactly as a re-walk's would.
///
/// The rebuilt encode records itself as it goes — the fast arms re-push their own
/// records, a slow command re-records through `command` — so the frame it produces is
/// as replayable as the one it came from.
#[expect(clippy::too_many_arguments)] // encode()'s own signature plus the list
pub(crate) fn replay(
    scene: &Scene,
    viewport: &Viewport<'_>,
    frame_budget_bytes: u64,
    max_dimension: u32,
    max_path_edges: u64,
    resources: &ResourceStore,
    atlas: &mut AtlasStore,
    kept: &mut KeptMeets,
    quantum: Option<u16>,
    coverage: Coverage,
    compute_assist: bool,
    tile_price: TilePrice,
    coverage_samples: u32,
    instrument: bool,
    threads: usize,
    list: &ReplayList,
) -> Result<Encoded, RenderError> {
    let commands = scene.commands();
    let (needed, lines) = instance_precount(commands);
    if needed > frame_budget_bytes {
        return Err(RenderError::FrameBudgetExceeded {
            needed,
            budget: frame_budget_bytes,
        });
    }
    let mut encoder = encoder_for(
        scene,
        viewport,
        frame_budget_bytes,
        max_dimension,
        max_path_edges,
        resources,
        atlas,
        kept,
        quantum,
        coverage,
        compute_assist,
        tile_price,
        coverage_samples,
        instrument,
        threads,
        (needed, lines),
        Some(ReplayList::default()),
        Some((list.distinct_outlines, list.segments)),
        kept_lines::Before::Nothing,
    );

    let records = &list.records;
    // As the walk: a slow record's line command is made ahead where the page is mostly lines
    // (`lines_ahead`, ADR 1884).
    encoder.walk_lines_ahead(
        records.len(),
        lines,
        move |at| match records.get(at) {
            Some(&ReplayRecord::Slow { index }) => commands
                .get(index as usize)
                .map(|command| (index as usize, command)),
            _ => None,
        },
        |encoder, at| {
            records
                .get(at)
                .map_or(Ok(()), |record| encoder.replay_record(record, commands))
        },
    )?;
    encoder.drain_last()?;
    finish(encoder, commands.len())
}

impl<'a> Encoder<'a> {
    /// One record of [`replay()`], replayed.
    fn replay_record(
        &mut self,
        record: &ReplayRecord,
        commands: &'a [Command],
    ) -> Result<(), RenderError> {
        match record {
            ReplayRecord::Rect {
                rect,
                transform,
                color,
                clip,
            } => {
                self.begin_command_records(0);
                self.record(record.clone());
                self.encode_rect(*rect, *transform, *color, *clip, None)?;
            }
            ReplayRecord::SolidFill {
                outline,
                control_box,
                rect_hint,
                marks,
                transform,
                even_odd,
                color,
                clip,
                style,
            } => {
                self.begin_command_records(0);
                self.record(record.clone());
                self.replay_solid_fill(
                    *outline,
                    *control_box,
                    *rect_hint,
                    marks,
                    *transform,
                    *even_odd,
                    *color,
                    *clip,
                    *style,
                )?;
            }
            ReplayRecord::Slow { index } => {
                let index = *index as usize;
                // Cannot miss: records live inside the `Encoded` held beside the scene
                // they index (`retained::Held`), and `set_scene`/`forget` drop them with
                // it — so the scene here is the scene the walk recorded. The bound is
                // ownership's, not a runtime promise.
                let command = &commands[index];
                self.command(index, command)?;
            }
        }
        Ok(())
    }
}

/// One frame's [`Encoder`], as both the walk ([`encode`]) and the record replay
/// ([`replay()`]) construct it — one literal, so the two cannot come to disagree about
/// an initial state.
#[expect(clippy::too_many_arguments)] // the encode's own signature, shared once
fn encoder_for<'a>(
    scene: &'a Scene,
    viewport: &'a Viewport<'a>,
    frame_budget_bytes: u64,
    max_dimension: u32,
    max_path_edges: u64,
    resources: &'a ResourceStore,
    atlas: &'a mut AtlasStore,
    kept: &'a mut KeptMeets,
    quantum: Option<u16>,
    coverage: Coverage,
    compute_assist: bool,
    tile_price: TilePrice,
    coverage_samples: u32,
    instrument: bool,
    threads: usize,
    (needed, lines): (u64, usize),
    replay: Option<ReplayList>,
    seeded_counts: Option<(u32, u32)>,
    before: kept_lines::Before<'a>,
) -> Encoder<'a> {
    Encoder {
        scene,
        viewport,
        visible: target_rect(viewport),
        coverage,
        compute_assist,
        tile_price,
        vanishing_width: thin::vanishing_width(coverage_samples),
        winding: crate::winding::Sheet::default(),
        compute: crate::compute::ComputeSheet::default(),
        // One pass over the commands before the walk: the lane a fill takes depends on
        // how many *other* fills share its tile, which is not knowable from the fill
        // (ADR 0029). Only the GPU lane reads it; an empty census answers "not placed
        // once" to every shape, which is the lane every fill would have taken anyway.
        census: match coverage {
            Coverage::Gpu => Census::of(scene),
            Coverage::Cpu | Coverage::Compute => Census::default(),
        },
        resources,
        atlas,
        kept,
        quantum,
        clips: ClipResolver::new(scene.clips().len()),
        residue: ResidueRegions::of(scene, residue::budget(frame_budget_bytes)),
        // The scratch sheet spans the full device dimension both ways: its *byte*
        // cost is charged tile by tile against the frame budget, so the dimension
        // is capacity, not commitment (QUORRA_FEEDBACK.md section 3).
        scratch: ScratchPacker::new(max_dimension, max_dimension),
        max_path_edges,
        // Sized from the count the caller just checked (brief section 5: count then allocate).
        rect_instances: Vec::with_capacity(instance_reserve(
            scene.commands().len().saturating_sub(lines),
            RECT_INSTANCE_STRIDE,
        )),
        quad_instances: Vec::with_capacity(instance_reserve(
            scene.commands().len().saturating_sub(lines),
            QUAD_INSTANCE_STRIDE,
        )),
        // A walk that keeps the encode before's line stream writes none of its own.
        line_instances: Vec::with_capacity(if before.keeps() {
            0
        } else {
            instance_reserve(lines, LINE_INSTANCE_STRIDE)
        }),
        kept_build: kept_lines::KeptBuilder::default(),
        before,
        lines_kept: 0,
        line_instances_omitted: 0,
        line_bounds_refused: 0,
        replay,
        current_command: 0,
        command_records_start: 0,
        seeded_counts,
        current_plan: usize::MAX,
        root: LayerPlan::default(),
        layers: Vec::new(),
        mask_plans: (0..scene.masks().len()).map(|_| None).collect(),
        style: DrawStyle::Over,
        group_alpha_walk: false,
        lanes: LaneCounts::default(),
        budget: frame_budget_bytes,
        spent: needed,
        distinct_outlines: FastSet::default(),
        atlas_keys: FastSet::default(),
        used_images: HashSet::new(),
        used_reductions: HashSet::new(),
        used_ramps: HashSet::new(),
        used_meshes: HashSet::new(),
        used_functions: HashSet::new(),
        segments: 0,
        culled: 0,
        culled_layers: 0,
        atlas_pressure: false,
        atlas_requested_bytes: 0,
        atlas_entries_used: 0,
        atlas_overflow_tiles: 0,
        scratch_charged: 0,
        clock: EncodeClock::new(instrument),
        hulls: hull::HullMemo::default(),
        expansions: expansion::Expansions::of(scene, frame_budget_bytes),
        threads,
        queue: Vec::new(),
        queued_keys: FastSet::default(),
        queued_inserts: crate::atlas::PendingInserts::default(),
        queued_weight: 0,
        queued_bytes: 0,
        in_flight_limit: parallel::in_flight_limit(frame_budget_bytes),
        exact_meets: Vec::new(),
        exact_held: 0,
        exact_pixels: 0,
        exact_helpers: None,
    }
}

impl Encoder<'_> {
    fn command(&mut self, index: usize, command: &Command) -> Result<(), RenderError> {
        self.begin_command_records(index);
        match command {
            Command::Rect {
                rect,
                transform,
                color,
                clip,
                mask,
            } => {
                // Probe-free at every viewport, so the record is the command itself. A
                // mask on it takes the whole frame off the replay road (`use_mask`).
                self.record(ReplayRecord::Rect {
                    rect: *rect,
                    transform: *transform,
                    color: *color,
                    clip: *clip,
                });
                self.encode_rect(*rect, *transform, *color, *clip, *mask)
            }
            Command::Fill {
                outline,
                transform,
                rule,
                paint,
                clip,
                blend,
                compose: compose_mode,
                mask,
            } => self.encode_fill(
                *outline,
                *transform,
                *rule,
                *paint,
                *clip,
                *blend,
                *compose_mode,
                *mask,
            ),
            Command::Stroke {
                outline,
                transform,
                stroke,
                paint,
                clip,
                blend,
                mask,
            } => self.encode_stroke(
                index, *outline, *transform, *stroke, *paint, *clip, *blend, *mask,
            ),
            // `of` answers every line command, so the `None` arm draws nothing it could have.
            Command::Line { .. } => {
                line::LineMark::of(command).map_or(Ok(()), |line| self.encode_line(&line))
            }
            Command::Image {
                image,
                transform,
                alpha,
                filter,
                clip,
                blend,
                mask,
            } => {
                // Per-command and self-contained, so the replay re-dispatches it: the
                // few pay full price, in order.
                self.record_slow();
                self.encode_image(*image, *transform, *alpha, *filter, *clip, *blend, *mask)
            }
            // A child layer takes the frame off the replay road, at `plan_child`.
            Command::Group { spec, commands } => self.encode_group(spec, commands),
        }
    }

    fn resolve_clip(&mut self, clip: Option<ClipId>) -> Result<ResolvedClip, RenderError> {
        match clip {
            Some(id) => self.clips.resolve(
                id,
                self.scene,
                self.viewport,
                self.resources,
                &mut self.hulls,
            ),
            None => Ok(open_clip()),
        }
    }

    /// Charge one coverage tile, remembering how much of the sheet has been paid for
    /// tile by tile — the sheet's own extent is charged once at the end (ADR 0021), and
    /// this is what keeps that from charging twice for the same bytes.
    fn charge_tile(&mut self, width: u32, height: u32) -> Result<(), RenderError> {
        let bytes = u64::from(width).saturating_mul(u64::from(height));
        self.scratch_charged = self.scratch_charged.saturating_add(bytes);
        self.charge(bytes)
    }

    /// Spend against the frame's budget, refusing before anything is allocated.
    ///
    /// The queue drains first, because a refusal names the running total and a queued
    /// mark has not added its own yet: charging out of encounter order would refuse the
    /// same frames with a different number in the message (`parallel`).
    fn charge(&mut self, bytes: u64) -> Result<(), RenderError> {
        self.drain_queue()?;
        let needed = self.spent.saturating_add(bytes);
        if needed > self.budget {
            return Err(RenderError::FrameBudgetExceeded {
                needed,
                budget: self.budget,
            });
        }
        self.spent = needed;
        Ok(())
    }
}
