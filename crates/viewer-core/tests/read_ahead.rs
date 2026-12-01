//! The next page read while the reader looks at this one, and the page just left kept
//! (`doc/questions/A1203`, ADRs 4227 and 4228).
//!
//! Every expectation is one of the owner's conditions for the read ahead, or the rule that a page
//! kept off the screen draws exactly what reading it again would — no clause decides either,
//! because neither changes a mark. Whether a turn interpreted anything is read off
//! `pdf_model::progress::Progress`, which the interpreter publishes to every few dozen operators of
//! a page's own stream: each fixture page states thousands, so a turn that interprets is seen, and
//! each test that asserts "nothing was interpreted" has a control beside it in which something is.

#![expect(
    clippy::expect_used,
    reason = "test code: an explanatory panic is the intended failure"
)]

use std::fmt::Write as _;
use std::sync::Arc;

use pdf_model::progress::Progress;
use viewer_core::{Command, DocumentId, Event, PageTarget, RenderRequest, Rendered, Viewer};

/// The one document these tests open.
const DOCUMENT: DocumentId = DocumentId(1);

/// Fills on each page: far past the interpreter's publishing interval.
const FILLS: usize = 3_000;

/// Four pages, each `FILLS` rectangle fills of its own grey.
fn four_pages() -> Vec<u8> {
    let pages = 4_usize;
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {pages} >>",
            (0..pages)
                .map(|page| format!("{} 0 R", page.saturating_mul(2).saturating_add(3)))
                .collect::<Vec<_>>()
                .join(" ")
        ),
    ];
    for page in 0..pages {
        let mut content = format!("0.{page} g");
        for at in 0..FILLS {
            let _ = write!(
                content,
                " {} {} 2 2 re f",
                at % 590,
                (at / 590).saturating_mul(3)
            );
        }
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 800] /Contents {} 0 R >>",
            page.saturating_mul(2).saturating_add(4)
        ));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ));
    }
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index.saturating_add(1));
    }
    let xref_at = out.len();
    let size = objects.len().saturating_add(1);
    let _ = write!(out, "xref\n0 {size}\n0000000000 65535 f \n");
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    out.into_bytes()
}

/// The render request among `events`.
fn asked(events: &[Event]) -> RenderRequest {
    events
        .iter()
        .find_map(|event| match event {
            Event::NeedsRender(request) => Some(request.clone()),
            _ => None,
        })
        .expect("a render was asked for")
}

/// Plays a tier-two host: says the request's frame went up.
fn present(viewer: &mut Viewer, request: &RenderRequest) {
    viewer
        .handle(Command::RenderReady {
            token: request.token,
            rendered: Rendered::Presented,
        })
        .for_each(drop);
}

/// A viewer with the fixture open and page one presented, and page one's request.
fn presenting() -> (Viewer, RenderRequest) {
    let mut viewer = Viewer::new(600, 800, 1.0);
    let events: Vec<Event> = viewer
        .handle(Command::Open {
            id: DOCUMENT,
            bytes: four_pages().into(),
            password: None,
            fragment: None,
        })
        .collect();
    let first = asked(&events);
    present(&mut viewer, &first);
    (viewer, first)
}

/// `command` handled, and how many operators any interpretation it caused published.
fn watched(viewer: &mut Viewer, command: Command) -> (Vec<Event>, u64) {
    let progress = Progress::new();
    let events = progress.watch(|| viewer.handle(command).collect());
    (events, progress.read().operators)
}

/// Nothing is handed out before the page in front has gone up, so page one pays nothing; once it
/// has, the page after it is.
#[test]
fn nothing_is_read_ahead_before_the_page_in_front_is_presented() {
    let mut viewer = Viewer::new(600, 800, 1.0);
    let events: Vec<Event> = viewer
        .handle(Command::Open {
            id: DOCUMENT,
            bytes: four_pages().into(),
            password: None,
            fragment: None,
        })
        .collect();
    assert!(
        viewer.read_ahead().is_none(),
        "read ahead of page one's frame"
    );
    present(&mut viewer, &asked(&events));
    let ahead = viewer
        .read_ahead()
        .expect("the next page, once page one is up");
    assert_eq!(ahead.page(), 1);
    assert!(viewer.read_ahead().is_none(), "one read out at a time");
}

