//! The survey of what a file holds past ISO 32000-1: one fixture per kind of construct ADR 4718's
//! census and the Arlington model name, and one for the file that holds none.
//!
//! Each expected construct is derived from the model's `SinceVersion` column or from a
//! `fn:SinceVersion(2.0,...)` item in its `latest` revision, which is where ISO 32000-2's own
//! "(PDF 2.0)" markings are written down as data; the clause each fixture exercises is named
//! beside it.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly"
)]

use std::fmt::Write as _;

use pdf_archive::version_survey::{Construct, VersionSurvey};
use pdf_archive::{Examination, Level, Target};
use pdf_syntax::Document;

/// Wraps a body of numbered objects in a header, a cross-reference table and a trailer.
fn assemble(header: &str, body: &str) -> Vec<u8> {
    let mut out = format!("{header}\n");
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
    out.into_bytes()
}

/// A one-page document: the catalog states `catalog`, the page `page`, its content `content`,
/// and `extra` holds objects numbered from 5.
fn document(header: &str, catalog: &str, page: &str, content: &str, extra: &str) -> Document {
    let length = content.len();
    let body = format!(
        "1 0 obj\n<< /Type /Catalog /Pages 2 0 R {catalog} >>\nendobj\n\
         2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n\
         3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << >> \
         /Contents 4 0 R {page} >>\nendobj\n\
         4 0 obj\n<< /Length {length} >>\nstream\n{content}\nendstream\nendobj\n{extra}"
    );
    Document::open(assemble(header, &body)).expect("the fixture is a valid PDF")
}

/// What the survey finds in a document, as the report names each construct.
fn found(document: &Document) -> (VersionSurvey, Vec<String>) {
    let exam = Examination::new(document, Target::Two(Level::B));
    let survey = VersionSurvey::of(&exam);
    let named = survey
        .constructs()
        .map(|(construct, _)| construct.to_string())
        .collect();
    (survey, named)
}

#[test]
fn a_file_that_meets_iso_32000_1_holds_nothing_past_it() {
    // A catalog, a page tree, a page with a link annotation to the page and an outline: every key
    // is in ISO 32000-1, and the page tree's `/Parent` and `/Kids` name each other.
    let document = document(
        "%PDF-1.7",
        "/Outlines 5 0 R /Version /1.7",
        "/Annots [7 0 R]",
        "0 0 m 10 10 l S",
        "5 0 obj\n<< /Type /Outlines /First 6 0 R /Last 6 0 R /Count 1 >>\nendobj\n\
         6 0 obj\n<< /Title (One) /Parent 5 0 R /Dest [3 0 R /XYZ 0 200 0] >>\nendobj\n\
         7 0 obj\n<< /Type /Annot /Subtype /Link /Rect [0 0 10 10] \
         /Dest [3 0 R /XYZ 0 200 0] >>\nendobj\n",
    );
    let (survey, named) = found(&document);
    assert!(named.is_empty(), "{named:?}");
    assert!(survey.is_complete());
    assert!(survey.nothing_past_iso_32000_1());
    assert!(survey.visits() > 0);
}

#[test]
fn the_namespace_keys_are_found_and_the_namespaces_own_keys_are_not_counted_again() {
    // ISO 32000-2 §14.7.2 Table 354 `/Namespaces` and Table 355 `/NS`, both "(PDF 2.0)"; Table
    // 356's namespace dictionary and its `/RoleMapNS` are reached only through them.
    let document = document(
        "%PDF-2.0",
        "/StructTreeRoot 5 0 R /MarkInfo << /Marked true >>",
        "",
        "/P << /MCID 0 >> BDC EMC",
        "5 0 obj\n<< /Type /StructTreeRoot /K 6 0 R /Namespaces [7 0 R] >>\nendobj\n\
         6 0 obj\n<< /Type /StructElem /S /P /P 5 0 R /NS 7 0 R /Pg 3 0 R /K 0 >>\nendobj\n\
         7 0 obj\n<< /Type /Namespace /NS (http://iso.org/pdf2/ssn) /RoleMapNS << >> >>\nendobj\n",
    );
    let (_, named) = found(&document);
    assert_eq!(
        named,
        [
            "the key /NS in a StructElem",
            "the key /Namespaces in a StructTreeRoot"
        ]
    );
}

#[test]
fn a_value_pdf_2_0_added_to_an_older_key_is_found() {
    // Table 31's `/Tabs` is PDF 1.5's; its value `/A`, annotation array order, is PDF 2.0's.
    let document = document("%PDF-2.0", "", "/Tabs /A", "", "");
    let (_, named) = found(&document);
    assert_eq!(named, ["the value /A of a PageObject's /Tabs"]);
}

#[test]
fn a_structure_destination_is_found_and_a_page_destination_is_not() {
    // §12.3.2.2: a destination whose first element is a structure element is PDF 2.0's, one whose
    // first element is a page is not, and the two are told apart by that element.
    let document = document(
        "%PDF-2.0",
        "/StructTreeRoot 5 0 R",
        "/Annots [7 0 R 8 0 R]",
        "",
        "5 0 obj\n<< /Type /StructTreeRoot /K 6 0 R >>\nendobj\n\
         6 0 obj\n<< /Type /StructElem /S /P /P 5 0 R >>\nendobj\n\
         7 0 obj\n<< /Type /Annot /Subtype /Link /Rect [0 0 10 10] /Dest [6 0 R /Fit] >>\nendobj\n\
         8 0 obj\n<< /Type /Annot /Subtype /Link /Rect [0 0 10 10] /Dest [3 0 R /Fit] >>\nendobj\n",
    );
    let (survey, named) = found(&document);
    assert_eq!(
        named,
        ["a Dest0StructArray, reached through a AnnotLink's /Dest"]
    );
    let places: Vec<usize> = survey.constructs().map(|(_, places)| places).collect();
    assert_eq!(places, [1]);
}

