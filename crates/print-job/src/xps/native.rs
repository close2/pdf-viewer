//! Which solid colours a job asked for native colour writes as the document's own components under
//! the document's own profile, and why each other stays the oracle's sRGB (ADRs 4618, 4619 and
//! 4625; the owner's `A1835`).
//!
//! A fill or a stroke is written as ECMA-388 section 15.2's `ContextColor` where every one of these
//! holds, tested in this order, and the first that fails is its reason ([`ColourAsSrgb`]):
//!
//! 1. the interpretation named it in its side table (`pdf_render::ColourMark`), which it does only
//!    for an opaque `ICCBased` colour nothing but the profile's transform reached (ADR 4618 point
//!    2), and named nothing else by the same path, transform and operation;
//! 2. the colour the command holds is the one the mark says the oracle converted;
//! 3. nothing it is written inside composes it: no group canvas below an opacity of one and no
//!    opacity mask, since section 15.5 leaves "non-sRGB alpha and gradient blending" to the
//!    consumer;
//! 4. it is not the glyph of a `<Glyphs>` run, which keeps the oracle's sRGB so that its text is
//!    printed (ADR 4725; a glyph written as a `<Path>` is not one);
//! 5. and its profile is one section 15.1.8 lets a package carry (`usable`).
//!
//! A profile is a part of its own, one per distinct profile in the job, named under section 2's
//! recommended `/Documents/1/Metadata/` [S2.30] and related to every page that uses it by a Required
//! Resource relationship [M2.10].

use std::collections::HashMap;
use std::fmt::Write as _;
use std::hash::{Hash as _, Hasher as _};
use std::sync::Arc;

use pdf_render::{ColourMark, Command, Paint, Transform};

/// Why a solid colour of a job that asked for native colour was written as the oracle's sRGB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ColourAsSrgb {
    /// The side table names two different colours for the command's path, transform and
    /// operation, so the command cannot say which it is.
    Ambiguous,
    /// The command's colour is not the one its mark says the oracle converted.
    NotTheMarksColour,
    /// It is written inside a group canvas below an opacity of one, or inside an opacity mask.
    Composed,
    /// It fills a glyph of a `<Glyphs>` run. Section 15.2 lists the `Fill` of a `<Glyphs>` element
    /// among a context colour's places, and [M8.44] binds a consumer to use its profile, but the
    /// one consumer this tree's print check reads, Windows' XPS print path into "Microsoft Print
    /// to PDF", made a PDF that draws such a run as no marks at all while it draws the same
    /// `ContextColor` on a `<Path>`; a run's text in the oracle's sRGB, which [M8.1] binds every consumer to, is what
    /// keeps the text on the paper (ADR 4725).
    GlyphRun,
    /// The bytes are not an ICC profile, or are past `pdf-colour`'s bound on one.
    NotAProfile,
    /// The profile's class is not one [M8.13] lists for its colour space.
    ProfileClass,
    /// The profile's data colour space is `'Lab '`, whose components lie outside the unit interval
    /// section 15.2 clamps to (ADR 4619 point 2), or is not the mark's component count.
    ProfileSpace,
    /// The profile is not ICC.1:2001-04's version 2, the one [M8.58] restricts a producer to when
    /// it cannot ascertain the consumer's support for the newer (ADR 4625).
    ProfileVersion,
    /// A one-channel profile with no `A2B1` and no `kTRC` tag: [M8.32] requires `AToB1Tag` of a
    /// chromatic one, and only a grey tone curve says it is neutral.
    GreyWithoutColorimetricTable,
    /// The command was not written as markup: it is inside a region the oracle drew, or nothing
    /// passes its clip.
    NotWritten,
}

/// The solid colours of a job asked for native colour: how many were written under their own
/// profile, and why the rest were not, by page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ColoursSent {
    /// Colours written as `ContextColor`.
    pub native: usize,
    /// Distinct profile parts the package holds.
    pub profiles: usize,
    /// Marked colours written in sRGB, by page and reason.
    pub as_srgb: Vec<(usize, ColourAsSrgb, usize)>,
}

/// The ICC profile's content type (ECMA-388 Annex's content-type table).
pub(crate) const PROFILE_CONTENT_TYPE: &str = "application/vnd.ms-color.iccprofile";

/// The extension every profile part is named with, by which the content types part gives it
/// [`PROFILE_CONTENT_TYPE`].
pub(crate) const PROFILE_EXTENSION: &str = "icc";

/// The part name of the job's profile `index`: section 2's four segments under
/// `/Documents/n/Metadata/` [S2.30].
pub(crate) fn profile_part(index: usize) -> String {
    format!("/Documents/1/Metadata/{index}.{PROFILE_EXTENSION}")
}

