//! Check 3's Windows half (ADR 4428 point 2, ADR 4528): a document and the PDF that "Microsoft
//! Print to PDF" made of `quorra-print`'s job, both read by this tree, compared.
//!
//! ```text
//! cargo run -p print-windows --example printed_check -- <original.pdf> <printed.pdf> [COPIES [TEXT]]
//! ```
//!
//! `COPIES` is the count the job printed, which its report's `copies:` line states — 1 where the
//! queue's default stood, as it does for a silent job whatever the document's Table 147
//! `/NumCopies` asks (ADR 4546). Each copy is the original's pages again, so the printed PDF holds
//! that many times as many; a document's `/NumCopies` printed by a job that was not given it is a failure
//! here, not a pass.
//!
//! `TEXT`, where given, is a line the original sets, which the printed page's text must hold,
//! white space aside: text the package wrote as glyph runs that the print kept as text (ADR 4746).
//!
//! Prints each figure, and exits 1 naming each failure: a page count other than the copies of the
//! original's, a page size more than a point from the original's, a text field value the original
//! printed and the printed page's text lacks, a `TEXT` it lacks, an image on the printed page where the package held none, structural
//! similarity at 72 dpi below [`SIMILAR`], or a marked fill (an `ICCBased` colour, or a `DeviceCMYK`
//! one under its output intent's profile) whose centre printed more than [`COLOUR_BOUND`] levels
//! from the original's.
#![expect(
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    reason = "a CI step: a document that does not open stops it loudly, and its figures are its \
              output"
)]

use pdf_render::Rasterizer as _;
use render_cpu::CpuRasterizer;
use viewer_core::{
    Answer, Command, DocumentId, Event, PrintPage, Printing, Query, Rendered, Sheet, Viewer,
};

/// The overall structural similarity a printed page must reach. A bound chosen as evidence, not
/// derived: the page was drawn by Windows' XPS consumer and its PDF driver, then by this tree, and
/// ADR 4428 makes a disagreement a question about the consumer (ADR 4528 point 3).
const SIMILAR: f64 = 0.9;

/// How far, in eight-bit levels, a printed marked fill's centre may be from the original's in
/// any channel. Evidence, not derived, as [`SIMILAR`] is: under `--native-colour` the colour was
/// converted by the consumer's colour management from the document's own profile, which this tree
/// does not control (ADR 4626).
const COLOUR_BOUND: u8 = 8;

/// What one document gives the check: its first page under the print intent at 72 dpi, its page
/// count, and its first page's text.
struct Read {
    page: Box<PrintPage>,
    pages: usize,
    text: String,
}

