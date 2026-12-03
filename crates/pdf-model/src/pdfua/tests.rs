//! The identification read, the decision settled, and the check, each against a packet or a file
//! whose every entry comes from ISO 14289-1 or ISO 14289-2.

use std::collections::BTreeMap;

use pdf_syntax::{Document, Object, ObjectId};

use super::{Claim, How, Settlement, Unmet, Unshown, check, settle_packet, settle_update};
use crate::xmp::{DC, PDFUAID, Xmp};

/// Part 1's Table 1, written as child elements, beside `dc:title` (part 1 §7.1).
const PART_1: &str = "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\
<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
<rdf:Description rdf:about=\"\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
<dc:title><rdf:Alt><rdf:li xml:lang=\"x-default\">A title</rdf:li></rdf:Alt></dc:title></rdf:Description>\
<rdf:Description rdf:about=\"\" xmlns:pdfuaid=\"http://www.aiim.org/pdfua/ns/id/\">\
<pdfuaid:part>1</pdfuaid:part></rdf:Description></rdf:RDF></x:xmpmeta><?xpacket end=\"w\"?>";

/// Part 2's Table 1, written as attributes, and under a prefix other than the required one:
/// a prefix is not a name, so this is still the identification.
const PART_2: &str = "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
<rdf:Description rdf:about=\"\" xmlns:ua=\"http://www.aiim.org/pdfua/ns/id/\" ua:part=\"2\" ua:rev=\"2024\"/>\
</rdf:RDF></x:xmpmeta>";

/// A tagged one-page file whose catalog's packet is `packet`, with `catalog_extra` in the catalog.
fn tagged(packet: &str, catalog_extra: &str) -> Document {
    use std::fmt::Write as _;
    let objects = [
        format!(
            "<< /Type /Catalog /Pages 2 0 R /Metadata 4 0 R /StructTreeRoot 5 0 R \
             /MarkInfo << /Marked true >> {catalog_extra}>>"
        ),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] >>".to_owned(),
        format!(
            "<< /Type /Metadata /Subtype /XML /Length {} >>\nstream\n{packet}\nendstream",
            packet.len()
        ),
        "<< /Type /StructTreeRoot >>".to_owned(),
    ];
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index.saturating_add(1));
    }
    let xref_at = out.len();
    let _ = write!(out, "xref\n0 6\n0000000000 65535 f \n");
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    Document::open(out.into_bytes()).expect("a valid file")
}

/// ISO 14289-1 clause 5: `pdfuaid:part` is the part; amendments and corrigenda are optional.
#[test]
fn part_1_s_identification_is_read() {
    let claim =
        Claim::in_packet(&Xmp::parse(PART_1.as_bytes()).expect("a packet")).expect("a claim");
    assert_eq!(claim.part_number(), Some(1));
    assert_eq!(claim.revision, None);
    assert_eq!(claim.name(), "PDF/UA-1");
}

/// ISO 14289-2 clause 5: `pdfuaid:rev` beside the part, read through the namespace whatever the
/// prefix.
#[test]
fn part_2_s_identification_is_read_with_its_revision() {
    let claim =
        Claim::in_packet(&Xmp::parse(PART_2.as_bytes()).expect("a packet")).expect("a claim");
    assert_eq!(claim.part_number(), Some(2));
    assert_eq!(claim.revision.as_deref(), Some("2024"));
    assert_eq!(claim.name(), "PDF/UA-2 (2024)");
}

/// A writer with nothing it cannot show keeps the claim and the packet's bytes.
#[test]
fn nothing_unshown_keeps_the_claim() {
    let (bytes, settlement) = settle_packet(PART_1.as_bytes(), &[]);
    assert_eq!(bytes, PART_1.as_bytes());
    assert!(matches!(settlement, Settlement::Kept(_)));
}