/// Whether `profile` may be sent as a colour of `channels` components (section 15.1.8).
///
/// [M8.13] lists the classes every profile in an `OpenXPS` document has one of: input, output,
/// monitor (RGB only), colour space conversion and named colour. A named colour profile states tints
/// of named colours (section 15.2.6), not the channels an `ICCBased` space's components are, so it
/// is refused here as not the class of a channel colour. [M8.58]: producers "MUST restrict associated
/// ICC profiles to conform to the requirements of the older ICC Color Profile specification,
/// ICC.1:2001-04, when consumer support of the newer ISO version cannot be ascertained" — a print
/// job cannot ascertain it, so version 2 only.
///
/// # Errors
///
/// The [`ColourAsSrgb`] that keeps the colour sRGB.
pub(crate) fn usable(profile: &[u8], channels: usize) -> Result<(), ColourAsSrgb> {
    let identified =
        pdf_colour::icc::Identification::read(profile).ok_or(ColourAsSrgb::NotAProfile)?;
    let space_channels = match &identified.space {
        b"GRAY" => 1,
        b"RGB " => 3,
        b"CMYK" => 4,
        _ => return Err(ColourAsSrgb::ProfileSpace),
    };
    if space_channels != channels {
        return Err(ColourAsSrgb::ProfileSpace);
    }
    let class_admitted = match &identified.class {
        b"scnr" | b"prtr" | b"spac" => true,
        b"mntr" => space_channels == 3,
        _ => false,
    };
    if !class_admitted {
        return Err(ColourAsSrgb::ProfileClass);
    }
    if identified.version.0 != 2 {
        return Err(ColourAsSrgb::ProfileVersion);
    }
    if channels == 1 && !has_tag(profile, *b"A2B1") && !has_tag(profile, *b"kTRC") {
        return Err(ColourAsSrgb::GreyWithoutColorimetricTable);
    }
    // The reader's and the oracle's transform: a profile this tree cannot apply could not be read
    // back, and the oracle drew it through its `/Alternate` rather than through this profile.
    if pdf_colour::icc::Profile::parse(profile).is_none() {
        return Err(ColourAsSrgb::NotAProfile);
    }
    Ok(())
}

/// Whether the tag table at offset 128 (ICC.1 section 7.3) lists `signature`.
fn has_tag(profile: &[u8], signature: [u8; 4]) -> bool {
    let word = |at: usize| -> Option<usize> {
        let bytes: [u8; 4] = profile.get(at..at.checked_add(4)?)?.try_into().ok()?;
        usize::try_from(u32::from_be_bytes(bytes)).ok()
    };
    let Some(count) = word(128) else {
        return false;
    };
    (0..count).any(|index| {
        index
            .checked_mul(12)
            .and_then(|offset| offset.checked_add(132))
            .and_then(|at| profile.get(at..at.checked_add(4)?))
            .is_some_and(|found| found == signature)
    })
}

/// A colour as section 15.2's `ContextColor ProfileURI AlphaFloat, Chan0Float, ...`: opaque, since
/// only an opaque mark is marked, and each component in Rust's shortest decimal that reads back to
/// the same `f32`, never in exponent form [M8.14].
pub(crate) fn context_colour(reference: &str, components: &[f32]) -> String {
    let mut text = format!("ContextColor {reference} 1");
    for component in components {
        let _ = write!(text, ",{component}");
    }
    text
}

/// One page's marks, by the command they name.
#[derive(Debug, Default)]
pub(crate) struct PageColours<'a> {
    by_command: HashMap<(usize, [u32; 6], bool), Result<&'a ColourMark, ColourAsSrgb>>,
    /// How many distinct commands the marks name.
    pub(crate) named: usize,
}

/// A command's key: its path's address, its transform's bits and whether it strokes.
fn key(
    path: &Arc<pdf_render::Path>,
    transform: Transform,
    stroke: bool,
) -> (usize, [u32; 6], bool) {
    let Transform { a, b, c, d, e, f } = transform;
    (
        Arc::as_ptr(path) as usize,
        [a, b, c, d, e, f].map(f32::to_bits),
        stroke,
    )
}

impl<'a> PageColours<'a> {
    pub(crate) fn new(marks: &'a [ColourMark]) -> Self {
        let mut by_command: HashMap<_, Result<&'a ColourMark, ColourAsSrgb>> = HashMap::new();
        for mark in marks {
            let slot = by_command
                .entry(key(&mark.path, mark.transform, mark.stroke))
                .or_insert(Ok(mark));
            if let Ok(held) = slot
                && (held.components != mark.components
                    || held.painted != mark.painted
                    || !Arc::ptr_eq(&held.profile, &mark.profile))
            {
                *slot = Err(ColourAsSrgb::Ambiguous);
            }
        }
        let named = by_command.len();
        Self { by_command, named }
    }

