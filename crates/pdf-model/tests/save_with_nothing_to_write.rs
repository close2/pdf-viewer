//! `ViewState::save` with nothing to write appends nothing (ISO 32000-2 §7.5.4; review 2363
//! finding W02, ADR 4021).
//!
//! §7.5.4: "Following this line shall be one or more cross-reference subsections". A view with
//! no edit has no object to put in an update, so the save is the file as opened, and
//! `Written::unchanged` says so.

use std::fmt::Write as _;

use pdf_model::view::ViewState;
use pdf_syntax::Document;

/// One empty page under a §7.5.4 table.
fn page() -> Vec<u8> {
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] >>",
    ];
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (number, object) in (1..).zip(objects) {
        offsets.push(out.len());
        let _ = write!(out, "{number} 0 obj\n{object}\nendobj\n");
    }
    let xref_at = out.len();
    out.push_str("xref\n0 4\n0000000000 65535 f \n");
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    out.into_bytes()
}

#[test]
fn a_view_with_no_edit_saves_the_file_as_it_was_opened() {
    let source = page();
    let document = Document::open(source.clone()).unwrap();
    let written = ViewState::of(&document).save(&document).unwrap();
    assert_eq!(
        written.bytes, source,
        "an `xref` line with no subsection under it is not a §7.5.4 section"
    );
    assert!(written.unchanged, "the save says it had nothing to write");
}
