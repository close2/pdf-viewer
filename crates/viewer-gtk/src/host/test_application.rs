//! The registered application each GTK window test opens its host on (ADR 3098).

use std::sync::atomic::{AtomicU32, Ordering};

use gtk4::gio;
use gtk4::prelude::*;

/// A registered application of its own, under `quorra-gtk`'s flags.
///
/// **Its own identifier, because the tests share a process** (ADR 4559): where a session bus
/// exists, registering exports the application's actions on it at a path made from its
/// identifier, and every application without one is given the same path,
/// `/org/gtk/Application/anonymous`. `cargo test` runs the crate's window tests in one process,
/// one after another on GTK's thread, so the second anonymous application of a run was refused
/// that path and its test failed before it opened a window. `NON_UNIQUE` still asks the bus for no
/// name, so no test's application can find another's and hand its work over.
pub(super) fn registered() -> gtk4::Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let id = format!(
        "org.pdfviewer.gtk.test.window{}",
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let app = gtk4::Application::new(Some(&id), gio::ApplicationFlags::NON_UNIQUE);
    app.register(None::<&gio::Cancellable>)
        .expect("a test's application registers under an identifier of its own");
    app
}
