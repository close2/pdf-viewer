//! Which fills of a display list are glyphs, and of which font and character: the side table a
//! print job reads to state text as text (ADR 4422 point 2). Beside it, which images were decoded
//! from a JPEG codestream and what that codestream is ([`ImageMark`], ADR 4493), and how many
//! glyphs painted without entering the table ([`UnmarkedGlyphs`], ADR 4495). Which glyphs were
//! filled with a tiling pattern, and what the tiling expanded ([`TilingMark`], ADR 4981), and which
//! other paths' fills were ([`TiledFill`], ADR 5031). And which solid
//! colours were an `ICCBased` space's own values, under its own profile ([`ColourMark`], ADRs 4618
//! and 4619), with how many such colours were not, by why ([`ColoursInSrgb`]).
//!
//! Beside the list rather than in it, because a rasteriser has no use for it: a [`Command`] stays
//! what a backend draws, and a page interpreted for the screen carries none of this. A print
//! interpretation fills it, one entry per glyph it filled, in the order it filled them.
//!
//! An entry names its fill by identity — the very outline the command shares and the transform it
//! carries — rather than by a command's index, because the interpreter wraps and regroups commands
//! after it pushes them (§11.7.4's implicit groups, §11.7.4.4's knockout pairs), and an index taken
//! at the push would name another command afterwards. A reader that finds no fill matching an
//! entry has lost nothing: that fill is still a path.
//!
//! [`Command`]: crate::Command

use std::sync::Arc;

use crate::{ClipId, Color, Command, FillRule, Path, SoftMaskId, Stroke, Transform};

/// One glyph a print interpretation filled.
#[derive(Debug, Clone, PartialEq)]
pub struct GlyphMark {
    /// The outline the fill command shares: the same `Arc`, so a reader matches it by pointer.
    pub outline: Arc<Path>,
    /// The fill's transform, glyph space (one unit an em) to the list's space.
    pub transform: Transform,
    /// Which font program drew it: equal for two glyphs of one font within an interpretation,
    /// and a grouping only — a reader that rebuilds fonts from it still compares outlines.
    pub font: u64,
    /// The character code the glyph was shown by, within [`Self::font`].
    pub code: u32,
    /// The glyph's horizontal advance, in ems (§9.2.4's glyph displacement over the font size).
    pub advance: f32,
    /// The code's readback (§9.10.2), empty where nothing names it.
    pub text: String,
    /// What the glyph's fill expanded to where it was a tiling pattern (ISO 32000-2 §8.7.3), so
    /// that a print job can state the tiling as a brush and the glyph as text (ADR 4981); `None`
    /// for every other fill. Where it is `Some`, no command of the list fills [`Self::outline`]:
    /// the glyph's interior is the clip the tiles are cut to.
    pub tiling: Option<Arc<TilingMark>>,
    /// The path the glyph's stroke strokes, where ISO 32000-2 §9.3.6's rendering mode strokes it
    /// (modes 1, 2, 5 and 6): the glyph's outline in user space, the very `Arc` the stroke
    /// command, or the stroke's [`TiledFill`], shares, so that a print job finds the stroke by
    /// pointer and states the glyph's text beside it (ADR 5061). `None` for a glyph only filled.
    ///
    /// Where the mode does not fill (1 and 5), no command fills [`Self::outline`]: the mark names
    /// the glyph by its outline and transform all the same, which is what a run places it by.
    pub stroke: Option<Arc<Path>>,
    /// Whether the glyph was filled (§9.3.6's modes 0, 2, 4 and 6, and every marked Type 3
    /// glyph): `false` only for a glyph stroked alone, whose [`Self::stroke`] is its one painting.
    pub filled: bool,
}

