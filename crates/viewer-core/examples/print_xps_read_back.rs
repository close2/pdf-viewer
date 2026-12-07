//! Check 3's read-back half over a document: every page printed under the print intent, written
//! as one XPS package, read back, and compared with the oracle (ADR 4428 point 1; RFC 0017 §6's
//! phase 2 measures section 2.2's samples with it).
//!
//! ```text
//! cargo run --release -p viewer-core --example print_xps_read_back -- <file.pdf> [dpi] [--jpeg-passthrough]
//! ```
//!
//! Prints the writer's own time in milliseconds (ADR 4571); one line a page — its fallbacks' area
//! and constructs, the read-back's largest channel difference, the oracle's inked pixels it lost,
//! and check 1 on the read-back's text (ADR 4422) — then the package's size in bytes, the fallback
//! area as a share of the document's pixels, and the glyphs written as runs and those that stayed
//! paths, by reason, and those the interpretation painted unmarked (ADR 4495). The resolution defaults to 300 dpi, the column RFC 0017 §2.3 prices
//! the raster routes at. `--jpeg-passthrough` asks the writer to pass `DCTDecode` codestreams
//! through where they qualify (ADR 4493), and the last line counts those that did and why the rest
//! did not.
#![expect(
    clippy::expect_used,
    clippy::print_stdout,
    clippy::cast_precision_loss,
    reason = "an instrument: a page that does not print or draw stops it loudly, its output is \
              its point, and its shares are figures for a reader"
)]

use pdf_render::Rasterizer as _;
use print_job::job::{Decision, Level, Loss, Mode};
use render_cpu::CpuRasterizer;
use viewer_core::{
    Answer, Command, DocumentId, Event, PrintPage, Printing, Query, Rendered, Sheet, Viewer,
};

/// The file, the resolution, the writer's options and the reader's level for losses
/// (`--restrictions off|warn|ask|on`, RFC 0017 §4.2) the command line names.
fn arguments() -> (String, f32, print_job::xps::Options, Option<Level>) {
    let (flags, arguments): (Vec<String>, Vec<String>) = std::env::args()
        .skip(1)
        .partition(|argument| argument.starts_with("--"));
    let options = print_job::xps::Options {
        jpeg_passthrough: flags.iter().any(|flag| flag == "--jpeg-passthrough"),
        native_colour: flags.iter().any(|flag| flag == "--native-colour"),
        context_colour_in_runs: false,
        tiled_brush_in_runs: false,
        raster: false,
        band_pixels: None,
    };
    let mut level = None;
    for flag in &flags {
        level = match flag.as_str() {
            "--jpeg-passthrough" | "--native-colour" => level,
            "--restrictions=off" => Some(Level::Off),
            "--restrictions=warn" => Some(Level::Warn),
            "--restrictions=ask" => Some(Level::Ask),
            "--restrictions=on" => Some(Level::On),
            _ => {
                eprintln!(
                    "the flags are --jpeg-passthrough and --restrictions=off|warn|ask|on: {flags:?}"
                );
                // RFC 0017 §4.2's status 2, usage.
                std::process::exit(2);
            }
        };
    }
    let dpi: f32 = arguments.get(1).map_or(300.0, |dpi| {
        dpi.parse().expect("a resolution in dots per inch")
    });
    let path = arguments.into_iter().next().expect(
        "usage: print_xps_read_back <file.pdf> [dpi] [--jpeg-passthrough] \
             [--restrictions=off|warn|ask|on]",
    );
    (path, dpi, options, level)
}

