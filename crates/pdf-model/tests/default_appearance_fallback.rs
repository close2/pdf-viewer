//! A value a person entered, whose `/DA` names no font that can set it, is still written with an
//! appearance (ISO 32000-2 §12.5.2, §12.7.4.3; ADR 6093).
//!
//! §12.5.2 has a writer include an appearance dictionary, and §12.7.4.3 builds a field's from its
//! `/DA` and its value. Where the `/DA` states no `Tf`, or names a font that cannot set any text,
//! the clause's construction has no face to set in; the value a person typed is then set in the
//! compiled-in Helvetica under a resource name the stream's resources do not hold, with every other
//! operator the `/DA` states, and the shortfall is reported. The file's own value keeps the
//! refusal: a stream the producer wrote is the producer's to draw (control below).

#![expect(
    clippy::expect_used,
    reason = "a failing assertion is the purpose of this integration test"
)]

use std::fmt::Write as _;

use pdf_model::view::{Entered, ViewState};
use pdf_syntax::{Dictionary, Document, FileBytes, ObjectId};

/// A classic-xref file whose objects are `objects`, numbered from 1.
fn assemble(objects: &[String]) -> Vec<u8> {
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = writeln!(out, "{} 0 obj\n{body}\nendobj", index.saturating_add(1));
    }
    let xref_at = out.len();
    let size = objects.len().saturating_add(1);
    let _ = writeln!(out, "xref\n0 {size}\n0000000000 65535 f ");
    for offset in offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    out.into_bytes()
}

fn open(bytes: Vec<u8>) -> Document {
    let document = Document::open(FileBytes::from(bytes)).expect("the file parses");
    assert!(!document.was_recovered(), "the cross references are exact");
    document
}

const OLD: &str = "/Tx BMC BT 2 5 Td (old) Tj ET EMC";
const WIDGET: ObjectId = ObjectId::new(5, 0);

/// One page, one annotation (object 5) whose body is `annotation`; object 6 is `/DR`'s `/Helv`,
/// object 7 a stream `OLD` for an `/AP` to name, object 8 `/DR`'s `/F1`, `f1`.
fn one_annotation(annotation: &str, f1: &str) -> Document {
    open(assemble(&[
        "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [5 0 R] \
         /DR << /Font << /Helv 6 0 R /F1 8 0 R >> >> >> >>"
            .to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 240 100] /Resources << >> \
         /Annots [5 0 R] >>"
            .to_owned(),
        "<< >>".to_owned(),
        annotation.to_owned(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_owned(),
        format!(
            "<< /Type /XObject /Subtype /Form /BBox [0 0 200 20] /Length {} >>\nstream\n{OLD}\nendstream",
            OLD.len()
        ),
        f1.to_owned(),
    ]))
}

fn text_field(default_appearance: &str) -> String {
    format!(
        "<< /Type /Annot /Subtype /Widget /FT /Tx /T (a) /F 4 /Rect [10 60 210 80] \
         {default_appearance} /AP << /N 7 0 R >> >>"
    )
}

const PLAIN_F1: &str = "<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>";

/// The saved annotation's `/AP` `/N`: its content, and the font its resources hold under the
/// name its `Tf` sets.
fn written_normal(document: &Document) -> (String, Dictionary) {
    let annotation = document
        .get(WIDGET)
        .as_dict()
        .cloned()
        .expect("a dictionary");
    let appearances = document
        .get_key(&annotation, "AP")
        .as_dict()
        .cloned()
        .expect("the saved annotation has an /AP");
    let normal = document.get_key(&appearances, "N");
    let stream = normal.as_stream().expect("its /N is a stream");
    let content = String::from_utf8_lossy(
        &document
            .decoded_stream_data(stream)
            .expect("the written stream decodes"),
    )
    .into_owned();
    let set = content
        .split_whitespace()
        .collect::<Vec<_>>()
        .windows(3)
        .filter(|words| words[2] == "Tf")
        .map(|words| words[0].trim_start_matches('/').to_owned())
        .next_back()
        .expect("the stream sets a font");
    let resources = document
        .get_key(&stream.dict, "Resources")
        .as_dict()
        .cloned()
        .expect("the stream has resources");
    let fonts = document
        .get_key(&resources, "Font")
        .as_dict()
        .cloned()
        .expect("its resources hold fonts");
    let font = document
        .get_key(&fonts, &set)
        .as_dict()
        .cloned()
        .expect("the name the stream sets is one its resources define");
    (content, font)
}

fn base_font(document: &Document, font: &Dictionary) -> Vec<u8> {
    document
        .get_key(font, "BaseFont")
        .as_name()
        .map_or_default(|name| name.as_bytes().to_vec())
}

/// Saves `document` after `value` is typed into field `a`.
fn typed(document: &Document, value: &str) -> pdf_model::view::Written {
    let mut view = ViewState::of(document);
    assert!(view.set_field(document, "a", &Entered::Text(value.to_owned())) > 0);
    view.save(document).expect("the edit is saved")
}

