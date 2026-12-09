//! A restriction's *ask* in the confined window: the in-process window's question, put for what the
//! worker's viewer holds (ADR 5446).
//!
//! `CLAUDE.md`'s *ask* level makes the viewer hold an operation a document restricts — §12.11.6's
//! processing, Table 22's printing, assembling or copying, §12.8.2.2's changes — and raise
//! `Event::Asking`; the held operation is the worker's viewer's, and `Command::Answer` releases or
//! forgets it there. So this side does what `viewer_host::native_window` does for every in-process
//! window: the question in [`viewer_host::asked`]'s words, titled by what it is about, and the
//! answer sent, with a `no` said because the viewer says nothing on one (ADR 0814). What a `yes`
//! releases — a print's grant, an archive's, a document opened — comes back as the event this window
//! already serves.

use std::rc::Rc;

use viewer_core::{Command, DocumentId};
use viewer_host::native_window::Asked;

use super::ConfinedWindow;

impl ConfinedWindow {
    /// `Event::Asking`: `operation` restricted by the document, held by the worker's viewer until
    /// the person answers the in-process window's question.
    pub(super) fn ask_whether_to_proceed(
        &mut self,
        document: DocumentId,
        operation: pdf_model::restriction::Operation,
        notes: &[String],
    ) {
        let me = self.me.clone();
        let words = viewer_host::asked(operation, notes);
        crate::host::question_window(
            &self.window,
            Asked::Restricted {
                document,
                operation,
            }
            .subject()
            .title(),
            &words,
            Rc::new(move |proceed| {
                if let Some(this) = me.upgrade() {
                    this.borrow_mut().answered(document, operation, proceed);
                }
            }),
        );
    }

    /// The person's answer, as `viewer_host::native_window` gives it: a `no` said by name, then the
    /// answer sent to the viewer that holds the operation.
    fn answered(
        &mut self,
        document: DocumentId,
        operation: pdf_model::restriction::Operation,
        proceed: bool,
    ) {
        if !proceed {
            self.say(&viewer_host::declined(operation));
        }
        self.dispatch(Command::Answer { document, proceed });
    }
}
