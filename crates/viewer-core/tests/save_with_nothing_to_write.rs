//! A save with nothing to write appends nothing, and says so (ISO 32000-2 §7.5.4; review 2363
//! finding W02, ADR 4021).
//!
//! §7.5.4: "Following this line shall be one or more cross-reference subsections", so an update
//! with no object in it is no section at all. The host is still handed a file, because a save-as
//! writes one, and it is the file as it was opened.

use std::fmt::Write as _;

use viewer_core::{Command, DocumentId, Event, Viewer};

const DOCUMENT: DocumentId = DocumentId(1);

/// One empty page under a §7.5.4 table.
fn page() -> Vec<u8> {
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] >>",
    ];
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (number, object) in (1..).zip(objects) {
        offsets.push(out.len());
        let _ = write!(out, "{number} 0 obj\n{object}\nendobj\n");
    }
    let xref_at = out.len();
    out.push_str("xref\n0 4\n0000000000 65535 f \n");
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    out.into_bytes()
}

#[test]
fn a_save_with_no_edit_hands_back_the_file_unchanged_and_says_so() {
    let source = page();
    let mut viewer = Viewer::new(800, 1000, 1.0);
    viewer
        .handle(Command::Open {
            id: DOCUMENT,
            bytes: source.clone().into(),
            password: None,
            fragment: None,
        })
        .for_each(drop);
    let events: Vec<Event> = viewer.handle(Command::Save).collect();

    let saved = events.iter().find_map(|event| match event {
        Event::Saved { bytes, .. } => Some(bytes.clone()),
        _ => None,
    });
    assert_eq!(
        saved.as_deref(),
        Some(&source[..]),
        "nothing is appended to a file nothing was done to"
    );
    assert!(
        events.iter().any(|event| matches!(
            event,
            Event::Reported { notes, .. }
                if notes.iter().any(|note| note.contains("nothing to save"))
        )),
        "the person is told the save wrote no update: {events:?}"
    );
}
