//! A value typed into a field of a document claiming PDF/UA, in a `/DA` font the window draws from
//! a face of this machine's at widths not the face's own, keeps the claim: the save embeds that
//! face fitted to the widths and renamed as this program's own, where its `OS/2` `fsType` permits
//! embedding, and names the licence as the loss where it does not (ADR 5493, `doc/questions/A2116`).
//!
//! Its own binary because it turns the machine's fonts off for the whole process —
//! `pdf_font::substitute::no_machine_fonts` cannot be undone — and hands the window its faces
//! through `pdf_font::provider`'s port, the one a confined worker is given faces through. So the
//! faces are the repository's own synthetic fixtures (`fixtures/opentype-selection`, rectangles
//! authored for the tests), and nothing here depends on which faces this machine has:
//!
//! - a sans-serif request is answered with the `glyf` fixture, `fsType` 0x0004 (preview and print);
//! - a serif request with the OpenType `CFF ` fixture, `fsType` 0x0004;
//! - a fixed-pitch request with the `glyf` fixture restated to `fsType` 0x0002 (restricted).
//!
//! ISO 14289-1 section 7.21.4.1 wants every font used for rendering embedded, and section 7.21.5
//! the widths of the dictionary and of the program consistent within 1/1000 unit.

#![expect(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "a test's failure is its purpose, and these helpers run outside #[test] bodies \
              where `allow-panic-in-tests` does not reach; the fixtures' offsets are their own"
)]

use std::fmt::Write as _;
use std::sync::Once;

use pdf_model::pdfua::{Settlement, Unshown};
use pdf_model::view::{Entered, LanguageTag, ViewState};
use pdf_syntax::{Document, Object, ObjectId};

/// The `glyf` fixture: `.notdef`, `A` and `B`, each advanced 500 of 1 000 units.
const GLYF: &[u8] = include_bytes!("fixtures/opentype-selection/glyf.ttf");

/// The OpenType `CFF ` fixture, name-keyed, with `A` and `B` advanced 500 of 1 000 units.
const CFF: &[u8] = include_bytes!("fixtures/opentype-selection/cff.otf");

/// The width every code is stated at, narrower than the faces' 500 so the window fits them
/// (ADR 0358).
const WIDTH: f32 = 0.4;

/// ISO 14289-1 section 7.21.1's identification of part 1, with the title section 7.1 asks for.
const PART_1: &str = "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\
<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
<rdf:Description rdf:about=\"\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
<dc:title><rdf:Alt><rdf:li xml:lang=\"x-default\">A title</rdf:li></rdf:Alt></dc:title></rdf:Description>\
<rdf:Description rdf:about=\"\" xmlns:pdfuaid=\"http://www.aiim.org/pdfua/ns/id/\">\
<pdfuaid:part>1</pdfuaid:part></rdf:Description></rdf:RDF></x:xmpmeta><?xpacket end=\"w\"?>";

/// The `glyf` fixture with its `OS/2` `fsType` restated as restricted-licence embedding (bit 1),
/// its checksums left as they were: the permission is read from the field, and the face is drawn.
fn restricted() -> Vec<u8> {
    let mut face = GLYF.to_vec();
    let count = usize::from(u16::from_be_bytes([face[4], face[5]]));
    let os2 = (0..count)
        .map(|record| 12 + 16 * record)
        .find(|&record| &face[record..record + 4] == b"OS/2")
        .map(|record| {
            usize::try_from(u32::from_be_bytes([
                face[record + 8],
                face[record + 9],
                face[record + 10],
                face[record + 11],
            ]))
            .expect("an offset")
        })
        .expect("the fixture's OS/2 table");
    // `fsType` is the `OS/2` table's fifth field, at byte 8.
    face[os2 + 8..os2 + 10].copy_from_slice(&0x0002_u16.to_be_bytes());
    face
}

