//! Which images a job asked to pass JPEGs through writes as the document's own codestream, and why
//! each other stays PNG (ADR 4493; the owner's `A1835`).
//!
//! An image qualifies where every one of these holds, tested in this order, and the first that
//! fails is its reason ([`ImageAsPng`]):
//!
//! 1. the interpretation drew it from a `DCTDecode` codestream (ISO 32000-2 §7.4.8) and named it
//!    in its side table (`pdf_render::ImageMark`);
//! 2. the writer would place its own samples under an `ImageBrush`: not §10.7.4's pixel centres of
//!    an unsmoothed image (ADR 4470), and not the oracle's reduction of more samples than the job
//!    has pixels for (ADR 4471), each of which writes samples the codestream does not hold;
//! 3. every sample is opaque, so no soft mask, colour key or stencil reached it (§8.9.6, §11.6.5);
//! 4. its markers say what this writer can state (`jpeg::facts`);
//! 5. `pdf-sandbox` decodes the codestream as a consumer with no dictionary would, and the frame
//!    is the image's grid;
//! 6. and the decode is the oracle's samples, byte for byte.
//!
//! Steps 5 and 6 are the owner's condition — passed through "only after `pdf-sandbox` has
//! decoded/validated them once" — and step 6 is the one that answers for the colour space (only
//! `DeviceGray`, `DeviceRGB` and spaces the oracle draws as them decode to the oracle's sRGB
//! unchanged), the `/Decode` array (§8.9.5.2's default is the identity) and Table 13's stated
//! `/ColorTransform` at once. A verdict is kept for the job by the samples' identity, so an image
//! drawn on forty pages is decoded once.

use std::collections::HashMap;
use std::sync::Arc;

use pdf_render::{Image, ImageMark};

pub use crate::jpeg::MarkersRefused;
use crate::jpeg::{self, Facts};

/// Why an image of a job that asked for JPEGs passed through was written as PNG.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ImageAsPng {
    /// The side table names no codestream for it: it was not `DCTDecode`, or the interpretation
    /// was not for paper.
    NoCodestream,
    /// The writer places §10.7.4's pixel centres of it rather than its samples (ADR 4470).
    ByCentres,
    /// The writer places the oracle's reduction of it rather than its samples (ADR 4471).
    Reduced,
    /// A sample is not opaque: a mask reached it.
    Masked,
    /// Its codestream's markers keep it PNG.
    Markers(MarkersRefused),
    /// `pdf-sandbox` did not decode the codestream.
    Undecoded,
    /// The codestream's frame, as its markers state it or as it decoded, is not the image's grid.
    NotTheImagesGrid,
    /// The decode is not the oracle's samples: a colour space, a `/Decode` array or a stated
    /// `/ColorTransform` made them something the codestream alone does not say.
    NotTheOraclesSamples,
}

/// The images of a job asked to pass JPEGs through: how many went as JPEG, and why the rest did
/// not, by page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImagesPassed {
    /// Image elements written as a JPEG part.
    pub as_jpeg: usize,
    /// Image elements written as PNG, by page and reason.
    pub as_png: Vec<(usize, ImageAsPng, usize)>,
}

/// A qualifying codestream, with the facts its element is written from.
#[derive(Debug, Clone)]
pub(crate) struct Passed {
    pub(crate) codestream: Arc<[u8]>,
    pub(crate) facts: Facts,
}

/// The job's verdicts, by the samples' address, and whether it asked at all.
#[derive(Debug, Default)]
pub(crate) struct Verdicts {
    asked: bool,
    known: HashMap<usize, Result<Passed, ImageAsPng>>,
}

impl Verdicts {
    pub(crate) fn new(asked: bool) -> Self {
        Self {
            asked,
            known: HashMap::new(),
        }
    }

    /// Whether the job asked for JPEGs passed through; nothing is counted where it did not.
    pub(crate) fn asked(&self) -> bool {
        self.asked
    }

    /// The verdict on `image`, whose codestream `marks` may name, decided once a job.
    pub(crate) fn of(&mut self, image: &Image, marks: &[ImageMark]) -> Result<Passed, ImageAsPng> {
        let address = Arc::as_ptr(&image.data).cast::<u8>() as usize;
        self.known
            .entry(address)
            .or_insert_with(|| decide(image, marks))
            .clone()
    }
}

/// Steps 1, 3, 4, 5 and 6 of the module's list; step 2 is the writer's, which knows the placement.
fn decide(image: &Image, marks: &[ImageMark]) -> Result<Passed, ImageAsPng> {
    let mark = marks
        .iter()
        .find(|mark| Arc::ptr_eq(&mark.samples, &image.data))
        .ok_or(ImageAsPng::NoCodestream)?;
    if !image.is_opaque() {
        return Err(ImageAsPng::Masked);
    }
    let facts = jpeg::facts(&mark.codestream).map_err(ImageAsPng::Markers)?;
    if (facts.width, facts.height) != (image.width, image.height) {
        return Err(ImageAsPng::NotTheImagesGrid);
    }
    // The sandbox's words are not kept: a reason is a tally a job reports by kind, and a sentence
    // would split one kind into as many rows as the decoder has words.
    let (width, height, samples) =
        jpeg::decode_confined(&mark.codestream).map_err(|_| ImageAsPng::Undecoded)?;
    if (width, height) != (image.width, image.height) {
        return Err(ImageAsPng::NotTheImagesGrid);
    }
    // A one-byte image is compared as the four bytes it stands for, which is what the decode
    // answers in (ADR 6453).
    if *samples != *image.rgba_samples() {
        return Err(ImageAsPng::NotTheOraclesSamples);
    }
    Ok(Passed {
        codestream: Arc::clone(&mark.codestream),
        facts,
    })
}
