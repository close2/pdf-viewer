//! Table 172's `/T` on an annotation a person added, written only where the reader named an author
//! (A1346 option 1, ADR 4175).
//!
//! ISO 32000-2 §12.5.6.2: the entry is "\[t]he text label that shall be displayed in the title bar of the annotation's
//! popup window when open and active. This entry shall identify the user who added the
//! annotation." A person's name is personal data that nothing in this crate can know, so it
//! arrives from the host exactly as Table 166's `/M` does (ADR 1160): stated, or absent and then
//! not written.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail where it is built"
)]

use std::fmt::Write as _;

use pdf_model::forms_data::FormsData;
use pdf_model::view::{Markup, ViewState};
use pdf_syntax::{Document, ObjectId};

const PAGE: ObjectId = ObjectId::new(3, 0);

/// One empty page with an exact cross-reference table.
fn page() -> Document {
    let body = "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n\
         2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n\
         3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] \
         /Resources << >> /Contents 4 0 R >>\nendobj\n\
         4 0 obj\n<< /Length 0 >>\nstream\n\nendstream\nendobj\n";
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for object in body.split_inclusive("endobj\n") {
        offsets.push(out.len());
        out.push_str(object);
    }
    let xref_at = out.len();
    let size = offsets.len().saturating_add(1);
    let _ = writeln!(out, "xref\n0 {size}");
    out.push_str("0000000000 65535 f \n");
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    let document = Document::open(out.into_bytes()).expect("the fixture is a valid PDF");
    assert!(!document.was_recovered(), "exact cross references");
    document
}

/// A highlight added under `author`, saved, and the saved annotation's `/T` read back.
fn saved_label(author: Option<&str>) -> Option<String> {
    let document = page();
    let mut view = ViewState::of(&document);
    view.set_annotation_author(author.map(str::to_owned));
    let added = view
        .add_markup(
            &document,
            PAGE,
            Markup::Highlight,
            [1.0, 1.0, 0.0],
            &[[20.0, 120.0, 180.0, 120.0, 20.0, 100.0, 180.0, 100.0]],
        )
        .expect("one quadrilateral is something to mark up");
    let written = view.save(&document).expect("it can be written").bytes;
    let saved = Document::open(written).expect("what was written can be read");
    let object = saved.get(added);
    let dict = object
        .as_dict()
        .expect("the added annotation is a dictionary");
    saved
        .get_key(dict, "T")
        .as_string()
        .map(pdf_syntax::text_string)
}

#[test]
fn an_added_annotation_carries_the_author_the_reader_named() {
    assert_eq!(
        saved_label(Some("Ada Reader")),
        Some("Ada Reader".to_owned())
    );
    // §7.9.2.2's text string: a name outside PDFDocEncoding is written in UTF-16BE and reads back.
    assert_eq!(
        saved_label(Some("Zoë Łukasz")),
        Some("Zoë Łukasz".to_owned())
    );
}

#[test]
fn no_author_and_an_empty_one_write_no_label() {
    assert_eq!(saved_label(None), None, "the default is empty (A1346)");
    assert_eq!(saved_label(Some("")), None, "an empty name is no name");
}

/// An imported comment is somebody else's: its own `/T`, or none, is what the producer stated,
/// and the reader's name is not written over it.
#[test]
fn an_imported_annotation_keeps_its_own_label() {
    let document = page();
    let mut view = ViewState::of(&document);
    view.set_annotation_author(Some("Ada Reader".to_owned()));
    let fdf = Document::open(
        b"%FDF-1.2\n1 0 obj\n<< /FDF << /Annots [ \
          << /Type /Annot /Subtype /Square /Page 0 /NM (theirs) /T (Grace) /Rect [10 10 50 50] >> \
          << /Type /Annot /Subtype /Square /Page 0 /NM (unsigned) /Rect [60 10 90 50] >> \
          ] >> >>\nendobj\ntrailer\n<< /Root 1 0 R >>\n%%EOF\n"
            .to_vec(),
    )
    .expect("an FDF file");
    let data = FormsData::read(&fdf).expect("an FDF catalog");
    let outcome = view.import(&document, &data);
    assert_eq!(outcome.annotations, 2, "{outcome:?}");
    let written = view.save(&document).expect("it can be written").bytes;
    let saved = Document::open(written).expect("what was written can be read");
    let page = saved.get(PAGE);
    let annots = saved.get_key(page.as_dict().expect("a page"), "Annots");
    let annots = annots
        .as_array()
        .expect("the import's annotations are on the page");
    let labels: Vec<(Option<String>, Option<String>)> = annots
        .iter()
        .map(|entry| {
            let object = saved.resolve(entry);
            let dict = object.as_dict().expect("an annotation").clone();
            let text = |key: &str| {
                saved
                    .get_key(&dict, key)
                    .as_string()
                    .map(pdf_syntax::text_string)
            };
            (text("NM"), text("T"))
        })
        .collect();
    assert_eq!(
        labels,
        vec![
            (Some("theirs".to_owned()), Some("Grace".to_owned())),
            (Some("unsigned".to_owned()), None),
        ]
    );
}
