//! A test's own directory under the system's temporary one: made new, so that nothing another run
//! left is in it, and removed when the test lets go of it.
//!
//! A name built from the process id alone is not a test's own. nextest runs every test as a
//! process, the kernel hands a dead process's id to a later one, and a directory a failed or
//! killed run left behind is then the later test's directory, with the dead run's files in it.
//! `create_dir_all` takes it silently. So the directory is made with `create_dir`, which fails
//! where the name exists, and the next serial is tried; a leftover is passed over, never entered
//! and never removed — it may be a live run's, and it may be another user's.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// A directory this test made and nobody else holds, removed when dropped.
///
/// It reads as the [`Path`] it is, so `dir.join(..)` and `&dir` where a `&Path` is wanted both
/// work.
#[derive(Debug)]
pub(crate) struct ScratchDir {
    path: PathBuf,
}

impl ScratchDir {
    /// A new, empty directory named `<label>-<process>-<serial>` under the temporary directory,
    /// every character of `label` outside ASCII letters, digits, `-`, `_` and `.` written as `-`.
    ///
    /// # Panics
    ///
    /// Where the temporary directory cannot be written: a test with nowhere to write has no
    /// result to report.
    #[expect(
        clippy::panic,
        reason = "test support: a test that cannot make its directory fails loudly"
    )]
    pub(crate) fn new(label: &str) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let root = std::env::temp_dir();
        // One path component: a label that prints a target or a path (`PDF/A-2b`) names no
        // directory under another.
        let label: String = label
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                    c
                } else {
                    '-'
                }
            })
            .collect();
        loop {
            let serial = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = root.join(format!("{label}-{}-{serial}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self { path },
                // Another run's, live or dead: passed over, and the next serial asked for.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!(
                    "the temporary directory {} is not writable: {error}",
                    root.display()
                ),
            }
        }
    }
}

impl std::ops::Deref for ScratchDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.path
    }
}

impl AsRef<Path> for ScratchDir {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}

impl Drop for ScratchDir {
    /// Removes the directory and what the test wrote into it. A removal that fails is reported
    /// by a panic, except while the test is already failing, where a second panic would abort
    /// the process and hide the first.
    #[expect(
        clippy::panic,
        reason = "test support: a directory a test cannot remove fails it loudly"
    )]
    fn drop(&mut self) {
        match std::fs::remove_dir_all(&self.path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) if !std::thread::panicking() => {
                panic!("{} could not be removed: {error}", self.path.display());
            }
            Err(error) => eprintln!("{} could not be removed: {error}", self.path.display()),
        }
    }
}
