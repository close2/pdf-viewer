//! What a save writes for a filled field, a retyped free text note and a reset, read back from
//! the saved file rather than from the view that wrote it (review 2332, M01 to M03).
//!
//! §7.5.6's update appends objects and leaves the producer's bytes as they were, so an object the
//! update writes under an existing number replaces that object for every reader of the file. A
//! stream two annotations name is therefore not this field's to replace (M01). Table 170 makes a
//! widget's `/R` and `/D` default to `/N`, so a stored one that still draws the old value is what a
//! reader shows on hover and press (M03). §12.7.6.3 resets "selected" fields, so a sibling the
//! action did not select keeps the value it inherits (M02, ISO 32000-2 §12.7.4.1).

#![expect(
    clippy::expect_used,
    reason = "a failing assertion is the purpose of this integration test"
)]

use std::fmt::Write as _;

use pdf_model::action::{Action, ResetForm, ResetTarget};
use pdf_model::view::{Entered, ViewState};
use pdf_syntax::{Document, FileBytes, Object, ObjectId};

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

fn stream(content: &str) -> String {
    format!(
        "<< /Type /XObject /Subtype /Form /BBox [0 0 200 20] /Length {} >>\nstream\n{content}\nendstream",
        content.len()
    )
}

const BLANK: &str = "/Tx BMC EMC";
const OLD: &str = "/Tx BMC BT /Helv 10 Tf 2 5 Td (old) Tj ET EMC";

/// Two text fields, objects 5 and 6, each a merged field and widget; `appearance_5` and
/// `appearance_6` are their `/AP` dictionaries, and objects 9 and 10 are streams for them to name.
fn two_text_fields(appearance_5: &str, appearance_6: &str, ten: &str) -> Vec<u8> {
    assemble(&[
        "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [5 0 R 6 0 R] \
         /DA (/Helv 10 Tf 0 g) /DR << /Font << /Helv 7 0 R >> >> >> >>"
            .to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 240 100] /Resources << >> \
         /Annots [5 0 R 6 0 R] >>"
            .to_owned(),
        "<< >>".to_owned(),
        format!(
            "<< /Type /Annot /Subtype /Widget /FT /Tx /T (a) /F 4 /Rect [10 60 210 80] \
             /DA (/Helv 10 Tf 0 g) /AP {appearance_5} >>"
        ),
        format!(
            "<< /Type /Annot /Subtype /Widget /FT /Tx /T (b) /F 4 /Rect [10 20 210 40] \
             /DA (/Helv 10 Tf 0 g) /AP {appearance_6} >>"
        ),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_owned(),
        "<< >>".to_owned(),
        stream(BLANK),
        stream(ten),
    ])
}

fn open(bytes: Vec<u8>) -> Document {
    let document = Document::open(FileBytes::from(bytes)).expect("the file parses");
    assert!(!document.was_recovered(), "the cross references are exact");
    document
}

/// The reference `/AP`'s `key` names on annotation `id` of `document`.
fn appearance_reference(document: &Document, id: ObjectId, key: &str) -> Option<ObjectId> {
    let annotation = document.get(id).as_dict().cloned()?;
    let appearances = document.get_key(&annotation, "AP").as_dict().cloned()?;
    appearances.get(key).and_then(Object::as_reference)
}

fn stream_bytes(document: &Document, id: ObjectId) -> Vec<u8> {
    let object = document.get(id);
    let stream = object.as_stream().expect("an appearance stream");
    assert!(
        stream.dict.get("Filter").is_none(),
        "the fixture's and the save's streams are unencoded"
    );
    stream.data.to_vec()
}

/// Whether the update `saved` appended to `original` writes object `number`.
fn update_writes(original: &[u8], saved: &[u8], number: u32) -> bool {
    let appended = String::from_utf8_lossy(saved.get(original.len()..).unwrap_or_default());
    appended.contains(&format!("\n{number} 0 obj"))
}

const A: ObjectId = ObjectId::new(5, 0);
const B: ObjectId = ObjectId::new(6, 0);
const SHARED: ObjectId = ObjectId::new(9, 0);

#[test]
fn a_saved_value_does_not_rewrite_a_stream_another_widget_draws() {
    let original = two_text_fields("<< /N 9 0 R >>", "<< /N 9 0 R >>", BLANK);
    let document = open(original.clone());
    let mut view = ViewState::of(&document);
    view.set_field(&document, "a", &Entered::Text("filled".to_owned()));
    let saved = view.save(&document).expect("the fill is saved").bytes;

    assert!(
        !update_writes(&original, &saved, 9),
        "the shared stream is the producer's, and the update does not replace it"
    );
    let reopened = open(saved);
    assert_eq!(
        appearance_reference(&reopened, B, "N"),
        Some(SHARED),
        "the other widget still names the producer's stream"
    );
    assert_eq!(
        stream_bytes(&reopened, SHARED),
        BLANK.as_bytes(),
        "the producer's stream draws what it drew"
    );
    let filled = appearance_reference(&reopened, A, "N").expect("the filled widget has an /N");
    assert_ne!(
        filled, SHARED,
        "the filled widget names a stream of its own"
    );
    let drawn = stream_bytes(&reopened, filled);
    assert!(
        String::from_utf8_lossy(&drawn).contains("filled"),
        "the filled widget's stream draws the value: {:?}",
        String::from_utf8_lossy(&drawn)
    );
}

