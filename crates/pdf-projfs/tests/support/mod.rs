//! A document whose pages say which they are, for the tests that delete and insert pages: each
//! page draws its number as a word, so a page is known by its text whatever generation it is read
//! from — a generated page file's bytes are not, once the document has been edited.

use std::fmt::Write as _;

/// A document of these objects, numbered from 1 in order, the first being the catalog, with
/// ISO 32000-2 §7.5.4's cross-reference table and §7.5.5's trailer.
fn built(objects: &[String]) -> Vec<u8> {
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::with_capacity(objects.len());
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(
            format!("{} 0 obj\n{object}\nendobj\n", index.saturating_add(1)).as_bytes(),
        );
    }
    let xref_at = out.len();
    let size = objects.len().saturating_add(1);
    let mut table = format!("xref\n0 {size}\n0000000000 65535 f \n");
    for offset in &offsets {
        let _ = writeln!(table, "{offset:010} 00000 n ");
    }
    let _ = write!(
        table,
        "trailer\n<< /Size {size} /Root 1 0 R /ID [<0102> <0304>] >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    out.extend_from_slice(table.as_bytes());
    out
}

/// Six pages, each drawing its own number as a word in Helvetica, which §9.6.2.2 makes one of
/// the standard 14 fonts and so needs nothing embedded.
pub(crate) fn six_pages() -> Vec<u8> {
    const WORDS: [&str; 6] = ["one", "two", "three", "four", "five", "six"];
    let kids: Vec<String> = (0_usize..6)
        .map(|index| format!("{} 0 R", index.saturating_add(3)))
        .collect();
    let mut objects = vec![
        String::from("<< /Type /Catalog /Pages 2 0 R >>"),
        format!("<< /Type /Pages /Kids [{}] /Count 6 >>", kids.join(" ")),
    ];
    for index in 0_usize..6 {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] \
             /Resources << /Font << /F1 15 0 R >> >> /Contents {} 0 R >>",
            index.saturating_add(9)
        ));
    }
    for word in WORDS {
        let data = format!("BT /F1 12 Tf 10 50 Td ({word}) Tj ET");
        objects.push(format!(
            "<< /Length {} >>\nstream\n{data}\nendstream",
            data.len()
        ));
    }
    objects.push(String::from(
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
    ));
    built(&objects)
}
