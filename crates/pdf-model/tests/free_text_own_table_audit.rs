//! A free text note reads its own table, Table 177, and not the interactive form's (review 2332,
//! M04).
//!
//! Table 177 gives a free text annotation's `/Q` "Default value: 0 (left-justified)", and makes
//! its `/DA` required; Table 224's `/DA` and `/Q` are defaults for variable text *fields*, which a
//! free text note is not. So an `/AcroForm /Q 2` does not move a note without `/Q`, and a note
//! without `/DA` is a file the reader repairs, said on the repair channel (ADR 3477).

#![expect(
    clippy::expect_used,
    reason = "fixture and renderer failures should identify the failed test premise"
)]

use std::fmt::Write as _;

use pdf_render::{Rasterizer, TargetSpec};
use pdf_syntax::Document;
use render_cpu::CpuRasterizer;

const GENEROUS: u64 = 1 << 30;

/// One `FreeText` note on a 200 by 100 page; `form` are extra `/AcroForm` entries, `note` extra
/// entries of the note's, and `da` its `/DA` entry or nothing.
fn free_text_pdf(form: &str, note: &str, da: &str) -> Vec<u8> {
    let body = format!(
        "1 0 obj\n<< /Type /Catalog /Pages 2 0 R /AcroForm \
         << /Fields [] /DA (/F1 16 Tf 0 g) /DR << /Font << /F1 6 0 R >> >> {form} >> >>\nendobj\n\
         2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n\
         3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] \
         /Resources << >> /Contents 4 0 R /Annots [5 0 R] >>\nendobj\n\
         4 0 obj\n<< /Length 0 >>\nstream\n\nendstream\nendobj\n\
         5 0 obj\n<< /Type /Annot /Subtype /FreeText /Rect [20 20 180 80] \
         /F 4 /Contents (MMMM) {da} /BS << /W 0 >> {note} >>\nendobj\n\
         6 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica \
         /Encoding /WinAnsiEncoding >>\nendobj\n"
    );
    let mut pdf = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for object in body.split_inclusive("endobj\n") {
        offsets.push(pdf.len());
        pdf.push_str(object);
    }
    let xref_at = pdf.len();
    let size = offsets.len().saturating_add(1);
    writeln!(pdf, "xref\n0 {size}").expect("write xref header");
    pdf.push_str("0000000000 65535 f \n");
    for offset in offsets {
        writeln!(pdf, "{offset:010} 00000 n ").expect("write xref row");
    }
    write!(
        pdf,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    )
    .expect("write trailer");
    pdf.into_bytes()
}

const DA: &str = "/DA (/F1 16 Tf 0 g)";

fn draw(document: &Document) -> pdf_render::Raster {
    assert!(!document.was_recovered(), "exact cross references");
    let page = pdf_model::Pages::new(document).get(0).expect("page one");
    let interpretation = pdf_model::interpret(document, &page);
    assert!(
        interpretation.is_complete(),
        "{:?}",
        interpretation.unsupported
    );
    let list = interpretation.display_list;
    let target = TargetSpec::for_page(&list, 1.0, GENEROUS).expect("valid target");
    CpuRasterizer::new()
        .with_medium(pdf_render::Medium::NONE)
        .rasterize(&list, target)
        .expect("supported display list")
}

/// The leftmost and rightmost columns holding ink.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "indices are bounded by the fixed 200 by 100 raster"
)]
fn ink_columns(raster: &pdf_render::Raster) -> (u32, u32) {
    let inked = |x: u32| {
        (0..raster.height).any(|y| raster.data[(y * raster.width + x) as usize * 4 + 3] > 0)
    };
    let columns: Vec<u32> = (0..raster.width).filter(|x| inked(*x)).collect();
    (
        *columns.first().expect("the note draws ink"),
        *columns.last().expect("the note draws ink"),
    )
}

fn drawn(form: &str, note: &str, da: &str) -> (u32, u32) {
    let document = Document::open(free_text_pdf(form, note, da)).expect("valid PDF 1.7");
    ink_columns(&draw(&document))
}

#[test]
fn a_free_text_note_without_q_is_left_aligned_whatever_the_form_says() {
    let left = drawn("", "/Q 0", DA);
    assert_eq!(
        drawn("/Q 2", "", DA),
        left,
        "Table 177's default, 0, and not the form's /Q"
    );
    // The control: the note's own /Q is read, so the comparison can tell the two apart.
    let right = drawn("/Q 2", "/Q 2", DA);
    assert!(
        right.0 > left.0.saturating_add(70),
        "{right:?} against {left:?}"
    );
}

#[test]
fn a_free_text_note_without_da_is_a_stated_repair() {
    let document = Document::open(free_text_pdf("", "", "")).expect("valid PDF 1.7");
    let _ = draw(&document);
    let classes: Vec<&str> = document
        .repairs()
        .into_iter()
        .map(|repair| repair.class.name)
        .collect();
    assert!(
        classes.contains(&pdf_model::repair::FREE_TEXT_DEFAULT_APPEARANCE_FROM_FORM.name),
        "the form's /DA stood in for the note's, and the log says so: {classes:?}"
    );

    let stated = Document::open(free_text_pdf("", "", DA)).expect("valid PDF 1.7");
    let _ = draw(&stated);
    assert!(
        !stated.repairs().into_iter().any(|repair| repair.class.name
            == pdf_model::repair::FREE_TEXT_DEFAULT_APPEARANCE_FROM_FORM.name),
        "a note stating its /DA is not repaired"
    );
}
