//! A shipped face fitted to a file's widths and written as a program of this reader's own: the one
//! construction the PDF/A conversion and the field writer share (ADRs 2262, 2769, 5341).
//!
//! This reader draws a simple font a document names and does not embed from a face it ships, and
//! where the file's `/Widths` say the absent font was narrower it scales each outline's x by one
//! number about the glyph's origin (`doc/adr/0358`). A writer that embeds the face for such a font
//! — the archive under the profile that keeps the window's picture, and a save filling a field of
//! a document claiming PDF/UA (`doc/questions/A2116`) — writes that scale into the program
//! ([`crate::stretch::sfnt_outlines`], [`crate::stretch::cff_outlines`]), so the output draws what
//! the window drew.
//!
//! **The modified program is this program's own font.** The SIL Open Font License 1.1 under which
//! Liberation is shipped (`data/standard-fonts/LICENSE_LIBERATION`) forbids, in its condition 3,
//! a Modified Version to use a Reserved Font Name without the copyright holder's written
//! permission, and its header reserves the name Liberation (ADR 5341 quotes both), so the identity
//! records of every modified `sfnt` are renamed ([`crate::modified_name::liberation`], `doc/questions/A550`) and its copyright and
//! licence records kept. The Foxit faces' licence (`LICENSE_FOXIT`) reserves no name. A face this
//! program does not ship — the machine's face the window drew a font from — carries no record of
//! the names its licence reserves, so [`machine_face`] states every identity record of the copy as
//! this program's own ([`crate::modified_name::own`], ADR 5493).
//!
//! **What the window drew is proved, not assumed.** [`draws_as_written`] holds one outline the
//! modified program draws to the one the viewer drew from the shipped face fitted, within the
//! distance [`Fitted::within`] states.

use std::collections::BTreeMap;

use crate::restate::RestateError;
use crate::stretch::StretchError;
use crate::substitute::Format;

/// The rounding two orders of one quadratic-to-cubic elevation can differ by, in ems: a few units
/// in the last place of a coordinate within a glyph's few ems, 2⁻²⁰ — a millionth of the em, a
/// thousandth of a pixel on a glyph a thousand pixels tall.
pub const ELEVATION_ROUNDING: f32 = 1.0 / 1_048_576.0;

/// A face's program with a fitting written into it and renamed as this program's own.
#[derive(Debug, Clone)]
pub struct Fitted {
    /// The program's bytes.
    pub program: Vec<u8>,
    /// The horizontal scale written into its outlines.
    pub stretch: f32,
    /// How far, in ems, a point it states may stand from the point the viewer drew: the
    /// rounding of a scaled coordinate to the program's integer grid
    /// ([`crate::stretch::within_in_ems`]).
    pub within: f32,
}

/// Why a face could not be fitted and written.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum NotFitted {
    /// The writer for the face's outline format refused it.
    #[error(transparent)]
    Outlines(#[from] StretchError),
    /// The advances could not be restated to the widths the text is laid out at.
    #[error(transparent)]
    Advances(#[from] RestateError),
    /// The modified program's `name` table could not be read or rewritten to remove the names its
    /// licence reserves, so the program may not be written.
    #[error(
        "a modified font's name table cannot be read or rewritten safely to remove the names its licence reserves, so the program is not written"
    )]
    NotRenamed,
    /// The modified program states no units per em to measure its rounding by.
    #[error("the fitted program's em could not be read")]
    NotMeasured,
}

/// `program`'s outlines scaled horizontally by `stretch`, by the writer for its outline format:
/// charstrings for a bare Compact Font Format program (`doc/adr/5469`) or an `OpenType` one with
/// a `CFF ` table (`doc/adr/2789`), points for a `glyf` one (`doc/adr/2769`).
///
/// # Errors
///
/// [`StretchError`] from the writer.
pub fn outlines(program: &[u8], format: Format, stretch: f32) -> Result<Vec<u8>, StretchError> {
    if format == Format::BareCff {
        crate::stretch::bare_cff_outlines(program, stretch)
    } else if crate::embed::has_cff_outlines(program) {
        crate::stretch::cff_outlines(program, stretch)
    } else {
        crate::stretch::sfnt_outlines(program, stretch)
    }
}

/// A modified program with the identity records the face's licence reserves renamed: an `sfnt`'s
/// `name` table through [`crate::modified_name::liberation`]; another format as it is, since no
/// face of that format this program ships reserves a name.
///
/// # Errors
///
/// [`NotFitted::NotRenamed`] where the `name` table cannot be rewritten.
pub fn renamed(program: &[u8], format: Format) -> Result<Vec<u8>, NotFitted> {
    if format != Format::Sfnt {
        return Ok(program.to_vec());
    }
    crate::modified_name::liberation(program).ok_or(NotFitted::NotRenamed)
}

