//! The outputs a pass writes to files: each staged beside its name and put in place only when the
//! pass succeeded (ADR 3812).
//!
//! The serializer writes a document as it walks it (`pdf_syntax::serialize`), so a verb that fails
//! after its first byte — a stream that does not encode, a budget passed, a full disk — has already
//! written part of a file. Written straight to its name, that part would be left there: a truncated
//! PDF under the name the person asked for, over whatever file stood there before. A redaction is
//! where that costs most, since the file it replaces may be the one the person meant to keep and
//! the part written is not a redaction of anything. So every output is written to a hidden file in
//! the same directory, and [`Sinks::commit`] renames each onto its name once the verb has answered
//! — every one of them, or where one cannot be put in place none, the names given back what they
//! held (ADR 4131); sinks dropped uncommitted remove what they staged. The same directory because a
//! rename within one file system is the one step that replaces a file whole (POSIX `rename(2)`): a
//! reader of the name sees the old file or the new one, never a part.
//!
//! **What a name may replace is the owner's rule** (`doc/questions/A1413`, ADR 4047), and
//! [`Guard`] holds it for the run. An output that is an input — the same file, however it was
//! named, so a hard or a symbolic link to it counts — is a usage error unless `--replace-input`
//! says otherwise. A name the operator wrote replaces what stands there, as it always has, with
//! no `--force` to learn to type reflexively. And a name the document chose (`%t`, `%l`) never
//! replaces anything: it is put in place with `link(2)`, which fails where the name exists, so
//! not even a file that appears during the pass is lost to it.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use pdf_transform::Sinks;

/// One output staged: the hidden file written, and the name it is renamed onto.
#[derive(Debug)]
struct Staged {
    /// The file being written.
    hidden: PathBuf,
    /// The name the plan expanded.
    name: PathBuf,
}

/// A file as the file system knows it, whatever path named it: its device and inode where the
/// platform states them, which is what makes a hard link and a symbolic link the same file.
#[cfg(unix)]
#[derive(Debug, Clone, PartialEq, Eq)]
struct Identity {
    /// `st_dev`.
    device: u64,
    /// `st_ino`.
    inode: u64,
}

/// A file as the file system knows it: its canonical path, which resolves a symbolic link, where
/// the standard library states no file index.
#[cfg(not(unix))]
#[derive(Debug, Clone, PartialEq, Eq)]
struct Identity {
    /// The path with every link and `..` resolved.
    path: PathBuf,
}

/// The file `path` names, following symbolic links; `None` where nothing is there to identify.
#[cfg(unix)]
fn identity(path: &Path) -> Option<Identity> {
    use std::os::unix::fs::MetadataExt as _;
    let metadata = std::fs::metadata(path).ok()?;
    Some(Identity {
        device: metadata.dev(),
        inode: metadata.ino(),
    })
}

/// The file `path` names, following symbolic links; `None` where nothing is there to identify.
#[cfg(not(unix))]
fn identity(path: &Path) -> Option<Identity> {
    std::fs::canonicalize(path)
        .ok()
        .map(|path| Identity { path })
}

/// What one run's outputs may replace, read off its command line once (A1413, ADR 4047).
#[derive(Debug, Clone, Default)]
pub(super) struct Guard {
    /// Each input that exists, as the file it is.
    inputs: Vec<Identity>,
    /// `--replace-input`: the operator said an output may be an input.
    replace_input: bool,
    /// Whether the document chooses part of every output name (`Pattern::document_chooses`).
    document_chooses: bool,
}

impl Guard {
    /// The rule for a run that reads `inputs` and writes names the document does or does not
    /// choose.
    pub(super) fn new<'a>(
        inputs: impl IntoIterator<Item = &'a Path>,
        replace_input: bool,
        document_chooses: bool,
    ) -> Self {
        Self {
            inputs: inputs.into_iter().filter_map(identity).collect(),
            replace_input,
            document_chooses,
        }
    }

    /// Whether a file may be put at `name`, asked when the output is opened and again just
    /// before it is put in place.
    fn admits(&self, name: &Path) -> std::io::Result<()> {
        // First, because it is the stronger rule and covers the input too: a name the document
        // chose replaces nothing, so an attachment named like the input is that one file
        // declined rather than the operator's mistake. `symlink_metadata`, because a link that
        // points nowhere is still a name a file stands at.
        if self.document_chooses && std::fs::symlink_metadata(name).is_ok() {
            return Err(taken(name));
        }
        if !self.replace_input
            && let Some(file) = identity(name)
            && self.inputs.contains(&file)
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!(
                    "{} is an input of this run, and an output replaces an input only under \
                     --replace-input",
                    name.display()
                ),
            ));
        }
        Ok(())
    }
}

