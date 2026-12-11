//! Each family of the policy's reads answers with its own typed error, and each error prints the
//! sentence the read returned when its error was a `String` (review 2315's E13, ADR 6510).
//!
//! The expected sentences are the format strings the reads held before they had a type, so a
//! sentence reworded or a refusal moved to another variant fails here by name.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly"
)]

use std::path::PathBuf;

use viewer_core::{Extraction, RestrictionPolicy};
use viewer_host::policy::CHOSEN_FILE_LIMIT;
use viewer_host::{
    ChooserRefusal, ExtractionRefusal, HandOverError, ImportRefusal, LAUNCHED_DOCUMENTS, Links,
    ReadRefusal, Scripts, Setting, SettingError, Settings,
};

/// A directory of this test's own, removed when the test ends.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("policy-errors-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).expect("a scratch directory");
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        drop(std::fs::remove_dir_all(&self.0));
    }
}

/// A word on the command line that sets nothing names its setting and its word, in the sentence
/// the word's parser printed before.
#[test]
fn a_word_that_sets_nothing_is_its_settings_variant_in_the_same_sentence() {
    let refused = viewer_host::restrictions("", RestrictionPolicy::default())
        .expect_err("a person who typed --restrictions= meant something");
    assert_eq!(refused, SettingError::NoRestrictions);
    assert_eq!(
        refused.to_string(),
        "--restrictions= wants off, on, ask or warn, or an operation and one of them"
    );

    let refused = viewer_host::restrictions("copy:maybe", RestrictionPolicy::default())
        .expect_err("`maybe` is not a level");
    assert_eq!(
        refused,
        SettingError::NotALevel {
            word: "maybe".to_owned()
        }
    );
    assert_eq!(
        refused.to_string(),
        "--restrictions: \"maybe\" is not off, on, ask or warn"
    );

    let refused = viewer_host::restrictions("scribble:on", RestrictionPolicy::default())
        .expect_err("`scribble` is not an operation");
    assert_eq!(
        refused,
        SettingError::NotAnOperation {
            word: "scribble".to_owned()
        }
    );
    let operations: Vec<&str> = RestrictionPolicy::OPERATIONS
        .iter()
        .map(|operation| RestrictionPolicy::word(*operation))
        .collect();
    assert_eq!(
        refused.to_string(),
        format!(
            "--restrictions: \"scribble\" is not one of {}",
            operations.join(", ")
        )
    );

    let refused = viewer_host::links("sometimes").expect_err("not a level");
    assert_eq!(
        refused,
        SettingError::NoSuchWord {
            setting: Setting::Links,
            word: "sometimes".to_owned()
        }
    );
    assert_eq!(
        refused.to_string(),
        format!(
            "--links=sometimes: no such level. One of {}",
            Links::ALL.map(Links::as_str).join(", ")
        )
    );

    let refused = viewer_host::separations("maybe").expect_err("not a setting");
    assert_eq!(
        refused.to_string(),
        "--separations=maybe: no such setting. One of on, off"
    );
    let refused = viewer_host::scripts("always").expect_err("not a level");
    assert_eq!(
        refused.to_string(),
        format!(
            "--scripts always: no such level. One of {}",
            Scripts::ALL.map(Scripts::as_str).join(", ")
        )
    );

    let refused = viewer_host::policy::document_memo("lots").expect_err("not a number");
    assert_eq!(
        refused,
        SettingError::NotABudget {
            value: "lots".to_owned()
        }
    );
    assert_eq!(
        refused.to_string(),
        "--document-memo lots: not a budget. A whole number of mebibytes, 0 for none (64 where \
         the word is not typed)"
    );

    // The settings' own reader carries the parser's variant, which is the host's to act on.
    let mut settings = Settings::default();
    let refused = settings
        .take(&format!("{LAUNCHED_DOCUMENTS}maybe"))
        .expect_err("not a level");
    assert_eq!(
        refused,
        SettingError::NoSuchWord {
            setting: Setting::LaunchedDocuments,
            word: "maybe".to_owned()
        }
    );
    assert_eq!(settings, Settings::default(), "and nothing changed");
}

