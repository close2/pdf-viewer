//! The window's commands reached without knowing a key, with a keyboard that writes another
//! script, and its tool buttons named in words (review 2392-Q07, Q10 and Q11; ADRs 4139 to 4142).
//! Built on a display, under `Xvfb` in the gates.

use std::cell::RefCell;
use std::path::Path;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use pdf_model::view::WidgetAppearances;
use viewer_host::{ReaderWords, Scripts, Settings, trace::Trace};

use super::commands::{accelerator, command_menus};
use super::window::header;
use super::{Host, Opening};

/// The XKB keycode of the key a United States board writes `o` on: `KEY_O`, 24, plus eight.
const XKB_O: u32 = 32;

/// **Each tool button carries its words** as its accessible label and its tooltip, and still
/// shows its glyph (review 2392-Q11, ADR 4142). GTK hands a test no reader of an accessible
/// property's value, so the label is checked present with GTK's own test function and the words
/// are read from the tooltip they are set beside.
#[gtk4::test]
fn the_tool_buttons_are_named_in_words() {
    let (_bar, buttons) = header(&Weak::new());
    let names: Vec<String> = buttons
        .iter()
        .map(|button| button.tooltip_text().map_or_default(String::from))
        .collect();
    assert_eq!(names, ["Previous page", "Next page", "Zoom out", "Zoom in"]);
    for button in &buttons {
        assert!(
            gtk4::test_accessible_has_property(button, gtk4::AccessibleProperty::Label),
            "{:?} has no accessible label",
            button.label()
        );
    }
    let glyphs: Vec<String> = buttons
        .iter()
        .map(|button| button.label().map_or_default(String::from))
        .collect();
    assert_eq!(glyphs, ["‹", "›", "−", "+"]);
}

/// **Every entry of the key table's menus is an action**, under one submenu per heading, and an
/// entry shows the chord the table states for it in GTK's own words (review 2392-Q10, ADR 4140).
#[gtk4::test]
fn every_command_entry_is_an_action_with_its_chord() {
    let (bar, actions) = command_menus(&Weak::new());
    assert_eq!(
        actions.list_actions().len(),
        viewer_host::menu::ENTRIES.len()
    );
    let model = bar.menu_model().expect("the bar has its model");
    assert_eq!(
        usize::try_from(model.n_items()).ok(),
        Some(viewer_host::menu::Heading::ALL.len())
    );
    let find = viewer_host::menu::ENTRIES
        .iter()
        .find(|entry| entry.label == "Find")
        .expect("a Find entry");
    assert_eq!(accelerator(find).as_deref(), Some("<Control>f"));
    let toggle = viewer_host::menu::ENTRIES
        .iter()
        .find(|entry| matches!(entry.does, viewer_host::menu::Does::NullFontSubstitute))
        .expect("the null font toggle");
    assert_eq!(accelerator(toggle), None, "no key states the toggle");
}

/// The window's loop, turned until `done` holds or two minutes pass.
fn turn_until(host: &Rc<RefCell<Host>>, what: &str, done: impl Fn(&Host) -> bool) {
    let began = Instant::now();
    let context = glib::MainContext::default();
    while !done(&host.borrow()) {
        assert!(
            began.elapsed() < Duration::from_mins(2),
            "the window never {what}"
        );
        if !context.iteration(false) {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

/// The GTK window over the committed document, taken in.
fn a_window() -> Rc<RefCell<Host>> {
    let document = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../doc/PDF20_AN001-BPC.pdf");
    let opening = Opening::start(
        &document,
        None,
        WidgetAppearances::Delegated,
        Settings {
            restrictions: viewer_core::RestrictionPolicy::uniform(
                viewer_core::RestrictionLevel::Off,
            ),
            links: viewer_host::Links::Refuse,
            remote_documents: viewer_host::RemoteDocuments::Refuse,
            embedded_documents: viewer_host::EmbeddedDocuments::Refuse,
            submissions: viewer_host::Submissions::Refuse,
            separations: false,
            scripts: Scripts::Off,
            launched_documents: viewer_host::LaunchedDocuments::Refuse,
            media_files: viewer_host::MediaFiles::Refuse,
            import_data: viewer_host::ImportedData::Ask,
            full_screen: viewer_host::FullScreen::Ask,
        },
        ReaderWords::default(),
    )
    .expect("the committed document is on disk");
    let app = gtk4::Application::new(None::<&str>, gio::ApplicationFlags::NON_UNIQUE);
    app.register(None::<&gio::Cancellable>)
        .expect("an application without a name registers locally");
    let host = Host::open(&app, opening, Trace::off(Instant::now()));
    host.borrow_mut().resized(400, 400);
    turn_until(&host, "took the opened document", |host| {
        host.state.anticipated.is_none() && host.state.awaiting.is_none()
    });
    host
}

/// **The Cyrillic `щ` and the panel's menu entry each move the panel**, as `o` does; without its
/// keycode, which is what the window's controller dropped before, the key moved nothing; and A738's
/// toggle is moved by its entry and said (review 2392-Q07 and Q10).
#[gtk4::test]
fn a_russian_o_key_and_the_menu_reach_what_the_keys_reach() {
    let host = a_window();
    let mut host = host.borrow_mut();
    let before = host.panel_wanted;
    host.key(gtk4::gdk::Key::Cyrillic_shcha, viewer_host::Modifiers::NONE);
    assert_eq!(host.panel_wanted, before, "GDK's own keyval states nothing");
    host.key_at(
        gtk4::gdk::Key::Cyrillic_shcha,
        Some(XKB_O),
        viewer_host::Modifiers::NONE,
    );
    assert_eq!(
        host.panel_wanted, !before,
        "the key at O's place is the panel's key"
    );
    let panel = viewer_host::menu::ENTRIES
        .iter()
        .position(|entry| entry.label == "Pages panel")
        .expect("a panel entry");
    host.choose_command(panel);
    assert_eq!(
        host.panel_wanted, before,
        "the entry does what its key does"
    );
    let toggle = viewer_host::menu::ENTRIES
        .iter()
        .position(|entry| matches!(entry.does, viewer_host::menu::Does::NullFontSubstitute))
        .expect("the null font toggle");
    host.choose_command(toggle);
    assert!(host.state.null_font_substitute);
    let said = host.ui.status.text();
    assert!(said.contains("substitute"), "{said}");
}
