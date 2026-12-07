//! `quorra_typing_language`: the C caller's route for the language its person types in, which a
//! save states on the element it files a typed note under (ISO 14289-1 section 7.2, ISO 32000-2
//! §14.9.2.2; ADRs 4941, 4957).

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly rather than \
              pass by doing nothing"
)]

#[path = "../../../tools/conformance/test-support/typed_note.rs"]
mod typed_note;

use std::ffi::CStr;

use viewer_ffi::{EventKind, Events, Session, Status};

/// States `tag` through the entry point, answering its status; the events it made are freed.
fn state(session: &mut Session, tag: &CStr) -> i32 {
    let mut events: *mut Events = std::ptr::null_mut();
    // SAFETY: `session` and `events` are live for the call, and `tag` is NUL-terminated UTF-8.
    let code =
        unsafe { viewer_ffi::abi::quorra_typing_language(session, tag.as_ptr(), &raw mut events) };
    // SAFETY: `events` is null or what the call allocated, freed once here.
    unsafe { viewer_ffi::abi::quorra_events_free(events) };
    code
}

/// The saved file of a free text typed into [`typed_note::part_1_file`] after `tag` was stated.
fn save_after(tag: &CStr) -> Vec<u8> {
    let mut session = Session::new(800, 1000, 1.0);
    assert_eq!(state(&mut session, tag), Status::Ok.code());
    drop(session.open(1, typed_note::part_1_file("/Lang (en-GB) "), None, None));
    let geometry = session.page_geometry(0).expect("page one is showing");
    let point = |x: f32, y: f32| {
        (
            geometry.origin.0 + geometry.page.width * x * geometry.scale,
            geometry.origin.1 + geometry.page.height * y * geometry.scale,
        )
    };
    drop(session.free_text(point(0.2, 0.2), point(0.6, 0.4), [0.0; 3]));
    let ((number, generation), _) = session
        .free_text_at(point(0.4, 0.3))
        .expect("the free text is where it was drawn");
    drop(session.set_free_text(number, generation, "Ein Hinweis".to_owned()));
    let saved = session.save();
    (0..saved.len())
        .find(|&index| saved.kind(index) == Ok(EventKind::Saved))
        .map(|index| saved.bytes(index).expect("a saved file").to_vec())
        .expect("the save wrote the file")
}

/// The tag the caller states is the `/Lang` the note's element carries under a catalog stating
/// another; the empty text states none.
#[test]
fn a_note_typed_after_the_call_states_the_callers_language() {
    assert!(typed_note::states_lang(&save_after(c"de-AT"), "de-AT"));
    assert!(!typed_note::states_lang(&save_after(c""), "de-AT"));
}

/// A tag of the wrong shape is refused and states nothing.
#[test]
fn a_tag_of_the_wrong_shape_is_out_of_range() {
    let mut session = Session::new(800, 1000, 1.0);
    assert_eq!(state(&mut session, c"de AT"), Status::OutOfRange.code());
}
