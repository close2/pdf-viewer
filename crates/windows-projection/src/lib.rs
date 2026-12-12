//! Windows' Projected File System behind a safe face, for RFC 0003's Windows face (ADR 5477).
//!
//! A *projection* is an ordinary directory whose entries and bytes a provider answers on demand:
//! listing a folder in it asks [`Provider::list`], the first open of a name asks
//! [`Provider::entry`], and the first read of a file's bytes asks [`Provider::read`]. Windows
//! keeps what it was told on disk as placeholders and hydrated files, which is why
//! [`Projection::forget`] exists: a provider whose answers changed says so, name by name.
//!
//! **Why a crate of its own.** The calls are `unsafe` and the face that uses them is
//! `pdf-vfs`'s, which reads PDF bytes through its worker and keeps `#![forbid(unsafe_code)]`;
//! `windows-sandbox` is the precedent (ADR 5285). This crate reads no PDF byte, holds no layout
//! knowledge and knows nothing of `pdf-vfs`: its paths are the projection's own, relative to its
//! root, with `\` between names.
//!
//! On every other platform the crate is the types alone, so a face's code can be read and linted
//! on Linux; [`Projection::start`] there answers [`ProjectionError::Unavailable`].

// Denied here and admitted only in `windows`, so that `unsafe` cannot spread past the calls
// without a second `expect` saying why.
#![deny(unsafe_code)]

#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "each ProjFS call is a foreign function; this module is the only place they are \
              made, and each is behind a safe function (ADR 5477)"
)]
mod windows;

use std::path::Path;
use std::sync::Arc;

/// One name in a projected directory, as its provider states it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The name alone, with the provider's own casing.
    pub name: String,
    /// Whether it is a directory.
    pub directory: bool,
    /// Its length in bytes; zero for a directory.
    pub size: u64,
}

/// Why Windows asked for a directory's entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listing {
    /// To show them: a search expression with a wildcard, or none, which is `*`.
    Whole,
    /// To find one name: `FindFirstFile` of an exact name, which Windows may ask as an
    /// enumeration of the directory under that name — `ren` asks one before it renames.
    OneName,
}

/// What a person tried to do to a projected name, asked before Windows does it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    /// Delete it.
    Delete,
    /// Rename or move it.
    Rename,
    /// Give it a second name.
    HardLink,
    /// Write into a file Windows has so far held as the provider's.
    Modify,
    /// Create a new name in a projected directory — reported after Windows has created it, so a
    /// refusal is a sentence and cannot undo the file.
    Create,
}

impl Operation {
    /// The verb in words, for a refusal's sentence.
    #[must_use]
    pub fn verb(self) -> &'static str {
        match self {
            Self::Delete => "delete",
            Self::Rename => "rename",
            Self::HardLink => "link",
            Self::Modify => "write",
            Self::Create => "create",
        }
    }
}

/// Why a provider did not answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Nothing has that name: Windows answers "file not found".
    NotFound,
    /// The provider will not: Windows answers "access denied".
    Denied,
    /// The provider could not: Windows answers "an I/O device error".
    Failed,
}

/// Bytes a provider did not take from a written file, and what becomes of the file.
///
/// Windows reports a close after the fact, so the refusal itself reaches nobody: it is the
/// provider's to say in its own words. What the answer still decides is whether the file stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unwritten {
    /// The file stays in the projection's folder as it is, the person's to keep or delete.
    Kept(Refusal),
    /// The file is removed from the folder at once, whatever was written into it, and the name
    /// is the provider's to answer again.
    Discarded(Refusal),
}

impl Unwritten {
    /// Why the bytes were not taken, whichever becomes of the file.
    #[must_use]
    pub fn refusal(self) -> Refusal {
        match self {
            Self::Kept(refusal) | Self::Discarded(refusal) => refusal,
        }
    }
}

/// The questions a projection asks, from Windows' threads.
///
/// Windows asks nothing about what the provider's own process does in the root: its reads are
/// served without a question to [`Provider::allow`], and its deletes and writes go through.
///
/// Every path is relative to the projection's root, with `\` between names and the casing the
/// person typed; the root itself is the empty path. A provider resolves a name the way Windows
/// does, without regard to case, and answers [`Entry::name`] with its own casing — which is the
/// casing Windows then keeps.
pub trait Provider: Send + Sync {
    /// The entries of the directory at `path`, in any order, asked for the reason `listing`
    /// states: Windows keeps those that match the search expression.
    ///
    /// # Errors
    ///
    /// A [`Refusal`], which Windows reports to whoever listed it.
    fn list(&self, path: &str, listing: Listing) -> Result<Vec<Entry>, Refusal>;

    /// The entry `path` names.
    ///
    /// # Errors
    ///
    /// [`Refusal::NotFound`] where nothing has that name.
    fn entry(&self, path: &str) -> Result<Entry, Refusal>;

    /// `length` bytes of the file at `path`, from `offset`. Fewer is an error, not an end.
    ///
    /// # Errors
    ///
    /// A [`Refusal`], which fails the read that asked.
    fn read(&self, path: &str, offset: u64, length: u32) -> Result<Vec<u8>, Refusal>;