    /// The mark naming `command`, or why it cannot be used; `None` where no mark names it.
    pub(crate) fn of(&self, command: &Command) -> Option<Result<&'a ColourMark, ColourAsSrgb>> {
        let (path, transform, colour, stroke) = match command {
            Command::Fill {
                path,
                transform,
                paint: Paint::Solid(colour),
                ..
            } => (path, *transform, colour, false),
            Command::Stroke {
                path,
                transform,
                paint: Paint::Solid(colour),
                ..
            } => (path, *transform, colour, true),
            _ => return None,
        };
        let found = *self.by_command.get(&key(path, transform, stroke))?;
        Some(found.and_then(|mark| {
            if mark.painted == *colour {
                Ok(mark)
            } else {
                Err(ColourAsSrgb::NotTheMarksColour)
            }
        }))
    }
}

/// The job's profile parts, one per distinct profile, and each profile's verdict.
#[derive(Debug, Default)]
pub(crate) struct ProfileParts {
    /// Each part's name and bytes, in the order they were made.
    parts: Vec<(String, Arc<[u8]>)>,
    /// Verdicts by the bytes' address and the channel count asked, so that a profile shared by a
    /// thousand marks is read once.
    verdicts: HashMap<(usize, usize), Result<usize, ColourAsSrgb>>,
    /// Parts by a digest of their bytes, so that two streams of one profile are one part.
    by_digest: HashMap<u64, Vec<usize>>,
}

impl ProfileParts {
    /// The part index holding `mark`'s profile, made where none does yet, or why it may not be.
    pub(crate) fn part_of(&mut self, mark: &ColourMark) -> Result<usize, ColourAsSrgb> {
        let address = (
            Arc::as_ptr(&mark.profile).cast::<u8>() as usize,
            mark.components.len(),
        );
        if let Some(verdict) = self.verdicts.get(&address) {
            return *verdict;
        }
        let verdict = usable(&mark.profile, mark.components.len()).map(|()| {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            mark.profile.hash(&mut hasher);
            let known = self.by_digest.entry(hasher.finish()).or_default();
            if let Some(found) = known.iter().copied().find(|index| {
                self.parts
                    .get(*index)
                    .is_some_and(|(_, bytes)| **bytes == *mark.profile)
            }) {
                return found;
            }
            let index = self.parts.len();
            known.push(index);
            self.parts
                .push((profile_part(index), Arc::clone(&mark.profile)));
            index
        });
        self.verdicts.insert(address, verdict);
        verdict
    }

    /// The part name of part `index`.
    pub(crate) fn name(&self, index: usize) -> Option<&str> {
        self.parts.get(index).map(|(name, _)| name.as_str())
    }

    /// How many parts there are.
    pub(crate) fn len(&self) -> usize {
        self.parts.len()
    }

    /// Forgets the parts made since there were `count`: a page that became one raster. Verdicts
    /// naming a forgotten part are forgotten with it.
    pub(crate) fn truncate(&mut self, count: usize) {
        self.parts.truncate(count);
        for indices in self.by_digest.values_mut() {
            indices.retain(|index| *index < count);
        }
        self.verdicts
            .retain(|_, verdict| verdict.map_or(true, |index| index < count));
    }

    /// The parts as the package's entries, in the order they were made.
    pub(crate) fn entries(self) -> impl Iterator<Item = (super::zip::Entry, bool)> {
        self.parts.into_iter().map(|(name, data)| {
            (
                super::zip::Entry {
                    name: name.trim_start_matches('/').to_owned(),
                    data: data.to_vec(),
                },
                true,
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRGB: &[u8] = include_bytes!("../../../../data/icc/sRGB2014.icc");

    #[test]
    fn a_version_2_display_profile_of_three_channels_is_usable() {
        assert_eq!(usable(SRGB, 3), Ok(()));
        assert_eq!(usable(SRGB, 4), Err(ColourAsSrgb::ProfileSpace));
    }

    #[test]
    fn a_version_4_profile_is_refused_by_m8_58() {
        let mut profile = SRGB.to_vec();
        profile[8] = 4;
        assert_eq!(usable(&profile, 3), Err(ColourAsSrgb::ProfileVersion));
    }

    #[test]
    fn an_abstract_or_device_link_class_is_refused_by_m8_13() {
        for class in [b"abst", b"link", b"nmcl"] {
            let mut profile = SRGB.to_vec();
            profile[12..16].copy_from_slice(class);
            assert_eq!(usable(&profile, 3), Err(ColourAsSrgb::ProfileClass));
        }
    }

    #[test]
    fn bytes_that_are_not_a_profile_are_refused() {
        assert_eq!(usable(b"not a profile", 3), Err(ColourAsSrgb::NotAProfile));
    }

    #[test]
    fn a_context_colour_is_decimal_and_opaque() {
        assert_eq!(
            context_colour("../../Metadata/0.icc", &[0.2, 1.0e-7, 1.0]),
            "ContextColor ../../Metadata/0.icc 1,0.2,0.0000001,1"
        );
    }
}
