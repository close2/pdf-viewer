//! A file the document names — §12.6.4.3's remote go-to, §12.6.4.6's launch, §12.6.4.7's thread in
//! another file, §12.7.8's named page and §12.7.6.4's import — opened by this process under the
//! in-process window's policy, and only its bytes given to the worker (ADR 5190).
//!
//! The worker's viewer asks with `Event::NeedsFile` because it has no filesystem; the confined
//! worker has not even a descriptor to ask with. So the decision is `viewer_host::remote`'s and
//! `viewer_host::policy::importing`'s, the levels are the reader's, the path is
//! `viewer_host::resolve_import`'s rule against the document's own directory, the read is this
//! process's, and the answer crosses as `Command::Supply` — the worker never names a path.
//!
//! **No `Command::Beside`**: a tab here is a worker with one document, so a document a link opens
//! replaces the one it was reached from in that worker, which is what `Command::Beside`'s
//! documentation says a host that never offers a name gets, and the worker's viewer says so out
//! loud where the action asked for a window of its own. The tab then names the file it shows.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use viewer_core::{Command, Purpose};
use viewer_host::native_window::Asked;

use super::ConfinedWindow;

impl ConfinedWindow {
    /// `Event::NeedsFile`, routed as the in-process window routes it
    /// (`viewer_host::under_remote_documents`): a second PDF under the remote-documents level, any
    /// other file under the import level.
    pub(super) fn needs_file(&mut self, purpose: Purpose, name: &str, beside: bool) {
        if viewer_host::under_remote_documents(purpose) {
            self.remote(purpose, name, beside);
        } else if purpose == Purpose::ImportData && viewer_host::import_is_fetched(name) {
            // Table Annex O.4's `fdf` naming a server: a fetch, which this window does not make yet
            // (`doc/todo/15`), said and declined so the worker's viewer says the import declined.
            self.say(&viewer_host::fetch_note(
                name,
                Some("the confined window does not fetch a document's import yet"),
            ));
            self.dispatch(Command::Supply {
                purpose,
                bytes: None,
            });
        } else {
            self.import(purpose, name);
        }
    }

    /// The directory a name the document wrote is resolved against: the document's own.
    fn directory(&self) -> Option<PathBuf> {
        self.path.parent().map(Path::to_path_buf)
    }

    /// §12.6.4.3's, §12.6.4.6's, §12.6.4.7's or §12.7.8's second file, at the reader's
    /// remote-documents level.
    fn remote(&mut self, purpose: Purpose, name: &str, beside: bool) {
        let directory = self.directory();
        match viewer_host::remote(
            directory.as_deref(),
            name,
            self.confining.remote_documents,
            purpose,
            beside,
        ) {
            viewer_host::Remote::Supply { path, note } => {
                self.supply_remote(purpose, name, &path, note.as_ref());
            }
            viewer_host::Remote::Ask { path, question } => {
                let me = self.me.clone();
                let asked = Asked::RemoteDocument {
                    purpose,
                    name: name.to_owned(),
                    path: path.clone(),
                };
                let name = name.to_owned();
                crate::host::question_window(
                    &self.window,
                    asked.subject().title(),
                    &question,
                    Rc::new(move |proceed| {
                        let Some(this) = me.upgrade() else {
                            return;
                        };
                        let mut this = this.borrow_mut();
                        if proceed {
                            this.supply_remote(purpose, &name, &path, None);
                        } else {
                            this.say(&viewer_host::remote_declined(purpose, &name));
                            this.dispatch(Command::Supply {
                                purpose,
                                bytes: None,
                            });
                        }
                    }),
                );
            }
            viewer_host::Remote::Refuse(why) => {
                self.say(&why);
                self.dispatch(Command::Supply {
                    purpose,
                    bytes: None,
                });
            }
        }
    }

    /// Reads the file the decision named and gives the worker its bytes; a file that cannot be
    /// read is said and supplied as nothing, so the worker's viewer says the action declined.
    fn supply_remote(
        &mut self,
        purpose: Purpose,
        name: &str,
        path: &Path,
        note: Option<&viewer_host::Warning>,
    ) {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => Some(bytes),
            Err(error) => {
                self.say(&viewer_host::remote_note(
                    purpose,
                    name,
                    Some(&format!("cannot read {}: {error}", path.display())),
                ));
                None
            }
        };
        if bytes.is_some() {
            if let Some(note) = note {
                self.say(note.told());
            }
            // Every purpose but §12.7.8's named page puts the second file in front, in place of
            // the one the action was in; the named page draws into the document being read.
            if purpose != Purpose::NamedPage {
                self.replacing = Some(path.to_owned());
            }
        }
        self.dispatch(Command::Supply { purpose, bytes });
    }

    /// §12.7.6.4's file beside the document, at the reader's import level, under
    /// `viewer_host::read_import`'s rule at every level (ADR 3991).
    fn import(&mut self, purpose: Purpose, name: &str) {
        match viewer_host::policy::importing(name, self.confining.import_data) {
            viewer_host::policy::Importing::Read(warned) => {
                if let Some(warned) = warned {
                    self.say(&warned);
                }
                self.read_and_supply(purpose, name);
            }
            viewer_host::policy::Importing::Ask(question) => {
                let me = self.me.clone();
                let asked = Asked::Import {
                    purpose,
                    name: name.to_owned(),
                };
                let name = name.to_owned();
                crate::host::question_window(
                    &self.window,
                    asked.subject().title(),
                    &question,
                    Rc::new(move |proceed| {
                        let Some(this) = me.upgrade() else {
                            return;
                        };
                        let mut this = this.borrow_mut();
                        if proceed {
                            this.read_and_supply(purpose, &name);
                        } else {
                            this.say(&viewer_host::policy::import_declined(&name));
                            this.dispatch(Command::Supply {
                                purpose,
                                bytes: None,
                            });
                        }
                    }),
                );
            }
            viewer_host::policy::Importing::Refuse(why) => {
                self.say(&why);
                self.dispatch(Command::Supply {
                    purpose,
                    bytes: None,
                });
            }
        }
    }

    /// Reads §12.7.6.4's file and supplies it, or says why not and supplies nothing.
    fn read_and_supply(&mut self, purpose: Purpose, name: &str) {
        let directory = self.directory();
        let bytes = match viewer_host::read_import(directory.as_deref(), name) {
            Ok(bytes) => Some(bytes),
            Err(why) => {
                self.say(&viewer_host::supply_note(purpose, &why));
                None
            }
        };
        self.dispatch(Command::Supply { purpose, bytes });
    }

    /// The document a remote go-to supplied is open in the worker: the tab names it, and a save
    /// or a restart reads it (ADR 5190).
    pub(super) fn replaced(&mut self) {
        let Some(path) = self.replacing.take() else {
            return;
        };
        self.name = path.file_name().map_or_else(
            || path.to_string_lossy().into_owned(),
            |name| name.to_string_lossy().into_owned(),
        );
        self.path = path;
        self.retitle();
    }
}
