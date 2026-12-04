//! Check 3's read-back half (ADR 4428 point 1): the package read back by this crate, drawn by
//! `render-cpu`, against the oracle's drawing of the list it was written from.
//!
//! # The bound, and where it comes from
//!
//! Every construct the writer states is exact but one: a colour leaves as ECMA-388 section 15.2's
//! two hexadecimal digits a channel, the nearest of 256 levels (ADR 4426 point 1). A channel is
//! then off by at most half a level, and compositing multiplies it by a coverage and an alpha of at
//! most one before the raster rounds it again — so a pixel of the read-back may differ from the
//! oracle's by **at most one level** in a channel, and anywhere else by nothing. Alpha, geometry,
//! dashes and image samples cross bit for bit (`markup`'s numbers, PNG's lossless samples), and a
//! fallback region is the oracle's own pixels. So [`LEVEL_BOUND`] is derived, not tuned: a pixel two
//! levels off is a writer or reader that stated something other than the list.
//!
//! # What stands in for check 1 on the read-back
//!
//! ADR 4428 asks that check 1 — every field value on the page — be run on the read-back as well.
//! Check 1 reads glyphs' Unicode, and the package holds glyphs as paths with no text until ADR
//! 4422's rebuilt fonts or point 2's provenance table exist. What is checked here instead is the
//! same property on pixels: **every pixel the oracle inked is inked in the read-back** within the
//! bound. A field value the writer lost is ink the oracle has and the read-back does not, and fails
//! [`ReadBack::keeps_every_mark`] wherever on the page it stood.

use pdf_render::{DisplayList, Raster, Rasterizer as _, TargetSpec};

/// The most a channel of the read-back may differ from the oracle's: one level, from section
/// 15.2's eight-bit colour (see the module's comment).
pub const LEVEL_BOUND: u8 = 1;

/// The read-back of one page against the oracle.
#[derive(Debug, Clone)]
pub struct ReadBack {
    /// `raster-compare`'s metrics over the two drawings.
    pub comparison: raster_compare::Comparison,
    /// Pixels on the page.
    pub pixels: u64,
    /// Pixels differing in any channel.
    pub differing: u64,
    /// The largest difference in any channel of any pixel.
    pub max_difference: u8,
    /// Pixels the oracle drew other than white.
    pub inked: u64,
    /// Of those, the ones the read-back drew more than [`LEVEL_BOUND`] away.
    pub inked_lost: u64,
}

impl ReadBack {
    /// Whether every pixel is within [`LEVEL_BOUND`] of the oracle's.
    #[must_use]
    pub fn within_bound(&self) -> bool {
        self.max_difference <= LEVEL_BOUND
    }

    /// Whether every mark the oracle drew is on the read-back page (the module's stand-in for
    /// check 1).
    #[must_use]
    pub fn keeps_every_mark(&self) -> bool {
        self.inked_lost == 0
    }
}

/// Why the read-back could not be compared.
#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    /// One of the two drawings failed.
    #[error("render-cpu could not draw the {which}: {reason}")]
    Raster {
        /// `"oracle"` or `"read-back"`.
        which: &'static str,
        /// The rasteriser's words.
        reason: String,
    },
    /// The two rasters could not be compared.
    #[error("the drawings could not be compared: {0}")]
    Compare(String),
}

/// Draws `original` and `read` at `target` and compares them.
///
/// # Errors
///
/// [`CheckError`] where either list does not draw or the rasters differ in size.
pub fn read_back(
    original: &DisplayList,
    read: &DisplayList,
    target: TargetSpec,
) -> Result<ReadBack, CheckError> {
    let draw = |list: &DisplayList, which: &'static str| -> Result<Raster, CheckError> {
        render_cpu::CpuRasterizer::new()
            .rasterize(list, target)
            .map_err(|error| CheckError::Raster {
                which,
                reason: error.to_string(),
            })
    };
    let oracle = draw(original, "oracle")?;
    let back = draw(read, "read-back")?;
    let comparison = raster_compare::compare(&oracle, &back)
        .map_err(|error| CheckError::Compare(error.to_string()))?;
    let mut answer = ReadBack {
        comparison,
        pixels: 0,
        differing: 0,
        max_difference: 0,
        inked: 0,
        inked_lost: 0,
    };
    for (left, right) in oracle
        .data
        .as_chunks::<4>()
        .0
        .iter()
        .zip(back.data.as_chunks::<4>().0)
    {
        answer.pixels = answer.pixels.saturating_add(1);
        let difference = left
            .iter()
            .zip(right)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap_or(0);
        if difference > 0 {
            answer.differing = answer.differing.saturating_add(1);
        }
        answer.max_difference = answer.max_difference.max(difference);
        if *left != [255, 255, 255, 255] {
            answer.inked = answer.inked.saturating_add(1);
            if difference > LEVEL_BOUND {
                answer.inked_lost = answer.inked_lost.saturating_add(1);
            }
        }
    }
    Ok(answer)
}
