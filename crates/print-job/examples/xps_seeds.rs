//! Writes `xps_read`'s glyph-run seed: a package whose page is one `<Glyphs>` run over a font
//! `print_job::xps::write` rebuilt from the run's outlines and obfuscated (ADR 4422), which the
//! fuzzer could not assemble from markup alone; and its JPEG seed, a page whose image is a JPEG
//! part the writer passed through (ADR 4493), so the fuzzer starts at the reader's marker scan;
//! and its gradient seed, a page of one linear and one radial gradient brush (ADR 4509), so the
//! fuzzer starts inside the stops and the brushes' geometry.
//!
//! The JPEG is this program's own ramp, encoded and decoded in this process (`pdf_sandbox`'s
//! `Isolation::InProcess`): no document's bytes are involved, and a seed writer need not find the
//! sandbox's worker.
//!
//! ```text
//! cargo run -p print-job --example xps_seeds -- <directory>
//! ```
#![expect(
    clippy::expect_used,
    reason = "a seed writer: a package that does not write stops it loudly"
)]

use std::sync::Arc;

use pdf_render::paint::{BlendMode, Color, Image, ImageSource, Paint, SampleAlpha};
use pdf_render::{
    Command, DisplayList, FillRule, GlyphMark, ImageMark, Path, PathCommand, Point, Ramp, Shading,
    ShadingKind, Size, Stop, TargetSpec, Transform,
};
use print_job::ticket::Ticket;
use print_job::xps::{self, PageToWrite};

