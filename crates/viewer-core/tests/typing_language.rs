//! The language a host says its person types in reaches what the viewer's save files from it.
//!
//! ISO 14289-1 section 7.2: "Natural language shall be declared as discussed in ISO 32000-1:2008,
//! 14.9.2", and "[c]hanges in natural language shall be declared". A free text a person types into
//! a document claiming part 1 is filed under an element of its own (ADR 4358), and that element
//! states the host's language as ISO 32000-2 §14.9.2.2's `/Lang` where what it inherits says
//! another or none (ADR 4941). `Command::TypingLanguage` is the host's route in (ADR 4957).

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly rather than \
              pass by doing nothing"
)]

#[path = "../../../tools/conformance/test-support/typed_note.rs"]
mod typed_note;

use pdf_model::view::LanguageTag;
use viewer_core::{Answer, Command, DocumentId, Edit, Event, Query, Viewer};

/// The document these tests open.
const DOCUMENT: DocumentId = DocumentId(1);

/// Opens [`typed_note::part_1_file`] with the catalog's `lang`, has the host state `typing` before the
/// document opens, types a free text, saves, and answers the saved bytes and the save's notes.
fn save_a_typed_note(lang: &str, typing: Option<&str>) -> (Vec<u8>, Vec<String>) {
    let mut viewer = Viewer::new(800, 1000, 1.0);
    let typing = typing.and_then(|tag| LanguageTag::stated(tag).expect("a language tag"));
    viewer
        .handle(Command::TypingLanguage(typing))
        .for_each(drop);
    viewer
        .handle(Command::Open {
            id: DOCUMENT,
            bytes: typed_note::part_1_file(lang).into(),
            password: None,
            fragment: None,
        })
        .for_each(drop);
    let geometry = match viewer.query(Query::PageGeometry(0)) {
        Answer::Geometry(geometry) => Some(geometry),
        _ => None,
    }
    .expect("the page on the screen has a geometry");
    let point = |x: f32, y: f32| {
        (
            geometry.origin.0 + geometry.page.width * x * geometry.scale,
            geometry.origin.1 + geometry.page.height * y * geometry.scale,
        )
    };
    viewer
        .handle(Command::Edit(Edit::FreeText {
            from: point(0.2, 0.2),
            to: point(0.6, 0.4),
            colour: [0.0; 3],
        }))
        .for_each(drop);
    let annotation = match viewer.query(Query::FreeTextAt {
        at: point(0.4, 0.3),
    }) {
        Answer::FreeText { annotation, .. } => Some(annotation),
        _ => None,
    }
    .expect("the free text is where it was drawn");
    viewer
        .handle(Command::Edit(Edit::SetFreeText {
            annotation,
            text: "Ein Hinweis".to_owned(),
        }))
        .for_each(drop);
    let saved: Vec<Event> = viewer.handle(Command::Save).collect();
    let notes = saved
        .iter()
        .filter_map(|event| match event {
            Event::Reported {
                page: None, notes, ..
            } => Some(notes.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    let bytes = saved
        .iter()
        .find_map(|event| match event {
            Event::Saved { bytes, .. } => Some(bytes.clone()),
            _ => None,
        })
        .expect("the save wrote the file");
    (bytes, notes)
}

/// The host's language reaches the element of the note the person typed, under a catalog stating
/// another (§14.9.2.3: the element's specification overrides the default).
#[test]
fn a_note_typed_under_another_catalog_language_states_the_hosts() {
    let (bytes, notes) = save_a_typed_note("/Lang (en-GB) ", Some("de-AT"));
    assert!(
        typed_note::states_lang(&bytes, "de-AT"),
        "the element states it"
    );
    assert!(
        !notes.iter().any(|note| note.contains("language")),
        "{notes:?}"
    );
}

/// Without a catalog language the host's language is what determines the note's (ISO 14289-1
/// section 7.2); without either, the save takes the claim and says why (ADR 4941).
#[test]
fn a_note_typed_without_a_catalog_language_takes_the_hosts_or_the_claim() {
    let (bytes, notes) = save_a_typed_note("", Some("en-GB"));
    assert!(
        typed_note::states_lang(&bytes, "en-GB"),
        "the element states it"
    );
    assert!(
        !notes.iter().any(|note| note.contains("language")),
        "{notes:?}"
    );
    let (bytes, notes) = save_a_typed_note("", None);
    assert!(
        !typed_note::holds(&bytes, b"/Lang"),
        "nothing stated, nothing written"
    );
    assert!(
        notes.iter().any(|note| note.contains("language")),
        "the claim goes and says why: {notes:?}"
    );
}
