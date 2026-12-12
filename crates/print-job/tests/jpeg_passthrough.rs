//! The opt-in JPEG passthrough (ADR 4493; the owner's `A1835`): a `DCTDecode` codestream is written
//! as itself only where the job asked, its markers say what the writer can state, and
//! `pdf-sandbox` decodes it to exactly the oracle's samples — and every other image is PNG, named
//! with why.
//!
//! The codestreams are `pdf-sandbox`'s own encoder's, and the "oracle's samples" are that crate's
//! decode of them, which is what `pdf-model` draws a `DeviceRGB` or `DeviceGray` image with a
//! default `/Decode` from (ISO 32000-2 §7.4.8, §8.9.5.2). Expected values follow from the module's
//! list in `print_job::xps::passthrough` and from `check::LEVEL_BOUND`.
#![expect(
    clippy::expect_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    reason = "test code: a fixture that does not write must fail loudly, and the ramp's terms are \
              the small integers this file chose"
)]

use std::sync::Arc;

use pdf_render::paint::{BlendMode, Image, ImageSource, SampleAlpha};
use pdf_render::{Command, DisplayList, ImageMark, Point, Rect, Size, TargetSpec, Transform};
use print_job::check;
use print_job::ticket::Ticket;
use print_job::xps::{self, ImageAsPng, Limits, Options, PageToWrite, Written};

/// A smooth ramp the encoder keeps close, so the decode is a picture rather than noise.
fn ramp(width: u32, height: u32, channels: u32) -> Vec<u8> {
    (0..height)
        .flat_map(|y| {
            (0..width).flat_map(move |x| {
                (0..channels).map(move |c| {
                    u8::try_from((x * 3 + y * 2 + c * 40) % 256).expect("taken modulo 256")
                })
            })
        })
        .collect()
}

/// A JPEG of `channels` components from `pdf-sandbox`'s encoder, and its decode by the same crate.
fn codestream(width: u32, height: u32, channels: u32) -> (Arc<[u8]>, Arc<Vec<u8>>) {
    let jpeg = pdf_sandbox::encode_dct(
        &ramp(width, height, channels),
        pdf_sandbox::DctParameters {
            width,
            height,
            components: if channels == 1 {
                pdf_sandbox::DctComponents::Gray
            } else {
                pdf_sandbox::DctComponents::Rgb
            },
            quality: 90,
        },
    )
    .expect("the encoder writes a ramp");
    let pdf_sandbox::Decoded::Jpeg(decoded) = pdf_sandbox::decode(&pdf_sandbox::Request::Jpeg {
        data: &jpeg,
        colour_transform: None,
        output: pdf_sandbox::JpegOutput::Raster,
        alone: true,
    })
    .expect("the sandbox decodes what its encoder wrote") else {
        panic!("a JPEG request is answered with a frame");
    };
    (jpeg.into(), decoded.samples.into())
}

