//! A first page whose list already says it will composite past `render_cpu`'s bound on one draw is
//! refused before it draws, and the heaviest page that finishes under that bound is not refused
//! (ADR 5462), and a page whose heaviest marks its draw refuses is not charged for them (ADR 5509).
//!
//! # What the expected values come from
//!
//! ISO 32000-2 §C.1 is informative: a processor has practical limits, and a computation past one is
//! an error. The bound is this project's (ADR 5405), so what these tests hold is two properties of
//! its demand, not a value of the standard's: the demand is a number of pixels the draw cannot come
//! in under, so a page it refuses is one the spend would refuse after spending it, and a page the
//! spend lets finish is one it does not refuse. Both pages are the census's: the witness, whose
//! sheet-wide strokes the spend refused only after near fifty minutes, and
//! `GHOSTSCRIPT-695040-0.zip-37.pdf`, the heaviest page that finishes (22.15 G in 142 s at 1:1, ADR
//! 5509's census).

use std::path::Path;
use std::time::Instant;

use pdf_render::{DisplayList, Rasterizer as _, TargetSpec};
use render_cpu::{CpuRasterError, CpuRasterizer};

/// The first page of a document of this machine's crawl, at 1:1, or `None` where the crawl does
/// not hold it.
#[expect(
    clippy::expect_used,
    reason = "a test's fixture: a census document that no longer opens should stop the test loudly"
)]
fn first_page(relative: &str) -> Option<(DisplayList, TargetSpec)> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus-cache/tika-issue-tracker/batch2/GHOSTSCRIPT")
        .join(relative);
    let Ok(bytes) = std::fs::read(&path) else {
        println!("skipped: {} is not in this machine's crawl", path.display());
        return None;
    };
    let document = pdf_syntax::Document::open(bytes).expect("the census's document opens");
    let pages = pdf_model::Pages::new(&document);
    let page = pages.get(0).expect("a first page");
    let view = pdf_model::view::ViewState::of(&document);
    let list = pdf_model::content::interpret_with(&document, &page, &view).display_list;
    let target = TargetSpec::for_page(&list, 1.0, 1 << 34).expect("a target at 1:1");
    Some((list, target))
}

/// The witness's 25 610 strokes each cover the sheet, which the list says before a pixel is
/// composited: the draw is refused by its demand, having spent nothing.
#[test]
fn the_witness_is_refused_before_it_draws() {
    let Some((list, target)) = first_page("GHOSTSCRIPT-695040-0.zip-99.pdf") else {
        return;
    };
    let mut rasterizer = CpuRasterizer::new();
    let started = Instant::now();
    let drawn = rasterizer.rasterize(&list, target);
    println!("refused in {:?}", started.elapsed());
    match drawn {
        Err(CpuRasterError::CompositedDemand { demanded, limit }) => {
            assert!(demanded > limit, "{demanded} is not past {limit}");
        }
        other => panic!("expected the demand's refusal, got {other:?}"),
    }
    assert_eq!(
        rasterizer.composited(),
        0,
        "the refused draw composited pixels"
    );
}

/// The heaviest page of the census that finishes under the bound is one its demand lets draw.
#[test]
fn the_heaviest_page_that_finishes_is_not_refused() {
    let Some((list, target)) = first_page("GHOSTSCRIPT-695040-0.zip-37.pdf") else {
        return;
    };
    let rasterizer = CpuRasterizer::new();
    let least = rasterizer.least_composited(&list, target);
    println!("demand {least} of {}", rasterizer.composited_limit());
    assert!(
        least <= rasterizer.composited_limit(),
        "the demand {least} refuses a page that finishes under {}",
        rasterizer.composited_limit()
    );
}

/// `GHOSTSCRIPT-695040-0.zip-19.pdf` places 49 696 marks by a matrix that is not finite, which
/// ISO 32000-2 §8.3.4 NOTE 3 refuses before any geometry; they composite nothing, so they are
/// charged nothing, and the page is drawn under the bound rather than refused at a sheet a mark
/// (ADR 5509).
#[test]
fn a_page_of_marks_refused_for_their_matrix_is_drawn() {
    let Some((list, target)) = first_page("GHOSTSCRIPT-695040-0.zip-19.pdf") else {
        return;
    };
    let mut rasterizer = CpuRasterizer::new();
    let least = rasterizer.least_composited(&list, target);
    let drawn = rasterizer.rasterize(&list, target);
    println!(
        "demand {least}, spent {} of {}",
        rasterizer.composited(),
        rasterizer.composited_limit()
    );
    assert!(drawn.is_ok(), "refused: {:?}", drawn.err());
    assert!(least <= rasterizer.composited());
}
