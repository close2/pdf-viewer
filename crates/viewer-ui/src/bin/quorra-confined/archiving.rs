//! ISO 19005's conversion in the confined window: asked of the worker's policy, granted, and run
//! in `quorra-transform-worker` over the file this window holds (ADR 4444, `doc/questions/A1751`).
//!
//! **Neither side of this window's pipe converts.** The worker that holds the document asks
//! Table 22's bit 11 at the reader's level and answers with the grant, whose bytes stay on its
//! side; this process opens the file it already opens to hand the worker, and gives it to a
//! second confined worker through `viewer_host::archiving::Converter` — the one the other windows
//! use — so this process still parses no document. That is also why a missing worker is not
//! offered the in-process conversion the other windows offer: this window's process is the one
//! that reads none.
//!
//! **An encrypted document converts with the password it was opened with** (ADR 4554): the card's
//! answer is kept beside the path it opened, as a `Secret`, and lent to the conversion, which hands
//! it to the transform worker on the descriptor its command line names — the one channel every
//! window's conversion uses, never a file, an argument or a line said.

use std::path::PathBuf;

use viewer_core::{Archiving, DocumentId, Secret};
use viewer_host::archiving::{Arrived, NotStarted};

use crate::Host;

impl Host {
    /// Shift+A: the conversion `--archive` chose, asked of the worker's policy; with none chosen,
    /// how to choose, since this window draws no chooser.
    pub(crate) fn ask_to_archive(&mut self) {
        match viewer_host::archiving::pressed(self.reader.archive.as_ref()) {
            viewer_host::archiving::Pressed::Convert(command) => self.dispatch(command),
            viewer_host::archiving::Pressed::Choose(_) => {
                eprintln!(
                    "note: {}",
                    viewer_host::archiving::CHOOSE_ON_THE_COMMAND_LINE
                );
            }
        }
    }

    /// The grant: the conversion starts in `quorra-transform-worker` over this window's file.
    pub(crate) fn start_archiving(&mut self, document: DocumentId, asked: Archiving) {
        let bytes = match pdf_syntax::FileBytes::on_disk(&self.path) {
            Ok(bytes) => bytes,
            Err(error) => {
                eprintln!("note: cannot convert {}: {error}", self.path.display());
                return;
            }
        };
        let password = self.lend_the_password();
        match self
            .converter
            .start(document, self.path.clone(), bytes, asked, password, None)
        {
            Ok(said) | Err(NotStarted::Busy(said) | NotStarted::NoThread(said)) => {
                eprintln!("note: {said}");
            }
            Err(NotStarted::Refused(lines)) => {
                for line in lines {
                    eprintln!("note: {line}");
                }
            }
            Err(NotStarted::WorkerMissing(question)) => {
                let said = self.converter.answer_unconfined(false, None);
                eprintln!(
                    "note: {} This window's process parses no document, so it does not offer \
                     to convert in itself: {said}",
                    question.reasons
                );
            }
        }
    }

    /// Keeps a copy of the password `path` is being opened with, replacing an earlier one: the
    /// last attempt's is the one that opened it, where any did.
    pub(crate) fn keep_the_password(&mut self, path: PathBuf, password: &Secret) {
        let mut copied = Secret::new();
        copied.push_str(password.reveal());
        self.opened_with = Some((path, copied));
    }

    /// A copy of the password this window's file was opened with, for its conversion; `None`
    /// where it opened without one, or the password was given for a file this window no longer
    /// holds.
    pub(crate) fn lend_the_password(&self) -> Option<Secret> {
        let (path, password) = self.opened_with.as_ref()?;
        (*path == self.path).then(|| {
            let mut copied = Secret::new();
            copied.push_str(password.reveal());
            copied
        })
    }

    /// Shift+Escape: the conversion running is stopped and nothing written; with none running,
    /// Escape's own abort.
    pub(crate) fn stop_archiving(&mut self) {
        match self.converter.stop() {
            Some(said) => eprintln!("note: {said}"),
            None => self.abort(),
        }
    }

    /// What the conversion said since the last look, and the file written beside the document once
    /// it finishes.
    pub(crate) fn take_the_conversions(&mut self) {
        for arrived in self.converter.collect() {
            match arrived {
                Arrived::Started(_) => {}
                Arrived::Said(line) | Arrived::Stopped(line) => eprintln!("note: {line}"),
                Arrived::Finished { path, converted } => eprintln!(
                    "note: {}",
                    viewer_host::archiving::write_beside(&path, &converted)
                ),
            }
        }
    }
}
