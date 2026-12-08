//! How many embedded sfnt programs carry a format 4 `cmap` subtable whose segments are out of
//! order, and in which documents.
//!
//! The instrument behind ADR 5109. The TrueType Reference Manual, to which ISO 32000-2 §9.9
//! Table 124 sends a `/FontFile2`, lists a format 4 subtable's segments by increasing `endCode`
//! so that a code is found by searching them, and a search over segments out of that order misses
//! every code past the first one out of place: `androidpdfviewer-12-0.pdf` drew `Rea` for
//! `Really` with nothing reported.
//!
//! What is counted is what the reader does about it, not a second reading of the format: a
//! program is counted where [`pdf_font::repaired_font_program`] hands back a `cmap` table other
//! than the one the program states, which only the segment-order repair writes. So the census and
//! the repair cannot disagree about which programs are reached, and a subtable whose segments
//! overlap — left as written — is not counted.
//!
//! ```sh
//! cargo run --release -p pdf-font --example cmap_segment_order_census -- doc/pdf.js <dir>…
//! ```

#![expect(
    clippy::print_stdout,
    reason = "an example whose whole product is a census"
)]

use std::collections::BTreeMap;

use pdf_syntax::{Document, FileBytes, ObjectId};
use skrifa::raw::TableProvider as _;

/// The two descriptor keys whose program can be an sfnt (Table 120).
const KEYS: [&str; 2] = ["FontFile2", "FontFile3"];

fn main() {
    let mut files = Vec::new();
    for root in std::env::args().skip(1) {
        collect(std::path::Path::new(&root), &mut files);
    }
    files.sort();

    let mut documents = 0usize;
    let mut programs = 0usize;
    let mut reordered: BTreeMap<String, usize> = BTreeMap::new();
    for path in &files {
        let Ok(bytes) = FileBytes::on_disk(path) else {
            continue;
        };
        let Ok(document) = Document::open(bytes) else {
            continue;
        };
        documents = documents.saturating_add(1);
        for number in document.xref().object_numbers() {
            let object = document.get(ObjectId::new(number, 0));
            let Some(descriptor) = object.as_dict() else {
                continue;
            };
            for key in KEYS {
                let entry = document.get_key(descriptor, key);
                let Some(stream) = entry.as_stream() else {
                    continue;
                };
                let Some(data) = document.decoded_stream_data(stream) else {
                    continue;
                };
                let Ok(stated) = skrifa::FontRef::new(&data) else {
                    continue;
                };
                programs = programs.saturating_add(1);
                let repaired = pdf_font::repaired_font_program(&data);
                let Ok(read) = skrifa::FontRef::new(&repaired) else {
                    continue;
                };
                let cmap = |font: &skrifa::FontRef<'_>| {
                    font.cmap()
                        .ok()
                        .map(|table| table.offset_data().as_bytes().to_vec())
                };
                if cmap(&stated) != cmap(&read) {
                    let name = path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    let found: &mut usize = reordered.entry(name).or_default();
                    *found = found.saturating_add(1);
                }
            }
        }
    }

    let total: usize = reordered
        .values()
        .copied()
        .fold(0usize, usize::saturating_add);
    println!(
        "{} files, {documents} opened, {programs} sfnt programs",
        files.len()
    );
    println!(
        "{total} program(s) in {} document(s) whose format 4 segments the reader puts in order",
        reordered.len()
    );
    for (name, found) in &reordered {
        println!("  {name}: {found}");
    }
}

/// Every `.pdf` under `dir`, recursively.
fn collect(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        if dir.extension().is_some_and(|ext| ext == "pdf") {
            out.push(dir.to_path_buf());
        }
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "pdf") {
            out.push(path);
        }
    }
}