/// The refusal of a name the document chose that a file already holds.
fn taken(name: &Path) -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        format!(
            "{} already exists, and a name the document chose never replaces a file",
            name.display()
        ),
    )
}

/// Puts `hidden` at `name` only where nothing stands at `name`, atomically: `link(2)` fails with
/// `EEXIST` rather than replace, which a check followed by a rename cannot promise. A file system
/// that has no hard links gets the file copied into one created with `create_new`, the same
/// promise made by `O_EXCL`.
fn place_without_replacing(hidden: &Path, name: &Path) -> std::io::Result<()> {
    match std::fs::hard_link(hidden, name) {
        Ok(()) => return std::fs::remove_file(hidden),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => return Err(taken(name)),
        Err(_) => {}
    }
    let mut placed = std::fs::File::options()
        .write(true)
        .create_new(true)
        .open(name)
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                taken(name)
            } else {
                error
            }
        })?;
    let copied = std::fs::File::open(hidden)
        .and_then(|mut from| std::io::copy(&mut from, &mut placed))
        .and_then(|_| placed.sync_all());
    if let Err(error) = copied {
        // The file at `name` is the one this call created, so a part of it is this run's own
        // to take back; the error says why the output is not there.
        drop(placed);
        let _ = std::fs::remove_file(name);
        return Err(error);
    }
    std::fs::remove_file(hidden)
}

/// Sinks that write files at the names the plan expands, staged until the pass is committed.
///
/// The name is a path as given: relative to the working directory, its parent directory
/// existing. Nothing is created but the file (and, until the commit, its hidden sibling).
#[derive(Debug, Default)]
pub(super) struct FileSinks {
    /// Every output opened and not yet put in place.
    staged: Mutex<Vec<Staged>>,
    /// What the outputs may replace.
    guard: Guard,
}

impl FileSinks {
    /// Sinks held to `guard`.
    pub(super) fn new(guard: Guard) -> Self {
        Self {
            staged: Mutex::default(),
            guard,
        }
    }
}

/// The hidden sibling `name` is written as: in its directory, so the rename is within one file
/// system, and named by this process and the output's position so two runs never share one.
fn hidden_beside(name: &Path, position: usize) -> PathBuf {
    let file = name
        .file_name()
        .map_or_else(|| "output".into(), |file| file.to_string_lossy());
    let hidden = format!(".{file}.{}-{position}.partial", std::process::id());
    name.with_file_name(hidden)
}

impl Sinks for FileSinks {
    fn open(&self, name: &str) -> std::io::Result<Box<dyn Write + Send + '_>> {
        let name = PathBuf::from(name);
        let mut staged = self
            .staged
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // One name twice in a pass would have the second rename replace the first, which is
        // the confined broker's rule too (`confined::OpenedSinks`).
        if staged.iter().any(|output| output.name == name) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!(
                    "{} is already written by this run, and a second file would replace the first",
                    name.display()
                ),
            ));
        }
        self.guard.admits(&name)?;
        let hidden = hidden_beside(&name, staged.len());
        // `create_new`: a file already at the hidden name is another writer's, never this one's
        // to truncate.
        let file = std::fs::File::options()
            .write(true)
            .create_new(true)
            .open(&hidden)?;
        staged.push(Staged { hidden, name });
        Ok(Box::new(std::io::BufWriter::new(file)))
    }

    /// Puts every staged output in place, or none of them (2397-C09).
    ///
    /// Each output is renamed onto its name in turn, and the file a name held is first kept
    /// under a hidden name beside it, so that an output that cannot be put in place — a
    /// directory at its name, a guard that now refuses it, a file system that stopped taking
    /// writes — takes back the ones before it: each name is given back the file it held, and a
    /// name that held nothing is emptied again. **What this cannot promise is stated rather than
    /// hidden.** Between the first rename and a failure's take-back, a reader of an earlier name
    /// sees this run's file; a take-back that itself fails is named in the error with where the
    /// earlier file is kept; and a run killed between `open` and the end of the commit leaves its
    /// `.partial` and `.kept` files beside the names, the earlier files among them, for a person
    /// to see — nothing sweeps them, since a file this process did not write is never its to
    /// delete (ADR 4131).
    fn commit(&self) -> std::io::Result<()> {
        let mut staged = self
            .staged
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut placed: Vec<Placed> = Vec::with_capacity(staged.len());
        for (position, output) in staged.iter().enumerate() {
            match self.place(output, position) {
                Ok(done) => placed.push(done),
                Err(error) => {
                    let unrestored = take_back(placed);
                    let after = if unrestored.is_empty() {
                        "no output of this run was put in place, and every name holds what it \
                         held before"
                            .to_owned()
                    } else {
                        format!(
                            "the outputs put in place before it were taken back except: {}",
                            unrestored.join("; ")
                        )
                    };
                    return Err(std::io::Error::new(
                        error.kind(),
                        format!(
                            "{} cannot be put in place ({error}); {after}",
                            output.name.display()
                        ),
                    ));
                }
            }
        }
        for done in placed {
            if let Some(kept) = done.kept {
                // The earlier file was replaced as the operator asked; its kept link is this
                // run's own, and one that cannot be removed is left beside the name to be seen.
                let _ = std::fs::remove_file(kept);
            }
        }
        staged.clear();
        Ok(())
    }
}

