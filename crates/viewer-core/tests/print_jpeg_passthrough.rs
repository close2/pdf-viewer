//! The opt-in JPEG passthrough over a whole print (ADR 4493; the owner's `A1835`): a page's
//! `DCTDecode` image (ISO 32000-2 §7.4.8) interpreted for paper, its codestream named in the side
//! table (`pdf_render::ImageMark`), and the print job writing the codestream itself only where the
//! dictionary leaves the samples what the bare codestream decodes to.
//!
//! Each expected value follows from the clause the dictionary entry is read under: `DeviceRGB` and
//! `DeviceGray` with §8.9.5.2's default `/Decode` are the frame's samples; `[1 0 1 0 1 0]` inverts
//! every component, so the oracle's samples are not the codestream's; and an image without
//! §8.9.5.3's `/Interpolate true` drawn larger than its grid is §10.7.4's pixel centres (ADR 4470).
#![expect(
    clippy::expect_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly, and the \
              offsets below are the small integers this file wrote"
)]

use std::io::Write as _;

use pdf_render::Rasterizer as _;
use print_job::xps::{ImageAsPng, Options, PageToWrite};
use render_cpu::CpuRasterizer;
use viewer_core::{
    Answer, Command, DocumentId, Event, PrintPage, Printing, Query, Rendered, Sheet, Viewer,
};

/// A 64 × 48 JPEG of `channels` components from the sandbox's encoder.
fn jpeg(channels: u32) -> Vec<u8> {
    let samples: Vec<u8> = (0..48_u32)
        .flat_map(|y| {
            (0..64_u32).flat_map(move |x| {
                (0..channels).map(move |c| {
                    u8::try_from((x * 3 + y * 2 + c * 40) % 256).expect("taken modulo 256")
                })
            })
        })
        .collect();
    pdf_sandbox::encode_dct(
        &samples,
        pdf_sandbox::DctParameters {
            width: 64,
            height: 48,
            components: if channels == 1 {
                pdf_sandbox::DctComponents::Gray
            } else {
                pdf_sandbox::DctComponents::Rgb
            },
            quality: 90,
        },
    )
    .expect("the encoder writes a ramp")
}

/// A one-page document drawing the JPEG over 150 × 112.5 points, its image dictionary `entries`.
fn document(codestream: &[u8], entries: &str) -> Vec<u8> {
    let content = b"q 150 0 0 112.5 50 50 cm /Im Do Q";
    let mut objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 300] \
           /Resources << /XObject << /Im 5 0 R >> >> /Contents 4 0 R >>"
            .to_vec(),
    ];
    let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
    stream.extend_from_slice(content);
    stream.extend_from_slice(b"\nendstream");
    objects.push(stream);
    let mut image = format!(
        "<< /Type /XObject /Subtype /Image /Width 64 /Height 48 /BitsPerComponent 8 \
         /Filter /DCTDecode {entries} /Length {} >>\nstream\n",
        codestream.len()
    )
    .into_bytes();
    image.extend_from_slice(codestream);
    image.extend_from_slice(b"\nendstream");
    objects.push(image);
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = writeln!(out, "{} 0 obj", index + 1);
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    let size = objects.len() + 1;
    let _ = write!(out, "xref\n0 {size}\n0000000000 65535 f \n");
    for offset in offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    );
    out
}

/// Page one of `bytes`, interpreted for paper at 300 dpi.
fn printed(bytes: Vec<u8>) -> Box<PrintPage> {
    let mut viewer = Viewer::new(400, 400, 1.0);
    let events: Vec<Event> = viewer
        .handle(Command::Open {
            id: DocumentId(1),
            bytes: bytes.into(),
            password: None,
            fragment: None,
        })
        .collect();
    settle(&mut viewer, events);
    let events: Vec<Event> = viewer
        .handle(Command::Print(Printing::Start(Sheet {
            media: Some([0.0, 0.0, 595.0, 842.0]),
            scale: 300.0 / 72.0,
            page_scale: 1.0,
        })))
        .collect();
    settle(&mut viewer, events);
    match viewer.query(Query::PrintPage(0)) {
        Answer::PrintPage(page) => page,
        _ => panic!("a job is running, so page one prints"),
    }
}

fn settle(viewer: &mut Viewer, events: Vec<Event>) {
    for event in events {
        let Event::NeedsRender(request) = event else {
            continue;
        };
        let raster = CpuRasterizer::new()
            .rasterize(&request.list, request.target)
            .expect("the CPU backend draws this page");
        let more: Vec<Event> = viewer
            .handle(Command::RenderReady {
                token: request.token,
                rendered: Rendered::Raster(raster),
            })
            .collect();
        settle(viewer, more);
    }
}

/// The page written with the passthrough asked for, read back within ADR 4448's bound: how many
/// images went as JPEG, and why the rest did not.
fn passed(page: &PrintPage) -> (usize, Vec<(usize, ImageAsPng, usize)>) {
    let target = page
        .target
        .expect("a 300 × 300 page fits the job's resolution");
    let written = print_job::xps::write(
        &[PageToWrite {
            list: &page.list,
            target,
            glyphs: &page.glyphs,
            tiled_fills: &page.tiled_fills,
            images: &page.images,
            colours: &[],
        }],
        &print_job::ticket::Ticket::default(),
        &Options {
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
    let read = print_job::xps::read(&written.package, &print_job::xps::Limits::default())
        .expect("the package reads back");
    let compared =
        print_job::check::read_back(&page.list, &read[0], target).expect("both pages draw");
    assert!(
        compared.max_difference <= print_job::check::LEVEL_BOUND,
        "{compared:?}"
    );
    (written.images.as_jpeg, written.images.as_png)
}

#[test]
fn a_device_rgb_or_gray_jpeg_with_the_default_decode_passes_through() {
    for (channels, space) in [(3, "/DeviceRGB"), (1, "/DeviceGray")] {
        let page = printed(document(
            &jpeg(channels),
            &format!("/ColorSpace {space} /Interpolate true"),
        ));
        assert_eq!(
            page.images.len(),
            1,
            "the print interpretation names the codestream"
        );
        assert_eq!(passed(&page), (1, vec![]), "{space}");
    }
}

#[test]
fn a_decode_array_or_an_unsmoothed_enlargement_keeps_the_image_png() {
    let inverted = printed(document(
        &jpeg(3),
        "/ColorSpace /DeviceRGB /Interpolate true /Decode [1 0 1 0 1 0]",
    ));
    assert_eq!(
        passed(&inverted),
        (0, vec![(0, ImageAsPng::NotTheOraclesSamples, 1)])
    );
    let unsmoothed = printed(document(&jpeg(3), "/ColorSpace /DeviceRGB"));
    assert_eq!(
        passed(&unsmoothed),
        (0, vec![(0, ImageAsPng::ByCentres, 1)])
    );
}
