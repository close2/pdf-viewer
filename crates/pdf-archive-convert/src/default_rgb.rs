//! A `/DefaultRGB` naming the ICC sRGB profile where the current destination cannot
//! license RGB (`doc/adr/2114`, `doc/adr/2230`).
//!
//! # The licence
//!
//! ISO 19005-2 section 6.2.4.3 and ISO 19005-4 section 6.2.4.3 admit `DeviceRGB` in two ways: a
//! device-independent `DefaultRGB` set where the space is used, or a PDF/A output intent holding
//! an RGB destination profile. Section 6.2.3 of each lets a file state one destination profile,
//! so a file whose own intent is a press's CMYK profile — or whose only unlicensed device colour
//! the shipped CMYK profile answered — cannot license its `DeviceRGB` through the intent at all.
//! The first licence is the one left, and it is the same for both parts.
//!
//! The same licence reaches a transparency group's `CS`: ISO 19005-2 section 6.2.10 and ISO
//! 19005-4 section 6.2.9 hold that entry to section 6.2.4, and ISO 32000-2 §11.6.6's Table 145
//! makes a group's device colour space subject to remapping by the `DefaultGray`, `DefaultRGB`
//! and `DefaultCMYK` entries of the current resource dictionary's `ColorSpace` subdictionary. It reaches an `Indexed` or a `Pattern` base and a `Separation` or
//! `DeviceN` alternate the same way, since §8.6.5.6 remaps a device space wherever one is the
//! space of the operation being performed.
//!
//! # Why sRGB states what this reader drew
//!
//! Nothing in the file says what its `DeviceRGB` meant, and ISO 32000-2 §8.6.4.1 gives the device
//! spaces no colorimetric meaning; sRGB is this program's documented convention for that silence
//! (`doc/pdf-a-conversion-limits.md` section 4.1), the one the shipped output intent already
//! states. On this reader it is also what the page showed: `pdf_colour` lets an output intent
//! stand in only for the family with its own number of components, so a CMYK intent left
//! `DeviceRGB` drawn as the screen's sRGB, and the shipped sRGB profile read as an `ICCBased`
//! source is the identity to one level of 255 (`pdf_colour::icc`'s
//! `the_shipped_srgb_profile_is_the_identity_through_the_profile_route`). What changes is what the
//! file asserts; a reader that had shown the same values through some other device sees them as
//! sRGB now, which is why the decision is `Decision::Stated` and carries [`REINTERPRETS`].
//!
//! # Where it goes
//!
//! Wherever the `/DefaultCMYK` would go: every resource dictionary explicitly associated with a
//! content stream, through the same structural walk (`super::rewrite`'s `DefaultSites`), and never
//! over an entry the producer wrote.

use pdf_archive::Part;
use pdf_archive::survey::{DeviceFamily, SpaceKind, Survey};
use pdf_syntax::Document;
use pdf_syntax::object::{Name, Object, ObjectId};

use super::decision::Because;
use super::prepare::{Intent, ProfileSource, Spare};

mod page_contexts;
pub(super) use page_contexts::PageContexts;

/// The `/DefaultRGB` a conversion is in a position to write, and the objects it needs.
#[derive(Debug)]
pub(super) struct DefaultRgb {
    /// The colour space array, in the *source's* numbering.
    pub(super) space: ObjectId,
    /// The two objects this conversion adds for it: the profile stream and the array naming it.
    pub(super) written: [(ObjectId, Object); 2],
}

/// What writing the `/DefaultRGB` asserts, which `doc/adr/0927` makes travel with the decision.
pub(super) const REINTERPRETS: &str = "every DeviceRGB value in this file, and every \
     transparency group blending in DeviceRGB, is now read through the ICC sRGB profile, because \
     the current page's destination profile is of another colour family and ISO 19005 section 6.2.4.3's \
     other licence for DeviceRGB is a device independent DefaultRGB. Those source values already \
     used this renderer's sRGB convention before conversion into the current blending space; the \
     shipped profile's source route agrees to within one level of 255. A reader that used another \
     device convention now reads the values as sRGB";

/// Why the existing RGB-intent route writes no default without a proved page override.
const BY_THE_INTENT: &str = "the destination profile in hand is an RGB one, which licenses \
     DeviceRGB itself, so no DefaultRGB is written";

/// Why no `/DefaultRGB` is written for a document whose content selects no `DeviceRGB`.
const NOTHING_IN_RGB: &str = "nothing this document draws selects DeviceRGB, so a DefaultRGB \
     would answer nothing; what failed is another family's, which the output intent answers or \
     the output's own verdict refuses";

/// Why the objects could not be numbered.
const NO_SPARE_OBJECT: &str = "no unused object number was found for the DefaultRGB's profile \
     stream and colour space array";

/// Whether the content this survey walked selects `DeviceRGB` with no `DefaultRGB` in force, as
/// a colour or as a transparency group's `CS`.
///
/// In force under the stricter of the two readings `pdf_archive::survey::DefaultSpace` keeps,
/// the explicitly associated dictionary's, which is `None` wherever the other is.
///
/// **Read off the survey rather than off the failed rows**, because six of the rows a
/// `/DefaultRGB` can answer — the group, the base and the alternate rows of both parts — state no
/// family: which family failed is the document's, and the survey is where the validator found it.
///
/// A use only ISO 32000-2 defines — a 3D stream's `ColorSpace`, Table 311 — counts under part 4
/// alone: ISO 32000-1:2008's Table 300 lists no such key, so in a file whose base standard that
/// edition is the name selects nothing, and the part 2 rows pass over it
/// (`pdf_archive::survey::DeviceColour::only_in_iso_32000_2`, ADR 6535).
pub(super) fn draws_in_rgb(survey: &Survey, part: Part) -> bool {
    survey.device_colours().iter().any(|colour| {
        colour.family == DeviceFamily::Rgb
            && colour.default.explicit.is_none()
            && (part == Part::Four || !colour.only_in_iso_32000_2)
    }) || survey.group_spaces().iter().any(|group| {
        group.kind == SpaceKind::Device(DeviceFamily::Rgb) && group.default.explicit.is_none()
    })
}

