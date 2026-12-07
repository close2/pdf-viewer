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
//! # Check 1 on the read-back
//!
//! ADR 4428 asks that check 1 — every field value on the page — be run on the read-back as well.
//! The package carries text as glyph runs over fonts rebuilt from the oracle's outlines (ADR 4422),
//! so [`text_kept`] reads each field's text back out of the runs inside its widget's box, as
//! `pdf_model::printed` read it out of the interpretation, and compares the two. Beside it,
//! [`ReadBack::keeps_every_mark`] holds the same property on pixels: every pixel the oracle inked is
//! inked in the read-back within the bound, so a mark the writer lost fails wherever it stood.

use std::fmt;

use pdf_render::{DisplayList, Raster, Rasterizer as _, TargetSpec};

use crate::xps::ReadGlyph;

pub mod sheet;

/// The most a channel of the read-back may differ from the oracle's: one level, from section
/// 15.2's eight-bit colour (see the module's comment).
pub const LEVEL_BOUND: u8 = 1;

/// The most a channel may differ on a page whose marks a tiled brush placed (ADR 4983): two
/// levels.
///
/// [`LEVEL_BOUND`]'s argument rests on geometry crossing bit for bit, and a brush's tile cannot:
/// the reader places each copy of the cell through the copy's, the lattice's, the brush's and the
/// element's maps, whose product is the oracle's placement but whose `f32` result lands within an
/// ulp of it rather than on it (`then_wide`, ADR 4981). `render-cpu` measures a mark's coverage
/// as area (ADRs 0476 and 1082), a continuous function of where the mark lies, so a placement an
/// ulp away moves a pixel's exact value by far less than a level — and that can still carry the
/// value across the half level at which the raster rounds. With the colour's half level `c`, the
/// trace run's darkening `t` over a glyph (under half a level, ADR 4898) and the placement's `g`,
/// `|round(v) − round(v + c + t + g)|` is at most two while `|c|, |t| ≤ ½` and `|g|` is under a
/// level, since the three then sum to less than two; it is never three. A third level is a writer or
/// reader that stated something other than the list.
pub const PLACED_BOUND: u8 = 2;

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
    /// Of those, the ones the read-back drew more than [`PLACED_BOUND`] away.
    pub inked_lost_past_placement: u64,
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

    /// Whether every pixel is within [`PLACED_BOUND`] of the oracle's: the bound for a page a
    /// tiled brush placed marks on.
    #[must_use]
    pub fn within_placed_bound(&self) -> bool {
        self.max_difference <= PLACED_BOUND
    }

    /// [`Self::keeps_every_mark`] under [`PLACED_BOUND`].
    #[must_use]
    pub fn keeps_every_placed_mark(&self) -> bool {
        self.inked_lost_past_placement == 0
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
        inked_lost_past_placement: 0,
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
            if difference > PLACED_BOUND {
                answer.inked_lost_past_placement =
                    answer.inked_lost_past_placement.saturating_add(1);
            }
        }
    }
    Ok(answer)
}

/// One field's printed text, as check 1 found it on the print display list.
#[derive(Clone, Copy)]
pub struct FieldText<'a> {
    /// The field's fully qualified name (ISO 32000-2 §12.7.4.2), as whatever holds it: the field
    /// tree's link (`pdf_model::printed::NameOnPaper`), whose text [`text_kept`] writes out for a
    /// field whose text was lost and for no other (ADR 4925). A name held as text is one as well.
    pub name: &'a (dyn fmt::Display + Sync),
    /// What its widget's appearance painted inside its box (`pdf_model::printed::FieldOnPaper`'s
    /// `printed`).
    pub printed: &'a str,
    /// The box, in the list's space, or `None` for the whole page.
    pub area: Option<[f32; 4]>,
}

impl fmt::Debug for FieldText<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The name is left out: written out, a field's name is every partial name above it.
        formatter
            .debug_struct("FieldText")
            .field("printed", &self.printed)
            .field("area", &self.area)
            .finish_non_exhaustive()
    }
}

/// A field whose text the read-back does not hold as the list did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextLost {
    /// The field's name, written out: the one name the check makes text of.
    pub field: String,
    /// What the print display list held inside its box.
    pub printed: String,
    /// What the package's glyph runs hold there.
    pub read: String,
}

/// Check 1 on the read-back (ADR 4428 point 1): for each field, the text of the package's glyphs
/// whose centres stand inside its box, in the order the page drew them, against what the print
/// display list held there. Whitespace is set aside on both sides, as `pdf_model::printed`'s
/// verdict sets it aside: where a line breaks is the layout's and not the value's.
#[must_use]
pub fn text_kept(glyphs: &[ReadGlyph], fields: &[FieldText<'_>]) -> Vec<TextLost> {
    /// The slack `pdf_model::printed` allows a centre, a hundredth of a unit.
    const SLACK: f32 = 0.01;
    let compact = |text: &str| -> String { text.chars().filter(|c| !c.is_whitespace()).collect() };
    let mut lost = Vec::new();
    for field in fields {
        let read: String = glyphs
            .iter()
            .filter(|glyph| {
                field.area.is_none_or(|[x0, y0, x1, y1]| {
                    let p = glyph.centre;
                    p.x >= x0 - SLACK && p.x <= x1 + SLACK && p.y >= y0 - SLACK && p.y <= y1 + SLACK
                })
            })
            .map(|glyph| glyph.text.as_str())
            .collect();
        if compact(&read) != compact(field.printed) {
            lost.push(TextLost {
                field: field.name.to_string(),
                printed: field.printed.to_owned(),
                read,
            });
        }
    }
    lost
}
