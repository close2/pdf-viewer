//! The fixtures the library's tests and `quorra-transform`'s tests that start the program both
//! build from, held once (ADR 5829).

#![expect(
    clippy::expect_used,
    reason = "test fixtures: a fixture that cannot be built must fail loudly"
)]

use pdf_archive::{Flavour, Level, Outcome, Target};
use pdf_syntax::{Document, Limits};
use pdf_transform::{Budget, MemorySinks, Policy, Source};

use crate::shared::plan_from;

pub(crate) const TARGETS: [Target; 2] = [Target::Two(Level::B), Target::Four(Flavour::Plain)];

/// The path of a document of the corpora under `doc/`, or `None` where the submodule is not
/// checked out (such a test passes and says so, as `doc/environment.md` describes).
pub(crate) fn corpus(path: &str) -> Option<Vec<u8>> {
    let full = format!("{}/../../{path}", env!("CARGO_MANIFEST_DIR"));
    if let Ok(bytes) = std::fs::read(&full) {
        Some(bytes)
    } else {
        eprintln!("{path} is not checked out; not checked");
        None
    }
}

/// Every profile `doc/profiles` ships, by name, with its text.
pub(crate) fn shipped_profiles() -> Vec<(String, String)> {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/../../doc/profiles");
    let mut profiles: Vec<(String, String)> = std::fs::read_dir(directory)
        .expect("doc/profiles")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "toml")
        })
        .map(|path| {
            let name = path
                .file_stem()
                .expect("a file name")
                .to_string_lossy()
                .into_owned();
            (name, std::fs::read_to_string(&path).expect("profile"))
        })
        .collect();
    profiles.sort();
    profiles
}

/// The checker's findings at the row `file-structure/page-tree-holds-a-page-it-counts`.
pub(crate) fn page_count_findings(source: &[u8], target: Target) -> Vec<String> {
    let document = Document::open_with_limits(source.to_vec(), Limits::DEFAULT).expect("it opens");
    pdf_archive::check(&document, target)
        .judgements
        .into_iter()
        .filter(|judgement| judgement.id == "file-structure/page-tree-holds-a-page-it-counts")
        .flat_map(|judgement| match judgement.outcome {
            Outcome::Failed { places, .. } => {
                places.into_iter().map(|finding| finding.what).collect()
            }
            _ => Vec::new(),
        })
        .collect()
}

/// A775: a source whose root counts `stated` pages and which holds none of them is refused under
/// every shipped profile with the one sentence the checker fails it with.
pub(crate) fn refused_under_every_profile_with_the_checker_s_sentence(source: &[u8]) -> String {
    let document = Document::open_with_limits(source.to_vec(), Limits::DEFAULT).expect("it opens");
    let sentence = pdf_archive::NoPageHeld::of(&document)
        .expect("the shape under test holds none of its pages")
        .to_string();
    for target in TARGETS {
        assert_eq!(
            page_count_findings(source, target),
            vec![sentence.clone()],
            "{target}: the checker's finding is the converter's sentence"
        );
        for (name, text) in shipped_profiles() {
            let configuration =
                pdf_transform::archive::Configuration::read(&text, target).expect("it reads");
            let mut plan = plan_from(&text, target);
            plan.authorised = configuration.authorisations(target);
            let refusal = pdf_transform::archive::convert(
                &plan,
                &[&Source::new(source.to_vec())],
                &MemorySinks::new(),
                &Policy::default(),
                &Budget::default(),
            )
            .expect_err("no archive of a document holding none of its pages is written");
            assert_eq!(refusal.to_string(), sentence, "{name} {target}");
        }
    }
    sentence
}