fn main() {
    let (path, dpi, options, level) = arguments();
    let bytes = std::fs::read(&path).expect("the file reads");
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
    let events: Vec<Event> = viewer
        .handle(Command::Print(Printing::Start(Sheet {
            media: None,
            scale: dpi / 72.0,
            page_scale: 1.0,
        })))
        .collect();
    settle(&mut viewer, events);
    let mut pages: Vec<Box<PrintPage>> = Vec::new();
    while let Answer::PrintPage(page) = viewer.query(Query::PrintPage(pages.len())) {
        pages.push(page);
    }
    refuse_a_loss(&pages, level);
    let to_write: Vec<print_job::xps::PageToWrite<'_>> = pages
        .iter()
        .map(|page| print_job::xps::PageToWrite {
            list: &page.list,
            target: page.target.expect("the page fits the job's resolution"),
            glyphs: &page.glyphs,
            tiled_fills: &page.tiled_fills,
            images: &page.images,
            colours: &page.colours,
        })
        .collect();
    let writing = std::time::Instant::now();
    let written = print_job::xps::write(&to_write, &print_job::ticket::Ticket::default(), &options)
        .expect("the job writes");
    // The writer's own time, apart from interpretation and the read-back (ADR 4571's measure).
    println!("write: {} ms", writing.elapsed().as_millis());
    let read = print_job::xps::read_pages(&written.package, &print_job::xps::Limits::default())
        .expect("the package reads back");
    let mut all_pixels = 0_u64;
    let mut fallback_pixels = 0_u64;
    for (index, (page, back)) in to_write.iter().zip(&read).enumerate() {
        let compared = print_job::check::read_back(page.list, &back.list, page.target)
            .expect("both pages draw");
        let fallbacks: Vec<_> = written
            .fallbacks
            .iter()
            .filter(|fallback| fallback.page == index)
            .collect();
        let area = fallbacks
            .iter()
            .fold(0_u64, |sum, fallback| sum.saturating_add(fallback.pixels));
        all_pixels = all_pixels.saturating_add(compared.pixels);
        fallback_pixels = fallback_pixels.saturating_add(area);
        let constructs: Vec<String> = fallbacks
            .iter()
            .map(|fallback| {
                let size = if fallback.whole_page {
                    "page"
                } else {
                    "region"
                };
                format!("{size}: {}", fallback.construct.row())
            })
            .collect();
        let fields = pages[index].fields.len();
        let text_lost = text_lost(&pages[index], back);
        println!(
            "page {}: fallback {area} px of {} ({:.1} %) {constructs:?}; read-back max {} \
             differing {} inked {} lost {}; fields checked {fields}, text lost {text_lost:?}",
            index.saturating_add(1),
            compared.pixels,
            100.0 * area as f64 / compared.pixels.max(1) as f64,
            compared.max_difference,
            compared.differing,
            compared.inked,
            compared.inked_lost,
        );
    }
    println!(
        "package {} bytes; fallback {:.2} % of {} px; {} pages; glyphs in runs {}, as paths {:?}",
        written.package.len(),
        100.0 * fallback_pixels as f64 / all_pixels.max(1) as f64,
        all_pixels,
        read.len(),
        written.glyphs.in_runs,
        written.glyphs.as_paths
    );
    unmarked_and_passed(&pages, &written, options);
}

/// ADR 4337 point 5: this job is silent, so a loss with no level stated refuses it whole, before
/// anything is written, with RFC 0017 §4.2's status; a stated level prints and says each loss.
fn refuse_a_loss(pages: &[Box<PrintPage>], level: Option<Level>) {
    let losses: Vec<Loss> = pages
        .iter()
        .flat_map(|page| {
            page.losses().into_iter().map(|sentence| Loss {
                page: page.page,
                sentence,
            })
        })
        .collect();
    match print_job::job::decide(losses, level, Mode::Silent) {
        Decision::Print { said, warned } => {
            for loss in &said {
                println!("printed with a loss ({level:?}): {}", loss.sentence);
            }
            if warned && !said.is_empty() {
                println!("{} losses printed at --restrictions=warn", said.len());
            }
        }
        Decision::Ask(losses) | Decision::Refuse(losses) => {
            for loss in &losses {
                println!("refused: {}", loss.sentence);
            }
            println!(
                "a silent job refuses a page missing a mark; --restrictions=warn prints it anyway"
            );
            std::process::exit(if level == Some(Level::On) { 4 } else { 5 });
        }
    }
}

/// The glyphs the interpretation painted unmarked (ADR 4495) and, where the job asked, the images
/// passed through and why the rest were not (ADR 4493).
fn unmarked_and_passed(
    pages: &[Box<PrintPage>],
    written: &print_job::xps::Written,
    options: print_job::xps::Options,
) {
    let unmarked = pages
        .iter()
        .fold(pdf_render::UnmarkedGlyphs::default(), |sum, page| {
            pdf_render::UnmarkedGlyphs {
                type3: sum.type3.saturating_add(page.unmarked_glyphs.type3),
                stroked: sum.stroked.saturating_add(page.unmarked_glyphs.stroked),
                clip_only: sum.clip_only.saturating_add(page.unmarked_glyphs.clip_only),
            }
        });
    println!(
        "glyphs unmarked: Type 3 {}, stroked {}, clip only {}",
        unmarked.type3, unmarked.stroked, unmarked.clip_only
    );
    if options.jpeg_passthrough {
        println!(
            "images as JPEG {}, as PNG {:?}",
            written.images.as_jpeg, written.images.as_png
        );
    }
    if options.native_colour {
        println!(
            "colours under their own profile {} ({} profiles), as sRGB {:?}",
            written.colours.native, written.colours.profiles, written.colours.as_srgb
        );
    }
}

/// Check 1 on the read-back (ADR 4481): each text field's printed text against the package's
/// glyph runs inside its widget's box.
fn text_lost(page: &PrintPage, back: &print_job::xps::ReadPage) -> Vec<print_job::check::TextLost> {
    let texts: Vec<print_job::check::FieldText<'_>> = page
        .fields
        .iter()
        .filter(|field| field.is_text)
        .map(|field| print_job::check::FieldText {
            name: &field.field,
            printed: &field.printed,
            area: field.area,
        })
        .collect();
    print_job::check::text_kept(&back.glyphs, &texts)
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