/// The port's answer: one fixture face per generic family the request names.
fn ask(request: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let (request, _, skip) = pdf_font::provider::decode_request(request)?;
    if skip > 0 {
        return None;
    }
    let (name, face) = match request.family {
        pdf_font::substitute::Family::SansSerif => ("AuditGlyf", GLYF.to_vec()),
        pdf_font::substitute::Family::Serif => ("AuditCFF", CFF.to_vec()),
        pdf_font::substitute::Family::Monospace => ("AuditRestricted", restricted()),
        _ => return None,
    };
    Some((pdf_font::provider::encode_identity(name), face))
}

/// Turns the machine's fonts off and arms the port, once for the process.
fn faces_from_the_fixtures() {
    static ARMED: Once = Once::new();
    ARMED.call_once(|| {
        pdf_font::substitute::no_machine_fonts();
        pdf_font::provider::faces_come_from(ask);
    });
}

/// A part 1 file with one text field, tagged as a `Form`, whose `/DA` names `/F1` from `/DR`:
/// object 12, an unembedded TrueType font named `base_font`, described without a program by
/// `flags` (Table 121: 1 fixed pitch, 2 serif, 32 nonsymbolic) and stated at [`WIDTH`] for `A`
/// and `B`.
fn a_form(base_font: &str, flags: u32) -> Document {
    let width = WIDTH * 1000.0;
    let content = "/P <</MCID 0>> BDC EMC";
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R /Metadata 4 0 R /StructTreeRoot 5 0 R /MarkInfo << \
         /Marked true >> /ViewerPreferences << /DisplayDocTitle true >> /Lang (en-GB) \
         /AcroForm << /Fields [10 0 R] /DA (/F1 12 Tf 0 g) /DR << /Font << /F1 12 0 R >> >> >> >>"
            .to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /StructParents 0 /Contents 8 0 R \
         /Tabs /S /Annots [10 0 R] >>"
            .to_owned(),
        format!(
            "<< /Type /Metadata /Subtype /XML /Length {} >>\nstream\n{PART_1}\nendstream",
            PART_1.len()
        ),
        "<< /Type /StructTreeRoot /K 6 0 R /ParentTree 7 0 R /ParentTreeNextKey 2 >>".to_owned(),
        "<< /Type /StructElem /S /Document /P 5 0 R /K [9 0 R 11 0 R] >>".to_owned(),
        "<< /Nums [0 [9 0 R] 1 11 0 R] >>".to_owned(),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
        "<< /Type /StructElem /S /P /P 6 0 R /Pg 3 0 R /K 0 >>".to_owned(),
        "<< /Type /Annot /Subtype /Widget /FT /Tx /T (Name) /TU (Your name) /Rect [20 20 120 40] \
         /F 4 /P 3 0 R /StructParent 1 >>"
            .to_owned(),
        "<< /Type /StructElem /S /Form /P 6 0 R /Pg 3 0 R /K << /Type /OBJR /Obj 10 0 R /Pg 3 0 \
         R >> >>"
            .to_owned(),
        format!(
            "<< /Type /Font /Subtype /TrueType /BaseFont /{base_font} /Encoding /WinAnsiEncoding \
             /FirstChar 65 /LastChar 66 /Widths [{width} {width}] /FontDescriptor << /Type \
             /FontDescriptor /FontName /{base_font} /Flags {flags} /FontBBox [0 0 1000 1000] \
             /ItalicAngle 0 /Ascent 800 /Descent -200 /CapHeight 700 /StemV 80 >> >>"
        ),
    ];
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index + 1);
    }
    let xref_at = out.len();
    let size = objects.len() + 1;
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

/// `ABBA` typed into the field and saved: the settlement, and the file written.
fn typed(document: &Document) -> (Settlement, Document) {
    let mut view = ViewState::of(document);
    view.set_typing_language(LanguageTag::stated("en-GB").expect("a tag"));
    assert_eq!(
        view.set_field(document, "Name", &Entered::Text("ABBA".into())),
        1
    );
    let written = view.save(document).expect("it can be written");
    let saved = Document::open(written.bytes).expect("what was written opens");
    (written.accessibility, saved)
}

