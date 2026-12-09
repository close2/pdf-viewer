//! A word gap is measured on the page, so a change of the current transform between two shows
//! does not hide it (review 2368, finding X01; ADR 5558).
//!
//! ISO 32000-2 §9.4.4 places a glyph by the text rendering matrix, which is the text matrix
//! *times the CTM*; a reader that infers a word break from where the pen moved (a heuristic
//! §14.8.2.6.2 names as one, ADR 1490) has to read both positions in one space. Two runs that each
//! start their own `BT` at the text matrix's identity under a different `cm`, and two widgets whose
//! appearances each say `BT 2 5 Td (…) Tj ET`, are side by side on the page and at the same `Tm`
//! origin, so a cursor kept in text space alone reads the second as a step backwards and writes no
//! space: `HelloWorld`, `JohnSmith`.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly"
)]

use std::fmt::Write as _;

use pdf_syntax::Document;

/// A one-page 612×792 document over the standard 14 Helvetica as `/F1`, holding `content`, with
/// `extra` written as objects 6 onwards and the page's `/Annots` naming those of them `annots`
/// lists by object number.
fn document(content: &str, extra: &[String], annots: &[usize]) -> Document {
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        String::new(),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_owned(),
    ];
    let mut refs = String::new();
    for number in annots {
        write!(refs, "{number} 0 R ").expect("String write");
    }
    objects.extend_from_slice(extra);
    objects[2] = format!(
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] \
         /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R /Annots [{refs}] >>"
    );
    let mut pdf = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (number, object) in (1..).zip(&objects) {
        offsets.push(pdf.len());
        write!(pdf, "{number} 0 obj\n{object}\nendobj\n").expect("String write");
    }
    let xref = pdf.len();
    let size = objects.len().saturating_add(1);
    write!(pdf, "xref\n0 {size}\n0000000000 65535 f \n").expect("String write");
    for offset in offsets {
        writeln!(pdf, "{offset:010} 00000 n ").expect("String write");
    }
    write!(
        pdf,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    )
    .expect("String write");
    let document = Document::open(pdf.into_bytes()).expect("the fixture opens");
    assert!(!document.was_recovered(), "the fixture's offsets are exact");
    document
}

/// Page one's readback.
fn readback(document: &Document) -> String {
    let page = pdf_model::Pages::new(document)
        .get(0)
        .expect("the fixture has a page");
    pdf_model::interpret(document, &page).text
}

#[test]
fn two_runs_placed_by_cm_at_one_text_origin_read_as_two_words() {
    // `Hello` ends near x = 100 on the page and `World` starts at x = 200, on one baseline; in
    // text space both runs start at the origin, so the second is 28 units *behind* the first.
    let document = document(
        "q 1 0 0 1 72 700 cm BT /F1 12 Tf (Hello) Tj ET Q \
         q 1 0 0 1 200 700 cm BT /F1 12 Tf (World) Tj ET Q",
        &[],
        &[],
    );
    let text = readback(&document);
    assert_eq!(text.trim(), "Hello World", "{text:?}");
}

#[test]
fn two_runs_placed_by_cm_one_above_the_other_read_as_two_lines() {
    let document = document(
        "q 1 0 0 1 72 700 cm BT /F1 12 Tf (Hello) Tj ET Q \
         q 1 0 0 1 72 680 cm BT /F1 12 Tf (World) Tj ET Q",
        &[],
        &[],
    );
    let text = readback(&document);
    assert_eq!(text.trim(), "Hello\nWorld", "{text:?}");
}

#[test]
fn two_widgets_side_by_side_read_as_two_words() {
    // Each value's appearance states the same text position inside its own form, and §12.5.5
    // places the form at its annotation's rectangle: x = 72 and x = 200 on one row.
    let appearance = |value: &str| {
        let stream = format!("/Tx BMC BT /F1 10 Tf 2 5 Td ({value}) Tj ET EMC");
        format!(
            "<< /Type /XObject /Subtype /Form /BBox [0 0 100 20] \
             /Resources << /Font << /F1 5 0 R >> >> /Length {} >>\nstream\n{stream}\nendstream",
            stream.len()
        )
    };
    let widget = |x: u32, value: &str, stream: usize| {
        format!(
            "<< /Type /Annot /Subtype /Widget /FT /Tx /T ({value}) /V ({value}) \
             /Rect [{x} 700 {} 720] /AP << /N {stream} 0 R >> >>",
            x.saturating_add(100)
        )
    };
    let extra = [
        widget(72, "John", 7),
        appearance("John"),
        widget(200, "Smith", 9),
        appearance("Smith"),
    ];
    let document = document("", &extra, &[6, 8]);
    let text = readback(&document);
    assert_eq!(
        text.split_whitespace().collect::<Vec<_>>(),
        ["John", "Smith"],
        "{text:?}"
    );
    assert!(!text.contains("JohnSmith"), "{text:?}");
}
