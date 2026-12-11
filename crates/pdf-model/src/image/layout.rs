//! Which of [`pdf_render::SampleLayout`]'s layouts an image route writes its raster in.
//!
//! Every reader of a raster expands a one-byte sample to the four bytes it stands for
//! ([`SampleLayout::grey_sample`], [`SampleLayout::coverage_sample`]; ADR 6349, ADR 6549), so a
//! route may write one byte a sample exactly where that byte's expansion is the four bytes the
//! route would otherwise have written, and nowhere else: the layout is a way of holding the same
//! pixels, never a different picture. The predicates here say where that holds, each under the
//! clause that makes it hold, and the routes ask them *before* they reserve a raster, so that the
//! four-byte raster is never built rather than built and shrunk (ADR 6605).
//!
//! **A table decides, and a family only admits a space to be asked.** A space's family says
//! whether its colour can be a grey at all; whether each level the route writes *is* one is read
//! off the four bytes the route computes for it, level by level, so the one-byte raster and the
//! four-byte one agree by construction rather than by an argument about arithmetic in `f32`.

use pdf_render::SampleLayout;

use super::mask::MaskEntry;
use super::soft_mask::SoftMaskEntry;
use super::space::ColourSpace;

/// Whether nothing after the route writes the raster's alpha, so that it may be held one byte a
/// sample at all.
///
/// [`SampleLayout::Grey`] states every sample opaque, and [`SampleLayout::Coverage`] states every
/// sample's alpha as its coverage of one paint, so a raster whose alpha a later step multiplies or
/// clears cannot be held either way. Three entries of the image dictionary do that:
///
/// - §8.9.6.3's explicit mask, a stencil multiplied into the image's alpha after its samples are
///   made (`mask::apply_explicit_mask`);
/// - §8.9.6.4's colour-key mask, which clears the alpha of the samples whose components fall in
///   its ranges, in the route itself;
/// - §11.6.5.2's soft mask where it is multiplied in eagerly (`SoftMaskEntry::Image`), and the
///   `/Matte` that entry alone can carry, whose inversion writes the mask's opacity as the alpha.
///
/// A soft mask carried to the device apart from the image (`SoftMaskEntry::AtDeviceScale`) leaves
/// the base's raster as it is, and the combination at device scale reads a one-byte base as the
/// four bytes it stands for (`combine::combine_on_the_finer_grid`), so it does not stop one.
pub(super) fn alpha_left_alone(entry: &SoftMaskEntry, mask: &MaskEntry) -> bool {
    !matches!(mask, MaskEntry::Explicit(_) | MaskEntry::ColourKey(_))
        && !matches!(entry, SoftMaskEntry::Image { .. })
}

/// Whether `space` is one of the families ADR 6349 admits to [`SampleLayout::Grey`]: a space whose
/// colour is a level of grey by the clause that defines it, or one whose levels a table states.
///
/// - **`DeviceGray`**, ISO 32000-2 §8.6.4.2:
///
///   > A grayscale value shall be represented by a single number in the range 0.0 to 1.0, where
///   > 0.0 corresponds to black, 1.0 to white, and intermediate values to different gray levels.
///
///   Reached through the converting arm too, inside a group whose compositing is not the device's
///   (`space::ColourSpace::reduced`), where its levels are whatever that conversion makes of them.
/// - **`CalGray`**, §8.6.5.2: a CIE-based A space whose one component is the gray component of a
///   calibrated gray space, mapped onto the space's own white point scaled.
/// - **An `ICCBased` space of one component**, §8.6.5.5, whose profile maps its one component to
///   colour by a curve the profile states and may state as anything, so its levels are read.
/// - **`Indexed`**, §8.6.6.3, whose colour is the palette entry a sample names in its base space,
///   so a palette whose every entry is a grey is a grey image.
///
/// Every other space is refused here, whatever its levels come to: `Separation` and `DeviceN`
/// (a tint transform), `Lab` and the three- and four-component spaces are not on ADR 6349's list.
pub(super) fn grey_family(space: &ColourSpace) -> bool {
    match space {
        ColourSpace::Gray => true,
        ColourSpace::Resolved(resolved) => match resolved {
            crate::colour::ColourSpace::Gray
            | crate::colour::ColourSpace::CalGray { .. }
            | crate::colour::ColourSpace::Indexed { .. } => true,
            crate::colour::ColourSpace::Icc { .. }
            | crate::colour::ColourSpace::IccAlternate { .. } => resolved.components() == 1,
            _ => false,
        },
        ColourSpace::Rgb | ColourSpace::Cmyk | ColourSpace::Mask => false,
    }
}

