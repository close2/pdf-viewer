//! What a generated page one of an XFA form costs: the merge, the layout and the conversion into
//! the display list, each timed alone (A1607's "page one pays", ADR 4294, `doc/todo/78` section 6).
//!
//! ```sh
//! cargo build --release -p pdf-model --example xfa_page_one_cost
//! <target>/release/examples/xfa_page_one_cost [runs] < paths
//! ```
//!
//! Each document is read and opened once; then each stage runs `runs` times (nine where none is
//! given) after a first run, and the first, the fastest and the median of the rest are printed in
//! milliseconds. The timings are warm: the file was read before any clock started, as the first
//! table of `doc/todo/78` section 6 is. *Merge* is `xfa::merged_with_template`: the packets
//! decoded and parsed, the template read, the data merged. *Layout* is `xfa_form::layout::lay_out`
//! with `/AcroForm /DR`'s fonts as the measure, read afresh in every run so that each pays the
//! fonts' reading and loading as page one does; the first run of the first document is also the
//! process's first font load. *Convert* is `xfa::generated::generated`, the tree into the display list. The last
//! columns are what the layout placed and declined, the glyphs the list holds, the characters of
//! every `draw`'s text in the whole template (what a page one could at most set of fixed text, so
//! that the conversion's cost per glyph prices a page the flowed slices will lay out) and the
//! typefaces `/DR` did not supply. What the layout declined, and each face page one asked for with
//! its load's time in a fresh set of fonts, are written to standard error.

#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "an example whose entire output is a measurement"
)]

use std::io::BufRead as _;
use std::time::Instant;

use pdf_model::xfa::form_fonts::FormFonts;
use pdf_model::xfa::{generated, merged_with_template};
use pdf_syntax::Document;

/// The first of `runs + 1` timings of `stage`, then the fastest and the median of the rest, in
/// milliseconds: the first is the process's first, which pays what a process keeps once loaded.
fn timed(runs: usize, mut stage: impl FnMut()) -> (f64, f64, f64) {
    let mut times: Vec<f64> = (0..=runs)
        .map(|_| {
            let start = Instant::now();
            stage();
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    let first = times.remove(0);
    times.sort_by(f64::total_cmp);
    let fastest = times.first().copied().unwrap_or_default();
    let median = times.get(times.len() / 2).copied().unwrap_or_default();
    (first, fastest, median)
}

/// Writes to standard error each face page one asked for, the default Courier among them, with
/// its load's time and its first character lookup's in a fresh set of fonts.
fn probe_faces(path: &str, document: &Document, layout: &xfa_form::layout::Layout) {
    let mut asked: Vec<xfa_form::template::Font> = vec![xfa_form::template::Font::default()];
    for run in layout
        .pages
        .iter()
        .flat_map(|page| &page.nodes)
        .flat_map(|node| &node.text)
    {
        if !asked.contains(&run.font) {
            asked.push(run.font.clone());
        }
    }
    for font in &asked {
        let fresh = FormFonts::new(document);
        let start = Instant::now();
        let face = fresh.face(font);
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        let start = Instant::now();
        let coded = face
            .as_ref()
            .map(|face| face.font.code_for('A').is_some())
            .ok();
        let first_code = start.elapsed().as_secs_f64() * 1000.0;
        let source = face.map_or_else(|refused| refused, |face| format!("{:?}", face.source));
        eprintln!(
            "{path}: face {} bold={} italic={}: load {elapsed:.3} ms, first code {first_code:.3} \
             ms ({coded:?}), {source}",
            font.typeface, font.bold, font.italic
        );
    }
}

/// A template font as a person reads it: its typeface and its style.
fn named(font: &xfa_form::template::Font) -> String {
    let bold = if font.bold { " bold" } else { "" };
    let italic = if font.italic { " italic" } else { "" };
    format!("{}{bold}{italic}", font.typeface)
}

fn main() {
    let runs = std::env::args()
        .nth(1)
        .and_then(|runs| runs.parse().ok())
        .unwrap_or(9_usize)
        .max(1);
    println!(
        "path\tmerge ms (first/fastest/median)\tlayout ms\tconvert ms\tnodes\tdeclined\tglyphs\tdraw chars\tunsupplied"
    );
    for path in std::io::stdin().lock().lines().map_while(Result::ok) {
        let Ok(bytes) = std::fs::read(&path) else {
            eprintln!("{path}: unreadable");
            continue;
        };
        let Ok(document) = Document::open(bytes) else {
            eprintln!("{path}: does not open");
            continue;
        };
        let Some(Ok((template, form, locales))) = merged_with_template(&document) else {
            eprintln!("{path}: no merge");
            continue;
        };
        let merge = timed(runs, || {
            drop(merged_with_template(&document));
        });
        let laid = timed(runs, || {
            let fonts = FormFonts::new(&document);
            drop(xfa_form::layout::lay_out(
                &template, &form, &locales, &fonts,
            ));
        });
        let fonts = FormFonts::new(&document);
        let Ok(layout) = xfa_form::layout::lay_out(&template, &form, &locales, &fonts) else {
            eprintln!("{path}: the layout refused");
            continue;
        };
        let converted = timed(runs, || {
            drop(generated::generated(&layout, &fonts));
        });
        let (glyphs, unsupplied) = generated::generated(&layout, &fonts).map_or_else(
            |refused| (refused.to_string(), "-".to_owned()),
            |page| {
                let names: Vec<String> = page
                    .unsupplied
                    .iter()
                    .map(|unsupplied| named(&unsupplied.font))
                    .collect();
                (page.list.command_count().to_string(), names.join(", "))
            },
        );
        let nodes: usize = layout.pages.iter().map(|page| page.nodes.len()).sum();
        let draw_chars: usize = (0..)
            .map_while(|at| template.draw(at))
            .map(|draw| match &draw.content {
                xfa_form::template::Fixed::Text(text) => text.chars().count(),
                _ => 0,
            })
            .sum();
        probe_faces(&path, &document, &layout);
        for remark in &layout.declined {
            eprintln!("{path}: declined {}: {}", remark.object, remark.what);
        }
        println!(
            "{path}\t{:.3}/{:.3}/{:.3}\t{:.3}/{:.3}/{:.3}\t{:.3}/{:.3}/{:.3}\t{nodes}\t{}\t{glyphs}\t{draw_chars}\t{unsupplied}",
            merge.0,
            merge.1,
            merge.2,
            laid.0,
            laid.1,
            laid.2,
            converted.0,
            converted.1,
            converted.2,
            layout.declined.len()
        );
    }
}
