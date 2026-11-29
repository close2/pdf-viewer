//! How many operators a real page spends reading nested streams that keep nothing.
//!
//! The census behind `MAX_BARREN_OPERATIONS` (ADR 3929). A form, glyph description, tiling cell,
//! soft-mask group or appearance stream whose reading adds nothing to the display list or the
//! readback is charged the operators it dispatched, and past the bound a stream already found to
//! keep nothing is skipped; this prints what pages actually spend, so that the bound is a stated
//! multiple of a measured figure rather than a guess.
//!
//! ```sh
//! # the first `--pages` pages of each document (default 8), one line per page that spent any
//! find doc/pdf.js/test/pdfs corpus-cache -name '*.pdf' -print0 > list
//! cargo run --release -p pdf-model --example barren_work_census -- --pages 8 list
//! ```
//!
//! The figure is [`pdf_model::Interpretation::barren_operators`], the charge the interpreter makes
//! as it reads — so the number this prints and the number the bound is asked against are one.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::sync::Mutex;
use std::time::Instant;

use rayon::prelude::*;

use pdf_syntax::Document;

/// The largest charge seen, with its page.
#[derive(Debug, Default)]
struct Largest {
    barren: usize,
    operators: usize,
    millis: u128,
    where_: String,
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (pages_per_document, list) = match arguments.as_slice() {
        [flag, count, list] if flag == "--pages" => {
            (count.parse::<usize>().expect("a page count"), list)
        }
        [list] => (8, list),
        _ => panic!("usage: barren_work_census [--pages N] <NUL-separated list of PDFs>"),
    };
    let listed = std::fs::read_to_string(list).expect("a NUL-separated list");
    let paths: Vec<&str> = listed.split('\0').filter(|path| !path.is_empty()).collect();
    let largest = Mutex::new(Largest::default());
    let reached = Mutex::new(Vec::new());
    let pages_read = std::sync::atomic::AtomicUsize::new(0);
    // A walk of every document meets parsers' recursion far past what one page of a viewer does,
    // so each worker gets the stack a corpus walk needs rather than rayon's two mebibytes.
    let pool = rayon::ThreadPoolBuilder::new()
        .stack_size(64 << 20)
        .build()
        .expect("a thread pool");
    pool.install(|| {
        paths.par_iter().for_each(|path| {
            // `start` and `done` let a driver that restarts the walk after a document exhausts the
            // walk's memory skip what was read and name what was in flight.
            println!("start\t{path}");
            let Ok(bytes) = std::fs::read(path) else {
                return;
            };
            let Ok(document) = Document::open(bytes) else {
                return;
            };
            let pages = pdf_model::Pages::new(&document);
            for index in 0..pages.len().min(pages_per_document) {
                let Some(page) = pages.get(index) else {
                    continue;
                };
                let started = Instant::now();
                let interpretation = pdf_model::interpret(&document, &page);
                let millis = started.elapsed().as_millis();
                pages_read.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let barren = interpretation.barren_operators;
                if barren == 0 {
                    continue;
                }
                let where_ = format!("{path} page {}", index.saturating_add(1));
                println!("{barren}\t{}\t{millis}\t{where_}", interpretation.operators);
                if interpretation.unsupported.iter().any(|item| {
                    matches!(
                        item,
                        pdf_model::Unsupported::LimitReached {
                            limit: "MAX_BARREN_OPERATIONS"
                        }
                    )
                }) {
                    reached.lock().unwrap().push(where_.clone());
                }
                let mut most = largest.lock().unwrap();
                if barren > most.barren {
                    *most = Largest {
                        barren,
                        operators: interpretation.operators,
                        millis,
                        where_,
                    };
                }
            }
            println!("done\t{path}");
        });
    });
    eprintln!(
        "{} documents listed, {} pages read",
        paths.len(),
        pages_read.into_inner()
    );
    let largest = largest.into_inner().unwrap();
    eprintln!(
        "largest charge: {} of {} operators, {} ms, {}",
        largest.barren, largest.operators, largest.millis, largest.where_
    );
    eprintln!(
        "pages reaching MAX_BARREN_OPERATIONS: {:?}",
        reached.into_inner().unwrap()
    );
}
