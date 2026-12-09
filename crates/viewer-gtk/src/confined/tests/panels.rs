//! The panels of one answer each, through the worker (ADR 5189): the panel's key asks for §12.3.3's
//! outline, §8.11.4.3's layers, §12.4.3's threads and §14.3.3's properties, each panel's rows are
//! the in-process viewer's rows for the same document (`viewer_host::panel::rows` read either side
//! of the pipe), and a press on an outline item turns both to its page; §12.3.4's rows are asked a
//! page at a time and are the in-process viewer's rows (ADR 5294).

use gtk4::prelude::*;
use viewer_core::{Answer, Command, Query};
use viewer_host::panel::{self, RowAction, Tab};

use super::pointer::both_sides;
use super::{turn_until, written};
use crate::confined::panels::SHOWN;

/// `objects` as a PDF file, numbered from 1 in order, with object 1 its catalog and `info` the
/// trailer's `/Info` where it is `Some`.
pub(super) fn a_document(objects: &[String], info: Option<usize>) -> Vec<u8> {
    let mut out = b"%PDF-2.0\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(
            format!("{} 0 obj\n{body}\nendobj\n", index.saturating_add(1)).as_bytes(),
        );
    }
    let xref = out.len();
    let size = objects.len().saturating_add(1);
    out.extend_from_slice(format!("xref\n0 {size}\n0000000000 65535 f \n").as_bytes());
    for offset in offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    let info = info.map_or_else(String::new, |info| format!(" /Info {info} 0 R"));
    out.extend_from_slice(
        format!("trailer\n<< /Size {size} /Root 1 0 R{info} >>\nstartxref\n{xref}\n%%EOF\n")
            .as_bytes(),
    );
    out
}

/// Two pages of 300 by 200 points, a §12.3.3 outline of two items — "Opening" at page one and
/// "Closing" at page two, each by a Table 151 `/Dest` — and a §14.3.3 `/Info` titled "Panels".
fn an_outlined_document() -> Vec<u8> {
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R /Outlines 5 0 R >>".to_owned(),
        "<< /Type /Pages /Count 2 /Kids [3 0 R 4 0 R] >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] >>".to_owned(),
        "<< /Type /Outlines /First 6 0 R /Last 7 0 R /Count 2 >>".to_owned(),
        "<< /Title (Opening) /Parent 5 0 R /Next 7 0 R /Dest [3 0 R /Fit] >>".to_owned(),
        "<< /Title (Closing) /Parent 5 0 R /Prev 6 0 R /Dest [4 0 R /Fit] >>".to_owned(),
        "<< /Title (Panels) >>".to_owned(),
    ];
    a_document(&objects, Some(8))
}

/// **Every panel this window shows says what the in-process window's says** (ADR 5189): the
/// panel's key shows the notebook and asks for the answers, each of the four panels' rows read
/// from what the worker answered equal the rows read from the in-process viewer, a slot holds a
/// tree, and the "Closing" item's press turns both viewers to page two.
#[gtk4::test]
fn the_panels_through_the_worker_are_the_in_process_panels() {
    let path = written("panels", &an_outlined_document());
    let (window, mut viewer) = both_sides(&path);
    assert!(
        !window.borrow().heard.has_panels(),
        "nothing of the panels is asked before they are shown"
    );
    let _ = window
        .borrow_mut()
        .pressed(gtk4::gdk::Key::o, gtk4::gdk::ModifierType::empty());
    turn_until(&window, "heard the panels' answers", |window| {
        window.heard.has_panels()
    });
    for tab in SHOWN {
        assert_eq!(
            panel::rows(*tab, &window.borrow().heard),
            panel::rows(*tab, &viewer),
            "the {} panel",
            tab.label()
        );
    }
    {
        let window = window.borrow();
        assert!(
            window.side.notebook.is_visible(),
            "the key shows the panels"
        );
        assert!(
            window
                .side
                .slots
                .iter()
                .all(|slot| slot.first_child().is_some()),
            "every panel is built"
        );
    }
    let rows = panel::rows(Tab::Contents, &viewer).expect("the contents panel is one answer");
    let closing = rows
        .iter()
        .find(|row| row.label == "Closing")
        .expect("the outline's second item is a row");
    let RowAction::Activate(object) = closing.action.clone() else {
        panic!("an outline item's row activates its item");
    };
    let _ = viewer.handle(Command::Activate(object)).count();
    assert!(
        matches!(
            viewer.query(Query::CurrentPage),
            Answer::Page { index: 1, .. }
        ),
        "the in-process viewer followed the item"
    );
    let press = window.borrow().row_sink();
    press(&closing.action);
    turn_until(&window, "followed the outline item to page two", |window| {
        window.at.as_ref().is_some_and(|at| at.0 == 1)
    });
    let _ = std::fs::remove_file(&path);
}

