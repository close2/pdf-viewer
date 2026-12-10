//! Who ISO 32000-2 §7.5.5's `/Size` sentence, Table 15's last, reaches — asked of the documents.
//!
//! > Any object in a cross-reference section whose number is greater than this value shall be
//! > ignored and defined to be missing by a PDF reader.
//!
//! This reader obeys the sentence (ADR 5933), so the census asks it what it ignored: every
//! document whose sections stated an in-use entry numbered past the `/Size` they were read with
//! is printed with the highest such number, whether what the sentence left named no catalogue and
//! §C.4's rebuild read the file instead, and whether a page one is shown — the last two being what
//! obeying the sentence costs that document.
//!
//! ```sh
//! cargo run --profile gates -p pdf-model --example size_census -- <file-or-directory>…
//! cargo run --profile gates -p pdf-model --example size_census -- --page-one <file>…
//! ```

#![expect(
    clippy::print_stdout,
    reason = "an example whose entire output is a measurement"
)]

use std::path::{Path, PathBuf};

use pdf_model::Pages;
use pdf_syntax::{Document, Object};

/// What one document says.
struct Finding {
    /// The trailer's `/Size`, where it states an integer.
    size: Option<i64>,
    /// The highest in-use entry a section stated past its own `/Size`, which this reader ignored.
    ignored: Option<u32>,
    /// Whether the reader shows a page one.
    page_one: bool,
    /// The table came from a scan rather than from the file.
    rebuilt: bool,
}

fn census(path: &Path) -> Option<Finding> {
    let bytes = std::fs::read(path).ok()?;
    let document = Document::open(bytes).ok()?;
    let xref = document.xref();
    Some(Finding {
        size: xref.trailer().get("Size").and_then(Object::as_integer),
        ignored: xref.ignored_past_size(),
        page_one: Pages::new(&document).get(0).is_some(),
        rebuilt: xref.recovered_by_scan(),
    })
}

fn files(arguments: impl Iterator<Item = String>) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for argument in arguments {
        let path = PathBuf::from(argument);
        if path.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&path) {
                found.extend(
                    entries
                        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                        .filter(|path| path.extension().is_some_and(|ext| ext == "pdf")),
                );
            }
        } else {
            found.push(path);
        }
    }
    found.sort();
    found
}

fn main() {
    let mut arguments = std::env::args().skip(1).peekable();
    // `--page-one` opens each document and asks for its first page and does nothing else, so
    // that an instruction count under callgrind is the cost of reaching page one on that reader.
    if arguments
        .peek()
        .is_some_and(|argument| argument == "--page-one")
    {
        let mut reached = 0_usize;
        for path in files(arguments.skip(1)) {
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            if let Ok(document) = Document::open(bytes)
                && Pages::new(&document).get(0).is_some()
            {
                reached = reached.saturating_add(1);
            }
        }
        println!("page one reached in {reached} document(s)");
        return;
    }
    let (mut read, mut opened, mut rebuilt, mut pageless) = (0_usize, 0_usize, 0_usize, 0_usize);
    let (mut ignoring, mut ignoring_rebuilt, mut ignoring_pageless) = (0_usize, 0_usize, 0_usize);
    for path in files(arguments) {
        read = read.saturating_add(1);
        let Some(finding) = census(&path) else {
            continue;
        };
        opened = opened.saturating_add(1);
        if finding.rebuilt {
            rebuilt = rebuilt.saturating_add(1);
        }
        if !finding.page_one {
            pageless = pageless.saturating_add(1);
        }
        let Some(ignored) = finding.ignored else {
            continue;
        };
        ignoring = ignoring.saturating_add(1);
        if finding.rebuilt {
            ignoring_rebuilt = ignoring_rebuilt.saturating_add(1);
        }
        if !finding.page_one {
            ignoring_pageless = ignoring_pageless.saturating_add(1);
        }
        println!(
            "{}\tsize={}\tignored_up_to={ignored}\trebuilt={}\tpage_one={}",
            path.display(),
            finding
                .size
                .map_or_else(|| "-".to_owned(), |size| size.to_string()),
            finding.rebuilt,
            finding.page_one
        );
    }
    println!(
        "size census: {read} read, {opened} opened, {rebuilt} on a rebuilt table, {pageless} with \
         no page one; {ignoring} state an in-use entry past /Size, {ignoring_rebuilt} of them \
         rebuilt, {ignoring_pageless} of them with no page one"
    );
}