/// One output a commit has put in place, and what its name held before.
#[derive(Debug)]
struct Placed {
    /// The name.
    name: PathBuf,
    /// Where the file the name held is kept until the commit ends; `None` where it held none.
    kept: Option<PathBuf>,
}

impl FileSinks {
    /// Puts one staged output at its name, keeping what the name held.
    fn place(&self, output: &Staged, position: usize) -> std::io::Result<Placed> {
        // Asked again: the names were checked when opened, and the pass ran in between.
        self.guard.admits(&output.name)?;
        if self.guard.document_chooses {
            place_without_replacing(&output.hidden, &output.name)?;
            return Ok(Placed {
                name: output.name.clone(),
                kept: None,
            });
        }
        let kept = keep(&output.name, position)?;
        if let Err(error) = std::fs::rename(&output.hidden, &output.name) {
            if let Some(kept) = &kept {
                let _ = std::fs::remove_file(kept);
            }
            return Err(error);
        }
        Ok(Placed {
            name: output.name.clone(),
            kept,
        })
    }
}

/// Keeps the file at `name` under a hidden name beside it, by a hard link, so the name goes on
/// holding it until the rename replaces it; `None` where nothing is there to keep, or where a
/// directory is, which the rename then refuses. A file system without hard links gets a copy.
fn keep(name: &Path, position: usize) -> std::io::Result<Option<PathBuf>> {
    match std::fs::symlink_metadata(name) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
        Ok(metadata) if metadata.is_dir() => return Ok(None),
        Ok(_) => {}
    }
    let file = name
        .file_name()
        .map_or_else(|| "output".into(), |file| file.to_string_lossy());
    let kept = name.with_file_name(format!(".{file}.{}-{position}.kept", std::process::id()));
    if std::fs::hard_link(name, &kept).is_err() {
        std::fs::copy(name, &kept)?;
    }
    Ok(Some(kept))
}

/// Takes back what a failed commit put in place, last first, and answers with a sentence for
/// each name it could not give back its earlier state.
fn take_back(placed: Vec<Placed>) -> Vec<String> {
    let mut unrestored = Vec::new();
    for done in placed.into_iter().rev() {
        let restored = match &done.kept {
            Some(kept) => std::fs::rename(kept, &done.name),
            None => std::fs::remove_file(&done.name),
        };
        if let Err(error) = restored {
            unrestored.push(match &done.kept {
                Some(kept) => format!(
                    "{} holds this run's file ({error}), and the earlier one is at {}",
                    done.name.display(),
                    kept.display()
                ),
                None => format!(
                    "{} holds this run's file and could not be removed ({error})",
                    done.name.display()
                ),
            });
        }
    }
    unrestored
}