#[test]
fn a_key_pdf_2_0_added_to_an_action_is_found_through_a_cycle_of_actions() {
    // Table 202's `/SD` is "(PDF 2.0)". The action names itself as its `/Next`, which §12.6.2
    // does not forbid and the walk must survive.
    let document = document(
        "%PDF-2.0",
        "/OpenAction 5 0 R",
        "",
        "",
        "5 0 obj\n<< /Type /Action /S /GoTo /D [3 0 R /Fit] /SD [3 0 R /Fit] /Next 5 0 R >>\n\
         endobj\n",
    );
    let (survey, named) = found(&document);
    assert_eq!(named, ["the key /SD in a ActionGoTo"]);
    assert!(survey.is_complete());
}

#[test]
fn an_inline_images_length_is_found_in_the_content() {
    // Table 91: `Length` (`L`) is the one inline image entry marked "(PDF 2.0)".
    let document = document(
        "%PDF-2.0",
        "",
        "",
        "q 10 0 0 10 0 0 cm BI /W 1 /H 1 /BPC 8 /CS /G /L 1 ID \u{0}\nEI Q",
        "",
    );
    let (_, named) = found(&document);
    assert_eq!(named, [Construct::InlineImageLength.to_string()]);
}

/// What the survey finds in what a PDF/A-2 file may hold, as the report names each construct.
fn found_in_part_two(document: &Document) -> Vec<String> {
    let exam = Examination::new(document, Target::Two(Level::B));
    VersionSurvey::of_what_part_two_admits(&exam)
        .constructs()
        .map(|(construct, _)| construct.to_string())
        .collect()
}

#[test]
fn an_annotation_part_two_does_not_admit_is_not_read_for_part_two_but_its_appearance_is() {
    // ISO 32000-2 Table 171 lists `RichMedia` as "(PDF 2.0)", and ISO 19005-2 section 6.3.1
    // admits only the annotation types ISO 32000-1 defines, so no PDF/A-2 file holds this
    // annotation. Its normal appearance can stay in the archive on a page of its own, so the
    // appearance stream is still read, and Table 93's `/AF` in it is "(PDF 2.0)".
    let document = document(
        "%PDF-2.0",
        "",
        "/Annots [5 0 R]",
        "",
        "5 0 obj\n<< /Type /Annot /Subtype /RichMedia /Rect [0 0 10 10] /F 4 \
         /AP << /N 6 0 R >> /RichMediaContent << /Assets << /Names [] >> >> >>\nendobj\n\
         6 0 obj\n<< /Type /XObject /Subtype /Form /BBox [0 0 10 10] /AF [] /Length 0 >>\n\
         stream\n\nendstream\nendobj\n",
    );
    let (_, whole) = found(&document);
    assert!(
        whole
            .iter()
            .any(|named| named == "a AnnotRichMedia, reached through a ArrayOfAnnots's /*"),
        "{whole:?}"
    );
    let in_part_two = found_in_part_two(&document);
    assert!(
        in_part_two.iter().all(|named| !named.contains("RichMedia")),
        "{in_part_two:?}"
    );
    assert!(
        in_part_two
            .iter()
            .any(|named| named.starts_with("the key /AF in a ")),
        "{in_part_two:?}"
    );
}

#[test]
fn an_annotation_part_two_admits_is_read_for_part_two_as_it_is_for_the_file() {
    // Table 166's `/BM` on an annotation is "(PDF 2.0)", and a `Square` annotation is one ISO
    // 19005-2 section 6.3.1 admits, so the key is in what a PDF/A-2 file would hold.
    let document = document(
        "%PDF-2.0",
        "",
        "/Annots [5 0 R]",
        "",
        "5 0 obj\n<< /Type /Annot /Subtype /Square /Rect [0 0 10 10] /F 4 /BM /Multiply >>\n\
         endobj\n",
    );
    let (_, whole) = found(&document);
    assert_eq!(found_in_part_two(&document), whole);
    assert!(
        whole
            .iter()
            .any(|named| named.starts_with("the key /BM in a ")),
        "{whole:?}"
    );
}

#[test]
fn a_requirement_part_two_keeps_out_of_the_catalog_is_not_read_for_part_two() {
    // ISO 32000-2 Table 275's `Navigation` requirement type is PDF 2.0's: ISO 32000-1 section 12.10 has
    // `EnableJavaScripts` as the one type. ISO 19005-2 section 6.11 keeps the catalog's
    // `/Requirements` out of every PDF/A-2 file, so nothing the array holds is the header's to
    // answer for.
    let document = document(
        "%PDF-2.0",
        "/Requirements [5 0 R]",
        "",
        "",
        "5 0 obj\n<< /Type /Requirement /S /Navigation >>\nendobj\n",
    );
    let (_, whole) = found(&document);
    assert!(
        whole
            .iter()
            .any(|named| named.contains("RequirementsNavigation")),
        "{whole:?}"
    );
    let in_part_two = found_in_part_two(&document);
    assert!(in_part_two.is_empty(), "{in_part_two:?}");
}
