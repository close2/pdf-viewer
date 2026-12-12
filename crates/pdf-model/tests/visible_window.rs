//! A large raster the page's boundary shows a corner of is held as that corner (ISO 32000-2
//! §14.11.2.1, ADR 6757).
//!
//! `GHOSTSCRIPT-702872-0` shows 79 × 66 points of a 1428 × 2075-point map drawn as thirteen
//! stencil masks of 91 MB each, and held all thirteen until the page was dropped. The fixture is
//! the same shape at a size a test affords: three 10 240 × 8 192 stencil masks, each 83 886 080
//! bytes of coverage, on a page whose crop box is 16 points square. The stencils are placed at 1 024
//! points a side, so every edge below is exact in `f32`.

#![allow(
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    reason = "fixtures built by the test; one that does not build is a broken test"
)]

use std::fmt::Write as _;
use std::io::Write as _;
use std::time::Duration;

use crate::{counting_allocator, hostile_shapes};

use pdf_render::{Command, ImageSource, Rasterizer, TargetSpec};
use pdf_syntax::Document;
use render_cpu::CpuRasterizer;

/// The stencils' grid: 83 886 080 samples, a coverage byte each, past the 64 MiB a page's raster
/// cache keeps, so that nothing but the display list holds one.
const WIDTH: usize = 10_240;
const HEIGHT: usize = 8_192;

/// How many stencils the page draws, each its own object so that no two share a raster.
const STENCILS: usize = 3;

/// A page of `STENCILS` stencil masks wholly marked, each on the square `[8, 8]`–`[1032, 1032]`
/// of a 1 100-point page whose crop box is `[0, 0]`–`[16, 16]`.
fn page_of_stencils() -> Document {
    let mut packed = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    // §8.9.6.2: a stencil's sample 0 marks the page with the current colour unless `/Decode`
    // says otherwise, so every sample here paints.
    packed
        .write_all(&vec![0; WIDTH.div_ceil(8) * HEIGHT])
        .expect("a vector takes every byte");
    let packed = packed.finish().expect("the encoder finishes");
    let mut objects = Vec::new();
    let mut names = String::new();
    let mut content = String::new();
    for at in 0..STENCILS {
        let number = at + 1;
        objects.push(hostile_shapes::stream(
            &format!(
                "/Type /XObject /Subtype /Image /Width {WIDTH} /Height {HEIGHT} /ImageMask true \
                 /BitsPerComponent 1 /Filter /FlateDecode"
            ),
            &packed,
        ));
        write!(names, "/S{at} {number} 0 R ").expect("a String takes every write");
        writeln!(content, "q 1024 0 0 1024 8 8 cm /S{at} Do Q")
            .expect("a String takes every write");
    }
    let page = STENCILS + 1;
    objects.push(hostile_shapes::stream("", content.as_bytes()));
    objects.push(
        format!(
            "<< /Type /Page /Parent {} 0 R /MediaBox [0 0 1100 1100] /CropBox [0 0 16 16] \
             /Resources << /XObject << {names}>> >> /Contents {page} 0 R >>",
            page + 3
        )
        .into_bytes(),
    );
    objects.push(format!("<< /Type /Catalog /Pages {} 0 R >>", page + 3).into_bytes());
    objects.push(format!("<< /Type /Pages /Kids [{} 0 R] /Count 1 >>", page + 1).into_bytes());
    let root = u32::try_from(page + 2).expect("a handful of objects");
    Document::open(hostile_shapes::file(&objects, root, "")).expect("the fixture opens")
}

/// The page's first page's display list.
fn interpreted(document: &Document) -> pdf_model::Interpretation {
    let page = pdf_model::Pages::new(document)
        .get(0)
        .expect("the fixture has a page");
    pdf_model::interpret(document, &page)
}

/// The page holds one stencil's raster at a time, not three: the bound is one coverage, its
/// packed grid, the filter's output beside it and eight mebibytes for the file and the list.
/// Holding each whole until the page is dropped, as before ADR 6757, is three coverages, 252 MB.
#[test]
fn a_page_holds_what_its_boundary_shows_of_each_large_raster() {
    let raster = WIDTH * HEIGHT;
    let packed = WIDTH.div_ceil(8) * HEIGHT;
    let bound = raster + 2 * packed + (8 << 20);
    let document = page_of_stencils();
    let bounds = hostile_shapes::Bounds::new(Duration::from_secs(120), bound).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    );
    hostile_shapes::in_a_child(bounds, move || {
        let interpretation = interpreted(&document);
        assert!(
            interpretation.is_complete(),
            "{:?}",
            interpretation.unsupported
        );
        // Kept until here, as a viewer keeps a page it shows.
        drop(interpretation);
    })
    .assert_within_bounds();
}

/// What the list holds of each stencil is the window its crop box meets, and it draws the same
/// marks there: the stencil covers the page from `(8, 8)` up and right, so the crop box's
/// top-right quarter is painted and the rest is not.
#[test]
fn the_window_is_drawn_where_the_whole_lay() {
    let document = page_of_stencils();
    let interpretation = interpreted(&document);
    let list = &interpretation.display_list;
    let images: Vec<_> = list
        .commands()
        .iter()
        .filter_map(|command| match command {
            Command::Image {
                image: ImageSource::Decoded(image),
                ..
            } => Some((image.width, image.height)),
            _ => None,
        })
        .collect();
    // x in [0, 16] is u up to 8 / 1024, columns 0..80 of 10 240, and two more; y in [0, 16] is
    // v up to 8 / 1024, the bottom 64 rows of 8 192, and two more above them.
    assert_eq!(images, vec![(82, 66); STENCILS]);

    let target = TargetSpec::for_page(list, 1.0, 1 << 20).expect("a 16 x 16 target");
    let raster = CpuRasterizer::new()
        .rasterize(list, target)
        .expect("the page draws");
    let at = |x: u32, y: u32| {
        let from = ((y * raster.width + x) * 4) as usize;
        raster.data.get(from..from + 4).map(<[u8]>::to_vec)
    };
    // Device rows run down from the crop box's top, y = 16.
    assert_eq!(at(12, 4), Some(vec![0, 0, 0, 255]), "inside the stencil");
    assert_ne!(at(4, 4), at(12, 4), "left of it");
    assert_eq!(at(4, 4), at(12, 12), "left of it and below it alike");
}