/// Two pages of 300 by 200 points labelled by §12.4.2's lower-case roman style, page one stating a
/// §12.3.4 `/Thumb` of two by two samples — red, green, blue and white — and page two none.
fn a_thumbnailed_document() -> Vec<u8> {
    let samples = "FF000000FF000000FFFFFFFF>";
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R /PageLabels << /Nums [0 << /S /r >>] >> >>".to_owned(),
        "<< /Type /Pages /Count 2 /Kids [3 0 R 4 0 R] >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] /Thumb 5 0 R >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] >>".to_owned(),
        format!(
            "<< /Width 2 /Height 2 /ColorSpace /DeviceRGB /BitsPerComponent 8 \
             /Filter /ASCIIHexDecode /Length {} >>\nstream\n{samples}\nendstream",
            samples.len()
        ),
    ];
    a_document(&objects, None)
}

/// A texture's samples, row by row, in the texture's own format.
fn samples_of(texture: &gtk4::gdk::MemoryTexture) -> (i32, i32, Vec<u8>) {
    let (width, height) = (texture.width(), texture.height());
    let stride = usize::try_from(width)
        .ok()
        .and_then(|width| width.checked_mul(4))
        .expect("a test miniature's row of four-byte samples fits");
    let length = usize::try_from(height)
        .ok()
        .and_then(|height| height.checked_mul(stride))
        .expect("a test miniature's samples fit");
    let mut samples = vec![0; length];
    texture.download(&mut samples, stride);
    (width, height, samples)
}

/// **A page's row through the worker is the in-process row** (ADR 5294): nothing is asked of the
/// pages before the panel is shown; a row the list asks for is `Busy` until the worker has
/// answered its page, and then carries `viewer_host::page_entry`'s label and miniature read from
/// what the worker answered, equal to the in-process viewer's for both pages — page one's `/Thumb`
/// sample for sample, and page two's absence; a row activated turns the worker's viewer to its
/// page.
#[gtk4::test]
fn a_page_s_row_through_the_worker_is_the_in_process_row() {
    let path = written("miniatures", &a_thumbnailed_document());
    let (window, viewer) = both_sides(&path);
    assert!(
        window.borrow().side.wanted_pages.is_empty()
            && window.borrow().side.miniatures.borrow().is_empty(),
        "no page's row is asked for before the panel is shown"
    );
    let _ = window
        .borrow_mut()
        .pressed(gtk4::gdk::Key::o, gtk4::gdk::ModifierType::empty());
    turn_until(&window, "heard the panels' answers", |window| {
        window.heard.has_panels()
    });
    let row = window.borrow().page_sink();
    for page in 0..2 {
        // Asked here as the list asks when GTK binds the row, which it may already have done.
        let _ = row(page);
        turn_until(&window, "held the worker's answer for the row", |window| {
            window.side.miniatures.borrow().shared(page).is_some()
        });
        let crate::pages::Answer::Row(held) = row(page) else {
            panic!("page {page}'s row is answered once the worker has answered for it");
        };
        let entry = viewer_host::page_entry(&viewer, page);
        assert_eq!(held.label, entry.label, "page {page}'s label");
        let in_process = entry.thumbnail.as_ref().map(|image| {
            samples_of(&crate::page::thumbnail(image).expect("the in-process miniature converts"))
        });
        assert_eq!(
            held.picture.as_ref().map(samples_of),
            in_process,
            "page {page}'s miniature"
        );
    }
    assert!(
        window
            .borrow()
            .side
            .miniatures
            .borrow()
            .shared(0)
            .is_some_and(|held| held.picture.is_some()),
        "page one states a /Thumb, so its row has a picture"
    );
    let show = window.borrow().show_page_sink();
    show(1);
    turn_until(&window, "turned to page two from its row", |window| {
        window.at.as_ref().is_some_and(|at| at.0 == 1)
    });
    let _ = std::fs::remove_file(&path);
}