/// The producer's font, object 12, as the window loads it.
fn the_producers(document: &Document) -> (pdf_syntax::Dictionary, pdf_font::LoadedFont) {
    let font = document.get(ObjectId::new(12, 0));
    let font = font.as_dict().expect("the producer's font").clone();
    let loaded = pdf_font::LoadedFont::load(document, &font, "F1").expect("the window loads it");
    (font, loaded)
}

/// The font the saved appearance names under `/F1`, a font beside the producer's, and its
/// descriptor.
fn written_font(saved: &Document) -> (pdf_syntax::Dictionary, pdf_syntax::Dictionary) {
    let (font, at) = named_by_the_appearance(saved);
    assert_ne!(at, ObjectId::new(12, 0), "a font beside the producer's");
    let descriptor = saved
        .get_key(&font, "FontDescriptor")
        .as_dict()
        .cloned()
        .expect("a descriptor");
    (font, descriptor)
}

/// The decoded program under `key` of `descriptor`, and its stream's `/Subtype`.
fn program(saved: &Document, descriptor: &pdf_syntax::Dictionary, key: &str) -> (Vec<u8>, Vec<u8>) {
    let Object::Stream(file) = saved.get_key(descriptor, key) else {
        panic!("Table 124's /{key}");
    };
    let subtype = saved
        .get_key(&file.dict, "Subtype")
        .as_name()
        .map_or_default(|name| name.as_bytes().to_vec());
    let bytes = saved
        .decoded_stream_data(&file)
        .expect("the program decodes");
    (bytes.to_vec(), subtype)
}

/// Every typed code of the written font drawn as the window drew the producer's: its program's
/// advance the stated width within 1/1000 unit, and its outline the fitted one within the
/// rounding the copy's writer states.
fn drawn_as_the_window_drew(
    window: &pdf_font::LoadedFont,
    saved: &Document,
    font: &pdf_syntax::Dictionary,
    program: &[u8],
) {
    let embedded = pdf_font::LoadedFont::load(saved, font, "F1").expect("the embedded font");
    assert!(
        embedded.substitute_program().is_none(),
        "drawn from the file"
    );
    let within = pdf_font::stretch::within_in_ems(program).expect("the copy's em");
    for byte in *b"AB" {
        let code = pdf_font::Code::single_byte(byte);
        let own = embedded
            .program_advance(code)
            .expect("the program advances the glyph");
        assert!(
            (own - WIDTH).abs() <= 0.001 && embedded.advance(code).to_bits() == WIDTH.to_bits(),
            "code {byte}: the program's {own} against the stated {WIDTH}"
        );
        let (drawn, written) = (
            window.outline(code).expect("the window draws the glyph"),
            embedded.outline(code).expect("the copy draws the glyph"),
        );
        assert!(
            pdf_font::fitted::draws_as_written(&drawn, &written, within),
            "code {byte}: the copy draws what the window drew"
        );
    }
}

/// Every family, full and PostScript name a program's `name` table states.
fn identities(program: &[u8]) -> Vec<String> {
    use read_fonts::TableProvider as _;
    use read_fonts::tables::name::NameId;
    let font = read_fonts::FontRef::new(program).expect("an sfnt");
    let name = font.name().expect("a name table");
    name.name_record()
        .iter()
        .filter(|record| {
            [
                NameId::FAMILY_NAME,
                NameId::FULL_NAME,
                NameId::POSTSCRIPT_NAME,
            ]
            .contains(&record.name_id())
        })
        .map(|record| {
            record
                .string(name.string_data())
                .expect("a record decodes")
                .chars()
                .collect()
        })
        .collect()
}

/// Whether every identity the copy states is this program's own, and it states some.
fn names_no_face(program: &[u8]) -> bool {
    let stated = identities(program);
    !stated.is_empty() && stated.iter().all(|name| name == "QuorraText")
}

