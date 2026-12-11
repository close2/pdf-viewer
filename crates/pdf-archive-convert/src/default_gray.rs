//! A `/DefaultGray` naming the profile of this renderer's own grey, where the output intent this
//! conversion adds is a CMYK one (`doc/adr/4066`).
//!
//! # Why it is written
//!
//! ISO 19005-2 and ISO 19005-4 section 6.2.4.3 license `DeviceGray` through a PDF/A output intent
//! of any family, and have a conforming reader draw a `DeviceGray` colour under a CMYK intent as
//! that press's black ink alone; this renderer does the same (ADR 2712). The source stated no
//! intent, and this renderer drew its `DeviceGray` as the sRGB grey of equal components
//! (ISO 32000-2 §10.4.2.2), so the intent alone would move every grey and every black the window
//! showed — `0 g` text from (0, 0, 0) to the inks' dark grey. The subclause's first licence, a
//! device independent `/DefaultGray` set where the space is used, is the one that keeps them:
//! §8.6.5.6 has the default "shall be used" in place of the device space, so it outranks the grey
//! rule, in this renderer as in any other (ADR 2765).
//!
//! # What it states
//!
//! `pdf_colour::colour::srgb_grey_profile`, checked in as `data/icc/quorra-srgb-grey.icc`: a
//! monochrome display profile whose tone curve is IEC 61966-2-1's decoding, so a grey drawn
//! through it is the sRGB grey this renderer drew, to half a level of 255. Like the `/DefaultRGB`
//! (`super::default_rgb`), it writes down the convention this renderer applied to a silence of the
//! file's, and a reader that drew the grey some other way sees it as that sRGB grey now, which is
//! why the decision is `Decision::Stated` and carries [`REINTERPRETS`].
//!
//! # Where it goes
//!
//! Wherever the other defaults go: every resource dictionary explicitly associated with a content
//! stream, through `super::rewrite`'s `DefaultSites`, and never over an entry the producer wrote.

use pdf_archive::survey::{DeviceFamily, SpaceKind, Survey};
use pdf_syntax::Document;
use pdf_syntax::object::{Name, Object, ObjectId};

use super::decision::Because;
use super::prepare::{Intent, ProfileSource, Spare};

/// The profile of `DeviceGray` as this renderer draws it (`pdf_colour::colour::srgb_grey_profile`).
///
/// Checked in, and regenerated and compared by a test of `pdf-colour`'s, so nothing computes it at
/// run time; `static` data, like the profiles `super::prepare` ships.
pub(super) const SRGB_GREY: &[u8] = include_bytes!("../../../data/icc/quorra-srgb-grey.icc");

/// The `/DefaultGray` a conversion is in a position to write, and the objects it needs.
#[derive(Debug)]
pub(super) struct DefaultGray {
    /// The colour space array, in the *source's* numbering.
    pub(super) space: ObjectId,
    /// The two objects this conversion adds for it: the profile stream and the array naming it.
    pub(super) written: [(ObjectId, Object); 2],
}

/// What writing the `/DefaultGray` asserts, which `doc/adr/0927` makes travel with the decision.
pub(super) const REINTERPRETS: &str = "every DeviceGray value in this file, and every \
     transparency group blending in DeviceGray, is now read through an ICC grey profile whose \
     tone curve is sRGB's, because the output intent this conversion adds is a CMYK one, under \
     which a conforming reader draws DeviceGray as the press's black ink alone, and ISO 19005 \
     section 6.2.4.3's other licence for DeviceGray is a device independent DefaultGray. This \
     renderer drew those greys as sRGB greys of the same value, and the profile draws them so \
     within half a level of 255; a reader that used another device convention now reads the \
     values as those sRGB greys";

/// Why no `/DefaultGray` is written beside an intent that is not a CMYK one this conversion adds.
const NOT_BESIDE_AN_ADDED_CMYK_INTENT: &str = "the output intent is not a CMYK one this \
     conversion adds, so DeviceGray draws as it drew and the intent answers the row";

/// Why no `/DefaultGray` is written for a document whose content selects no `DeviceGray`.
const NOTHING_IN_GREY: &str = "nothing this document draws selects DeviceGray, so a DefaultGray \
     would answer nothing";

/// Why no `/DefaultGray` is written where a grey is composited in four components.
const COMPOSITED_IN_FOUR: &str = "a DeviceGray colour here is composited in a blending space of \
     four components, where this renderer took it as black ink alone in the source as the intent \
     takes it in the archive, and a soft mask built of it masks by that ink; a DefaultGray would \
     separate it through the profile instead and move the mask, so none is written and the grey \
     is drawn as the intent's black ink";

/// Why no `/DefaultGray` is written where every grey is composited in four components.
const EVERY_GREY_IN_FOUR: &str = "every DeviceGray colour here is composited in a blending space \
     of four components, where this renderer took it as black ink alone in the source as the \
     intent takes it in the archive, so none moves; a DefaultGray would separate it through the \
     profile instead and move it, so none is written";

/// Why the objects could not be numbered.
const NO_SPARE_OBJECT: &str = "no unused object number was found for the DefaultGray's profile \
     stream and colour space array";

