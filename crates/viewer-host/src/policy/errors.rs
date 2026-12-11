//! Why one of the policy's reads answered no, as a type per family rather than a sentence.
//!
//! `CLAUDE.md` principle 3 attaches a restriction's four levels to the one place a host asks the
//! policy, and a host can only attach *ask* or *warn* to a refusal it can tell apart from a word it
//! could not read or a file it could not open. So each family of the policy's reads answers with
//! its own enum (review 2315's E13, ADR 6510): a word on the command line that sets nothing
//! ([`SettingError`]), a file read for a person or a document ([`ReadRefusal`]), an act the policy
//! declines ([`ChooserRefusal`], [`ExtractionRefusal`]), and a URI or a file handed to this
//! machine's opener ([`HandOverError`]).
//!
//! **Every sentence is the one the read returned before it had a type**, byte for byte: a window
//! prints the `Display` and a person reads what they read before. `tests/policy_errors.rs` holds
//! the variants and the sentences together.

use std::io;
use std::path::PathBuf;

use super::{
    CHOSEN_FILE_LIMIT, DOCUMENT_MEMO, EMBEDDED_DOCUMENTS, EmbeddedDocuments, FULL_SCREEN,
    FullScreen, IMPORT_DATA, ImportRefusal, ImportedData, LAUNCHED_DOCUMENTS, LINK_SCHEMES, LINKS,
    LaunchedDocuments, Links, MEDIA_FILES, MediaFiles, REMOTE_DOCUMENTS, RemoteDocuments, SCRIPTS,
    SEPARATIONS, SUBMISSIONS, Scripts, Submissions, URI_HANDLER,
};
use crate::printing::{PRINT_LOSSES, PrintLosses};

/// The four levels' words, as [`super::restrictions`] names them in a refusal.
const LEVELS: &str = "off, on, ask or warn";

/// The settings whose word is one of a fixed list, for [`SettingError::NoSuchWord`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    /// [`LINKS`], read by [`super::links`].
    Links,
    /// [`SEPARATIONS`], read by [`super::separations`].
    Separations,
    /// [`REMOTE_DOCUMENTS`], read by [`super::remote_documents`].
    RemoteDocuments,
    /// [`EMBEDDED_DOCUMENTS`], read by [`super::embedded_documents`].
    EmbeddedDocuments,
    /// [`SUBMISSIONS`], read by [`super::submissions`].
    Submissions,
    /// [`SCRIPTS`], read by [`super::scripts`].
    Scripts,
    /// [`LAUNCHED_DOCUMENTS`], read by [`super::launched_documents`].
    LaunchedDocuments,
    /// [`MEDIA_FILES`], read by [`super::media_files`].
    MediaFiles,
    /// [`IMPORT_DATA`], read by [`super::imported_data`].
    ImportData,
    /// [`FULL_SCREEN`], read by [`super::full_screen`].
    FullScreen,
    /// [`PRINT_LOSSES`], read by [`crate::printing::print_losses`].
    PrintLosses,
}

/// Why a word given for one of the reader's settings sets nothing.
///
/// Each names the word that is wrong and the words that would have been right, which is what a
/// person at a command line needs; the variant is what a host needs to ask again for the one
/// setting that was wrong.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SettingError {
    /// [`super::RESTRICTIONS`] with nothing after it: a person who typed it meant something.
    #[error("--restrictions= wants {LEVELS}, or an operation and one of them")]
    NoRestrictions,
    /// A level [`super::RESTRICTIONS`] does not take, alone or after an operation's colon.
    #[error("--restrictions: {word:?} is not {LEVELS}")]
    NotALevel {
        /// The word as it was given.
        word: String,
    },
    /// An operation [`super::RESTRICTIONS`] does not name.
    #[error("--restrictions: {word:?} is not one of {}", operation_words())]
    NotAnOperation {
        /// The word as it was given.
        word: String,
    },
    /// A word `setting` does not take.
    #[error("{}", no_such_word(*.setting, .word))]
    NoSuchWord {
        /// Which setting it was given for.
        setting: Setting,
        /// The word as it was given.
        word: String,
    },
    /// [`DOCUMENT_MEMO`]'s value, which is not a whole number of mebibytes a byte count can hold.
    #[error(
        "{DOCUMENT_MEMO} {value}: not a budget. A whole number of mebibytes, 0 for none (64 where \
         the word is not typed)"
    )]
    NotABudget {
        /// The value as it was given.
        value: String,
    },
}

