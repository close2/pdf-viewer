//! Prints what the survey of constructs past ISO 32000-1 finds in each PDF given on the command
//! line, or in each PDF under a directory: one line per file, and a tally by construct.
//!
//! The survey is `pdf_archive::version_survey` (ADR 4773); this is its printer, for reading a
//! population such as the PDF/UA samples against ADR 4718's census.

#![expect(
    clippy::print_stdout,
    reason = "an example whose whole product is a table a person reads"
)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pdf_archive::version_survey::VersionSurvey;
use pdf_archive::{Examination, Level, Target};
use pdf_syntax::{Document, FileBytes};

fn main() {
    let mut files = Vec::new();
    for argument in std::env::args().skip(1) {
        collect(&PathBuf::from(argument), &mut files);
    }
    files.sort();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut clean = 0usize;
    for path in &files {
        let Ok(bytes) = std::fs::read(path) else {
            println!("{}\tunreadable", path.display());
            continue;
        };
        let Ok(document) = Document::open(FileBytes::from(bytes)) else {
            println!("{}\tdoes not open", path.display());
            continue;
        };
        let exam = Examination::new(&document, Target::Two(Level::B));
        let survey = VersionSurvey::of(&exam);
        let found: Vec<String> = survey
            .constructs()
            .map(|(construct, places)| format!("{construct} ({places})"))
            .collect();
        for (construct, _) in survey.constructs() {
            let count = tally.entry(construct.to_string()).or_insert(0);
            *count = count.saturating_add(1);
        }
        if survey.nothing_past_iso_32000_1() {
            clean = clean.saturating_add(1);
        }
        println!(
            "{}\t{}\tvisits {}\t{}",
            path.display(),
            if survey.is_complete() {
                "complete"
            } else {
                "stopped"
            },
            survey.visits(),
            found.join("; ")
        );
    }
    println!(
        "== {} files, {clean} with nothing past ISO 32000-1",
        files.len()
    );
    for (construct, count) in tally {
        println!("{count}\t{construct}");
    }
}

/// Every `.pdf` under a path, or the path itself.
fn collect(path: &Path, into: &mut Vec<PathBuf>) {
    if path.is_dir() {
        let Ok(entries) = std::fs::read_dir(path) else {
            return;
        };
        for entry in entries.flatten() {
            collect(&entry.path(), into);
        }
    } else if path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
    {
        into.push(path.to_path_buf());
    }
}
