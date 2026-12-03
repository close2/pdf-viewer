//! ISO 32000-2 §13.2.4.2's form `XObject` media clip on the page: while one plays in a screen
//! annotation's rectangle, the page renderer draws the form there, fitted by Table 291's `/F`, over
//! Table 294's `/B` (ADR 4179), drawn on the CPU path.
//!
//! Table 285: "If D references a form `XObject`, the associated player is implicitly the interactive
//! PDF processor, and the form `XObject` shall be rendered as if it were any other data type."
#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "the controlled fixtures should fail loudly if malformed or indexed incorrectly"
)]

use std::sync::Arc;

use pdf_model::media::{Background, Fit, FormInRect};
use pdf_model::optional_content::Purpose;
use pdf_model::view::ViewState;
use pdf_render::{Rasterizer, TargetSpec};
use pdf_syntax::{Document, Object, ObjectId};
use render_cpu::CpuRasterizer;

/// A 100 × 100 page whose screen annotation (object 5) at `[10 10 90 90]` shows an appearance
/// filled pure green, and object 7, a 20 × 10 form `XObject` filled pure red — the clip.
fn screen_page() -> Vec<u8> {
    let appearance = "0 1 0 rg 0 0 80 80 re f";
    let clip = "1 0 0 rg 0 0 20 10 re f";
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Resources << >> /Contents 4 0 R \
         /Annots [5 0 R] >>"
            .to_owned(),
        "<< /Length 0 >>\nstream\n\nendstream".to_owned(),
        "<< /Type /Annot /Subtype /Screen /Rect [10 10 90 90] /AP << /N 6 0 R >> >>".to_owned(),
        format!(
            "<< /Type /XObject /Subtype /Form /BBox [0 0 80 80] /Length {} >>\nstream\n\
             {appearance}\nendstream",
            appearance.len()
        ),
        format!(
            "<< /Type /XObject /Subtype /Form /BBox [0 0 20 10] /Length {} >>\nstream\n\
             {clip}\nendstream",
            clip.len()
        ),
    ];
    let mut output = b"%PDF-2.0\n".to_vec();
    let mut offsets = Vec::new();
    for (number, object) in (1_usize..).zip(&objects) {
        offsets.push(output.len());
        output.extend_from_slice(format!("{number} 0 obj\n{object}\nendobj\n").as_bytes());
    }
    let xref = output.len();
    let size = offsets.len() + 1;
    output.extend_from_slice(format!("xref\n0 {size}\n0000000000 65535 f \n").as_bytes());
    for offset in offsets {
        output.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    output.extend_from_slice(
        format!("trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").as_bytes(),
    );
    output
}

/// The page drawn for `purpose` with the form clip playing under `fit` over a blue background, or
/// nothing playing; answers the pixel at each of `points`, in page space.
fn pixels(purpose: Purpose, fit: Option<Fit>, points: &[(u32, u32)]) -> Vec<[u8; 3]> {
    let document = Document::open(screen_page()).expect("the fixture parses");
    assert!(!document.was_recovered(), "the fixture's offsets are exact");
    let page = pdf_model::Pages::new(&document).get(0).expect("one page");
    let Object::Stream(form) = document.resolve(&Object::Reference(ObjectId::new(7, 0))) else {
        panic!("object 7 is the form");
    };
    let mut view = ViewState::of(&document);
    view.set_purpose(purpose);
    if let Some(fit) = fit {
        assert!(view.set_form_in(
            ObjectId::new(5, 0),
            Some(FormInRect {
                form: Arc::clone(&form),
                fit,
                background: Background {
                    colour: [0.0, 0.0, 1.0],
                    opacity: 1.0,
                },
            }),
        ));
    }
    let list = pdf_model::content::interpret_with(&document, &page, &view).display_list;
    let target = TargetSpec::for_page(&list, 1.0, 1 << 20).expect("bounded target");
    let raster = CpuRasterizer::new()
        .with_medium(pdf_render::Medium::NONE)
        .rasterize(&list, target)
        .expect("supported raster");
    points
        .iter()
        .map(|&(x, y)| {
            // Rows run down from the page's top, at one pixel per unit.
            let offset = (((100 - y) * raster.width + x) as usize) * 4;
            [
                raster.data[offset],
                raster.data[offset + 1],
                raster.data[offset + 2],
            ]
        })
        .collect()
}

const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];

/// Table 291's `/F` over the 80 × 80 rectangle: `0` ("displaying all media content") scales the
/// 20 × 10 form by 4 to the rectangle's width, 80 × 40 standing at its top, so the lower half is
/// Table 294's `/B`; `2` ("scaled independently so that the media and play rectangles are the
/// same") fills it; `4` ("shall not be scaled") leaves 20 × 10 at the top-left corner — the corner is ADR
/// 3553's choice, since Table 291 does not say where an unscaled form stands; `1` ("the
/// play rectangle is entirely filled") scales by 8 and is cut at the rectangle, so nothing spills
/// onto the page beside it, which stays as the page draws it. **The controls**: nothing playing shows the green appearance, and a
/// printed sheet plays nothing.
#[test]
fn the_form_is_drawn_in_the_rectangle_under_each_fit() {
    let upper = (50, 70);
    let lower = (50, 30);
    let corner = (15, 85);
    let beside = (95, 50);
    let [page] = pixels(Purpose::View, None, &[beside])[..] else {
        panic!("one point asked");
    };
    assert_eq!(pixels(Purpose::View, None, &[upper, lower]), [GREEN, GREEN]);
    assert_eq!(
        pixels(Purpose::View, Some(Fit::Meet), &[upper, lower, beside]),
        [RED, BLUE, page]
    );
    assert_eq!(
        pixels(Purpose::View, Some(Fit::PlayersDefault), &[upper, lower]),
        [RED, BLUE],
        "this player's default is meet (ADR 3553)"
    );
    assert_eq!(
        pixels(Purpose::View, Some(Fit::Fill), &[upper, lower]),
        [RED, RED]
    );
    assert_eq!(
        pixels(Purpose::View, Some(Fit::Hidden), &[corner, upper]),
        [RED, BLUE]
    );
    assert_eq!(
        pixels(Purpose::View, Some(Fit::Slice), &[upper, lower, beside]),
        [RED, RED, page]
    );
    assert_eq!(
        pixels(Purpose::Print, Some(Fit::Fill), &[upper]),
        pixels(Purpose::Print, None, &[upper]),
        "a printed sheet plays nothing"
    );
}
