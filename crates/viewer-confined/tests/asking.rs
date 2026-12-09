//! A restriction's *ask* through the confined worker (ADR 5446).
//!
//! At `CLAUDE.md`'s *ask* level the viewer holds an operation a document restricts and raises
//! `Event::Asking`; `Command::Answer` releases or forgets it. Behind the pipe the held operation is
//! the worker's viewer's, so what is asked here is whether the boundary changes anything: the
//! question crosses with the operation and notes the in-process viewer raises, a `yes` releases
//! what was held, and a `no` forgets it.
//!
//! The witness is §12.11.6's, because it is the one restriction a file states without encryption
//! or a corpus: two requirements this program cannot meet, priced at 60 and 55, whose total is over
//! §12.11.3's 100, so that "the processing of the document shall not continue" unless the person
//! says otherwise.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly rather than \
              pass by doing nothing"
)]

use pdf_model::restriction::Operation;
use viewer_confined::Confined;
use viewer_core::{
    Command, DocumentId, Event, RestrictionLevel, RestrictionPolicy, RestrictionScope, Viewer,
};

/// The document every test opens.
const DOCUMENT: DocumentId = DocumentId(1);

/// A one-page document whose `/Requirements` cost more than ISO 32000-2 §12.11.3's threshold: a
/// form `XObject` media clip and `Markup`'s modification are requirements `Kind::unmet` answers,
/// and `Navigation`, which is met, costs nothing.
const OVER_THE_THRESHOLD: &[u8] = b"%PDF-2.0\n\
     1 0 obj\n<< /Type /Catalog /Pages 2 0 R /Requirements [\
     << /S /Multimedia /Penalty 60 >> << /S /Markup /Penalty 55 >> \
     << /S /Navigation /Penalty 100 >>] >>\nendobj\n\
     2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n\
     3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] >>\nendobj\n\
     trailer\n<< /Root 1 0 R /Size 4 >>\n";

/// The commands that open the witness with §12.11.6's processing at *ask*, as a window sends them.
fn opening() -> Vec<Command> {
    vec![
        Command::Resize {
            width: 400,
            height: 400,
            scale: 1.0,
        },
        Command::Restrict(RestrictionScope::Window(
            RestrictionPolicy::default().with(Operation::Process, RestrictionLevel::Ask),
        )),
        Command::Open {
            id: DOCUMENT,
            bytes: OVER_THE_THRESHOLD.to_vec().into(),
            password: None,
            fragment: None,
        },
    ]
}

/// The person's answer.
fn answer(proceed: bool) -> Command {
    Command::Answer {
        document: DOCUMENT,
        proceed,
    }
}

/// The questions and openings among `events`, as the comparison reads them.
fn asked_and_opened(events: &[Event]) -> Vec<String> {
    events
        .iter()
        .filter(|event| matches!(event, Event::Asking { .. } | Event::Opened { .. }))
        .map(|event| format!("{event:?}"))
        .collect()
}

/// What the in-process viewer raises for the opening and then each of `answers`.
fn in_process(answers: &[bool]) -> Vec<Vec<String>> {
    let mut viewer = Viewer::new(400, 400, 1.0);
    let mut heard: Vec<Event> = Vec::new();
    for command in opening() {
        heard.extend(viewer.handle(command));
    }
    let mut each = vec![asked_and_opened(&heard)];
    for &proceed in answers {
        let heard: Vec<Event> = viewer.handle(answer(proceed)).collect();
        each.push(asked_and_opened(&heard));
    }
    each
}

/// What the worker's viewer raises for the same commands, through the pipe.
fn through_the_worker(answers: &[bool]) -> Vec<Vec<String>> {
    let mut confined = Confined::start().expect("a confined viewer starts");
    let heard = confined
        .handle_all(&opening())
        .expect("the opening crosses");
    let mut each = vec![asked_and_opened(&heard)];
    for &proceed in answers {
        let heard = confined
            .handle(&answer(proceed))
            .expect("the answer crosses");
        each.push(asked_and_opened(&heard));
    }
    each
}

/// **The question crosses, and a `yes` opens the document** (ADR 5446): the worker's viewer holds
/// the processing, raises `Event::Asking` with the notes the in-process viewer raises and opens
/// nothing, and the answer that crosses back releases it. The second `yes` finds nothing held.
#[test]
fn a_restriction_s_question_crosses_and_a_yes_releases_what_was_held() {
    let through = through_the_worker(&[true, true]);
    assert_eq!(through, in_process(&[true, true]), "the same as in process");
    assert!(
        through[0].len() == 1 && through[0][0].starts_with("Asking"),
        "asked and nothing opened: {:?}",
        through[0]
    );
    assert!(
        through[1].iter().any(|event| event.starts_with("Opened")),
        "the yes opens it: {:?}",
        through[1]
    );
    assert!(
        through[2].is_empty(),
        "nothing held twice: {:?}",
        through[2]
    );
}

/// **A `no` forgets what was held** (ADR 5446): "the processing of the document shall not continue",
/// so nothing opens, and a later `yes` finds nothing to release.
#[test]
fn a_no_forgets_what_was_held() {
    let through = through_the_worker(&[false, true]);
    assert_eq!(
        through,
        in_process(&[false, true]),
        "the same as in process"
    );
    assert!(
        through[1].is_empty() && through[2].is_empty(),
        "nothing opened: {through:?}"
    );
}