impl Drop for FileSinks {
    fn drop(&mut self) {
        let staged = self
            .staged
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for output in staged.drain(..) {
            // A pass that was not committed failed, and its report says how; a hidden file that
            // cannot be removed is left for the person to see beside the name, which is still
            // the file it was before the pass (or absent).
            let _ = std::fs::remove_file(&output.hidden);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh directory under the system's temporary one, removed by the caller.
    fn directory(label: &str) -> PathBuf {
        let at = std::env::temp_dir().join(format!(
            "quorra-transform-files-{label}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("a temporary directory");
        at
    }

    /// Every file in `at`, by name.
    fn listed(at: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(at)
            .expect("the directory reads")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_pass_that_fails_after_writing_leaves_the_file_that_was_there() {
        let at = directory("failed");
        let name = at.join("out.pdf");
        std::fs::write(&name, b"the file the person had").expect("the earlier file");
        {
            let sinks = FileSinks::default();
            let mut writer = sinks.open(&name.to_string_lossy()).expect("it opens");
            writer
                .write_all(b"%PDF-2.0\n1 0 obj")
                .expect("the first part");
            writer.flush().expect("the part reaches the disk");
            // The verb fails here, as a serializer error mid-body does: the writer and the sinks
            // are dropped and `commit` is never called.
        }
        assert_eq!(
            std::fs::read(&name).expect("the name still reads"),
            b"the file the person had",
            "a failed pass wrote over the file at its name"
        );
        assert_eq!(listed(&at), ["out.pdf"], "the staged part was left behind");
        let _ = std::fs::remove_dir_all(&at);
    }

    #[test]
    fn a_name_the_document_chose_is_not_replaced_even_by_a_file_that_appears_during_the_pass() {
        let at = directory("chosen");
        let name = at.join("a.txt");
        let sinks = FileSinks::new(Guard::new([], false, true));
        let mut writer = sinks
            .open(&name.to_string_lossy())
            .expect("nothing is there yet");
        writer.write_all(b"the document's").expect("written");
        writer.flush().expect("flushed");
        drop(writer);
        assert_eq!(
            sinks
                .open(&name.to_string_lossy())
                .err()
                .map(|error| error.kind()),
            Some(std::io::ErrorKind::AlreadyExists),
            "a second output of one name in a pass"
        );
        // Another writer puts a file at the name between the open and the commit.
        std::fs::write(&name, b"somebody's").expect("the other file");
        let refused = sinks.commit().expect_err("the commit does not replace it");
        assert_eq!(refused.kind(), std::io::ErrorKind::AlreadyExists);
        drop(sinks);
        assert_eq!(std::fs::read(&name).expect("it reads"), b"somebody's");
        assert_eq!(listed(&at), ["a.txt"], "the staged file is taken back");
        let _ = std::fs::remove_dir_all(&at);
    }

    #[test]
    fn a_committed_pass_puts_every_output_in_place() {
        let at = directory("committed");
        let names = [at.join("a.pdf"), at.join("b.pdf")];
        let sinks = FileSinks::default();
        for (name, text) in names.iter().zip([b"first", b"other"]) {
            let mut writer = sinks.open(&name.to_string_lossy()).expect("it opens");
            writer.write_all(text).expect("written");
            writer.flush().expect("flushed");
        }
        assert_eq!(listed(&at).len(), 2, "both staged");
        assert!(!names[0].exists(), "nothing is at a name before the commit");
        sinks.commit().expect("the pass commits");
        drop(sinks);
        assert_eq!(listed(&at), ["a.pdf", "b.pdf"]);
        assert_eq!(std::fs::read(&names[1]).expect("it reads"), b"other");
        let _ = std::fs::remove_dir_all(&at);
    }
    /// 2397-C09: a commit that cannot put its k-th output in place leaves the k-1 before it as
    /// they were — the file a name held is back at it, and a name that held nothing holds nothing
    /// — and the error says that no output was put in place.
    #[test]
    fn a_commit_that_fails_part_way_puts_back_what_it_already_replaced() {
        let at = directory("part-way");
        let kept = at.join("a.pdf");
        let new = at.join("b.pdf");
        let blocked = at.join("c.pdf");
        std::fs::write(&kept, b"the file the person had").expect("the earlier file");
        let sinks = FileSinks::default();
        for name in [&kept, &new, &blocked] {
            let mut writer = sinks.open(&name.to_string_lossy()).expect("it opens");
            writer.write_all(b"this run's").expect("written");
            writer.flush().expect("flushed");
        }
        // A directory appears at the third name during the pass, so its rename fails after the
        // first two have been made.
        std::fs::create_dir(&blocked).expect("the directory");
        let refused = sinks
            .commit()
            .expect_err("a directory cannot be replaced by a file");
        drop(sinks);
        let said = refused.to_string();
        assert!(said.contains("c.pdf"), "the error names the output: {said}");
        assert!(
            said.contains("no output of this run was put in place"),
            "the error says what the names hold: {said}"
        );
        assert_eq!(
            std::fs::read(&kept).expect("the name still reads"),
            b"the file the person had",
            "an output replaced before the failure was left in place"
        );
        assert!(
            !new.exists(),
            "an output at a name that held nothing was left in place"
        );
        assert_eq!(
            listed(&at),
            ["a.pdf", "c.pdf"],
            "a staged or a kept file was left behind"
        );
        let _ = std::fs::remove_dir_all(&at);
    }
}