#[test]
fn a_retyped_free_text_does_not_rewrite_a_stream_another_note_draws() {
    let note = |rect: &str| {
        format!(
            "<< /Type /Annot /Subtype /FreeText /F 4 /Rect {rect} /Contents (before) \
             /DA (/Helv 10 Tf 0 g) /AP << /N 9 0 R >> >>"
        )
    };
    let original = assemble(&[
        "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [] \
         /DR << /Font << /Helv 7 0 R >> >> >> >>"
            .to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 240 100] /Resources << >> \
         /Annots [5 0 R 6 0 R] >>"
            .to_owned(),
        "<< >>".to_owned(),
        note("[10 60 210 80]"),
        note("[10 20 210 40]"),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_owned(),
        "<< >>".to_owned(),
        stream(OLD),
    ]);
    let document = open(original.clone());
    let mut view = ViewState::of(&document);
    assert!(
        view.set_free_text(&document, A, "retyped"),
        "the note is free text"
    );
    let saved = view.save(&document).expect("the retyping is saved").bytes;

    assert!(
        !update_writes(&original, &saved, 9),
        "the shared stream is the producer's, and the update does not replace it"
    );
    let reopened = open(saved);
    assert_eq!(appearance_reference(&reopened, B, "N"), Some(SHARED));
    assert_eq!(stream_bytes(&reopened, SHARED), OLD.as_bytes());
    let retyped = appearance_reference(&reopened, A, "N").expect("the retyped note has an /N");
    assert_ne!(
        retyped, SHARED,
        "the retyped note names a stream of its own"
    );
}

#[test]
fn a_saved_value_leaves_no_stale_down_or_rollover_appearance() {
    let original = two_text_fields("<< /N 9 0 R /D 10 0 R /R 10 0 R >>", "<< /N 9 0 R >>", OLD);
    let document = open(original.clone());
    let mut view = ViewState::of(&document);
    view.set_field(&document, "a", &Entered::Text("new".to_owned()));
    let saved = view.save(&document).expect("the fill is saved").bytes;
    assert!(
        !update_writes(&original, &saved, 10),
        "the producer's down stream is not replaced under its own number"
    );
    let reopened = open(saved);
    for key in ["D", "R"] {
        // Table 170: "(Optional) The annotation's down appearance. Default value: the value of
        // the N entry", and the same of `/R`. Either answer shows the new value.
        let annotation = reopened.get(A).as_dict().cloned().expect("the widget");
        let appearances = reopened
            .get_key(&annotation, "AP")
            .as_dict()
            .cloned()
            .expect("an /AP");
        let Some(stated) = appearances.get(key).cloned() else {
            continue;
        };
        let id = stated.as_reference().expect("a stream reference");
        assert_ne!(
            id,
            ObjectId::new(10, 0),
            "/{key} is not the producer's stream"
        );
        let drawn = String::from_utf8_lossy(&stream_bytes(&reopened, id)).into_owned();
        assert!(
            drawn.contains("new") && !drawn.contains("old"),
            "/{key} draws the new value: {drawn:?}"
        );
    }
}

/// A nonterminal field `p` holding `/V (x)` over two terminal text fields `a` and `b`, objects 5
/// and 6, neither stating `/V` or `/DV`.
fn inherited() -> Vec<u8> {
    assemble(&[
        "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [4 0 R] \
         /DA (/Helv 10 Tf 0 g) /DR << /Font << /Helv 7 0 R >> >> >> >>"
            .to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 240 100] /Resources << >> \
         /Annots [5 0 R 6 0 R] >>"
            .to_owned(),
        "<< /T (p) /FT /Tx /V (x) /Kids [5 0 R 6 0 R] >>".to_owned(),
        "<< /Type /Annot /Subtype /Widget /Parent 4 0 R /T (a) /F 4 /Rect [10 60 210 80] >>"
            .to_owned(),
        "<< /Type /Annot /Subtype /Widget /Parent 4 0 R /T (b) /F 4 /Rect [10 20 210 40] >>"
            .to_owned(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_owned(),
    ])
}

fn saved_values_after_reset(fields: Vec<ResetTarget>) -> (String, String) {
    let document = open(inherited());
    let mut view = ViewState::of(&document);
    view.perform(
        &document,
        &Action::ResetForm(ResetForm {
            fields: Some(fields),
            exclude: false,
        }),
    );
    let saved = view.save(&document).expect("the reset is saved").bytes;
    let reopened = open(saved);
    let reopened_view = ViewState::of(&reopened);
    let value = |name: &str| {
        reopened_view
            .field_value(&reopened, name)
            .map_or_default(|value| value.text)
    };
    (value("p.a"), value("p.b"))
}

#[test]
fn a_reset_of_one_field_keeps_its_siblings_inherited_value() {
    let (a, b) = saved_values_after_reset(vec![ResetTarget::Field(A)]);
    assert_eq!(
        a, "",
        "the field reset has no default, so its value is removed"
    );
    assert_eq!(
        b, "x",
        "the sibling the action did not select keeps its value"
    );
}

#[test]
fn a_reset_of_the_parent_clears_every_field_below_it() {
    let (a, b) = saved_values_after_reset(vec![ResetTarget::Field(ObjectId::new(4, 0))]);
    assert_eq!((a.as_str(), b.as_str()), ("", ""));
}