/// Whether a `/DefaultGray` that was not prepared leaves a grey this document draws to move: every
/// reason but "nothing selects `DeviceGray`", "every grey is composited in four components" and
/// "the intent is not one this applies beside" does (`doc/adr/4146`, `doc/adr/4188`).
pub(super) fn moves_grey(prepared: &Result<DefaultGray, Because>) -> bool {
    match prepared {
        Ok(_) => false,
        Err(Because::NotBuiltYet(reason)) => ![
            NOTHING_IN_GREY,
            EVERY_GREY_IN_FOUR,
            NOT_BESIDE_AN_ADDED_CMYK_INTENT,
        ]
        .contains(reason),
        Err(_) => true,
    }
}

/// Whether `intent` is one beside which a `/DefaultGray` is prepared: a CMYK profile this
/// conversion adds, which the source's `DeviceGray` was not drawn through.
pub(super) fn beside(intent: &Intent) -> bool {
    intent.family == DeviceFamily::Cmyk && intent.reported.source != ProfileSource::AlreadyInTheFile
}

/// Whether the content this survey walked selects `DeviceGray` with no `DefaultGray` in force, as
/// a colour or as a transparency group's `CS`, under the explicitly associated dictionary's
/// reading as `super::default_rgb::draws_in_rgb` reads `DeviceRGB`.
fn draws_in_grey(survey: &Survey) -> bool {
    survey
        .device_colours()
        .iter()
        .any(|colour| colour.family == DeviceFamily::Gray && colour.default.explicit.is_none())
        || survey.group_spaces().iter().any(|group| {
            group.kind == SpaceKind::Device(DeviceFamily::Gray) && group.default.explicit.is_none()
        })
}

/// Whether a `DeviceGray` colour this survey walked is composited in a space of four components:
/// one painted where ISO 32000-2 §11.3.4's blending space is CMYK, a soft mask's group stating a
/// CMYK `CS` among them, whose luminosity §11.5.3 takes in that space whether or not the group is
/// isolated and which the survey records as the blending space of what it paints (ADR 4188).
///
/// There the source took the grey as §10.4.2.3's black ink alone, and the archive's intent takes
/// it the same way (ADR 2712), so a soft mask built of it masks as it did; a `/DefaultGray` would
/// put it through the CMYK profile's own separation, which §11.5.3's device branch weighs
/// differently (ADR 2708). The default is one entry per resource dictionary and cannot leave
/// those greys out, so it is not written at all beside one.
fn composited_in_four(survey: &Survey) -> bool {
    survey
        .device_colours()
        .iter()
        .any(|colour| colour.family == DeviceFamily::Gray && colour.blending.is_some_and(four))
}

/// Whether `kind` is a blending space of four components.
const fn four(kind: SpaceKind) -> bool {
    matches!(
        kind,
        SpaceKind::Device(DeviceFamily::Cmyk) | SpaceKind::Independent(Some(DeviceFamily::Cmyk))
    )
}

/// Whether every grey [`draws_in_grey`] counts is composited in four components — painted where
/// ISO 32000-2 §11.3.4's blending space is CMYK, a soft mask's group among them — and the survey
/// walked the content to its end, so that no grey drawn under the intent alone moves.
///
/// A grey painted outside such a group was drawn as the sRGB grey and would draw as the press's
/// black ink; so would a group blending in `DeviceGray`, whose result is a grey painted onto its
/// backdrop. Either makes the withheld default the loss `grey-as-the-press-black`.
fn every_grey_in_four(survey: &Survey) -> bool {
    !survey.stopped_short()
        && survey.device_colours().iter().all(|colour| {
            colour.family != DeviceFamily::Gray
                || colour.default.explicit.is_some()
                || colour.blending.is_some_and(four)
        })
        && !survey.group_spaces().iter().any(|group| {
            group.kind == SpaceKind::Device(DeviceFamily::Gray) && group.default.explicit.is_none()
        })
}

/// Prepares the `/DefaultGray`: [`SRGB_GREY`] as a stream, and the `ICCBased` array.
pub(super) fn prepare(
    document: &Document,
    intent: &Intent,
    survey: Option<&Survey>,
    spare: &mut Spare,
) -> Result<DefaultGray, Because> {
    if !beside(intent) {
        return Err(Because::NotBuiltYet(NOT_BESIDE_AN_ADDED_CMYK_INTENT));
    }
    if !survey.is_some_and(draws_in_grey) {
        return Err(Because::NotBuiltYet(NOTHING_IN_GREY));
    }
    if let Some(survey) = survey.filter(|survey| composited_in_four(survey)) {
        return Err(Because::NotBuiltYet(if every_grey_in_four(survey) {
            EVERY_GREY_IN_FOUR
        } else {
            COMPOSITED_IN_FOUR
        }));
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
    Ok(DefaultGray {
        space: at,
        written: [
            (
                profile,
                super::prepare::profile_stream(SRGB_GREY, DeviceFamily::Gray),
            ),
            (at, icc_based),
        ],
    })
}
