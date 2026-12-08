//! §14.7's reading through the worker (ADR 5214): what the confined window publishes to AT-SPI is
//! `viewer_accessibility::Reading::of` over the worker's answers, and it equals the reading of the
//! in-process viewer holding the same document — an untagged page's text among it — before and
//! after an assistive technology's click ticks a check box.

use pdf_model::view::QualifiedName;
use viewer_accessibility::Reading;
use viewer_core::{Command, Edit, PointerAction};

use super::filling::{a_form, give, settled};
use super::pointer::{both_sides, on_page_one};
use super::{turn_until, written};
use crate::confined::ConfinedWindow;

/// The reading a window publishes, by its parts, with the host's three facts held equal.
fn read(viewer: &dyn viewer_host::answering::Answering, viewport: (f32, f32)) -> String {
    format!("{:?}", Reading::of(viewer, "window", "document", viewport))
}

/// The viewport the window was sized to, in device pixels.
fn viewport(window: &ConfinedWindow) -> (f32, f32) {
    let (width, height, _) = window.viewport.expect("the window was sized");
    #[expect(
        clippy::cast_precision_loss,
        reason = "a test window's viewport; f32 is exact to 2^24"
    )]
    (width as f32, height as f32)
}

/// **The confined window's reading is the in-process window's** (ADR 5214): the bridge comes up
/// once page one is shown, the six questions go out with the next exchange and not before, the
/// reading built from their answers equals the in-process viewer's — including the untagged page's
/// text, which crosses with its structure — and a client's click on the check box is decided by
/// the worker's `FieldAt` there, ticks the box as the in-process click does, and the reading
/// published after it is the in-process reading after it.
#[gtk4::test]
fn the_reading_through_the_worker_is_the_in_process_reading() {
    let path = written("speaking", &a_form());
    let (window, mut viewer) = both_sides(&path);
    assert!(
        window.borrow().speaking.is_up(),
        "the bridge comes up once page one is shown"
    );
    turn_until(&window, "heard the reading's answers", |window| {
        window.heard.has_reading()
    });
    {
        let window = window.borrow();
        let viewport = viewport(&window);
        assert_eq!(read(&window.heard, viewport), read(&viewer, viewport));
        let reading = Reading::of(&window.heard, "window", "document", viewport);
        let drawn = reading.drawn();
        assert!(
            drawn
                .iter()
                .flatten()
                .any(|drawn| drawn.lines.iter().any(|line| line.text.contains("Hello"))),
            "the untagged page's text crossed: {drawn:?}"
        );
    }
    // The check box `agree` over [20 20 40 40], at its middle.
    let at = on_page_one(&viewer, (30.0, 30.0));
    let viewer_host::Clicked::Toggles { entered, .. } = viewer_host::clicked(&viewer, at) else {
        panic!("a click on the check box toggles it");
    };
    give(
        &mut viewer,
        vec![
            Command::Edit(Edit::SetField {
                field: QualifiedName::root("agree"),
                value: entered,
            }),
            Command::Pointer {
                at,
                action: PointerAction::Pressed,
            },
            Command::Pointer {
                at,
                action: PointerAction::Released,
            },
        ],
    );
    window.borrow_mut().clicked_by_a_client(at);
    window.borrow_mut().send_held();
    settled(&window);
    turn_until(&window, "heard the reading after the click", |window| {
        window.heard.has_reading() && window.held.is_empty()
    });
    assert_eq!(
        viewer_host::form::fields(&window.borrow().heard),
        viewer_host::form::fields(&viewer),
        "the client's click ticked the box as the in-process click did"
    );
    let viewport = viewport(&window.borrow());
    assert_eq!(
        read(&window.borrow().heard, viewport),
        read(&viewer, viewport)
    );
    let _ = std::fs::remove_file(&path);
}
