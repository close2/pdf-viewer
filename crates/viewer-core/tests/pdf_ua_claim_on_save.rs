//! What the viewer's save does to an ISO 14289 claim when the person brought an annotation in.
//!
//! The claim is settled once, in `pdf_model::pdfua` (ADR 4346): a save keeps a claim only where it
//! showed it kept it. An annotation an FDF file carries here is the person's addition, and what its
//! `/Contents` states is the description the parts ask of it.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly rather than \
              pass by doing nothing"
)]

use std::fmt::Write as _;

use viewer_core::{Command, DocumentId, Event, Viewer};

/// The document these tests open.
const DOCUMENT: DocumentId = DocumentId(1);

/// ISO 14289-2's Table 1: `pdfuaid:part` 2 and the revision part 2 makes required.
const PART_2: &str = "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF \
xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"><rdf:Description rdf:about=\"\" \
xmlns:pdfuaid=\"http://www.aiim.org/pdfua/ns/id/\" pdfuaid:part=\"2\" pdfuaid:rev=\"2024\"/>\
</rdf:RDF></x:xmpmeta>";

/// A tagged one-page file claiming part 2: one `P` in a `Document`, reached through §14.7.5.4's
/// parent tree, and no annotation yet — so the save has somewhere to file what is added.
fn part_2_file() -> Vec<u8> {
    let content = "/P <</MCID 0>> BDC EMC";
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R /Metadata 4 0 R /StructTreeRoot 5 0 R /MarkInfo << \
         /Marked true >> /ViewerPreferences << /DisplayDocTitle true >> /Lang (en-GB) >>"
            .to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /StructParents 0 /Contents 8 0 R \
         >>"
        .to_owned(),
        format!(
            "<< /Type /Metadata /Subtype /XML /Length {} >>\nstream\n{PART_2}\nendstream",
            PART_2.len()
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
    let mut out = String::from("%PDF-2.0\n");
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

/// The notes of `events` that name no page.
fn notes(events: &[Event]) -> Vec<String> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::Reported {
                page: None, notes, ..
            } => Some(notes.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

/// Opens [`part_2_file`], imports an FDF file carrying one ink annotation whose `/Contents` is
/// `contents`, saves, and answers the save's notes.
fn save_with_ink(contents: &str) -> Vec<String> {
    save_with_imported(&format!(
        "/Subtype /Ink /Rect [10 10 90 90] /InkList [[10 10 50 80 90 10]] /Contents {contents}"
    ))
}

/// Opens [`part_2_file`], imports an FDF file carrying one annotation on the first page whose
/// entries past `/Type` and `/Page` are `entries`, saves, and answers the save's notes.
fn save_with_imported(entries: &str) -> Vec<String> {
    let mut viewer = Viewer::new(800, 1000, 1.0);
    // Annex O's `fdf` is the headless way to have the viewer import a file (Table Annex O.4).
    let opened: Vec<Event> = viewer
        .handle(Command::Open {
            id: DOCUMENT,
            bytes: part_2_file().into(),
            password: None,
            fragment: Some("fdf=ink.fdf".to_owned()),
        })
        .collect();
    assert!(
        opened
            .iter()
            .any(|event| matches!(event, Event::NeedsFile { .. })),
        "{opened:?}"
    );
    // Table 245's `/Annots`, one annotation on the first page (`/Page` 0).
    let fdf = format!(
        "%FDF-1.2\n1 0 obj\n<< /FDF << /Annots [ << /Type /Annot /Page 0 {entries} >> ] >> \
         >>\nendobj\ntrailer\n<< /Root 1 0 R >>\n%%EOF\n"
    );
    viewer
        .handle(Command::Supply {
            purpose: viewer_core::Purpose::ImportData,
            bytes: Some(fdf.into_bytes()),
        })
        .for_each(drop);
    let saved: Vec<Event> = viewer.handle(Command::Save).collect();
    assert!(
        saved.iter().any(|event| matches!(
            event,
            Event::Saved { bytes, .. } if bytes.windows(7).any(|window| window == b"/Annots")
        )),
        "the save wrote the annotation: {saved:?}"
    );
    notes(&saved)
}

/// ISO 14289-2 section 8.9.2.4.8: "A Contents entry describing the author's intent shall be
/// provided." An empty text string is a `/Contents` entry that describes nothing, so a save
/// that brought one in takes part 2's claim and names why (ADR 4346), as the check refuses it.
#[test]
fn an_ink_annotation_with_empty_contents_takes_part_2_s_claim() {
    let notes = save_with_ink("()");
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("PDF/UA-2") && note.contains("no /Contents")),
        "{notes:?}"
    );
}

/// The passing half: an ink annotation whose `/Contents` describes it leaves the claim standing.
#[test]
fn an_ink_annotation_described_keeps_part_2_s_claim() {
    let notes = save_with_ink("(the signature of Ada Lovelace)");
    assert!(
        !notes.iter().any(|note| note.starts_with("PDF/UA")),
        "{notes:?}"
    );
}

/// Opens [`part_2_file`], attaches a file to its page through the viewer's own §7.11.4 attach,
/// saves, and answers the saved bytes and the save's notes.
fn save_with_page_attachment(description: Option<&str>) -> (Vec<u8>, Vec<String>) {
    let mut viewer = Viewer::new(800, 1000, 1.0);
    viewer
        .handle(Command::Open {
            id: DOCUMENT,
            bytes: part_2_file().into(),
            password: None,
            fragment: None,
        })
        .for_each(drop);
    let geometry = match viewer.query(viewer_core::Query::PageGeometry(0)) {
        viewer_core::Answer::Geometry(geometry) => Some(geometry),
        _ => None,
    }
    .expect("the page on the screen has a geometry");
    let at = (
        geometry.origin.0 + geometry.page.width * 0.5 * geometry.scale,
        geometry.origin.1 + geometry.page.height * 0.5 * geometry.scale,
    );
    viewer
        .handle(Command::Edit(viewer_core::Edit::Attach {
            bytes: b"the quarter's figures\n".to_vec().into(),
            name: "figures.txt".to_owned(),
            description: description.map(str::to_owned),
            mime: Some("text/plain".to_owned()),
            home: viewer_core::AttachHome::Page { at },
        }))
        .for_each(drop);
    let saved: Vec<Event> = viewer.handle(Command::Save).collect();
    let bytes = saved
        .iter()
        .find_map(|event| match event {
            Event::Saved { bytes, .. } => Some(bytes.clone()),
            _ => None,
        })
        .expect("the save wrote the file");
    (bytes, notes(&saved))
}

/// ISO 14289-2 section 8.9.2.4.10 asks the file specification a file attachment annotation
/// references to include an `/AFRelationship` entry. The viewer's attach writes Table 43's `/AFRelationship` on the file
/// specification its annotation references, as `Unspecified` — "Unspecified shall be used when
/// the relationship is not known" — so a file attached to a page of a part 2 document leaves the
/// claim standing (ADR 4821).
#[test]
fn a_file_attached_to_a_page_keeps_part_2_s_claim() {
    let (bytes, notes) = save_with_page_attachment(Some("the quarter's figures"));
    assert!(
        bytes
            .windows(b"/AFRelationship /Unspecified".len())
            .any(|window| window == b"/AFRelationship /Unspecified"),
        "the file specification states its relationship"
    );
    assert!(
        !notes.iter().any(|note| note.starts_with("PDF/UA")),
        "{notes:?}"
    );
    let saved = pdf_syntax::Document::open(bytes).expect("the saved file opens");
    let claim = pdf_model::pdfua::Claim::of(&saved).expect("the saved file still claims part 2");
    let unmet = pdf_model::pdfua::check(&saved, &claim);
    assert!(
        !unmet.iter().any(|unmet| matches!(
            unmet,
            pdf_model::pdfua::Unmet::FileSpecification {
                entry: "AFRelationship",
                ..
            }
        )),
        "{unmet:?}"
    );
}

/// ISO 14289-2 section 8.9.2.3: "When both RC and Contents entries are present, they shall be
/// textually equivalent." A note an FDF file brings in whose rich text says something its
/// `/Contents` does not takes part 2's claim, and names why; the same note whose rich text is its
/// `/Contents` keeps it (ADR 4824).
#[test]
fn a_note_whose_rich_text_is_not_its_contents_takes_part_2_s_claim() {
    let note = |rich: &str| {
        format!(
            "/Subtype /Text /Rect [10 10 30 30] /Contents (Check the totals) /RC (<?xml \
             version=\"1.0\"?><body xmlns=\"http://www.w3.org/1999/xhtml\"><p>{rich}</p></body>)"
        )
    };
    let notes = save_with_imported(&note("Ignore the totals"));
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("PDF/UA-2") && note.contains("rich text")),
        "{notes:?}"
    );
    let notes = save_with_imported(&note("Check the totals"));
    assert!(
        !notes.iter().any(|note| note.starts_with("PDF/UA")),
        "{notes:?}"
    );
}