    /// Whether `operation` on `path` may go ahead.
    ///
    /// # Errors
    ///
    /// A [`Refusal`], which Windows hands to the program that asked as the operation's failure.
    fn allow(&self, path: &str, operation: Operation) -> Result<(), Refusal>;

    /// The file at `path` was closed by a program that had written into it; `file` is where its
    /// bytes are on disk, which the provider's own process reads without a question.
    ///
    /// Windows reports this after the handle is closed, so the write itself cannot be undone by
    /// the answer: a provider that cannot take the bytes says so in its own words, and says
    /// whether the file stays.
    ///
    /// # Errors
    ///
    /// An [`Unwritten`]: its refusal Windows does not report to anybody, and where it is
    /// [`Unwritten::Discarded`] the projection removes the file before the next question.
    fn written(&self, path: &str, file: &Path) -> Result<(), Unwritten>;
}

/// Why a projection could not be started or told something.
#[derive(Debug, thiserror::Error)]
pub enum ProjectionError {
    /// This Windows has no Projected File System, or this platform is not Windows.
    #[error(
        "this Windows has no Projected File System: it is the optional feature `Client-ProjFS`, \
         turned on once by an administrator with `Enable-WindowsOptionalFeature -Online \
         -FeatureName Client-ProjFS`"
    )]
    Unavailable,
    /// A `ProjFS` call answered an error.
    #[error("{call} failed: {message} (0x{code:08X})")]
    Call {
        /// The function.
        call: &'static str,
        /// Its `HRESULT`.
        code: u32,
        /// Windows' words for it.
        message: String,
    },
    /// The root could not be prepared.
    #[error("the projection's root {root}: {error}")]
    Root {
        /// The directory.
        root: String,
        /// What the file system said.
        error: std::io::Error,
    },
}

/// A directory being projected; dropping it stops the projection.
///
/// What Windows wrote into the root while it ran — placeholders and hydrated files — stays there
/// afterwards; [`Projection::start`]'s caller owns the root and decides whether to remove it.
#[derive(Debug)]
pub struct Projection {
    #[cfg(windows)]
    running: windows::Running,
}

impl Projection {
    /// Makes `root`, which must not exist, a projection answered by `provider`.
    ///
    /// The root is created and marked as a new virtualization root under an identity of its own,
    /// so that no earlier projection's placeholders can be mistaken for this one's.
    ///
    /// # Errors
    ///
    /// [`ProjectionError::Unavailable`] where Windows has no Projected File System,
    /// [`ProjectionError::Root`] where the directory exists or cannot be made, and
    /// [`ProjectionError::Call`] where Windows refused to start.
    pub fn start(root: &Path, provider: Arc<dyn Provider>) -> Result<Self, ProjectionError> {
        #[cfg(windows)]
        {
            Ok(Self {
                running: windows::Running::start(root, provider)?,
            })
        }
        #[cfg(not(windows))]
        {
            let _ = (root, provider);
            Err(ProjectionError::Unavailable)
        }
    }

    /// Tells Windows to forget what it holds for `path`, so the provider is asked again.
    ///
    /// A name Windows never asked about, or one already gone, is not an error. A file a person
    /// wrote into is kept — that write is theirs — and so is a directory holding a file a person
    /// made.
    ///
    /// # Errors
    ///
    /// [`ProjectionError::Call`] where Windows refused.
    pub fn forget(&self, path: &str) -> Result<(), ProjectionError> {
        #[cfg(windows)]
        {
            self.running.forget(path)
        }
        #[cfg(not(windows))]
        {
            let _ = path;
            Err(ProjectionError::Unavailable)
        }
    }

    /// Tells Windows to forget `path` **including what a person wrote into it**: for a file whose
    /// bytes the provider has taken, so that the name is answered by the provider again.
    ///
    /// A name already gone is not an error.
    ///
    /// # Errors
    ///
    /// [`ProjectionError::Call`] where Windows refused.
    pub fn discard(&self, path: &str) -> Result<(), ProjectionError> {
        #[cfg(windows)]
        {
            self.running.discard(path)
        }
        #[cfg(not(windows))]
        {
            let _ = path;
            Err(ProjectionError::Unavailable)
        }
    }
}

/// Whether this Windows has the Projected File System, asked without starting anything.
///
/// # Errors
///
/// [`ProjectionError::Unavailable`] where it does not.
pub fn available() -> Result<(), ProjectionError> {
    #[cfg(windows)]
    {
        windows::functions().map(|_| ())
    }
    #[cfg(not(windows))]
    {
        Err(ProjectionError::Unavailable)
    }
}

/// Whether two names are one name to Windows, which compares them as the file system does,
/// without regard to case. Off Windows, and where the Projected File System is missing, it
/// compares them case-insensitively by Unicode's simple lowercase.
#[must_use]
pub fn same_name(first: &str, second: &str) -> bool {
    #[cfg(windows)]
    if let Ok(functions) = windows::functions() {
        return windows::compare(functions, first, second) == std::cmp::Ordering::Equal;
    }
    first.to_lowercase() == second.to_lowercase()
}
