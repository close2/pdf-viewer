//! A tagged one-page file claiming ISO 14289-1, for the tests that type a note into it through a
//! host's route and read what the save states of the note's language (ISO 14289-1 section 7.2,
//! ISO 32000-2 §14.9.2.2; ADRs 4941, 4957). One copy, so that every layer's test types into the
//! same file.

use std::fmt::Write as _;

/// ISO 14289-1 section 5's identification: `pdfuaid:part` 1.
const PART_1: &str = "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF \
xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"><rdf:Description rdf:about=\"\" \
xmlns:pdfuaid=\"http://www.aiim.org/pdfua/ns/id/\" pdfuaid:part=\"1\"/></rdf:RDF></x:xmpmeta>";

/// A tagged one-page file claiming part 1, its catalog stating `lang` (none where it is empty):
/// one `P` in a `Document`, reached through §14.7.5.4's parent tree, and no annotation yet.
pub(crate) fn part_1_file(lang: &str) -> Vec<u8> {
    let content = "/P <</MCID 0>> BDC EMC";
    let objects = [
        format!(
            "<< /Type /Catalog /Pages 2 0 R /Metadata 4 0 R /StructTreeRoot 5 0 R /MarkInfo << \
             /Marked true >> /ViewerPreferences << /DisplayDocTitle true >> {lang}>>"
        ),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /StructParents 0 /Contents 8 0 R \
         >>"
        .to_owned(),
        format!(
            "<< /Type /Metadata /Subtype /XML /Length {} >>\nstream\n{PART_1}\nendstream",
            PART_1.len()
        ),
        "<< /Type /StructTreeRoot /K 6 0 R /ParentTree 7 0 R /ParentTreeNextKey 1 >>".to_owned(),
        "<< /Type /StructElem /S /Document /P 5 0 R /K [9 0 R] >>".to_owned(),
        "<< /Nums [0 [9 0 R]] >>".to_owned(),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
        "<< /Type /StructElem /S /P /P 6 0 R /Pg 3 0 R /K 0 >>".to_owned(),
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
    out.into_bytes()
}

/// Whether `bytes` holds `needle`.
pub(crate) fn holds(bytes: &[u8], needle: &[u8]) -> bool {
    bytes.windows(needle.len()).any(|window| window == needle)
}

/// Whether a `/Lang` entry in `bytes` states `tag`, as a literal string or as the hexadecimal one
/// §7.3.4.3 makes equivalent and the writer uses.
pub(crate) fn states_lang(bytes: &[u8], tag: &str) -> bool {
    let hex = tag.bytes().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02X}");
        hex
    });
    holds(bytes, format!("/Lang ({tag})").as_bytes())
        || holds(bytes, format!("/Lang <{hex}>").as_bytes())
}
