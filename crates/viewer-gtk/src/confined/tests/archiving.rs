//! ISO 19005's conversion and §7.6's copy encrypted afresh from the confined window: the worker's
//! viewer grants the one and writes the other, and this side runs, chooses and writes as the
//! in-process window does (ADRs 5413, 5414, 5415).

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk4::gdk::{Key, ModifierType};
use gtk4::glib;
use gtk4::prelude::*;
use viewer_core::{Command, Edit};
use viewer_host::archiving::{CHOOSING_TITLE, chosen};

use super::pointer::{both_sides, on_page_one};
use super::saving::descendant;
use super::{a_window, a_window_confined, nothing_restricted, turn_until, written};

#[path = "../../../../../tools/conformance/test-support/keyed_on_no_id.rs"]
mod keyed_on_no_id;

/// The application note `doc/` ships, copied to a file of `name`'s own so that what is written
/// beside it is this test's alone.
fn the_application_note(name: &str) -> PathBuf {
    let note = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../doc/PDF20_AN001-BPC.pdf");
    written(
        name,
        &std::fs::read(note).expect("doc/ ships the application note"),
    )
}

/// The toplevel titled `title`, once it is up.
pub(super) fn put_up(title: &str) -> gtk4::Window {
    let began = Instant::now();
    let context = glib::MainContext::default();
    loop {
        context.iteration(false);
        if let Some(window) = gtk4::Window::list_toplevels()
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk4::Window>().ok())
            .find(|window| window.title().as_deref() == Some(title) && window.is_visible())
        {
            return window;
        }
        assert!(
            began.elapsed() < Duration::from_mins(1),
            "{title:?} was never put up"
        );
    }
}

/// The button labelled `label` in `dialogue`.
pub(super) fn button(dialogue: &gtk4::Window, label: &str) -> gtk4::Button {
    descendant::<gtk4::Button>(dialogue.upcast_ref(), &|button| {
        button.label().as_deref() == Some(label)
    })
    .unwrap_or_else(|| panic!("{label:?} is offered"))
}

/// Whether the window's last sentence begins with `start`.
fn said_starting(window: &super::ConfinedWindow, start: &str) -> bool {
    window
        .said
        .as_deref()
        .is_some_and(|said| said.starts_with(start))
}

/// **Shift+A with nothing chosen puts the in-process chooser, and its choice converts through the
/// worker** (ADR 5413): the worker's viewer grants Table 22's bit 11, the conversion runs in
/// `quorra-transform-worker` over this side's copy of the file, and the file is written beside the
/// document by this side. The choice is the window's for its life.
#[gtk4::test]
fn shift_a_chooses_and_the_grant_converts_beside_the_document() {
    crate::worker_programs::require(&crate::worker_programs::TRANSFORM);
    let document = the_application_note("archive-chosen");
    let target = chosen("2b:as-if-printed")
        .expect("a shipped profile")
        .target;
    let _ = std::fs::remove_file(viewer_host::archiving::beside(&document, target));
    let window = a_window(&document);
    super::filling::settled(&window);
    let strip = Rc::clone(&window.borrow().strip);
    assert!(strip.pressed(Key::A, ModifierType::SHIFT_MASK));
    let dialogue = put_up(CHOOSING_TITLE);
    // The chooser opens on the first target, ISO 19005-2's level B, and the first shipped profile.
    button(&dialogue, "Convert").emit_clicked();
    turn_until(&window, "said what the conversion wrote", |window| {
        said_starting(window, "converted to") || said_starting(window, "no ")
    });
    let held = strip.archive.borrow().clone().expect("the choice is kept");
    let beside = viewer_host::archiving::beside(&document, held.target);
    assert!(
        said_starting(&window.borrow(), "converted to"),
        "{:?}",
        window.borrow().said
    );
    let converted = std::fs::read(&beside).expect("the conversion was written beside");
    assert!(converted.starts_with(b"%PDF-"));
    assert_ne!(
        converted,
        std::fs::read(&document).expect("the document reads"),
        "a conversion, not the document"
    );
    let _ = std::fs::remove_file(beside);
}

