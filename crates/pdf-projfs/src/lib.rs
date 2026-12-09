//! RFC 0003's **Windows face**: Windows' Projected File System, answered from `pdf-vfs`
//! (ADR 5477).
//!
//! The FUSE face maps a kernel's file verbs onto [`pdf_vfs::Vfs`]; this one maps a projection's
//! questions onto it, and holds as little: no path pattern, no directory name, no generator. What
//! it adds is what Windows needs and a core does not — names resolved without regard to case,
//! paths with `\` between names, a size for every file before its first read, and a list of
//! every name Windows was told about, so that a document that changed can be forgotten name by
//! name ([`Projected::forget_all`]).
//!
//! # What a projection keeps, and why the face forgets it
//!
//! Windows writes each answer into the root as a placeholder, and a file's bytes as a hydrated
//! file, and serves them again without asking. RFC 0003 section 5.4 makes a generation served
//! after the document changed a wrong answer given silently, so the binary watches the document's
//! generation, as the FUSE face's invalidation thread does, and has Windows forget every name it
//! was told when the generation moves.
//!
//! # A file's size is generated when it is opened, and not to list its folder
//!
//! The core's `stat` states a file's true size, which means generating it (RFC 0003 section 5.5:
//! "the kernel clamps reads at the stated size"). A placeholder needs exactly that — Windows holds
//! its size as the file's length and cuts every read to it — so the first open of a name stats
//! it. A listing does not: Windows asks for a size beside every name, and a stat per entry would
//! generate every page of `pages/` to list it, so a listing states zero for a file and the
//! placeholder states the truth (ADR 5477).
//!
//! # Writes
//!
//! This face writes nothing yet. Every operation Windows asks about — delete, rename, link,
//! a first write — is refused with a sentence to the face's log, since a projection, like FUSE,
//! has no channel for one (RFC 0003 section 5.3). A new file is the exception Windows makes: it
//! is reported once it exists, so it stays in the folder, is never written into the document,
//! may be deleted again, and is removed by [`Projected::clear`] when the projection stops. RFC
//! 0003 section 5.2's five writes are the FUSE face's until this one maps a projection's
//! closed-and-modified file onto [`pdf_vfs::Vfs::create`] and [`pdf_vfs::Vfs::flush`].

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::{BTreeSet, HashMap};
use std::sync::{Mutex, PoisonError};

use pdf_vfs::generation::Generation;
use pdf_vfs::layout::Kind;
use pdf_vfs::{Errno, Handle, Vfs, VfsError};
use windows_projection::{Entry, Operation, Projection, ProjectionError, Provider, Refusal};

/// Where a refusal's sentence goes.
pub type Sink = Box<dyn Fn(&str) + Send + Sync>;

/// A document's tree, as a projection's provider.
pub struct Projected {
    vfs: Vfs,
    sink: Sink,
    /// Every name Windows was told about, in the core's form (`/pages/0001.pdf`).
    told: Mutex<BTreeSet<String>>,
    /// The last file opened under each name, which the reads after a placeholder are served
    /// from while its generation is the document's.
    open: Mutex<HashMap<String, Handle>>,
    /// Files a person made in the root, in the projection's form: Windows reports a new file
    /// after creating it, so it cannot be refused, and [`Projected::clear`] removes it.
    created: Mutex<BTreeSet<String>>,
}

impl std::fmt::Debug for Projected {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Projected")
            .field("vfs", &self.vfs)
            .finish_non_exhaustive()
    }
}

impl Projected {
    /// A provider over `vfs`, whose refusals are logged to `sink`.
    #[must_use]
    pub fn new(vfs: Vfs, sink: Sink) -> Self {
        Self {
            vfs,
            sink,
            told: Mutex::new(BTreeSet::new()),
            open: Mutex::new(HashMap::new()),
            created: Mutex::new(BTreeSet::new()),
        }
    }

    /// The core this face asks.
    #[must_use]
    pub fn vfs(&self) -> &Vfs {
        &self.vfs
    }