/// A writer that cannot show the part kept loses the identification, and only it: `dc:title`
/// stays, and the loss names the part.
#[test]
fn something_unshown_cuts_the_identification_and_names_the_loss() {
    for packet in [PART_1, PART_2] {
        let (bytes, settlement) = settle_packet(packet.as_bytes(), &[Unshown::TitleRemoved]);
        let read = Xmp::parse(&bytes).expect("still a packet");
        assert_eq!(read.text(PDFUAID, "part"), None);
        assert_eq!(read.text(PDFUAID, "rev"), None);
        if packet == PART_1 {
            assert_eq!(read.text(DC, "title"), Some("A title"));
        }
        assert!(matches!(
            &settlement,
            Settlement::Removed {
                how: How::Identification,
                ..
            }
        ));
        let loss = settlement.loss().expect("a loss");
        assert!(loss.starts_with("PDF/UA-"), "{loss}");
        assert!(loss.contains("identification removed"), "{loss}");
    }
}

/// The incremental writers' route: the update gains the packet without the claim, at the object
/// the catalog names.
#[test]
fn an_update_gains_the_packet_without_the_claim() {
    let document = tagged(PART_1, "");
    let mut replacements: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let settlement = settle_update(
        &document,
        &[Unshown::AnnotationsOutsideTree],
        &mut replacements,
    );
    assert!(matches!(settlement, Settlement::Removed { .. }));
    let written = replacements
        .get(&ObjectId {
            number: 4,
            generation: 0,
        })
        .and_then(Object::as_stream)
        .expect("the packet replaced in its own object");
    let read = Xmp::parse(&written.data).expect("a packet");
    assert_eq!(read.text(PDFUAID, "part"), None);

    let mut untouched: BTreeMap<ObjectId, Object> = BTreeMap::new();
    assert!(matches!(
        settle_update(&document, &[], &mut untouched),
        Settlement::Kept(_)
    ));
    assert!(untouched.is_empty());
}

/// Part 1 §7.1's `dc:title` and `/DisplayDocTitle`, read by the check.
#[test]
fn the_check_reads_the_title_and_its_display() {
    let claim =
        Claim::in_packet(&Xmp::parse(PART_1.as_bytes()).expect("a packet")).expect("a claim");
    let meets = tagged(PART_1, "/ViewerPreferences << /DisplayDocTitle true >> ");
    assert_eq!(check(&meets, &claim), Vec::new());
    let undisplayed = tagged(PART_1, "");
    assert_eq!(check(&undisplayed, &claim), vec![Unmet::TitleNotDisplayed]);
}

/// Part 2 clause 5 requires `pdfuaid:rev`; a part 2 claim without it is unmet. The file's empty
/// structure tree root holds no `Document`, which ISO 14289-2 section 8.2.5.2 also requires.
#[test]
fn part_2_without_its_revision_is_unmet() {
    let claim = Claim {
        part: "2".to_owned(),
        revision: None,
        amendment: None,
        corrigenda: None,
    };
    let document = tagged(PART_1, "/ViewerPreferences << /DisplayDocTitle true >> ");
    assert_eq!(
        check(&document, &claim),
        vec![Unmet::Revision, Unmet::DocumentRoot]
    );
}

/// 2505-P02: a markup a person adds is not filed into the structure tree, so the viewer's save
/// writes the packet without the claim and says so; a save that adds nothing keeps it.
#[test]
fn the_viewers_save_settles_the_claim() {
    let document = tagged(PART_1, "/ViewerPreferences << /DisplayDocTitle true >> ");
    let page = ObjectId {
        number: 3,
        generation: 0,
    };
    let mut view = crate::view::ViewState::of(&document);
    view.add_markup(
        &document,
        page,
        crate::view::Markup::Highlight,
        [1.0, 1.0, 0.0],
        &[[10.0, 110.0, 90.0, 110.0, 10.0, 100.0, 90.0, 100.0]],
    )
    .expect("one quadrilateral is something to mark up");
    let written = view.save(&document).expect("it can be written");
    let loss = written.accessibility.loss().expect("the claim went");
    assert!(
        loss.starts_with("PDF/UA-1 identification removed"),
        "{loss}"
    );
    let saved = Document::open(written.bytes).expect("what was written opens");
    assert_eq!(Claim::of(&saved), None);

    let untouched = crate::view::ViewState::of(&document)
        .save(&document)
        .expect("it can be written");
    assert!(matches!(untouched.accessibility, Settlement::Kept(_)));
    assert!(untouched.unchanged);
}