#[test]
fn a_typed_value_in_a_machines_glyf_face_at_widths_not_its_own_embeds_it_fitted() {
    faces_from_the_fixtures();
    let document = a_form("AuditGlyf", 32);
    let (_, window) = the_producers(&document);
    assert_eq!(
        window.substitute_program(),
        Some(GLYF),
        "the window draws the machine's face"
    );
    assert!(window.stretch() < 1.0, "the window draws the face fitted");
    let (settlement, saved) = typed(&document);
    assert!(matches!(settlement, Settlement::Kept(_)), "{settlement:?}");
    let (font, descriptor) = written_font(&saved);
    let (program, subtype) = program(&saved, &descriptor, "FontFile2");
    assert!(subtype.is_empty(), "a /FontFile2 states no /Subtype");
    assert_ne!(program, GLYF, "a copy, not the face");
    assert!(names_no_face(&program), "{:?}", identities(&program));
    drawn_as_the_window_drew(&window, &saved, &font, &program);
}

#[test]
fn a_typed_value_in_a_machines_cff_face_at_widths_not_its_own_embeds_it_fitted() {
    faces_from_the_fixtures();
    let document = a_form("AuditSerif", 34);
    let (_, window) = the_producers(&document);
    assert_eq!(
        window.substitute_program(),
        Some(CFF),
        "the window draws the machine's face"
    );
    assert!(window.stretch() < 1.0, "the window draws the face fitted");
    let (settlement, saved) = typed(&document);
    assert!(matches!(settlement, Settlement::Kept(_)), "{settlement:?}");
    let (font, descriptor) = written_font(&saved);
    // Table 124: an OpenType program whose `CFF ` table has no CIDFont operators goes under a
    // `Type1` dictionary as `/FontFile3` `/OpenType`.
    assert_eq!(
        saved
            .get_key(&font, "Subtype")
            .as_name()
            .map(pdf_syntax::Name::as_bytes),
        Some(&b"Type1"[..])
    );
    let (program, subtype) = program(&saved, &descriptor, "FontFile3");
    assert_eq!(subtype, b"OpenType");
    assert_ne!(program, CFF, "a copy, not the face");
    assert!(names_no_face(&program), "{:?}", identities(&program));
    drawn_as_the_window_drew(&window, &saved, &font, &program);
}

#[test]
fn a_machines_face_whose_licence_forbids_embedding_removes_the_claim_saying_so() {
    faces_from_the_fixtures();
    let document = a_form("AuditFixed", 33);
    let (_, window) = the_producers(&document);
    assert_eq!(
        window.substitute_program(),
        Some(restricted().as_slice()),
        "the window draws the restricted face"
    );
    let (settlement, saved) = typed(&document);
    assert!(
        matches!(&settlement, Settlement::Removed { because, .. }
            if because == &[Unshown::FieldFontEmbeddingForbidden]),
        "{settlement:?}"
    );
    let (font, _) = named_by_the_appearance(&saved);
    assert_ne!(
        pdf_font::shown::embedding(&saved, &font),
        pdf_font::shown::Embedding::Embedded,
        "no program of the face is written"
    );
}

/// The font the saved appearance names under `/F1`, and its object: one beside the producer's where
/// the save embedded a program, and the producer's where it refused.
fn named_by_the_appearance(saved: &Document) -> (pdf_syntax::Dictionary, ObjectId) {
    let annot = saved.get(ObjectId::new(10, 0));
    let Some(Object::Stream(normal)) = annot
        .as_dict()
        .and_then(|annot| saved.get_key(annot, "AP").as_dict().cloned())
        .map(|ap| saved.get_key(&ap, "N"))
    else {
        panic!("the save wrote a normal appearance");
    };
    let fonts = saved
        .get_key(&normal.dict, "Resources")
        .as_dict()
        .map(|resources| saved.get_key(resources, "Font"))
        .and_then(|fonts| fonts.as_dict().cloned())
        .expect("the appearance's fonts");
    let at = match fonts.get("F1") {
        Some(Object::Reference(at)) => *at,
        _ => panic!("the appearance names its font by reference"),
    };
    (saved.get(at).as_dict().expect("a font").clone(), at)
}