/// A turn onto a page read ahead interprets nothing, and asks for the list the read made; the
/// same turn with nothing read ahead interprets, which is the control that the instrument sees.
#[test]
fn a_turn_onto_the_page_read_ahead_interprets_nothing() {
    let (mut cold, _) = presenting();
    let (events, operators) = watched(&mut cold, Command::GoTo(PageTarget::Next));
    assert!(operators > 0, "a turn with nothing read ahead interprets");
    let unread = asked(&events);

    let (mut viewer, _) = presenting();
    let ahead = viewer.read_ahead().expect("page two");
    let read = ahead.read();
    assert!(!read.cancelled());
    assert!(viewer.read_ahead_done(read), "kept");
    let (events, operators) = watched(&mut viewer, Command::GoTo(PageTarget::Next));
    assert_eq!(
        operators, 0,
        "the turn interpreted the page read ahead again"
    );
    let turned = asked(&events);
    assert_eq!(turned.page, 1);
    assert_eq!(
        format!("{:?}", turned.list),
        format!("{:?}", unread.list),
        "the page read ahead draws what the page read on the turn draws"
    );
}

/// Any command cancels the read out, and what it then returns is dropped.
#[test]
fn any_command_cancels_the_read_ahead_and_its_read_is_dropped() {
    let (mut viewer, _) = presenting();
    let ahead = viewer.read_ahead().expect("page two");
    viewer
        .handle(Command::Resize {
            width: 600,
            height: 800,
            scale: 1.0,
        })
        .for_each(drop);
    let read = ahead.read();
    assert!(read.cancelled(), "a command came in and the read ran on");
    assert!(!viewer.read_ahead_done(read));
    let (_, operators) = watched(&mut viewer, Command::GoTo(PageTarget::Next));
    assert!(operators > 0, "a dropped read was used");
}

/// A turn back finds the page just left: no interpretation, and the very list it drew before.
#[test]
fn a_turn_back_finds_the_page_just_left() {
    let (mut viewer, first) = presenting();
    let events: Vec<Event> = viewer.handle(Command::GoTo(PageTarget::Next)).collect();
    present(&mut viewer, &asked(&events));
    let (events, operators) = watched(&mut viewer, Command::GoTo(PageTarget::Previous));
    assert_eq!(operators, 0, "the turn back interpreted the page just left");
    let back = asked(&events);
    assert_eq!(back.page, 0);
    assert!(Arc::ptr_eq(&back.list, &first.list));
}

/// What the screen's own pages are dropped for drops the kept ones: a change of ink — here
/// §10.8.3's simulation switched on — and the turn back reads the page again.
#[test]
fn a_change_of_ink_drops_the_page_kept() {
    let (mut viewer, first) = presenting();
    let events: Vec<Event> = viewer.handle(Command::GoTo(PageTarget::Next)).collect();
    present(&mut viewer, &asked(&events));
    let events: Vec<Event> = viewer.handle(Command::Separations(true)).collect();
    if let Some(request) = events.iter().find_map(|event| match event {
        Event::NeedsRender(request) => Some(request.clone()),
        _ => None,
    }) {
        present(&mut viewer, &request);
    }
    let (events, operators) = watched(&mut viewer, Command::GoTo(PageTarget::Previous));
    assert!(operators > 0, "a page kept under the old ink was used");
    assert!(!Arc::ptr_eq(&asked(&events).list, &first.list));
}

/// A host that keeps nothing across pages — a memo budget of zero — gets no read ahead and keeps
/// no page behind.
#[test]
fn a_memo_budget_of_zero_reads_nothing_ahead_and_keeps_nothing() {
    let (mut viewer, first) = presenting();
    viewer.handle(Command::MemoBudget(0)).for_each(drop);
    assert!(viewer.read_ahead().is_none());
    let events: Vec<Event> = viewer.handle(Command::GoTo(PageTarget::Next)).collect();
    present(&mut viewer, &asked(&events));
    let (events, operators) = watched(&mut viewer, Command::GoTo(PageTarget::Previous));
    assert!(operators > 0);
    assert!(!Arc::ptr_eq(&asked(&events).list, &first.list));
}