/// A file of `objects`, numbered from 1, with the first as the catalog.
fn file_of(objects: &[String]) -> Document {
    use std::fmt::Write as _;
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
    Document::open(out.into_bytes()).expect("a valid file")
}

/// A part 1 file meeting its part: one page whose one marked-content sequence is a `P` in a
/// `Document`, reached through §14.7.5.4's parent tree, and no annotation yet.
fn conforming_part_1() -> Document {
    let content = "/P <</MCID 0>> BDC EMC";
    file_of(&[
        "<< /Type /Catalog /Pages 2 0 R /Metadata 4 0 R /StructTreeRoot 5 0 R /MarkInfo << \
         /Marked true >> /ViewerPreferences << /DisplayDocTitle true >> >>"
            .to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /StructParents 0 /Contents 8 0 R >>"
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
    ])
}

/// The page of [`conforming_part_1`].
const PAGE: ObjectId = ObjectId {
    number: 3,
    generation: 0,
};

/// 2505-P02: a note a person adds to a PDF/UA document is filed into the structure tree in the
/// same update — an `Annot` element holding Table 358's object reference, after the page's own
/// content, its key in the parent tree and `/Tabs /S` on the page (ISO 14289-1 sections 7.18.1 and
/// 7.18.3) — so the save keeps the claim and the part is still met.
#[test]
fn a_note_added_by_the_viewer_is_filed_and_keeps_the_claim() {
    let document = conforming_part_1();
    let claim = Claim::of(&document).expect("a claim");
    assert_eq!(
        check(&document, &claim),
        Vec::new(),
        "the input meets part 1"
    );
    let mut view = crate::view::ViewState::of(&document);
    let note = view
        .add_free_text(
            &document,
            PAGE,
            [20.0, 20.0, 120.0, 60.0],
            "A note",
            [0.0; 3],
        )
        .expect("a box is something to write in");
    let written = view.save(&document).expect("it can be written");
    assert!(
        matches!(written.accessibility, Settlement::Kept(_)),
        "{:?}",
        written.accessibility.loss()
    );
    let saved = Document::open(written.bytes).expect("what was written opens");
    assert_eq!(check(&saved, &claim), Vec::new());
    let annot = saved.get(note);
    let key = saved
        .get_key(annot.as_dict().expect("a dictionary"), "StructParent")
        .as_integer()
        .expect("filed");
    assert_eq!(key, 1, "§14.7.5.4's next key");
    let document_element = saved.get(ObjectId {
        number: 6,
        generation: 0,
    });
    let kids = saved.get_key(document_element.as_dict().expect("an element"), "K");
    assert_eq!(
        kids.as_array().map(<[Object]>::len),
        Some(2),
        "after the page's P"
    );
}

/// A highlight a person adds is filed too, and states no `/Contents`: part 1 section 7.18.1's
/// description is the person's to write, so the claim goes and the loss names why.
#[test]
fn a_highlight_without_contents_is_filed_and_named() {
    let document = conforming_part_1();
    let mut view = crate::view::ViewState::of(&document);
    let highlight = view
        .add_markup(
            &document,
            PAGE,
            crate::view::Markup::Highlight,
            [1.0, 1.0, 0.0],
            &[[10.0, 110.0, 90.0, 110.0, 10.0, 100.0, 90.0, 100.0]],
        )
        .expect("one quadrilateral is something to mark up");
    let written = view.save(&document).expect("it can be written");
    let loss = written.accessibility.loss().expect("the claim went");
    assert!(loss.contains("no /Contents"), "{loss}");
    let saved = Document::open(written.bytes).expect("what was written opens");
    let annot = saved.get(highlight);
    assert!(
        annot
            .as_dict()
            .is_some_and(|annot| annot.get("StructParent").is_some()),
        "filed all the same"
    );
}

