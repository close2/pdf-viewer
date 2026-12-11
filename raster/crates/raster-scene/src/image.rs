//! Images: decoded pixels, and a filtering decision that is not ours.
//!
//! [`ImageSpec`] is real as of M2 because `Device::upload_image` validates it at
//! upload time; the *drawing* of images — the image lane's quad, the alpha, the
//! per-command filter — is M7's work (`raster/doc/PLAN.md`).
//!
//! # The filtering decision (section 4.5 of the brief, integration note 1 in `raster/doc/PLAN.md`)
//!
//! ISO 32000-2 §8.9.5.3's `/Interpolate` and the caller's documented
//! area-averaging departure from §10.7.4 are decisions settled upstream, and in the
//! caller's tree they are *methods of the placement*, not flags of the image —
//! `is_smoothed(placement)` depends on how large the image is drawn. What that means
//! for this API: the uploaded resource carries **pixels only**, and the resolved
//! filter for a given placement arrives on the image *command* (M7), which is the
//! thing that knows its placement. An uploaded image is placement-independent, which
//! is what lets one upload serve every zoom level.

use std::borrow::Cow;
use std::sync::Arc;

/// How [`ImageSpec::data`] holds a sample — the caller's own `SampleLayout`, stated again here
/// because this crate depends on nothing of the caller's (ADR 6453).
///
/// A device draws straight-alpha RGBA8, and an image of one component held four bytes a sample to
/// be uploaded as that. A one-byte layout holds it at a quarter of the size and states the four
/// bytes each sample stands for, which is what a device reads it as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SampleLayout {
    /// Four bytes a sample: red, green, blue and straight alpha.
    Rgba,
    /// One byte a sample, a level of grey, opaque: the byte `g` is the sample `[g, g, g, 255]`.
    Grey,
    /// One byte a sample, a stencil mask's coverage, painted in `paint`: the byte `c` is `paint`
    /// with its alpha scaled by `c / 255`, rounded to nearest, and `0` is `[0, 0, 0, 0]`.
    Coverage {
        /// The paint as straight-alpha RGBA8: the four bytes a wholly covered sample is.
        paint: [u8; 4],
    },
}

impl SampleLayout {
    /// The bytes one sample takes in [`ImageSpec::data`].
    #[must_use]
    pub const fn bytes_per_sample(self) -> usize {
        match self {
            Self::Rgba => 4,
            Self::Grey | Self::Coverage { .. } => 1,
        }
    }

    /// The sample a [`SampleLayout::Grey`] byte stands for: its level in all three channels,
    /// opaque — the caller's `grey_sample`, statement for statement.
    #[must_use]
    pub const fn grey_sample(level: u8) -> [u8; 4] {
        [level, level, level, u8::MAX]
    }

    /// The sample a [`SampleLayout::Coverage`] byte stands for: `paint` with its alpha scaled by
    /// `coverage / 255`, rounded to nearest, and transparent black where `coverage` is zero — the
    /// caller's `coverage_sample`, statement for statement, whose comment has why a coverage of
    /// zero is black rather than `paint` at no alpha.
    #[must_use]
    pub fn coverage_sample(paint: [u8; 4], coverage: u8) -> [u8; 4] {
        if coverage == 0 {
            return [0, 0, 0, 0];
        }
        let [red, green, blue, alpha] = paint;
        // The caller's `round_div` of `alpha · coverage` by 255: at most 255 · 255 + 127 before
        // the division, so the quotient is at most 255.
        let scaled = u32::from(alpha)
            .saturating_mul(u32::from(coverage))
            .saturating_add(127)
            .checked_div(255)
            .unwrap_or(0);
        [red, green, blue, u8::try_from(scaled).unwrap_or(u8::MAX)]
    }
}

/// A decoded image as uploaded to a device: straight-alpha RGBA8 as a device reads it, row-major,
/// top row first, no padding (section 3 of the brief), each sample held as [`ImageSpec::layout`]
/// states — the caller's own `Image` layout.
///
/// The samples sit behind an `Arc` because the caller already holds them behind one;
/// an upload borrows the same allocation rather than copying it. A `Vec` inside it, as
/// the caller's own `Image` holds them, so that a decoder's buffer becomes the samples
/// without a copy: an `Arc<[u8]>` cannot take a `Vec`'s allocation over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageSpec {
    /// Width in samples. Nonzero for a consistent spec.
    pub width: u32,
    /// Height in samples. Nonzero for a consistent spec.
    pub height: u32,
    /// `width × height` samples, each [`SampleLayout::bytes_per_sample`] bytes of `layout`.
    pub data: Arc<Vec<u8>>,
    /// How each sample of `data` is held.
    pub layout: SampleLayout,
}

impl ImageSpec {
    /// Whether the dimensions and the buffer length agree, and neither dimension is
    /// zero.
    ///
    /// Checked at upload: a mismatch means an indexing bug upstream, and a device that
    /// trusted the dimensions would read past a short buffer or render garbage — the
    /// caller's own `Image::is_consistent` guards the same boundary for the same
    /// reason.
    #[must_use]
    pub fn is_consistent(&self) -> bool {
        let expected = (self.width as usize)
            .saturating_mul(self.height as usize)
            .saturating_mul(self.layout.bytes_per_sample());
        self.width > 0 && self.height > 0 && self.data.len() == expected
    }

    /// The bytes this image costs while resident, for the resource budget.
    #[must_use]
    pub fn byte_size(&self) -> u64 {
        self.data.len() as u64
    }

    /// The samples as four bytes each: borrowed where [`ImageSpec::layout`] holds them so, and
    /// each one-byte sample expanded to the four it stands for otherwise — the caller's
    /// `rgba_samples`, for a reader with no use for one byte a sample.
    #[must_use]
    pub fn rgba_samples(&self) -> Cow<'_, [u8]> {
        match self.layout {
            SampleLayout::Rgba => Cow::Borrowed(&self.data),
            SampleLayout::Grey => Cow::Owned(
                self.data
                    .iter()
                    .flat_map(|&level| SampleLayout::grey_sample(level))
                    .collect(),
            ),
            SampleLayout::Coverage { paint } => Cow::Owned(
                self.data
                    .iter()
                    .flat_map(|&covered| SampleLayout::coverage_sample(paint, covered))
                    .collect(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{ImageSpec, SampleLayout};

    /// Consistency is dimensions times the layout's bytes a sample exactly, and no zero
    /// dimension — brief section 4.7's boundary check, defined once.
    #[test]
    fn consistency_checks_dimensions_and_length() {
        let good = ImageSpec {
            width: 2,
            height: 3,
            data: Arc::new(vec![0_u8; 24]),
            layout: SampleLayout::Rgba,
        };
        assert!(good.is_consistent());
        let short = ImageSpec {
            data: Arc::new(vec![0_u8; 23]),
            ..good.clone()
        };
        assert!(!short.is_consistent());
        let zero = ImageSpec {
            width: 0,
            ..good.clone()
        };
        assert!(!zero.is_consistent());
        // Six samples of one byte are six bytes, and the four-byte length is now the wrong one.
        for layout in [
            SampleLayout::Grey,
            SampleLayout::Coverage {
                paint: [1, 2, 3, 255],
            },
        ] {
            let one_byte = ImageSpec {
                data: Arc::new(vec![0_u8; 6]),
                layout,
                ..good.clone()
            };
            assert!(one_byte.is_consistent());
            assert!(
                !ImageSpec {
                    layout,
                    ..good.clone()
                }
                .is_consistent()
            );
        }
    }
}
