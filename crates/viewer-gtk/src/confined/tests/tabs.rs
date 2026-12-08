//! A second document in the confined window: a tab and a worker of its own, keys reaching only the
//! front document's worker, and a closed tab's worker ended (ADR 5166).

use gtk4::gdk::{Key, ModifierType};

use super::filling::a_form;
use super::pressing::a_field_that_turns_the_page;
use super::{a_window, gone, shown, the_workers_process, turn_until, written};

/// **A second document opens beside the first in a worker of its own** (ADR 5166): each
/// document's pages come from its own `pdf-view-worker`, each viewer answers its own count — the
/// first one page, the second two — and a key turns only the document in front. Ctrl+Tab brings
/// the first back to the front without touching the second, and Ctrl+W closes the front tab and
/// ends its worker while the other document and its worker stay.
#[gtk4::test]
fn a_second_document_opens_beside_in_a_worker_of_its_own() {
    let first_path = written("first-tab", &a_form());
    let second_path = written("second-tab", &a_field_that_turns_the_page());
    let first = a_window(&first_path);
    turn_until(&first, "showed the first document", |window| {
        shown(window, 0)
    });
    let strip = std::rc::Rc::clone(&first.borrow().strip);
    let second = first.borrow().open_beside(&second_path);
    turn_until(&second, "showed the second document", |window| {
        shown(window, 0) && window.at.as_ref().is_some_and(|at| at.2 == 2)
    });
    assert_eq!(strip.len(), 2);
    assert!(
        strip
            .front()
            .is_some_and(|front| std::rc::Rc::ptr_eq(&front, &second)),
        "the document a person opened is in front"
    );
    assert_eq!(first.borrow().at.as_ref().map(|at| at.2), Some(1));
    let first_worker = the_workers_process(&first.borrow()).expect("the first has a worker");
    let second_worker = the_workers_process(&second.borrow()).expect("the second has a worker");
    assert_ne!(
        first_worker, second_worker,
        "each document has a worker of its own"
    );
    assert!(strip.pressed(Key::Right, ModifierType::empty()));
    turn_until(&second, "turned the front document", |window| {
        window.at.as_ref().is_some_and(|at| at.0 == 1)
    });
    assert_eq!(first.borrow().at.as_ref().map(|at| at.0), Some(0));
    assert!(strip.pressed(Key::Tab, ModifierType::CONTROL_MASK));
    turn_until(&first, "brought the first document to the front", |_| {
        strip
            .front()
            .is_some_and(|front| std::rc::Rc::ptr_eq(&front, &first))
    });
    assert!(strip.pressed(Key::w, ModifierType::CONTROL_MASK));
    assert_eq!(strip.len(), 1);
    turn_until(&second, "ended the closed document's worker", |_| {
        gone(first_worker)
    });
    assert!(!gone(second_worker), "the other document's worker stays");
    assert_eq!(the_workers_process(&second.borrow()), Some(second_worker));
    let _ = std::fs::remove_file(&first_path);
    let _ = std::fs::remove_file(&second_path);
}