fn main() {
    let directory = std::env::args()
        .nth(1)
        .expect("usage: xps_seeds <directory>");
    let mut outline = Path::new();
    outline.push(PathCommand::MoveTo(Point::new(0.05, 0.0)));
    outline.push(PathCommand::LineTo(Point::new(0.5, 0.0)));
    outline.push(PathCommand::CurveTo(
        Point::new(0.55, 0.3),
        Point::new(0.4, 0.7),
        Point::new(0.25, 0.7),
    ));
    outline.push(PathCommand::Close);
    let outline = Arc::new(outline);
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    let mut marks = Vec::new();
    for (code, text) in (0_u32..).zip(["a", "fi", "", "&"]) {
        let transform = Transform::new(
            12.0,
            0.0,
            0.0,
            12.0,
            20.0 + 7.5 * f32::from(u8::try_from(code).unwrap_or(0)),
            40.0,
        );
        list.push(Command::Fill {
            path: Arc::clone(&outline),
            transform,
            fill_rule: FillRule::NonZero,
            paint: Paint::Solid(Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            }),
            clip: None,
            mask: None,
            blend: BlendMode::Normal,
        });
        marks.push(GlyphMark {
            outline: Arc::clone(&outline),
            transform,
            font: 1,
            code,
            advance: 0.625,
            text: text.to_owned(),
            tiling: None,
            stroke: None,
            filled: true,
        });
    }
    let target = TargetSpec::for_page(&list, 1.0, 1 << 20).expect("a small page has a target");
    let written = xps::write(
        &[PageToWrite {
            list: &list,
            target,
            glyphs: &marks,
            tiled_fills: &[],
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options::default(),
    )
    .expect("the page writes");
    std::fs::write(format!("{directory}/glyph-run"), written.package).expect("the seed writes");
    std::fs::write(format!("{directory}/jpeg-part"), jpeg_seed()).expect("the seed writes");
    std::fs::write(format!("{directory}/gradients"), gradient_seed()).expect("the seed writes");
}

/// A page of an axial shading under a shear and a radial one with an unextended start, each
/// written as a gradient brush.
fn gradient_seed() -> Vec<u8> {
    let mut list = DisplayList::new(Size::new(64.0, 32.0));
    let ramp = Ramp {
        stops: [
            (0.0, Color::rgb(0.9, 0.1, 0.2)),
            (0.5, Color::rgb(0.2, 0.8, 0.3)),
            (1.0, Color::rgb(0.1, 0.2, 0.9)),
        ]
        .into_iter()
        .map(|(at, colour)| Stop { at, colour })
        .collect(),
    };
    let kinds = [
        ShadingKind::Axial {
            start: Point::new(4.0, 4.0),
            end: Point::new(28.0, 20.0),
            ramp: ramp.clone(),
            extend: (true, false),
        },
        ShadingKind::Radial {
            start: Point::new(46.0, 16.0),
            start_radius: 3.0,
            end: Point::new(48.0, 16.0),
            end_radius: 14.0,
            ramp,
            extend: (false, true),
        },
    ];
    for (kind, (x, transform)) in kinds.into_iter().zip([
        (0.0, Transform::new(1.0, 0.2, 0.3, 1.0, 0.0, 0.0)),
        (32.0, Transform::IDENTITY),
    ]) {
        let mut path = Path::new();
        path.push(PathCommand::MoveTo(Point::new(x, 0.0)));
        for (px, py) in [(x + 32.0, 0.0), (x + 32.0, 32.0), (x, 32.0)] {
            path.push(PathCommand::LineTo(Point::new(px, py)));
        }
        path.push(PathCommand::Close);
        list.push(Command::Fill {
            path: Arc::new(path),
            transform: Transform::IDENTITY,
            fill_rule: FillRule::NonZero,
            paint: Paint::Shading(Arc::new(Shading {
                kind: Arc::new(kind),
                transform,
                background: None,
                anti_alias: false,
            })),
            clip: None,
            mask: None,
            blend: BlendMode::Normal,
        });
    }
    let target = TargetSpec::for_page(&list, 1.0, 1 << 20).expect("a small page has a target");
    let written = xps::write(
        &[PageToWrite {
            list: &list,
            target,
            glyphs: &[],
            tiled_fills: &[],
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options::default(),
    )
    .expect("the page writes");
    assert!(
        written.fallbacks.is_empty(),
        "the seed's gradients are brushes"
    );
    written.package
}

/// A page of one 16 × 8 image passed through as a JPEG part.
fn jpeg_seed() -> Vec<u8> {
    pdf_sandbox::set_isolation(pdf_sandbox::Isolation::InProcess);
    let ramp: Vec<u8> = (0..=255_u8).chain(0..128).collect();
    let codestream = pdf_sandbox::encode_dct(
        &ramp,
        pdf_sandbox::DctParameters {
            width: 16,
            height: 8,
            components: pdf_sandbox::DctComponents::Rgb,
            quality: 90,
        },
    )
    .expect("the encoder writes a ramp");
    let pdf_sandbox::Decoded::Jpeg(decoded) = pdf_sandbox::decode(&pdf_sandbox::Request::Jpeg {
        data: &codestream,
        colour_transform: None,
        output: pdf_sandbox::JpegOutput::Raster,
        alone: true,
    })
    .expect("the decoder reads what the encoder wrote") else {
        unreachable!("a JPEG request is answered with a frame");
    };
    let samples = Arc::new(decoded.samples);
    let mut list = DisplayList::new(Size::new(100.0, 50.0));
    list.push(Command::Image {
        image: ImageSource::Decoded(Image {
            width: 16,
            height: 8,
            data: Arc::clone(&samples),
            interpolate: true,
            sample_alpha: SampleAlpha::Shape,
            layout: pdf_render::SampleLayout::Rgba,
        }),
        transform: Transform::new(80.0, 0.0, 0.0, 40.0, 10.0, 5.0),
        alpha: 1.0,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    let marks = [ImageMark {
        samples,
        codestream: codestream.into(),
    }];
    let target = TargetSpec::for_page(&list, 1.0, 1 << 20).expect("a small page has a target");
    let written = xps::write(
        &[PageToWrite {
            list: &list,
            target,
            glyphs: &[],
            tiled_fills: &[],
            images: &marks,
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options {
            jpeg_passthrough: true,
            native_colour: false,
            context_colour_in_runs: false,
            tiled_brush_in_runs: false,
            tiled_paths_as_brushes: false,
            raster: false,
            band_pixels: None,
        },
    )
    .expect("the page writes");
    assert_eq!(written.images.as_jpeg, 1, "the seed holds a JPEG part");
    written.package
}