/// A file that was not read says whether the policy refused it or the file system did.
#[test]
fn a_file_that_was_not_read_is_the_refusal_that_stopped_it() {
    let scratch = Scratch::new("read");
    let directory = scratch.0.display().to_string();

    let refused = viewer_host::policy::read_chosen("").expect_err("nothing is named");
    assert!(matches!(refused, ReadRefusal::Unnamed), "{refused:?}");
    assert_eq!(
        refused.to_string(),
        "no file is named, so there is nothing to submit for this field"
    );

    let refused = viewer_host::policy::read_chosen(&directory).expect_err("a directory");
    assert!(matches!(&refused, ReadRefusal::NotAFile { path } if *path == scratch.0));
    assert_eq!(refused.to_string(), format!("{directory} is not a file"));

    let large = scratch.0.join("large.bin");
    std::fs::File::create(&large)
        .and_then(|file| file.set_len(CHOSEN_FILE_LIMIT + 1))
        .expect("a sparse file one byte over the limit");
    let refused =
        viewer_host::policy::read_chosen(&large.display().to_string()).expect_err("over the limit");
    assert!(
        matches!(refused, ReadRefusal::OverTheLimit { size, .. } if size == CHOSEN_FILE_LIMIT + 1)
    );
    assert_eq!(
        refused.to_string(),
        format!(
            "{} is {} bytes, over this program's {CHOSEN_FILE_LIMIT}-byte limit for a file-select \
             control",
            large.display(),
            CHOSEN_FILE_LIMIT + 1
        )
    );

    let missing = scratch.0.join("missing.pdf");
    let refused = viewer_host::policy::read_chosen(&missing.display().to_string())
        .expect_err("nothing there");
    let ReadRefusal::Unreadable { source, .. } = &refused else {
        panic!("{refused:?}");
    };
    assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
    assert_eq!(
        refused.to_string(),
        format!("cannot read {}: {source}", missing.display())
    );

    let refused = viewer_host::open_chosen(&scratch.0).expect_err("a directory");
    assert!(
        matches!(refused, ReadRefusal::NotADocument { .. }),
        "{refused:?}"
    );
    assert_eq!(
        refused.to_string(),
        format!("{directory} is not a file, so there is no document to open")
    );
    let refused = viewer_host::open_chosen(&missing).expect_err("nothing there");
    let ReadRefusal::Unopenable { source, .. } = &refused else {
        panic!("{refused:?}");
    };
    assert_eq!(
        refused.to_string(),
        format!("cannot open {}: {source}", missing.display())
    );

    let refused = viewer_host::read_import(None, "data.fdf").expect_err("no directory");
    assert!(
        matches!(refused, ReadRefusal::Import(ImportRefusal::NoDirectory)),
        "{refused:?}"
    );
    assert_eq!(
        refused.to_string(),
        "the document is not in a known directory"
    );
}

/// An act the policy declines is its own variant, in the sentence it was said in before.
#[test]
fn an_act_the_policy_declines_is_its_variant() {
    let refused = viewer_host::may_choose_file(None).expect_err("no control");
    assert_eq!(refused, ChooserRefusal::NotAFileSelect);
    assert_eq!(
        refused.to_string(),
        "this field's value is its text rather than a file, so there is no file to choose for it \
         (ISO 32000-2 §12.7.5.3, Table 231 bit 21)"
    );

    assert_eq!(viewer_host::may_write_extracted(Extraction::Asked), Ok(()));
    let refused =
        viewer_host::may_write_extracted(Extraction::Fragment).expect_err("not a person's ask");
    assert_eq!(refused, ExtractionRefusal::Fragment);
    assert_eq!(
        refused.to_string(),
        "the URI's fragment asked for this embedded file rather than a person, so it was not \
         written to disk — open it from the files panel to extract it (ISO 32000-2 §O.2.1)"
    );
    let refused =
        viewer_host::may_write_extracted(Extraction::Activated).expect_err("not a person's ask");
    assert_eq!(refused, ExtractionRefusal::Activated);
    assert_eq!(
        refused.to_string(),
        "the annotation offers this file and asks for no copy on disk, so it was not written — \
         choose it in the files panel to save it (ISO 32000-2 §12.5.6.15)"
    );
}

/// A URI whose scheme is not handed over is refused before anything is started, by name.
#[test]
fn a_uri_that_is_not_handed_over_is_refused_by_name() {
    let refused = viewer_host::open_uri("file:///etc/passwd").expect_err("not a link scheme");
    assert!(
        matches!(&refused, HandOverError::NoScheme { uri } if uri == "file:///etc/passwd"),
        "{refused:?}"
    );
    let said = refused.to_string();
    assert!(said.contains("file:///etc/passwd"), "{said}");
    assert!(
        said.ends_with(
            " names no scheme this reader hands to another program (http, https, mailto)"
        ),
        "{said}"
    );
    assert!(matches!(
        viewer_host::handable_uri("javascript:alert(1)"),
        Err(HandOverError::NoScheme { .. })
    ));
}
