//! Which fills of a display list are glyphs, and of which font and character: the side table a
//! print job reads to state text as text (ADR 4422 point 2). Beside it, which images were decoded
//! from a JPEG codestream and what that codestream is ([`ImageMark`], ADR 4493), and how many
//! glyphs painted without entering the table ([`UnmarkedGlyphs`], ADR 4495).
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

use crate::{Path, Transform};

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
    pub samples: Arc<[u8]>,
    /// The `DCTDecode` filter's input: the codestream after any filter before it in the chain.
    pub codestream: Arc<[u8]>,
}

/// The glyphs a print interpretation painted that never entered its side table of
/// [`GlyphMark`]s, by why (ADR 4495): each stays whatever the list draws it as, a path or a group,
/// and this is the count a report names.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnmarkedGlyphs {
    /// Glyphs of a Type 3 font (§9.6.4), whose descriptions paint as any content stream does,
    /// but for those whose description painted one fill, which are marked (ADR 4570).
    pub type3: usize,
    /// Glyphs stroked under §9.3.6's rendering modes 1, 2, 5 and 6: the stroke stays a path, and
    /// in modes 2 and 6 the fill beside it is marked.
    pub stroked: usize,
    /// Glyphs under mode 7, which adds the outline to the clip and paints nothing of its own.
    pub clip_only: usize,
}

impl UnmarkedGlyphs {
    /// Every glyph counted, whatever its reason.
    #[must_use]
    pub fn total(&self) -> usize {
        self.type3
            .saturating_add(self.stroked)
            .saturating_add(self.clip_only)
    }
}