/// The level of grey each of `answers` is — the four bytes a route writes for each raw value of a
/// sample — where every one of them is a grey and opaque, `[g, g, g, 255]`, which is exactly the
/// sample [`SampleLayout::grey_sample`] expands `g` to; `None` where any one is not.
///
/// One level that is not neutral refuses the whole table, the levels the image never draws
/// included: the question is about the space as this image converts it, answered once, and a
/// per-sample answer would make the layout a function of the picture.
pub(super) fn neutral_levels(answers: &[[u8; 4]]) -> Option<Vec<u8>> {
    answers
        .iter()
        .map(|&[red, green, blue, alpha]| {
            (red == green && green == blue && alpha == u8::MAX).then_some(red)
        })
        .collect()
}

/// The [`SampleLayout::Coverage`] of a stencil's paint and the coverage each of `answers` is, for
/// §8.9.6.2's image mask, where every answer is either the paint or the transparent black of a
/// sample that leaves the page unchanged; `None` where an answer is neither.
///
/// §8.9.6.2 makes each sample of an image mask either "mark the page with the current colour" or
/// leave "the previous contents unchanged", so a route's answers for the two values of its one bit
/// are the paint and nothing. A coverage of [`u8::MAX`] expands to the paint itself and one of zero
/// to `[0, 0, 0, 0]` ([`SampleLayout::coverage_sample`]), so the two answers are held exactly.
pub(super) fn coverage_levels(answers: &[[u8; 4]]) -> Option<(SampleLayout, Vec<u8>)> {
    const UNMARKED: [u8; 4] = [0; 4];
    let paint = answers
        .iter()
        .copied()
        .find(|&answer| answer != UNMARKED)
        // not a repair: a stencil whose every answer is unmarked paints nothing whatever its
        // paint, and coverage zero stands for those bytes under any paint.
        .unwrap_or(UNMARKED);
    let coverage = answers
        .iter()
        .map(|&answer| {
            if answer == UNMARKED {
                Some(0)
            } else {
                (answer == paint).then_some(u8::MAX)
            }
        })
        .collect::<Option<Vec<u8>>>()?;
    Some((SampleLayout::Coverage { paint }, coverage))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_of_greys_is_held_as_its_levels() {
        let answers = [[0, 0, 0, 255], [128, 128, 128, 255], [255, 255, 255, 255]];
        let levels = neutral_levels(&answers).expect("every answer is a grey");
        assert_eq!(levels, [0, 128, 255]);
        for (level, answer) in levels.iter().zip(answers) {
            assert_eq!(SampleLayout::grey_sample(*level), answer);
        }
    }

    #[test]
    fn one_level_off_the_neutral_axis_refuses_the_table() {
        // The rounding a CIE or ICC route can leave in one channel of one level.
        assert_eq!(
            neutral_levels(&[[0, 0, 0, 255], [127, 128, 128, 255], [255; 4]]),
            None
        );
    }

    #[test]
    fn a_grey_that_is_not_opaque_refuses_the_table() {
        // An unpainted sample is transparent black, which one opaque byte cannot state.
        assert_eq!(neutral_levels(&[[0, 0, 0, 0], [255; 4]]), None);
    }

    #[test]
    fn a_stencils_two_answers_are_its_paint_and_nothing() {
        let paint = [200, 30, 40, 255];
        let (held, coverage) = coverage_levels(&[paint, [0; 4]]).expect("a stencil's two answers");
        assert_eq!(
            (held, coverage.as_slice()),
            (SampleLayout::Coverage { paint }, &[255, 0][..])
        );
        for (covered, answer) in coverage.iter().zip([paint, [0; 4]]) {
            assert_eq!(SampleLayout::coverage_sample(paint, *covered), answer);
        }
    }

    #[test]
    fn a_translucent_paint_is_held_at_its_own_alpha() {
        let paint = [10, 20, 30, 77];
        let (held, coverage) = coverage_levels(&[[0; 4], paint]).expect("a stencil's answers");
        assert_eq!(held, SampleLayout::Coverage { paint });
        assert_eq!(SampleLayout::coverage_sample(paint, coverage[1]), paint);
    }

    #[test]
    fn two_paints_are_not_a_stencil() {
        assert_eq!(
            coverage_levels(&[[10, 20, 30, 255], [10, 20, 31, 255]]),
            None
        );
    }

    #[test]
    fn the_alpha_two_masks_and_an_eager_soft_mask_write_refuses_one_byte() {
        assert!(alpha_left_alone(&SoftMaskEntry::Absent, &MaskEntry::Absent));
        assert!(alpha_left_alone(
            &SoftMaskEntry::AtDeviceScale,
            &MaskEntry::Absent
        ));
        assert!(alpha_left_alone(
            &SoftMaskEntry::Unusable(String::new()),
            &MaskEntry::Overridden
        ));
        assert!(!alpha_left_alone(
            &SoftMaskEntry::Absent,
            &MaskEntry::ColourKey(vec![(0, 0)])
        ));
    }
}