/// `program` with `stretch` written into its outlines, the advance of each glyph `widths` names
/// restated to the width it gives, and renamed: the archive's construction for a face it keeps
/// the fitting of (no widths: its advances are the face's, `doc/adr/2769`), and the field
/// writer's for a font whose widths are not the face's (`doc/adr/5341`).
///
/// The order is the archive's restatement route's: the scale moves outlines only and the advances
/// are then made the dictionary's widths ([`crate::restate::with_widths`], ISO 14289-1 section
/// 7.21.5 and ISO 19005-2 section 6.2.11.5's consistency), and the name goes last, over the
/// program as it will be written. A `stretch` of exactly one scales nothing: the window drew the
/// face at its own shapes, and only the advances differ.
///
/// # Errors
///
/// [`NotFitted`], naming which step refused.
pub fn face(
    program: &[u8],
    format: Format,
    stretch: f32,
    widths: &BTreeMap<u16, f32>,
) -> Result<Fitted, NotFitted> {
    fitted_and(program, format, stretch, widths, |modified| {
        renamed(modified, format)
    })
}

/// [`face`] for a face this program does not ship — the `sfnt` of the machine's face the window
/// drew a font from, `glyf` or `CFF ` — with every identity record stated as this program's own
/// ([`crate::modified_name::own`]): no record says which names the face's licence reserves, so the
/// copy keeps none (ADR 5493). Whether the face may be embedded at all is its `OS/2` `fsType`'s
/// to say, and the caller's to ask before this ([`crate::embed::may_be_embedded`]).
///
/// # Errors
///
/// [`NotFitted`], naming which step refused.
pub fn machine_face(
    program: &[u8],
    stretch: f32,
    widths: &BTreeMap<u16, f32>,
) -> Result<Fitted, NotFitted> {
    fitted_and(program, Format::Sfnt, stretch, widths, |modified| {
        crate::modified_name::own(modified).ok_or(NotFitted::NotRenamed)
    })
}

/// Scale, restate, then `rename`, and measure the rounding: [`face`]'s order, its renaming the
/// caller's.
fn fitted_and(
    program: &[u8],
    format: Format,
    stretch: f32,
    widths: &BTreeMap<u16, f32>,
    rename: impl FnOnce(&[u8]) -> Result<Vec<u8>, NotFitted>,
) -> Result<Fitted, NotFitted> {
    let mut modified = if stretch.to_bits() == 1.0_f32.to_bits() {
        program.to_vec()
    } else {
        outlines(program, format, stretch)?
    };
    if !widths.is_empty() {
        modified = crate::restate::with_widths(&modified, format, widths)?;
    }
    let program = rename(&modified)?;
    let within = crate::stretch::within_in_ems(&program).ok_or(NotFitted::NotMeasured)?;
    Ok(Fitted {
        program,
        stretch,
        within,
    })
}

/// Whether an embedded program whose outlines carry the viewer's fitting draws the substitute's
/// outline: the same commands, every y within [`ELEVATION_ROUNDING`] and every x within `within`
/// ems.
///
/// The program states each scaled x as the integer nearest it, so a point stands up to half a unit
/// of the program's em from the viewer's, and a component's or an accent's point up to one (its
/// offset is rounded too); [`crate::stretch::sfnt_outlines`] and [`crate::stretch::cff_outlines`]
/// have already held every glyph of the program to that, and this holds a glyph a page shows to it
/// as the written font draws it. A CFF program does not state a line whose two ends round to one
/// point, which a reader would drop (ADR 2789), so a line of the substitute no longer than
/// `within` that does not move y may be missing. An outline wound the other way is reversed
/// first: the nonzero rule fills either winding alike.
#[must_use]
pub fn draws_as_written(
    substituted: &pdf_render::Path,
    embedded: &pdf_render::Path,
    within: f32,
) -> bool {
    use pdf_render::PathCommand;
    let embedded = if embedded.signed_area() < 0.0 {
        embedded.reversed()
    } else {
        embedded.clone()
    };
    let near = |source: pdf_render::Point, point: pdf_render::Point| {
        (source.x - point.x).abs() <= within && (source.y - point.y).abs() <= ELEVATION_ROUNDING
    };
    let mut after = embedded.commands().iter().peekable();
    let mut pen: Option<pdf_render::Point> = None;
    for command in substituted.commands() {
        let alike = after.peek().is_some_and(|stated| match (command, stated) {
            (PathCommand::MoveTo(a), PathCommand::MoveTo(b))
            | (PathCommand::LineTo(a), PathCommand::LineTo(b)) => near(*a, *b),
            (PathCommand::CurveTo(a1, a2, a), PathCommand::CurveTo(b1, b2, b)) => {
                near(*a1, *b1) && near(*a2, *b2) && near(*a, *b)
            }
            (PathCommand::Close, PathCommand::Close) => true,
            _ => false,
        });
        if alike {
            after.next();
        } else if !matches!(command, PathCommand::LineTo(to) if pen.is_some_and(|from| near(from, *to)))
        {
            return false;
        }
        pen = match command {
            PathCommand::MoveTo(to) | PathCommand::LineTo(to) | PathCommand::CurveTo(_, _, to) => {
                Some(*to)
            }
            PathCommand::Close => None,
        };
    }
    after.next().is_none()
}
