//! ISO 32000-2 §13.2.4.2's form `XObject` media clip, played by this processor (ADR 4179).
//!
//! Table 285: "If D references a form `XObject`, the associated player is implicitly the interactive
//! PDF processor, and the form `XObject` shall be rendered as if it were any other data type", and
//! "The F and D entries in the media play parameters dictionary … apply to a form `XObject` just as
//! they do to a `QuickTime` movie." So a rendition action whose clip is a form plays it here: the
//! page is drawn again with the form in the screen annotation's rectangle, nothing is handed to a
//! player, and the clip comes off the page when §13.2.5's active duration has passed in ticks.
//! The wrong answers excluded: the clip reported as one nothing here plays, the clip handed to the
//! host, and a clock that never ends or ends early.

use viewer_core::{Answer, Command, DocumentId, Event, Query, Viewer};

/// The document under test.
const DOCUMENT: DocumentId = DocumentId(1);

/// Assembles a document from object bodies, with object 1 the catalog.
fn assembled(objects: &[String]) -> Vec<u8> {
    let mut out: Vec<u8> = b"%PDF-2.0\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(
            format!("{} 0 obj\n{body}\nendobj\n", index.saturating_add(1)).as_bytes(),
        );
    }
    let xref_at = out.len();
    let size = objects.len().saturating_add(1);
    out.extend_from_slice(format!("xref\n0 {size}\n0000000000 65535 f \n").as_bytes());
    for offset in &offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!("trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n")
            .as_bytes(),
    );
    out
}

/// A page with two screen annotations: object 4, whose `/A` plays a rendition whose clip is the
/// form `XObject` object 8 under the media play parameters `parameters`, and object 9, whose `/A`
/// is a rendition action of `/OP` `operation` naming object 4.
fn document(parameters: &str, operation: u8) -> Vec<u8> {
    let form = "1 0 0 rg 0 0 20 10 re f";
    assembled(&[
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Count 1 /Kids [3 0 R] >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Annots [4 0 R 9 0 R] >>".to_owned(),
        "<< /Type /Annot /Subtype /Screen /P 3 0 R /Rect [0 0 50 50] /A 5 0 R >>".to_owned(),
        "<< /Type /Action /S /Rendition /OP 0 /AN 4 0 R /R 6 0 R >>".to_owned(),
        format!("<< /Type /Rendition /S /MR /N (clip) /C 7 0 R /P << {parameters} >> >>"),
        "<< /Type /MediaClip /S /MCD /D 8 0 R >>".to_owned(),
        format!(
            "<< /Type /XObject /Subtype /Form /BBox [0 0 20 10] /Length {} >>\nstream\n{form}\n\
             endstream",
            form.len()
        ),
        format!(
            "<< /Type /Annot /Subtype /Screen /P 3 0 R /Rect [50 50 100 100] /A << /Type /Action \
             /S /Rendition /OP {operation} /AN 4 0 R >> >>"
        ),
    ])
}

/// Opens `bytes` and activates screen annotation 4.
fn activated(bytes: Vec<u8>) -> (Viewer, Vec<Event>) {
    let mut viewer = Viewer::new(400, 400, 1.0);
    viewer
        .handle(Command::Open {
            id: DOCUMENT,
            bytes: bytes.into(),
            password: None,
            fragment: None,
        })
        .for_each(drop);
    let events = viewer
        .handle(Command::Activate(pdf_syntax::ObjectId::new(4, 0)))
        .collect();
    (viewer, events)
}

/// Every sentence the events report.
fn notes(events: &[Event]) -> Vec<String> {
    events
        .iter()
        .flat_map(|event| match event {
            Event::Reported { notes, .. } => notes.clone(),
            _ => Vec::new(),
        })
        .collect()
}

/// Whether the events ask for the page to be drawn again.
fn damaged(events: &[Event]) -> bool {
    events.iter().any(|event| matches!(event, Event::Damage(_)))
}

/// Milliseconds of ticks until something is owed one.
fn due(viewer: &Viewer) -> Option<u32> {
    match viewer.query(Query::TimerDue) {
        Answer::TimerDue(due) => due,
        _ => None,
    }
}

/// Table 292's one-and-a-half-second `/T`, repeated twice by `/RC`.
const THREE_SECONDS: &str = "/MH << /D << /S /T /T << /S /S /V 1.5 >> >> /RC 2 >>";

/// The clip is viable, said so in the clause's terms, played here — the page drawn again and
/// nothing handed to the host — and taken off the page once three seconds of ticks have passed,
/// not before.
#[test]
fn a_form_clip_plays_in_its_rectangle_for_its_active_duration() {
    let (mut viewer, events) = activated(document(THREE_SECONDS, 1));
    let said = notes(&events);
    assert!(
        said.iter()
            .any(|note| note.contains("is viable (§13.2.2): a form XObject")),
        "{said:?}"
    );
    assert!(
        !said.iter().any(|note| note.contains("only this processor")),
        "{said:?}"
    );
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, Event::Media { .. })),
        "a form clip is handed to no player: {events:?}"
    );
    assert!(damaged(&events), "the page is drawn again with the form");
    assert_eq!(due(&viewer), Some(3000));

    let early: Vec<Event> = viewer.handle(Command::Tick { millis: 2999 }).collect();
    assert!(!damaged(&early), "still playing");
    assert_eq!(due(&viewer), Some(1));
    let ended: Vec<Event> = viewer.handle(Command::Tick { millis: 1 }).collect();
    assert!(damaged(&ended), "the form comes off the page at its end");
    assert_eq!(due(&viewer), None);
}

/// Table 218's `/OP` 1 stops the rendition associated with the annotation, and a form clip's is
/// this processor's to stop: the page is drawn again and the host is asked nothing. `/A` false
/// starts it paused, so no clock runs; `/OP` 3 resumes it.
#[test]
fn a_form_clip_is_stopped_paused_and_resumed_here() {
    let (mut viewer, _) = activated(document(THREE_SECONDS, 1));
    let stopped: Vec<Event> = viewer
        .handle(Command::Activate(pdf_syntax::ObjectId::new(9, 0)))
        .collect();
    assert!(damaged(&stopped), "{stopped:?}");
    assert!(
        !stopped
            .iter()
            .any(|event| matches!(event, Event::OperateMedia { .. })),
        "{stopped:?}"
    );
    assert_eq!(due(&viewer), None);

    let (mut viewer, _) = activated(document(
        "/MH << /A false /D << /S /T /T << /S /S /V 1 >> >> >>",
        3,
    ));
    assert_eq!(due(&viewer), None, "paused at activation");
    viewer
        .handle(Command::Activate(pdf_syntax::ObjectId::new(9, 0)))
        .for_each(drop);
    assert_eq!(due(&viewer), Some(1000), "resumed");
}