/// `viewer_core::RestrictionPolicy`'s six operation words, in its order.
fn operation_words() -> String {
    use viewer_core::RestrictionPolicy;
    RestrictionPolicy::OPERATIONS
        .iter()
        .map(|operation| RestrictionPolicy::word(*operation))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The sentence for a word `setting` does not take, in the spelling each option has on a
/// command line.
fn no_such_word(setting: Setting, word: &str) -> String {
    match setting {
        Setting::Links => format!(
            "{LINKS}{word}: no such level. One of {}",
            Links::ALL.map(Links::as_str).join(", ")
        ),
        Setting::Separations => format!("{SEPARATIONS}{word}: no such setting. One of on, off"),
        Setting::RemoteDocuments => format!(
            "{REMOTE_DOCUMENTS}{word}: no such level. One of {}",
            RemoteDocuments::ALL.map(RemoteDocuments::as_str).join(", ")
        ),
        Setting::EmbeddedDocuments => format!(
            "{EMBEDDED_DOCUMENTS}{word}: no such level. One of {}",
            EmbeddedDocuments::ALL
                .map(EmbeddedDocuments::as_str)
                .join(", ")
        ),
        Setting::Submissions => format!(
            "{SUBMISSIONS}{word}: no such level. One of {}",
            Submissions::ALL.map(Submissions::as_str).join(", ")
        ),
        Setting::Scripts => format!(
            "{SCRIPTS} {word}: no such level. One of {}",
            Scripts::ALL.map(Scripts::as_str).join(", ")
        ),
        Setting::LaunchedDocuments => format!(
            "{LAUNCHED_DOCUMENTS}{word}: no such level. One of {}",
            LaunchedDocuments::ALL
                .map(LaunchedDocuments::as_str)
                .join(", ")
        ),
        Setting::MediaFiles => format!(
            "{MEDIA_FILES}{word}: no such level. One of {}",
            MediaFiles::ALL.map(MediaFiles::as_str).join(", ")
        ),
        Setting::ImportData => format!(
            "{IMPORT_DATA}{word}: no such level. One of {}",
            ImportedData::ALL.map(ImportedData::as_str).join(", ")
        ),
        Setting::FullScreen => format!(
            "{FULL_SCREEN}{word}: no such level. One of {}",
            FullScreen::ALL.map(FullScreen::as_str).join(", ")
        ),
        Setting::PrintLosses => format!(
            "{PRINT_LOSSES}{word}: no such level. One of {}",
            PrintLosses::ALL.map(PrintLosses::as_str).join(", ")
        ),
    }
}

/// Why a file was not read, for a document that named it or a person who chose it.
///
/// The policy's refusals and the file system's are both here, each its own variant, because a
/// host that asks a person again does so for the first and reports the second.
#[derive(Debug, thiserror::Error)]
pub enum ReadRefusal {
    /// The document named a file [`super::resolve_import`] does not supply.
    #[error(transparent)]
    Import(#[from] ImportRefusal),
    /// A file-select control's text names no file.
    #[error("no file is named, so there is nothing to submit for this field")]
    Unnamed,
    /// A field's file names something that is not a regular file.
    #[error("{} is not a file", .path.display())]
    NotAFile {
        /// The path as it was named.
        path: PathBuf,
    },
    /// A document to open names something that is not a regular file.
    #[error("{} is not a file, so there is no document to open", .path.display())]
    NotADocument {
        /// The path as it was named.
        path: PathBuf,
    },
    /// A field's file is larger than [`CHOSEN_FILE_LIMIT`].
    #[error(
        "{} is {size} bytes, over this program's {CHOSEN_FILE_LIMIT}-byte limit for a \
         file-select control",
        .path.display()
    )]
    OverTheLimit {
        /// The path as it was named.
        path: PathBuf,
        /// Its length, as the file system states it.
        size: u64,
    },
    /// The file system would not state or read the file.
    #[error("cannot read {}: {source}", .path.display())]
    Unreadable {
        /// The path as it was named.
        path: PathBuf,
        /// The file system's error.
        source: io::Error,
    },
    /// The file system would not state or open the document.
    #[error("cannot open {}: {source}", .path.display())]
    Unopenable {
        /// The path as it was named.
        path: PathBuf,
        /// The file system's error.
        source: io::Error,
    },
}

/// Why [`super::may_choose_file`] puts no file chooser in front of a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ChooserRefusal {
    /// The control is not §12.7.5.3's file-select control, so its value is its text.
    #[error(
        "this field's value is its text rather than a file, so there is no file to choose for it \
         (ISO 32000-2 §12.7.5.3, Table 231 bit 21)"
    )]
    NotAFileSelect,
}

/// Why [`super::may_write_extracted`] wrote an embedded file to no disk: `viewer_core::Extraction`'s
/// two routes that are not a person's own request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ExtractionRefusal {
    /// A URI's fragment asked for the file (§O.2.1), not a person.
    #[error(
        "the URI's fragment asked for this embedded file rather than a person, so it was not \
         written to disk — open it from the files panel to extract it (ISO 32000-2 §O.2.1)"
    )]
    Fragment,
    /// An annotation offered the file (§12.5.6.15), and storing it is the person's next act.
    #[error(
        "the annotation offers this file and asks for no copy on disk, so it was not written — \
         choose it in the files panel to save it (ISO 32000-2 §12.5.6.15)"
    )]
    Activated,
}

/// Why a URI or a file was not handed to [`URI_HANDLER`].
#[derive(Debug, thiserror::Error)]
pub enum HandOverError {
    /// The URI's scheme is not one of [`LINK_SCHEMES`], or it has none.
    #[error(
        "{} names no scheme this reader hands to another program ({})",
        super::said(.uri),
        LINK_SCHEMES.join(", ")
    )]
    NoScheme {
        /// The URI as the document gave it.
        uri: String,
    },
    /// [`URI_HANDLER`] could not be started.
    #[error("{URI_HANDLER} could not be started: {source}")]
    NotStarted {
        /// The operating system's error.
        source: io::Error,
    },
    /// No thread could be started to wait for [`URI_HANDLER`].
    #[error("no thread to wait for {URI_HANDLER} on: {source}")]
    NoWaiter {
        /// The operating system's error.
        source: io::Error,
    },
}
