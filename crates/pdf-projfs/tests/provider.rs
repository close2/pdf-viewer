//! The face's answers, asked as a projection asks them, on every platform (ADR 5477).
//!
//! What is checked is the face's own work — names without regard to case, `\` between names, a
//! size before the first read, a refusal with its sentence — against the core's answers for the
//! same document, so that no expected value here is the face's own say-so.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly"
)]

use std::sync::{Arc, Mutex};

use pdf_projfs::Projected;
use pdf_vfs::worker::InProcessWorkers;
use pdf_vfs::{Config, MemoryBacking, Vfs};
use windows_projection::{Listing, Operation, Provider as _, Refusal};

/// The five-page annex, which every checkout has once `doc/specs` is checked out.
const FIVE_PAGES: &str = "PDF20_AN001-BPC.pdf";

/// Everything the face logged.
type Journal = Arc<Mutex<Vec<String>>>;

fn projected() -> (Projected, Journal) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../doc")
        .join(FIVE_PAGES);
    let bytes = std::fs::read(path).expect("a committed document");
    let journal: Journal = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&journal);
    let face = Projected::new(
        Vfs::new(
            Box::new(MemoryBacking::new(FIVE_PAGES, bytes)),
            Box::new(InProcessWorkers),
            Config::default(),
        ),
        Box::new(move |sentence: &str| {
            sink.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(sentence.to_owned());
        }),
    );
    (face, journal)
}

#[test]
fn the_root_lists_what_the_core_lists() {
    let (face, _) = projected();
    let mut listed: Vec<String> = face
        .list("", Listing::Whole)
        .expect("the root")
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    let mut core: Vec<String> = face
        .vfs()
        .list("/")
        .expect("the root")
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    listed.sort();
    core.sort();
    assert_eq!(listed, core);
}

#[test]
fn a_name_is_found_without_regard_to_case_and_answered_in_the_core_s() {
    let (face, _) = projected();
    let page = face
        .entry("PAGES\\0001.PDF")
        .expect("the first page, as Windows may spell it");
    assert_eq!(page.name, "0001.pdf");
    assert!(!page.directory);
    let core = face
        .vfs()
        .open("/pages/0001.pdf")
        .expect("the core's first page");
    assert_eq!(
        page.size,
        core.len(),
        "a placeholder's size is the file's length"
    );
    let bytes = face
        .read(
            "pages\\0001.pdf",
            0,
            u32::try_from(core.len()).expect("small"),
        )
        .expect("its bytes");
    assert_eq!(
        bytes,
        core.read(0, usize::try_from(core.len()).expect("small"))
    );
}

#[test]
fn a_listing_states_no_size_and_a_placeholder_the_true_one() {
    let (face, _) = projected();
    let listed = face.list("pages", Listing::Whole).expect("the pages");
    assert!(
        listed
            .iter()
            .all(|entry| entry.size == 0 && !entry.directory)
    );
    let core = face
        .vfs()
        .open("/pages/0002.pdf")
        .expect("the core's second page");
    assert_eq!(
        face.entry("pages\\0002.pdf").expect("the second page").size,
        core.len()
    );
}

#[test]
fn a_name_nothing_has_is_not_found_and_not_logged() {
    let (face, journal) = projected();
    assert_eq!(face.entry("pages\\9999.pdf"), Err(Refusal::NotFound));
    assert_eq!(face.entry("nowhere\\at-all"), Err(Refusal::NotFound));
    assert!(journal.lock().expect("journal").is_empty());
}

#[test]
fn a_read_past_the_file_is_refused_by_name_rather_than_cut_short() {
    let (face, journal) = projected();
    let size = face.entry("pages\\0001.pdf").expect("the first page").size;
    assert_eq!(face.read("pages\\0001.pdf", size, 1), Err(Refusal::Failed));
    assert!(
        journal
            .lock()
            .expect("journal")
            .iter()
            .any(|line| line.contains("bytes were asked for"))
    );
}

/// RFC 0003 section 5.3 refuses a rename and a link, and a write over a derived file replaces
/// nothing (section 5.2 gives `text/` no write): each is refused before Windows acts, with its
/// sentence (ADRs 6749, 6781).
#[test]
fn every_write_this_face_does_not_make_is_refused_with_its_sentence() {
    let (face, journal) = projected();
    for operation in [Operation::Rename, Operation::HardLink] {
        assert_eq!(
            face.allow("pages\\0001.pdf", operation),
            Err(Refusal::Denied)
        );
    }
    assert_eq!(
        face.allow("text\\0001.txt", Operation::Modify),
        Err(Refusal::Denied)
    );
    let journal = journal.lock().expect("journal");
    assert_eq!(journal.len(), 3);
    assert!(
        journal
            .iter()
            .all(|line| (line.starts_with("/pages/0001.pdf: ")
                || line.starts_with("/text/0001.txt: "))
                && line.contains("refused")),
        "{journal:?}"
    );
}

#[test]
fn the_two_path_forms_are_each_other_s_inverse() {
    assert_eq!(pdf_projfs::core_path("pages\\0001.pdf"), "/pages/0001.pdf");
    assert_eq!(pdf_projfs::core_path(""), "/");
    assert_eq!(
        pdf_projfs::windows_path("/pages/0001.pdf"),
        "pages\\0001.pdf"
    );
}

#[test]
fn a_file_a_person_made_may_be_deleted_without_asking_the_document() {
    let (face, journal) = projected();
    // The name after the last page: a copy there would append, so the core has nothing to say.
    assert_eq!(face.allow("pages\\0006.pdf", Operation::Create), Ok(()));
    assert!(journal.lock().expect("journal").is_empty());
    // Never written, the file is not the document's, so its maker may delete it again.
    assert_eq!(face.allow("PAGES\\0006.PDF", Operation::Delete), Ok(()));
    assert_eq!(
        face.allow("pages\\0006.pdf", Operation::Delete),
        Err(Refusal::NotFound),
        "a name is the person's only until it is deleted, and the document has no sixth page"
    );
    assert_eq!(face.vfs().list("/pages").expect("the pages").len(), 5);
    assert_eq!(journal.lock().expect("journal").len(), 1);
}
