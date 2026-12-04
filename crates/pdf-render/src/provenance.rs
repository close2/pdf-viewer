//! Which fills of a display list are glyphs, and of which font and character: the side table a
//! print job reads to state text as text (ADR 4422 point 2).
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