fn read(path: &str) -> Read {
    let bytes = std::fs::read(path).expect("the file reads");
    let mut viewer = Viewer::new(800, 800, 1.0);
    let events: Vec<Event> = viewer
        .handle(Command::Open {
            id: DocumentId(1),
            bytes: bytes.into(),
            password: None,
            fragment: None,
        })
        .collect();
    settle(&mut viewer, events);
    let text = match viewer.query(Query::Text) {
        Answer::Text(pages) => pages
            .iter()
            .filter(|page| page.page == 0)
            .map(|page| page.text.to_owned())
            .collect(),
        _ => String::new(),
    };
    let events: Vec<Event> = viewer
        .handle(Command::Print(Printing::Start(Sheet {
            media: None,
            scale: 1.0,
            page_scale: 1.0,
        })))
        .collect();
    let pages = events
        .iter()
        .find_map(|event| match event {
            Event::Printing { pages, .. } => Some(*pages),
            _ => None,
        })
        .expect("the print job starts");
    settle(&mut viewer, events);
    let Answer::PrintPage(page) = viewer.query(Query::PrintPage(0)) else {
        panic!("{path}: the first page does not print");
    };
    Read { page, pages, text }
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: printed_check <original.pdf> <printed.pdf> [COPIES [TEXT]]";
    let (original, printed, rest) = match arguments.as_slice() {
        [original, printed, rest @ ..] if rest.len() <= 2 => (original, printed, rest),
        _ => panic!("{usage}"),
    };
    let copies = rest.first().map_or(1, |copies| {
        copies
            .parse::<usize>()
            .ok()
            .filter(|copies| *copies > 0)
            .expect("COPIES is a whole number of at least one")
    });
    let line = rest.get(1);
    let original = read(original);
    let printed = read(printed);
    let mut failures = Vec::new();
    let expected = original.pages.saturating_mul(copies);
    println!(
        "pages: {} (expected {expected}: {copies} copies of {})",
        printed.pages, original.pages
    );
    if printed.pages != expected {
        failures.push(format!("{} pages printed of {expected}", printed.pages));
    }
    let size = |read: &Read| {
        read.page
            .target
            .map_or((0, 0), |target| (target.width, target.height))
    };
    let (want, got) = (size(&original), size(&printed));
    println!("size at 72 dpi: original {want:?}, printed {got:?}");
    if want.0.abs_diff(got.0) > 1 || want.1.abs_diff(got.1) > 1 {
        failures.push(format!("the page is {got:?} points, not {want:?}"));
    }
    let compact = |text: &str| -> String { text.chars().filter(|c| !c.is_whitespace()).collect() };
    let text = compact(&printed.text);
    println!("printed text: {:?}", printed.text);
    if let Some(line) = line {
        let found = text.contains(&compact(line));
        println!("line {line:?} found {found}");
        if !found {
            failures.push(format!("the line {line:?} is not in the printed text"));
        }
    }
    for field in &original.page.fields {
        if field.is_text && !field.printed.is_empty() {
            let found = text.contains(&compact(&field.printed));
            println!("field {:?}: {:?} found {found}", field.field, field.printed);
            if !found {
                failures.push(format!(
                    "field {:?}'s {:?} is not in the printed text",
                    field.field, field.printed
                ));
            }
        }
    }
    println!("images on the printed page: {}", printed.page.images.len());
    if !printed.page.images.is_empty() {
        failures.push("an image was printed where the package held none".to_owned());
    }
    match (original.page.target, printed.page.target) {
        (Some(target), Some(right)) if want == got => {
            let left = CpuRasterizer::new()
                .rasterize(&original.page.list, target)
                .expect("the original draws");
            let right = CpuRasterizer::new()
                .rasterize(&printed.page.list, right)
                .expect("the printed page draws");
            let compared = raster_compare::compare(&left, &right).expect("same size");
            println!("{compared:?}");
            if compared.structural_similarity < SIMILAR {
                failures.push(format!(
                    "structural similarity {:.3} is below {SIMILAR}",
                    compared.structural_similarity
                ));
            }
            failures.extend(colours_kept(&original.page, target, &left, &right));
        }
        _ => failures.push("the pages could not be compared pixel for pixel".to_owned()),
    }
    for failure in &failures {
        println!("FAILED: {failure}");
    }
    if !failures.is_empty() {
        std::process::exit(1);
    }
    println!("check 3's Windows half holds");
}

/// Each fill the original's print interpretation marked (ADR 4618), read at its centre
/// on both drawings: printed and compared, and a failure past [`COLOUR_BOUND`].
fn colours_kept(
    original: &PrintPage,
    target: pdf_render::TargetSpec,
    left: &pdf_render::Raster,
    right: &pdf_render::Raster,
) -> Vec<String> {
    let mut failures = Vec::new();
    for mark in original.colours.iter().filter(|mark| !mark.stroke) {
        let Some(bounds) = mark.path.bounds(mark.transform.then(target.transform)) else {
            continue;
        };
        let centre = |low: f32, high: f32| {
            // A pixel index inside a page this example drew: finite and non-negative.
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "the centre of a box on a raster of at most a page's pixels"
            )]
            let at = f32::midpoint(low, high).max(0.0) as usize;
            at
        };
        let (x, y) = (
            centre(bounds.min.x, bounds.max.x),
            centre(bounds.min.y, bounds.max.y),
        );
        let pixel = |raster: &pdf_render::Raster| -> Option<[u8; 3]> {
            let width = usize::try_from(raster.width).ok()?;
            let at = y.checked_mul(width)?.checked_add(x)?.checked_mul(4)?;
            raster.data.get(at..at.checked_add(3)?)?.try_into().ok()
        };
        let (Some(want), Some(got)) = (pixel(left), pixel(right)) else {
            failures.push(format!("the marked fill at ({x}, {y}) is off the page"));
            continue;
        };
        let worst = want
            .iter()
            .zip(got)
            .map(|(want, got)| want.abs_diff(got))
            .max()
            .unwrap_or(0);
        println!(
            "marked fill {:?} at ({x}, {y}): original {want:?}, printed {got:?}",
            mark.components
        );
        if worst > COLOUR_BOUND {
            failures.push(format!(
                "the marked fill {:?} printed {got:?} for {want:?}, past {COLOUR_BOUND} levels",
                mark.components
            ));
        }
    }
    failures
}

/// Answers whatever renders the events asked for, so that the viewer holds a frame.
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