    /// The document's generation, or `None` where it cannot be read.
    #[must_use]
    pub fn generation(&self) -> Option<Generation> {
        self.vfs.generation().ok()
    }

    /// Has `projection` forget every name it was told about, the deepest first, and forgets the
    /// open files: what the next question asks is answered from the document as it is now.
    ///
    /// A directory holding a file a person made is kept, and so is the file.
    ///
    /// # Errors
    ///
    /// The first name Windows refused to forget; the rest are still tried.
    pub fn forget_all(&self, projection: &Projection) -> Result<(), ProjectionError> {
        let told = std::mem::take(&mut *self.told.lock().unwrap_or_else(PoisonError::into_inner));
        self.open
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
        let mut names: Vec<String> = told.into_iter().collect();
        names.sort_by_key(|name| std::cmp::Reverse(name.matches('/').count()));
        let mut first = None;
        for name in names {
            if let Err(error) = projection.forget(&windows_path(&name)) {
                first.get_or_insert(error);
            }
        }
        first.map_or(Ok(()), Err)
    }

    /// Empties the projection under `root` while it runs: the files a person made, then every
    /// name Windows was told about. Windows deletes a placeholder only while its provider runs
    /// ("the provider is temporarily unavailable" afterwards), so this comes before the
    /// projection stops, and the root is then an empty directory.
    ///
    /// # Errors
    ///
    /// A file that could not be removed, or the first name Windows refused to forget.
    pub fn clear(
        &self,
        root: &std::path::Path,
        projection: &Projection,
    ) -> Result<(), ProjectionError> {
        let created =
            std::mem::take(&mut *self.created.lock().unwrap_or_else(PoisonError::into_inner));
        for name in created {
            // This process's own delete: Windows asks the provider nothing about it.
            match std::fs::remove_file(root.join(&name)) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(ProjectionError::Root {
                        root: root.join(&name).display().to_string(),
                        error,
                    });
                }
            }
        }
        self.forget_all(projection)
    }

    /// The core's path for a projection's, resolving each name without regard to case.
    fn resolve(&self, path: &str) -> Result<String, Refusal> {
        let exact = core_path(path);
        match self.vfs.stat(&exact) {
            Ok(_) => return Ok(exact),
            Err(VfsError::NoSuchPath(_)) => {}
            Err(error) => return Err(self.refusal(&exact, &error)),
        }
        let mut resolved = String::from("/");
        for name in path.split('\\').filter(|name| !name.is_empty()) {
            let listed = self
                .vfs
                .list(&resolved)
                .map_err(|error| self.refusal(&resolved, &error))?;
            let found = listed
                .into_iter()
                .find(|entry| windows_projection::same_name(&entry.name, name))
                .ok_or(Refusal::NotFound)?;
            resolved = join(&resolved, &found.name);
        }
        Ok(resolved)
    }

    /// The entry at the core's `path`, named `name`, with its true size, which for a file the
    /// core generates to state.
    fn entry_at(&self, path: &str, name: &str) -> Result<Entry, Refusal> {
        let attributes = self
            .vfs
            .stat(path)
            .map_err(|error| self.refusal(path, &error))?;
        Ok(Entry {
            name: name.to_owned(),
            directory: attributes.kind == Kind::Directory,
            size: attributes.size.unwrap_or(0),
        })
    }

    /// The open file at the core's `path`, of the document's current generation.
    fn handle(&self, path: &str) -> Result<Handle, Refusal> {
        let now = self.generation();
        if let Some(handle) = self
            .open
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(path)
            .filter(|handle| Some(handle.generation()) == now)
        {
            return Ok(handle.clone());
        }
        let handle = self
            .vfs
            .open(path)
            .map_err(|error| self.refusal(path, &error))?;
        self.open
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(path.to_owned(), handle.clone());
        Ok(handle)
    }

    /// Notes that Windows was told about the core's `path`.
    fn told(&self, path: &str) {
        if path != "/" {
            self.told
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(path.to_owned());
        }
    }

    /// The refusal a core error is, with its sentence logged where it is more than "no such
    /// name" — which is every listing's commonest answer and not news.
    fn refusal(&self, path: &str, error: &VfsError) -> Refusal {
        let errno = error.errno();
        if errno != Errno::NoSuchFile {
            (self.sink)(&format!("{path}: {error}"));
        }
        match errno {
            Errno::NoSuchFile | Errno::NotADirectory => Refusal::NotFound,
            Errno::OperationNotPermitted | Errno::PermissionDenied | Errno::ReadOnly => {
                Refusal::Denied
            }
            _ => Refusal::Failed,
        }
    }
}