/// What a print interpretation's `Interpreter::tile` expanded for one glyph's fill: the cell and the
/// lattice the tiles were copied over, which the list's copies no longer state once
/// `fold_repeated_marks` has dropped the subpaths one cell shares with another and the box clip
/// from the copies (ADR 4837, built by ADR 4981).
///
/// Its region is the [`GlyphMark`] that carries it — the glyph's outline under the mark's
/// transform — so the region is not stated twice. ISO 32000-2 §8.7.3.1 places the cell "at fixed
/// horizontal and vertical intervals": the site at lattice position `(i, j)` is the cell under
/// `translate(i·step.0, j·step.1)` then [`Self::matrix`], and the copy at [`Self::site`] is the one
/// [`Self::cell`] holds.
#[derive(Debug, Clone, PartialEq)]
pub struct TilingMark {
    /// The top-level commands the tiling wrote, as the list stood when it was finished: the tiles
    /// and any group `compose_tiling` wrapped them in. A reader checks them against
    /// [`Self::region_clip`] before replacing them, since a wrapper the interpreter adds later
    /// moves them.
    pub commands: std::ops::Range<usize>,
    /// The clip every tile, and every command of [`Self::cell`], is drawn inside. For a fill it is
    /// the clip `Interpreter::tile` made of the region (§8.5.3.3's fill of the outline), and never
    /// `None`; for a stroke it is the clip in force at the stroke, `None` where none was, since a
    /// stroke's region is the shape mask [`TiledPart::Stroke`] names rather than a clip (ADR 5045).
    pub region_clip: Option<ClipId>,
    /// The cell's own commands as the interpretation drew them once, in the list's space at
    /// [`Self::site`], before `fold_repeated_marks`: inside [`Self::region_clip`], clipped to
    /// `/BBox` by a clip whose parent it is unless `unclip_redundant_cell` found the box cut
    /// nothing, and an uncoloured cell's (`PaintType` 2) colour already poured in.
    pub cell: Arc<[Command]>,
    /// The pattern matrix as `Interpreter::lattice` placed it: pattern space to the list's space,
    /// after Table 74's snap for tiling types 1 and 3.
    pub matrix: Transform,
    /// `/XStep` and `/YStep` as `Interpreter::lattice` placed them, in pattern units; neither zero.
    pub step: (f32, f32),
    /// The lattice position the cell was drawn at, in pattern units: [`Self::cell`] is in the
    /// list's space under `translate(site).then(matrix)`.
    pub site: (f32, f32),
    /// Table 74's `/BBox` in pattern space, `None` where the pattern stated none (and its cell was
    /// then not clipped).
    pub bbox: Option<[f32; 4]>,
}

/// One path, not a glyph's fill, whose fill (ISO 32000-2 §8.5.3.3) or stroke (§8.5.3.2) a print
/// interpretation painted with a tiling pattern (§8.7.3), and what the tiling expanded (ADRs 5031
/// and 5045): the record [`TilingMark`] is to a glyph's mark, for a print job to state the region
/// as the path filled, or stroked, with a tiled brush.
///
/// A stroke is recorded here rather than in a list of its own because §8.7.2 makes a pattern one
/// colour whichever operator paints with it, and a reader states both in one order — the order of
/// their tiles — which one list keeps without a merge (ADR 5045). A glyph's stroke is recorded
/// here too, as the path its outline is in user space: a glyph's *fill* alone carries text.
///
/// Named by identity as [`GlyphMark`] is: the outline is the very `Arc` the interpretation shared
/// between the fill and any stroke of the same operator, and no command fills or strokes it — a
/// fill's region is the clip [`TilingMark::region_clip`] names, which is the outline under
/// [`Self::transform`] and the rule; a stroke's is the shape mask [`TiledPart::Stroke`] names.
#[derive(Debug, Clone, PartialEq)]
pub struct TiledFill {
    /// The path the fill or the stroke painted.
    pub outline: Arc<Path>,
    /// The path's transform, user space to the list's space.
    pub transform: Transform,
    /// Which of the path's two paintings the tiling was the colour of.
    pub part: TiledPart,
    /// What the tiling expanded.
    pub tiling: Arc<TilingMark>,
}

/// Which painting of a path a tiling pattern was the colour of (ISO 32000-2 §8.7.2: "All patterns
/// shall be treated as colours").
#[derive(Debug, Clone, PartialEq)]
pub enum TiledPart {
    /// §8.5.3.3's fill, under this rule: the region is the clip [`TilingMark::region_clip`].
    Fill(FillRule),
    /// §8.5.3.2's stroke, under these parameters (in the path's space, as a
    /// [`Command::Stroke`]'s are): the region is the outline the stroke deposits, applied to the
    /// tiles as the shape mask `shape`, whose one command strokes the path in opaque white.
    Stroke {
        /// The stroke's parameters.
        stroke: Stroke,
        /// The mask the tiles' group is shaped by: §11.6.4.2's shape of the stroke.
        shape: SoftMaskId,
    },
}

