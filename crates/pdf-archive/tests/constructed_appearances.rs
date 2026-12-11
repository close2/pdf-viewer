//! The survey of a document a conversion is about to give appearance streams (ADR 6629).
//!
//! ISO 32000-2 §12.5.5 makes an annotation's normal appearance content the document renders, and
//! a form's variable text lays a field's value out in the font its `/DA` names through the form's
//! `/DR`. So a
//! stream a conversion constructs for a widget shows its text in a font object the file already
//! holds, and the survey that decides what that font's program keeps has to read it as content.
#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot be opened should fail loudly"
)]

use std::collections::{BTreeMap, BTreeSet};

use pdf_archive::survey::Survey;
use pdf_syntax::{Document, ObjectId};

/// A page showing `a` in Helvetica (object 4), a text widget with no appearance (object 5), and
/// object 7, a form `XObject` showing `xyz` in the same font that nothing references: the stream a
/// conversion would construct for the widget.
fn a_page_and_a_widget_with_no_appearance() -> Document {
    let content = b"BT /F1 12 Tf 10 100 Td (a) Tj ET";
    let appearance = b"/Tx BMC BT /F1 12 Tf 2 5 Td (xyz) Tj ET EMC";
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Annots [5 0 R] \
         /Resources << /Font << /F1 4 0 R >> >> /Contents 6 0 R >>"
            .to_owned(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_owned(),
        "<< /Type /Annot /Subtype /Widget /Rect [10 10 110 30] /FT /Tx /T (Total) /V (xyz) \
         /DA (/F1 12 Tf 0 g) >>"
            .to_owned(),
        format!(
            "<< /Length {} >>\nstream\n{}\nendstream",
            content.len(),
            String::from_utf8_lossy(content)
        ),
        format!(
            "<< /Type /XObject /Subtype /Form /BBox [0 0 100 20] \
             /Resources << /Font << /F1 4 0 R >> >> /Length {} >>\nstream\n{}\nendstream",
            appearance.len(),
            String::from_utf8_lossy(appearance)
        ),
    ];
    let mut file = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(file.len());
        file.extend_from_slice(
            format!("{} 0 obj\n{body}\nendobj\n", index.saturating_add(1)).as_bytes(),
        );
    }
    let xref = file.len();
    file.extend_from_slice(
        format!(
            "xref\n0 {}\n0000000000 65535 f \n",
            objects.len().saturating_add(1)
        )
        .as_bytes(),
    );
    for offset in offsets {
        file.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    file.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len().saturating_add(1)
        )
        .as_bytes(),
    );
    Document::open(file).expect("the fixture is a valid PDF")
}

/// The strings `survey` records the font object 4 showing.
fn shown_by_the_font(survey: &Survey) -> BTreeSet<Vec<u8>> {
    survey
        .fonts()
        .filter(|used| used.id == Some(ObjectId::new(4, 0)))
        .flat_map(|used| used.shown.keys().cloned())
        .collect()
}

#[test]
fn a_constructed_appearance_shows_its_text_in_the_font_object_the_page_shows() {
    let document = a_page_and_a_widget_with_no_appearance();
    assert_eq!(
        shown_by_the_font(&Survey::of(&document)),
        BTreeSet::from([b"a".to_vec()]),
        "the document alone: the page's string, and nothing of the unreferenced stream"
    );
    let constructed = BTreeMap::from([(ObjectId::new(5, 0), document.get(ObjectId::new(7, 0)))]);
    let survey = Survey::with_appearances(&document, &constructed);
    assert_eq!(
        shown_by_the_font(&survey),
        BTreeSet::from([b"a".to_vec(), b"xyz".to_vec()]),
        "the widget's constructed appearance shows its value in the page's own font object"
    );
    assert_eq!(
        survey
            .fonts()
            .filter(|used| used.id == Some(ObjectId::new(4, 0)))
            .count(),
        1,
        "one record for the one font object, read by both"
    );
}