/// The extra route only states this program's own shipped source convention.
/// Producer/supplied profiles and part 2 retain their existing decisions.
pub(super) fn page_contexts(
    document: &Document,
    target: pdf_archive::Target,
    intent: &Intent,
) -> Result<Option<PageContexts>, Because> {
    if target.part() != Part::Four
        || intent.family != DeviceFamily::Rgb
        || intent.reported.source != ProfileSource::Shipped
    {
        return Ok(None);
    }
    let Some(Object::Stream(profile)) = &intent.written else {
        return Ok(None);
    };
    if document
        .decoded_stream_data(profile)
        .is_none_or(|bytes| bytes.as_ref() != super::prepare::SRGB)
    {
        return Ok(None);
    }
    PageContexts::of(document)
}

/// Prepares the `/DefaultRGB`: the shipped sRGB profile as a stream, and the `ICCBased` array.
pub(super) fn prepare(
    document: &Document,
    intent: &Intent,
    survey: Option<&Survey>,
    page_contexts: &Result<Option<PageContexts>, Because>,
    target: pdf_archive::Target,
    spare: &mut Spare,
) -> Result<DefaultRgb, Because> {
    if intent.family == DeviceFamily::Rgb {
        let contexts = page_contexts
            .as_ref()
            .map_err(Clone::clone)?
            .as_ref()
            .ok_or(Because::NotBuiltYet(BY_THE_INTENT))?;
        contexts.selected(survey.ok_or(Because::NotBuiltYet(NOTHING_IN_RGB))?)?;
    }
    if !survey.is_some_and(|survey| draws_in_rgb(survey, target.part())) {
        return Err(Because::NotBuiltYet(NOTHING_IN_RGB));
    }
    let missing = Because::NotBuiltYet(NO_SPARE_OBJECT);
    let profile = spare.take(document).ok_or(missing.clone())?;
    let at = spare.take(document).ok_or(missing)?;
    let icc_based = Object::Array(
        vec![
            Object::Name(Name::new(&b"ICCBased"[..])),
            Object::Reference(profile),
        ]
        .into(),
    );
    Ok(DefaultRgb {
        space: at,
        written: [
            (
                profile,
                super::prepare::profile_stream(super::prepare::SRGB, DeviceFamily::Rgb),
            ),
            (at, icc_based),
        ],
    })
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use pdf_archive::Part;
    use pdf_archive::survey::Survey;
    use pdf_syntax::Document;

    use super::draws_in_rgb;

    /// A file built from its objects, numbered from 1, with `/Root 1 0 R`.
    fn document(objects: &[&str]) -> Document {
        let mut out = String::from("%PDF-1.7\n");
        let mut offsets = Vec::new();
        for (index, body) in objects.iter().enumerate() {
            offsets.push(out.len());
            let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index.saturating_add(1));
        }
        let xref_at = out.len();
        let _ = write!(
            out,
            "xref\n0 {}\n0000000000 65535 f \n",
            objects.len().saturating_add(1)
        );
        for offset in &offsets {
            let _ = writeln!(out, "{offset:010} 00000 n ");
        }
        let _ = write!(
            out,
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n",
            objects.len().saturating_add(1)
        );
        Document::open(out.into_bytes()).expect("the test file opens")
    }

    /// One page carrying `annotation` as object 4, and drawing `content` as object 5.
    fn page(annotation: &str, content: &str) -> Document {
        let length = content.len();
        document(&[
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] /Resources << >> \
             /Annots [4 0 R] /Contents 5 0 R >>",
            annotation,
            &format!("<< /Length {length} >> stream\n{content}\nendstream"),
            "<< /Type /3D /Subtype /U3D /ColorSpace /DeviceRGB /Length 1 >> stream\nx\nendstream",
        ])
    }

    /// ISO 32000-2 Table 311 makes a 3D stream's `ColorSpace` the space its artwork's colour
    /// values are encoded in, and ISO 32000-1:2008's Table 300 lists no such key: so a page whose
    /// one `DeviceRGB` is a 3D stream's draws in RGB under part 4 and not under part 2, whose base
    /// standard that edition is, as the validator's rows of the two parts read it. An `rg` in the
    /// page's content is both editions' use.
    #[test]
    fn a_three_d_streams_device_rgb_draws_in_rgb_under_part_four_alone() {
        let three_d = "<< /Type /Annot /Subtype /3D /Rect [0 0 10 10] /3DD 6 0 R >>";
        let square = "<< /Type /Annot /Subtype /Square /Rect [0 0 10 10] >>";
        let only_three_d = Survey::of(&page(three_d, "0 0 1 1 re f"));
        assert!(draws_in_rgb(&only_three_d, Part::Four));
        assert!(!draws_in_rgb(&only_three_d, Part::Two));
        let filled = Survey::of(&page(square, "1 0 0 rg 0 0 1 1 re f"));
        assert!(draws_in_rgb(&filled, Part::Two) && draws_in_rgb(&filled, Part::Four));
    }
}
