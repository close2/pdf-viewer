//! The documents `quorra-print` is checked with, here and on Windows (ADR 4428 point 2, ADR
//! 4528): hand-built, so that what each page shows is derivable from the clauses each object
//! names, and Letter-sized, so that a printer's default paper on a `windows-latest` runner holds
//! the page at its own size.

use std::fmt::Write as _;

/// The text field values [`filled_form`] holds, in the order its fields are listed.
pub(crate) const VALUES: [&str; 3] = ["Ada", "Lovelace", "London"];

/// A one-page document of `objects`, numbered from 1, whose first is the catalog.
fn document(objects: &[String]) -> Vec<u8> {
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index.saturating_add(1));
    }
    let xref = out.len();
    let size = objects.len().saturating_add(1);
    let _ = write!(out, "xref\n0 {size}\n0000000000 65535 f \n");
    for offset in offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    );
    out.into_bytes()
}

/// A stream object with `entries` and `content`.
fn stream(entries: &str, content: &str) -> String {
    format!(
        "<< {entries} /Length {} >>\nstream\n{content}\nendstream",
        content.len()
    )
}

/// The standard 14 font every page here names (§9.6.2.2).
const HELVETICA: &str = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica \
                         /Encoding /WinAnsiEncoding >>";

/// pdfium issue 932's shape (RFC 0017 section 0): three text fields, each with a value and a normal
/// appearance that shows it (§12.7.4.3), each widget with Table 167's Print flag, and nothing on
/// the page but the fields — so every character printed is a field's.
#[must_use]
pub(crate) fn filled_form() -> Vec<u8> {
    let widget = |name: &str, bottom: u32, value: &str, stream: u32| {
        format!(
            "<< /Type /Annot /Subtype /Widget /FT /Tx /T ({name}) /F 4 \
             /Rect [72 {bottom} 372 {}] /P 3 0 R /DA (/Helv 18 Tf 0 g) /V ({value}) \
             /AP << /N {stream} 0 R >> >>",
            bottom.saturating_add(30)
        )
    };
    let shown = |value: &str| {
        stream(
            "/Type /XObject /Subtype /Form /BBox [0 0 300 30] \
             /Resources << /Font << /Helv 4 0 R >> >>",
            &format!("/Tx BMC BT /Helv 18 Tf 4 8 Td ({value}) Tj ET EMC"),
        )
    };
    document(&[
        "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [6 0 R 7 0 R 8 0 R] \
         /DA (/Helv 18 Tf 0 g) /DR << /Font << /Helv 4 0 R >> >> >> >>"
            .to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << >> \
         /Contents 5 0 R /Annots [6 0 R 7 0 R 8 0 R] >>"
            .to_owned(),
        HELVETICA.to_owned(),
        stream("", ""),
        widget("first", 680, VALUES[0], 9),
        widget("last", 620, VALUES[1], 10),
        widget("city", 560, VALUES[2], 11),
        shown(VALUES[0]),
        shown(VALUES[1]),
        shown(VALUES[2]),
    ])
}

/// The sentence [`vector_page`] sets in Helvetica.
pub(crate) const LINE: &str = "Printed without a window";

/// Text, a filled rectangle and a stroked line (§8.5.3, §9.4), with Table 147's `/NumCopies` 2
/// and `/Duplex` `/Simplex`, which a silent job takes as its defaults (ADR 4339 point 2).
#[must_use]
pub(crate) fn vector_page() -> Vec<u8> {
    document(&[
        "<< /Type /Catalog /Pages 2 0 R \
         /ViewerPreferences << /NumCopies 2 /Duplex /Simplex >> >>"
            .to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] \
         /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>"
            .to_owned(),
        HELVETICA.to_owned(),
        stream(
            "",
            &format!(
                "0.2 0.4 0.8 rg 72 500 200 120 re f \
                 0.8 0 0 RG 6 w 72 460 m 540 380 l S \
                 0 g BT /F1 24 Tf 72 680 Td ({LINE}) Tj ET"
            ),
        ),
    ])
}

/// A page whose one annotation cannot be drawn: a `Stamp` with Table 167's Print flag and no
/// appearance stream, which §12.5.6.12 leaves this reader no artwork to construct (ADR 4337) — a
/// named loss.
#[must_use]
pub(crate) fn unprintable_stamp() -> Vec<u8> {
    document(&[
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << >> \
         /Contents 5 0 R /Annots [6 0 R] >>"
            .to_owned(),
        HELVETICA.to_owned(),
        stream("", ""),
        "<< /Type /Annot /Subtype /Stamp /Rect [72 600 272 680] /F 4 /Name /Approved >>".to_owned(),
    ])
}