impl Provider for Projected {
    fn list(&self, path: &str) -> Result<Vec<Entry>, Refusal> {
        let directory = self.resolve(path)?;
        let listed = self
            .vfs
            .list(&directory)
            .map_err(|error| self.refusal(&directory, &error))?;
        listed
            .into_iter()
            .map(|entry| {
                self.told(&join(&directory, &entry.name));
                Ok(Entry {
                    directory: entry.kind == Kind::Directory,
                    name: entry.name,
                    size: 0,
                })
            })
            .collect()
    }

    fn entry(&self, path: &str) -> Result<Entry, Refusal> {
        let resolved = self.resolve(path)?;
        let name = resolved.rsplit('/').next().unwrap_or_default().to_owned();
        let entry = self.entry_at(&resolved, &name)?;
        self.told(&resolved);
        Ok(entry)
    }

    fn read(&self, path: &str, offset: u64, length: u32) -> Result<Vec<u8>, Refusal> {
        let resolved = self.resolve(path)?;
        let handle = self.handle(&resolved)?;
        let count = usize::try_from(length).map_err(|_| Refusal::Failed)?;
        let bytes = handle.read(offset, count);
        if bytes.len() == count {
            Ok(bytes.to_vec())
        } else {
            (self.sink)(&format!(
                "{resolved}: {count} bytes were asked for at {offset} and the file holds {} — the \
                 document changed after Windows was told its size",
                handle.len()
            ));
            Err(Refusal::Failed)
        }
    }

    fn allow(&self, path: &str, operation: Operation) -> Result<(), Refusal> {
        if operation == Operation::Delete {
            // A file a person made is not the document's, and deleting it changes nothing the
            // core serves: refused, it could not be removed until the projection stopped.
            let mut created = self.created.lock().unwrap_or_else(PoisonError::into_inner);
            let made = created
                .iter()
                .find(|name| windows_projection::same_name(name, path))
                .cloned();
            if let Some(name) = made {
                created.remove(&name);
                return Ok(());
            }
        }
        if operation == Operation::Create {
            self.created
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(path.to_owned());
            (self.sink)(&format!(
                "{}: create refused — the file is in the projection's folder only, is not written \
                 into the document, and is removed when the projection stops (ADR 5477)",
                core_path(path)
            ));
            return Err(Refusal::Denied);
        }
        (self.sink)(&format!(
            "{}: {} refused — this face writes nothing yet, and RFC 0003 section 5.2's writes are \
             the FUSE face's (ADR 5477)",
            core_path(path),
            operation.verb()
        ));
        Err(Refusal::Denied)
    }
}

/// The core's form of a projection's path: `pages\0001.pdf` is `/pages/0001.pdf`.
#[must_use]
pub fn core_path(path: &str) -> String {
    let mut core = String::from("/");
    core.push_str(&path.replace('\\', "/"));
    core
}

/// A projection's form of the core's path: `/pages/0001.pdf` is `pages\0001.pdf`.
#[must_use]
pub fn windows_path(path: &str) -> String {
    path.trim_start_matches('/').replace('/', "\\")
}

/// `name` under the core's `directory`.
fn join(directory: &str, name: &str) -> String {
    if directory.ends_with('/') {
        format!("{directory}{name}")
    } else {
        format!("{directory}/{name}")
    }
}