/// **The `--archive` word converts on Shift+A without asking, and Shift+Escape stops it with nothing
/// written** (ADRs 4442, 5413): the conversion is a process that is not this window's, and the
/// stop ends it.
#[gtk4::test]
fn shift_escape_stops_the_conversion_and_nothing_is_written() {
    crate::worker_programs::require(&crate::worker_programs::TRANSFORM);
    let document = the_application_note("archive-stopped");
    let asked = chosen("2b:as-if-printed").expect("a shipped profile");
    let beside = viewer_host::archiving::beside(&document, asked.target);
    let _ = std::fs::remove_file(&beside);
    let mut confining = nothing_restricted();
    confining.reader.archive = Some(asked);
    let window = a_window_confined(&document, None, confining);
    super::filling::settled(&window);
    let strip = Rc::clone(&window.borrow().strip);
    assert!(strip.pressed(Key::A, ModifierType::SHIFT_MASK));
    turn_until(&window, "started the conversion", |window| {
        window.converter.process_id().is_some()
    });
    let process = window.borrow().converter.process_id();
    assert_ne!(process, Some(std::process::id()), "not this process");
    assert!(strip.pressed(Key::Escape, ModifierType::SHIFT_MASK));
    turn_until(&window, "stopped the conversion", |window| {
        !window.converter.is_running()
    });
    assert!(
        window.borrow().worker.is_some(),
        "the stop ends the conversion, not the document's worker"
    );
    // Long enough for a conversion the stop missed to have written its file.
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(2) {
        glib::MainContext::default().iteration(false);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!beside.exists(), "a stopped conversion writes nothing");
}

/// **A save the worker's viewer refuses puts the in-process chooser, and the copy it writes is
/// written beside the document by this side** (ADRs 4219, 5414): a note drawn on a file keyed on
/// no `/ID` cannot take §7.5.6's update, `Event::FreshCopyOffered` crosses, the chooser's default
/// answer sends `Command::SaveFreshCopy`, and `Event::FreshCopy`'s bytes are written as
/// `<stem>.fresh-copy.pdf`, opening with the password the document opened with and carrying the
/// note.
#[gtk4::test]
fn a_refused_save_offers_the_copy_and_this_side_writes_it() {
    let document = written("keyed-on-no-id", &keyed_on_no_id::document());
    let copy = document.with_extension("fresh-copy.pdf");
    let _ = std::fs::remove_file(&copy);
    let (window, viewer) = both_sides(&document);
    window.borrow_mut().dispatch(Command::Edit(Edit::FreeText {
        from: on_page_one(&viewer, (100.0, 600.0)),
        to: on_page_one(&viewer, (300.0, 500.0)),
        colour: [0.0; 3],
    }));
    turn_until(&window, "heard the note make an edit", |window| {
        window.dirty
    });
    let strip = Rc::clone(&window.borrow().strip);
    assert!(strip.pressed(Key::s, ModifierType::CONTROL_MASK));
    let chooser = put_up("This file cannot take an update");
    descendant::<gtk4::Button>(chooser.upcast_ref(), &|button| {
        button.has_css_class("suggested-action")
    })
    .expect("the copy under the document's own handler is the default")
    .emit_clicked();
    turn_until(&window, "wrote the copy beside the document", |_| {
        copy.exists()
    });
    let bytes = std::fs::read(&copy).expect("the copy reads");
    let opened = pdf_syntax::Document::open_with_password(bytes, pdf_syntax::Limits::DEFAULT, "")
        .expect("the copy opens with the password the document opened with");
    assert!(
        opened.trailer().get("Encrypt").is_some(),
        "the copy is encrypted"
    );
    assert!(
        std::fs::read(&copy)
            .expect("the copy reads")
            .windows(b"/FreeText".len())
            .any(|name| name == b"/FreeText"),
        "the copy carries the note"
    );
    let _ = std::fs::remove_file(copy);
}

/// **A worker's update that does not begin with the document's own bytes is not written** (review
/// 2385's W01, ADR 5415): §7.5.6 makes every update extend the file, and the worker's answer is
/// checked against the file on disk before anything lands beside it.
#[gtk4::test]
fn an_update_that_does_not_extend_the_document_is_not_written() {
    let document = written("forged-update", &super::a_text_document(&["a line"]));
    let edited = document.with_extension("edited.pdf");
    let _ = std::fs::remove_file(&edited);
    let window = a_window(&document);
    window
        .borrow_mut()
        .saved(b"%PDF-1.7\nnot the document's bytes\n");
    assert!(!edited.exists(), "nothing was written");
    assert!(
        window
            .borrow()
            .said
            .as_deref()
            .is_some_and(|said| said.ends_with("nothing was written")),
        "{:?}",
        window.borrow().said
    );
}