/// The heading census part 1 section 7.4.4 needs of documents being joined.
#[test]
fn the_heading_census_finds_a_mixture() {
    use super::Headings;
    let strong = Headings {
        generic: true,
        numbered: false,
    };
    let weak = Headings {
        generic: false,
        numbered: true,
    };
    let strong_with_numbers = Headings {
        generic: true,
        numbered: true,
    };
    assert!(Headings::mixed(&[strong, weak]));
    assert!(!Headings::mixed(&[strong, strong_with_numbers]));
    assert!(!Headings::mixed(&[weak, weak]));
    assert_eq!(Headings::of(&conforming_part_1()), Headings::default());
}

/// A page whose content is a table cell: Annex L's Table L.2 lists no `Annot` among a row's
/// children, so the note's element is filed beside the whole table, not in its row.
#[test]
fn a_note_on_a_table_is_filed_beside_the_table() {
    let content = "/TD <</MCID 0>> BDC EMC";
    let document = file_of(&[
        "<< /Type /Catalog /Pages 2 0 R /Metadata 4 0 R /StructTreeRoot 5 0 R /MarkInfo << \
         /Marked true >> /ViewerPreferences << /DisplayDocTitle true >> >>"
            .to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /StructParents 0 /Contents 8 0 R >>"
            .to_owned(),
        format!(
            "<< /Type /Metadata /Subtype /XML /Length {} >>\nstream\n{PART_1}\nendstream",
            PART_1.len()
        ),
        "<< /Type /StructTreeRoot /K 6 0 R /ParentTree 7 0 R /ParentTreeNextKey 1 >>".to_owned(),
        "<< /Type /StructElem /S /Document /P 5 0 R /K [10 0 R] >>".to_owned(),
        "<< /Nums [0 [9 0 R]] >>".to_owned(),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
        "<< /Type /StructElem /S /TD /P 11 0 R /Pg 3 0 R /K 0 >>".to_owned(),
        "<< /Type /StructElem /S /Table /P 6 0 R /K [11 0 R] >>".to_owned(),
        "<< /Type /StructElem /S /TR /P 10 0 R /K [9 0 R] >>".to_owned(),
    ]);
    let mut view = crate::view::ViewState::of(&document);
    let note = view
        .add_free_text(
            &document,
            PAGE,
            [20.0, 20.0, 120.0, 60.0],
            "A note",
            [0.0; 3],
        )
        .expect("a box is something to write in");
    let written = view.save(&document).expect("it can be written");
    assert!(matches!(written.accessibility, Settlement::Kept(_)));
    let saved = Document::open(written.bytes).expect("what was written opens");
    let annot = saved.get(note);
    let key = saved
        .get_key(annot.as_dict().expect("a dictionary"), "StructParent")
        .as_integer()
        .expect("filed");
    let parent_tree = saved.get(ObjectId {
        number: 7,
        generation: 0,
    });
    let element = pdf_syntax::tree::lookup_unresolved(
        parent_tree.as_dict().expect("a number tree"),
        &pdf_syntax::tree::TreeKey::Number(key),
        &|object| saved.resolve(object),
    )
    .and_then(|element| element.as_reference())
    .expect("the parent tree names the element");
    let element = saved.get(element);
    assert_eq!(
        saved
            .get_key(element.as_dict().expect("an element"), "P")
            .as_dict()
            .and_then(|parent| parent.get("S").and_then(Object::as_name).cloned())
            .map(|name| name.as_bytes().to_vec()),
        Some(b"Document".to_vec())
    );
}
