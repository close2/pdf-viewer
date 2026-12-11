//! How many nested content streams a real page enters: the measurement behind a headless host's
//! default allowance (ADR 6709).
//!
//! Every page of every `*.pdf` under the named directories is interpreted, and
//! `Interpretation::form_entries` — each form, glyph description, tiling cell, soft-mask group and
//! appearance stream, once per placement that read it — is collected. It prints the largest counts
//! with the page each was found on, and how many pages pass each power of ten. The allowance a
//! headless host states by default is set above the largest honest count with headroom, and the
//! ADR says by how much.
//!
//! A page is interpreted under an allowance of a hundred million, so that a fan-out in a corpus
//! ends rather than hanging the census; a page past it is printed as such and is not honest.
//!
//! ```sh
//! cargo run --release -p pdf-model --example form_entry_census -- doc/pdf.js/test/pdfs doc/corpora
//! ```
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::path::{Path, PathBuf};
/// The census's own ceiling, far past any figure it is measuring for.
const CENSUS_ALLOWANCE: u64 = 100_000_000;

fn walk(directory: &Path, into: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, into);
        } else if path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
        {
            into.push(path);
        }
    }
}

/// Each page's count, with where it was found.
fn census(path: &Path) -> Vec<(u64, String)> {
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    let Ok(document) = pdf_syntax::Document::open(bytes) else {
        return Vec::new();
    };
    let mut state = pdf_model::view::ViewState::of(&document);
    state.set_form_entry_allowance(Some(CENSUS_ALLOWANCE));
    let fonts = pdf_model::FontCache::new();
    let pages = pdf_model::Pages::new(&document);
    (0..pages.len())
        .filter_map(|index| {
            let page = pages.get(index)?;
            let interpretation =
                pdf_model::content::interpret_with_fonts(&document, &page, &state, &fonts);
            let past = interpretation.past_form_entry_allowance().is_some();
            Some((
                interpretation.form_entries,
                format!(
                    "{} page {}{}",
                    path.display(),
                    index.saturating_add(1),
                    if past {
                        " (past the census's ceiling)"
                    } else {
                        ""
                    }
                ),
            ))
        })
        .collect()
}

fn main() {
    let directories: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let mut files = Vec::new();
    for directory in &directories {
        walk(directory, &mut files);
    }
    files.sort();
    // Each document on a thread of the crate's own, never the global pool (ADR 3941); eight at
    // most, because a census shares the machine it runs on and its answer does not depend on how
    // many threads found it.
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let counted = pdf_model::own_threads::map(&files, threads, || (), |(), _, path| census(path))
        .expect("the census's threads start");
    let mut pages: Vec<(u64, String)> = counted.into_iter().flatten().collect();
    pages.sort_unstable_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    println!("documents: {}; pages: {}", files.len(), pages.len());
    for (count, where_) in pages.iter().take(20) {
        println!("{count:>12}  {where_}");
    }
    let mut threshold = 1u64;
    while threshold <= CENSUS_ALLOWANCE {
        let past = pages.iter().filter(|(count, _)| *count > threshold).count();
        println!("pages past {threshold:>12}: {past}");
        threshold = threshold.saturating_mul(10);
    }
}
