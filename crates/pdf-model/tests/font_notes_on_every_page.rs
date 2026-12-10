//! What a page says of a font it selects is said by every page that selects it, whether the font
//! was loaded for that page or served from the cache that outlives the page (ADR 3119, ADR 6261).
//!
//! A font is loaded once a document and drawn by many pages, and a report is about the page, whose
//! glyphs were drawn from what the font is: a second page drawing a substitute in silence because
//! the first page's load already spoke is trap 5's own failure.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that does not open should fail loudly"
)]

use std::fmt::Write as _;

use pdf_font::LoadedFont;
use pdf_model::Pages;
use pdf_model::content::{FontCache, Unsupported, interpret_with_fonts};
use pdf_model::view::ViewState;
use pdf_syntax::Document;

/// Two pages drawing one content stream through `/F1`, the font dictionary holding `font`.
fn two_pages(font: &str) -> Document {
    let operators = "BT /F1 12 Tf 1 1 Td (AB) Tj ET";
    let page = "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] /Contents 6 0 R \
                /Resources << /Font << /F1 5 0 R >> >> >>";
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>".to_owned(),
        page.to_owned(),
        page.to_owned(),
        format!("<< /Type /Font {font} >>"),
        format!(
            "<< /Length {} >>\nstream\n{operators}\nendstream",
            operators.len()
        ),
    ];
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index.saturating_add(1));
    }
    let xref_at = out.len();
    let size = objects.len().saturating_add(1);
    let _ = write!(out, "xref\n0 {size}\n0000000000 65535 f \n");
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    Document::open(out.into_bytes()).expect("the fixture opens")
}

/// Whether each of the two pages says that `/F1` states no `/FontDescriptor`, both read through
/// one font cache that outlives them, as an open document's does.
fn said_per_page(font: &str) -> Vec<bool> {
    let document = two_pages(font);
    let state = ViewState::of(&document);
    let fonts = FontCache::new();
    let pages = Pages::new(&document);
    let missing = LoadedFont::missing_descriptor_detail("F1");
    (0..2)
        .map(|index| {
            let page = pages.get(index).expect("the page is read");
            interpret_with_fonts(&document, &page, &state, &fonts)
                .unsupported
                .iter()
                .any(|note| matches!(note, Unsupported::Font { detail } if *detail == missing))
        })
        .collect()
}

/// ISO 32000-2 Table 109 requires `/FontDescriptor` of every simple font outside §9.6.2.2's
/// fourteen, and §9.8.1 gives the descriptor the choice of a substitute to inform; a font stating
/// none is drawn from a face chosen by `/BaseFont` and `/Encoding` alone, which every page that
/// shows it says — the second page, served the font from the cache, as much as the first that
/// loaded it. The standard font's twin owes the sentence on neither page.
#[test]
fn a_font_stating_no_descriptor_is_said_by_every_page_that_selects_it() {
    assert_eq!(
        said_per_page(
            "/Subtype /TrueType /BaseFont /Unembedded /FirstChar 65 /LastChar 66 /Widths [600 600]"
        ),
        [true, true]
    );
    assert_eq!(
        said_per_page("/Subtype /Type1 /BaseFont /Helvetica"),
        [false, false]
    );
}