/// §12.7.4.3: "\[a]t a minimum, the byte string shall include a Tf (text font) operator along
/// with its two operands, font and size" (Issue #318's wording). This `/DA` states a colour and no
/// font, so the value is set in the compiled-in Helvetica, in the colour the `/DA` states, at the
/// size §12.7.4.3's auto-sizing chooses — and the producer's stream, which draws "old", is not
/// what the saved file shows.
#[test]
fn a_typed_value_whose_default_appearance_states_no_font_is_written_in_its_colour() {
    let document = one_annotation(&text_field("/DA (0 0 1 rg)"), PLAIN_F1);
    let written = typed(&document, "typed");
    assert!(written.unappeared.is_empty(), "{:?}", written.unappeared);
    let saved = open(written.bytes);
    let (content, font) = written_normal(&saved);
    assert!(content.contains("(typed) Tj"), "{content}");
    assert!(content.contains("0 0 1 rg"), "{content}");
    assert!(!content.contains("(old)"), "{content}");
    assert_eq!(base_font(&saved, &font), b"Helvetica");
}

/// No `/DA` anywhere up the chain or on the form is the same absence of a `Tf`, and the field had
/// no stream of its own either: §12.5.2's writer gives it one.
#[test]
fn a_typed_value_with_no_default_appearance_at_all_is_given_an_appearance() {
    let document = one_annotation(
        "<< /Type /Annot /Subtype /Widget /FT /Tx /T (a) /F 4 /Rect [10 60 210 80] >>",
        PLAIN_F1,
    );
    let saved = open(typed(&document, "typed").bytes);
    let (content, font) = written_normal(&saved);
    assert!(content.contains("(typed) Tj"), "{content}");
    assert_eq!(base_font(&saved, &font), b"Helvetica");
}

/// A `/DA` whose font will not load even as a substitute: an `Identity-V` composite font with no
/// program and no `/ToUnicode`, which §9.7.5.2 says shall not be used. The size the `/DA` states
/// is kept. The stand-in's name is one the form's resources do not already hold — `/Helv` is
/// `/DR`'s here — so the stream's own `/Resources` cannot name two fonts by one name.
#[test]
fn an_unusable_font_keeps_its_size_and_the_stand_in_takes_an_unclaimed_name() {
    let unusable = "<< /Type /Font /Subtype /Type0 /BaseFont /Vertical /Encoding /Identity-V \
                    /DescendantFonts [<< /Type /Font /Subtype /CIDFontType2 /BaseFont /Vertical \
                    /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> \
                    /FontDescriptor << /Type /FontDescriptor /FontName /Vertical /Flags 32 \
                    /FontBBox [0 -200 1000 800] /ItalicAngle 0 /Ascent 800 /Descent -200 \
                    /CapHeight 700 /StemV 80 >> >>] >>";
    let document = one_annotation(&text_field("/DA (/F1 9 Tf 0 g)"), unusable);
    // The screen draws what the file is given, and says why the face is not the `/DA`'s.
    let mut view = ViewState::of(&document);
    assert!(view.set_field(&document, "a", &Entered::Text("typed".to_owned())) > 0);
    let page = pdf_model::Pages::new(&document).get(0).expect("page one");
    let reports: Vec<String> = pdf_model::content::interpret_with(&document, &page, &view)
        .unsupported
        .iter()
        .map(|item| format!("{item:?}"))
        .collect();
    assert!(
        reports
            .iter()
            .any(|report| report.contains("unusable") && report.contains("set in Helvetica")),
        "{reports:?}"
    );
    let saved = open(view.save(&document).expect("the edit is saved").bytes);
    let (content, font) = written_normal(&saved);
    assert!(content.contains("(typed) Tj"), "{content}");
    assert_eq!(base_font(&saved, &font), b"Helvetica");
    assert!(!content.contains("/F1 "), "{content}");
    assert!(!content.contains("/Helv 9 Tf"), "{content}");
    assert!(content.contains(" 9 Tf"), "{content}");
}

/// §12.5.6.6's note, retyped: Table 177 makes its `/DA` Required and this one states no `Tf`.
/// ADR 0304 wrote such a note with no appearance at all; it is now written with one.
#[test]
fn a_retyped_note_whose_default_appearance_states_no_font_keeps_an_appearance() {
    let document = one_annotation(
        "<< /Type /Annot /Subtype /FreeText /F 4 /Rect [10 20 210 80] /Contents (before) \
         /DA (1 0 0 rg) /AP << /N 7 0 R >> >>",
        PLAIN_F1,
    );
    let mut view = ViewState::of(&document);
    assert!(view.set_free_text(&document, WIDGET, "retyped"));
    let written = view.save(&document).expect("the retyping is saved");
    assert!(written.unappeared.is_empty(), "{:?}", written.unappeared);
    let saved = open(written.bytes);
    let (content, font) = written_normal(&saved);
    assert!(content.contains("(retyped) Tj"), "{content}");
    assert!(content.contains("1 0 0 rg"), "{content}");
    assert_eq!(base_font(&saved, &font), b"Helvetica");
}

/// The control: the file's own value, which nobody typed, keeps the refusal, and the stream the
/// producer wrote is what is drawn — so the construction is reached only by a value this program
/// writes.
#[test]
fn the_files_own_value_keeps_the_refusal() {
    let document = one_annotation(
        "<< /Type /Annot /Subtype /Widget /FT /Tx /T (a) /V (stated) /F 4 \
         /Rect [10 60 210 80] /DA (0 0 1 rg) >>",
        PLAIN_F1,
    );
    let page = pdf_model::Pages::new(&document).get(0).expect("page one");
    let reports: Vec<String> = pdf_model::interpret(&document, &page)
        .unsupported
        .iter()
        .map(|item| format!("{item:?}"))
        .collect();
    assert!(
        reports
            .iter()
            .any(|report| report.contains("requires a /DA holding a /Tf")),
        "{reports:?}"
    );
}