/// A page of 200 × 100 points holding one smoothed image over 120 × 80 points, at 150 dpi: more
/// pixels than samples, so the writer places the samples themselves.
fn page_with(samples: &Arc<Vec<u8>>, (width, height): (u32, u32)) -> DisplayList {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    list.set_content_clip(Rect::from_corners(
        Point::new(0.0, 0.0),
        Point::new(200.0, 100.0),
    ));
    list.push(Command::Image {
        image: ImageSource::Decoded(Image {
            width,
            height,
            data: Arc::clone(samples),
            interpolate: true,
            sample_alpha: SampleAlpha::Shape,
            layout: pdf_render::SampleLayout::Rgba,
        }),
        transform: Transform::new(120.0, 0.0, 0.0, 80.0, 40.0, 10.0),
        alpha: 1.0,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    list
}

fn write(list: &DisplayList, marks: &[ImageMark], jpeg_passthrough: bool) -> (Written, u8) {
    let target = TargetSpec::for_page(list, 150.0 / 72.0, 1 << 26).expect("a small page");
    let written = xps::write(
        &[PageToWrite {
            list,
            target,
            glyphs: &[],
            tiled_fills: &[],
            images: marks,
            colours: &[],
        }],
        &Ticket::default(),
        &Options {
            jpeg_passthrough,
            native_colour: false,
            context_colour_in_runs: false,
            tiled_brush_in_runs: false,
            tiled_paths_as_brushes: false,
            raster: false,
            band_pixels: None,
        },
    )
    .expect("the page writes");
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads back");
    let compared = check::read_back(list, &read[0], target).expect("both draw");
    assert_eq!(compared.inked_lost, 0, "{compared:?}");
    (written, compared.max_difference)
}

fn holds(package: &[u8], bytes: &[u8]) -> bool {
    package.windows(bytes.len()).any(|window| window == bytes)
}

/// The owner's condition, both ways: off by default and PNG, on and the codestream itself, and the
/// two read back within ADR 4448's bound — the JPEG part decoded by `pdf-sandbox` as the writer
/// validated it.
#[test]
fn a_qualifying_codestream_passes_through_only_when_asked_and_reads_back_within_a_level() {
    for channels in [3, 1] {
        let (jpeg, samples) = codestream(64, 48, channels);
        let list = page_with(&samples, (64, 48));
        let marks = [ImageMark {
            samples: Arc::clone(&samples),
            codestream: Arc::clone(&jpeg),
        }];
        let (png, png_difference) = write(&list, &marks, false);
        assert!(
            !holds(&png.package, &jpeg),
            "off by default: no byte of the codestream"
        );
        assert_eq!(png.images, xps::ImagesPassed::default());
        let (passed, jpeg_difference) = write(&list, &marks, true);
        assert!(
            holds(&passed.package, &jpeg),
            "the part is the codestream, byte for byte"
        );
        assert!(holds(&passed.package, b"Resources/Images/0.jpg"));
        assert_eq!(passed.images.as_jpeg, 1);
        assert_eq!(passed.images.as_png, []);
        assert!(png_difference <= check::LEVEL_BOUND);
        assert!(jpeg_difference <= check::LEVEL_BOUND);
    }
}

/// Every image that does not qualify is PNG, and the reason is named: no codestream, a mask, and
/// samples the bare codestream does not decode to (a `/Decode` array or a colour space would make
/// them so; one changed sample stands for both).
#[test]
fn an_image_that_does_not_qualify_is_png_and_says_why() {
    let (jpeg, samples) = codestream(64, 48, 3);
    let reason = |samples: &Arc<Vec<u8>>, marked: bool| -> Vec<(usize, ImageAsPng, usize)> {
        let list = page_with(samples, (64, 48));
        let marks = [ImageMark {
            samples: Arc::clone(samples),
            codestream: Arc::clone(&jpeg),
        }];
        let (written, difference) = write(&list, if marked { &marks } else { &[] }, true);
        assert!(difference <= check::LEVEL_BOUND);
        assert!(!holds(&written.package, &jpeg));
        assert_eq!(written.images.as_jpeg, 0);
        written.images.as_png
    };
    assert_eq!(reason(&samples, false), [(0, ImageAsPng::NoCodestream, 1)]);
    let mut changed = samples.to_vec();
    changed[0] ^= 1;
    assert_eq!(
        reason(&changed.into(), true),
        [(0, ImageAsPng::NotTheOraclesSamples, 1)]
    );
    let mut masked = samples.to_vec();
    masked[3] = 128;
    assert_eq!(reason(&masked.into(), true), [(0, ImageAsPng::Masked, 1)]);
}

/// A codestream whose frame is not the image's grid is PNG for that reason, not as a codestream
/// the sandbox did not decode: the two reasons are told apart.
#[test]
fn a_codestream_of_another_grid_says_so_rather_than_undecoded() {
    let (_, samples) = codestream(64, 48, 3);
    let (other_grid, _) = codestream(32, 48, 3);
    let list = page_with(&samples, (64, 48));
    let marks = [ImageMark {
        samples: Arc::clone(&samples),
        codestream: Arc::clone(&other_grid),
    }];
    let (written, difference) = write(&list, &marks, true);
    assert!(difference <= check::LEVEL_BOUND);
    assert_eq!(written.images.as_jpeg, 0);
    assert_eq!(
        written.images.as_png,
        [(0, ImageAsPng::NotTheImagesGrid, 1)]
    );
}
