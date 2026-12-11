//! One page through both of raster's coverage lanes, beside the CPU oracle.
//!
//! `tests/corpus.rs` runs one lane per invocation and writes an artefact only where that lane
//! differs, so a page that differs on **one** lane leaves no picture of the other — which is
//! exactly the population ADR 0413 is about: the two lanes' differing sets have the
//! same size and not the same members. This renders each named document's first page three
//! times — the oracle, `Coverage::Cpu`, `Coverage::Gpu` — prints all three pairwise
//! comparisons, and writes the three rasters so the side-by-side can be looked at.
//!
//! ```sh
//! cargo run --release -p render-raster --example lane_diff -- bug1743245 issue16500
//! ```
//!
//! With no arguments it takes the four documents that round diagnosed. An argument that names a
//! file (`/…/PDFBOX-4778-0.pdf`) is read from where it names rather than from pdf.js's corpus.
//!
//! **A refusal is an answer, and it is printed as one.** The oracle refuses a page past one of
//! its bounds — a path past `MOST_EDGES`, a draw past `COMPOSITED_LIMIT` — and a lane refuses a
//! frame past one of its own; either is printed with the time it took, and only the pairs that
//! both drew are compared. A probe that stopped at the oracle's refusal could not show what the
//! lanes do on the very pages the bounds were drawn for.
#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::print_stdout,
    reason = "a measurement example: the numbers on stdout are the point, and a missing corpus \
              document must stop the run rather than be reported as a lane's answer"
)]

use std::path::{Path, PathBuf};
use std::time::Instant;

use pdf_render::{Raster, Rasterizer, TargetSpec};
use pdf_syntax::Document;
use render_cpu::CpuRasterizer;
use render_raster::QuorraRasterizer;

/// The pages ADR 0413 named: two each lane differs on alone.
const DEFAULT: [&str; 4] = ["bug1743245", "issue21068", "bug1863910", "issue16500"];

fn main() {
    let wanted: Vec<String> = std::env::args().skip(1).collect();
    let stems: Vec<String> = if wanted.is_empty() {
        DEFAULT.iter().map(|s| (*s).to_owned()).collect()
    } else {
        wanted
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../doc/pdf.js/test/pdfs");
    for stem in &stems {
        let path = if Path::new(stem).is_file() {
            PathBuf::from(stem)
        } else {
            root.join(format!("{stem}.pdf"))
        };
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let bytes = std::fs::read(&path).expect("the corpus document");
        let document = Document::open(bytes).expect("opens");
        let pages = pdf_model::Pages::new(&document);
        let page = pages.get(0).expect("has a first page");
        let list = pdf_model::content::interpret(&document, &page).display_list;
        let target = TargetSpec::for_page(&list, 1.0, 64 << 20).unwrap();
        println!("{name}: {}x{}", target.width, target.height);
        let started = Instant::now();
        let cpu = CpuRasterizer::new().rasterize(&list, target);
        let cpu = answer("oracle", started, cpu);

        let mut lanes: Vec<(&str, Raster)> = Vec::new();
        for (lane, coverage) in [
            ("cpu-lane", raster_gpu::Coverage::Cpu),
            ("gpu-lane", raster_gpu::Coverage::Gpu),
        ] {
            // **The quantum stays off here, and it is no longer the gate's setting.** The only
            // variable this example may have is the coverage lane, and the glyph-phase quantum is
            // a second one — so it is held at the value that has none. `tests/corpus.rs` runs at
            // the shipped quantum since ADR 0498 and this line deliberately does not follow it.
            //
            // That divergence is worth naming rather than leaving to be discovered: the round
            // that wrote `QUORRA_FEEDBACK.md`'s lane-placement finding described its numbers as
            // the gate's, the raster team read the sentence instead of the line, and both trees
            // spent a section wondering whether those offsets were the quantum. They are not,
            // and this comment is why nobody should have to check again.
            let mut backend = QuorraRasterizer::with_options(&raster_gpu::Options {
                glyph_quantum: None,
                ..render_raster::options()
            })
            .expect("adapter");
            backend.set_coverage(coverage);
            let started = Instant::now();
            let ours = backend.rasterize(&list, target);
            let Some(ours) = answer(lane, started, ours) else {
                continue;
            };
            if let Some(cpu) = &cpu {
                print_comparison(&format!("oracle vs {lane}"), cpu, &ours);
            }
            lanes.push((lane, ours));
        }
        if let [(first, a), (second, b)] = lanes.as_slice() {
            print_comparison(&format!("{first} vs {second}"), a, b);
        }

        let out: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/tmp/raster-lanes")
            .join(&name);
        std::fs::create_dir_all(&out).unwrap();
        if let Some(cpu) = &cpu {
            write(&out.join("oracle.png"), cpu);
        }
        for (lane, raster) in &lanes {
            write(&out.join(format!("{lane}.png")), raster);
        }
    }
}

/// One rasteriser's answer, printed with the time it took: the raster where it drew, and the
/// refusal's own sentence where it did not.
fn answer<E: std::fmt::Display>(
    who: &str,
    started: Instant,
    answer: Result<Raster, E>,
) -> Option<Raster> {
    let seconds = started.elapsed().as_secs_f64();
    match answer {
        Ok(raster) => {
            println!("  {who}: drew in {seconds:.2} s");
            Some(raster)
        }
        Err(refusal) => {
            println!("  {who}: refused in {seconds:.2} s: {refusal}");
            None
        }
    }
}

/// One pair's comparison on a line.
fn print_comparison(pair: &str, a: &Raster, b: &Raster) {
    let c = raster_compare::compare(a, b).unwrap();
    println!(
        "  {pair}: mean {:.4} worst tile {:.2} at {:?} differing {:.4} ssim {:.5}",
        c.mean_error,
        c.worst_tile_error,
        c.worst_tile_at,
        c.differing_fraction,
        c.structural_similarity
    );
}

fn write(at: &Path, raster: &Raster) {
    let file = std::fs::File::create(at).unwrap();
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), raster.width, raster.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&raster.data)
        .unwrap();
}