/// One image a print interpretation drew from a `DCTDecode` codestream (ISO 32000-2 §7.4.8): the
/// codestream beside the samples it was decoded to, so that a print job asked to pass a JPEG
/// through can find the bytes behind an image command (ADR 4493).
///
/// Named by identity as [`GlyphMark`] is, and for the same reason: the samples the command's
/// `Image` shares — the same `Arc` — and not an index. The mark says only where the samples came
/// from; whether the codestream decodes to exactly them is the reader's to establish, since a
/// colour space, a `/Decode` array, a mask or a stated `/ColorTransform` may each have made the
/// samples something the bare codestream does not say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageMark {
    /// The samples the image command shares: the same `Arc`, so a reader matches it by pointer.
    pub samples: Arc<Vec<u8>>,
    /// The `DCTDecode` filter's input: the codestream after any filter before it in the chain.
    pub codestream: Arc<[u8]>,
}

/// One solid fill or stroke a print interpretation painted in an `ICCBased` colour (ISO 32000-2
/// §8.6.5.5) under ADR 4618 point 2's conditions: opaque, `Normal`, no soft mask, no transfer
/// function, no overprint, `RelativeColorimetric` with black point compensation as the oracle
/// applies it, and painted onto the page's own components rather than into a group's blending
/// space. The command's colour is what the oracle converted these values to.
///
/// Named by identity as [`GlyphMark`] is — the path the command shares, its transform and whether
/// it strokes — and carrying the colour the command holds, so that a reader can refuse a match whose
/// colour is not the one this mark converted.
#[derive(Debug, Clone, PartialEq)]
pub struct ColourMark {
    /// The path the command shares: the same `Arc`, so a reader matches it by pointer.
    pub path: Arc<Path>,
    /// The command's transform.
    pub transform: Transform,
    /// Whether the command is a stroke rather than a fill.
    pub stroke: bool,
    /// The colour the command holds: the oracle's conversion of [`Self::components`].
    pub painted: Color,
    /// The colour's components in the profile's own data colour space, each clamped to its range,
    /// which is the unit interval (a profile of any other range is not marked).
    pub components: Vec<f32>,
    /// The profile's bytes, as the document's stream holds them after its filters.
    pub profile: Arc<[u8]>,
    /// Whether the profile is the `/DestOutputProfile` of the output intent the oracle drew a
    /// `DeviceCMYK` colour through (ISO 32000-2 §14.11.5, ADR 4665) rather than an `ICCBased`
    /// space's own: the profile of the device the document was prepared for, which a print may
    /// name to the printer as its output-ready profile (ECMA-388 section 15.1.7, ADR 4705).
    pub output_intent: bool,
}

/// The solid `ICCBased` colours a print interpretation painted without a [`ColourMark`], by why
/// (ADR 4618 point 5): each stays the oracle's sRGB, and this is the count a report names.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ColoursInSrgb {
    /// Under a constant alpha below one, a blend mode other than `Normal`, a soft mask, or inside
    /// a soft mask's own content (ECMA-388 section 15.5: non-sRGB blending is the consumer's).
    pub transparency: usize,
    /// Under a §10.5 transfer function, which the oracle applied to the converted colour.
    pub transfer: usize,
    /// Under §8.6.7's overprint parameter for the operation.
    pub overprint: usize,
    /// Under a rendering intent or black point setting other than the oracle's default
    /// colorimetric one, which XPS states no form for.
    pub intent: usize,
    /// Painted into a blending space of a group or page other than the device's.
    pub blending_space: usize,
    /// A profile whose bytes were not kept, or whose range is not the unit interval.
    pub profile: usize,
}

impl ColoursInSrgb {
    /// Every colour counted, whatever its reason.
    #[must_use]
    pub fn total(&self) -> usize {
        [
            self.transparency,
            self.transfer,
            self.overprint,
            self.intent,
            self.blending_space,
            self.profile,
        ]
        .into_iter()
        .fold(0, usize::saturating_add)
    }
}

/// The glyphs a print interpretation painted that never entered its side table of
/// [`GlyphMark`]s, by why (ADR 4495): each stays whatever the list draws it as, a path or a group,
/// and this is the count a report names. A glyph of an outline font that is stroked is marked
/// ([`GlyphMark::stroke`], ADR 5061), so only the two kinds below go unmarked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnmarkedGlyphs {
    /// Glyphs of a Type 3 font (§9.6.4), whose descriptions paint as any content stream does,
    /// but for those whose description painted one fill, which are marked (ADR 4570).
    pub type3: usize,
    /// Glyphs under mode 7, which adds the outline to the clip and paints nothing of its own.
    pub clip_only: usize,
}

impl UnmarkedGlyphs {
    /// Every glyph counted, whatever its reason.
    #[must_use]
    pub fn total(&self) -> usize {
        self.type3.saturating_add(self.clip_only)
    }
}
