//! A real projection on a real Windows, read by the file system's own calls (ADR 5477).
//!
//! Each test makes a root of its own under the temporary directory, projects the five-page
//! annex into it, reads it with `std::fs` — which is every program's way in — and compares what
//! arrives with the core's answer for the same name. Needs the optional feature `Client-ProjFS`,
//! and says so by failing rather than passing quietly where it is missing.
#![cfg(windows)]
#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly"
)]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use pdf_projfs::Projected;
use pdf_vfs::worker::{InProcessWorkers, Workers};
use pdf_vfs::{Config, ConfinedWorkers, MemoryBacking, Vfs};
use windows_projection::{Projection, Provider};

const FIVE_PAGES: &str = "PDF20_AN001-BPC.pdf";

type Journal = Arc<Mutex<Vec<String>>>;

/// A root nothing else uses, which must not exist yet.
fn root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("quorrafs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    root
}

fn started(
    name: &str,
    workers: Box<dyn Workers>,
) -> (PathBuf, Arc<Projected>, Projection, Journal) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../doc")
        .join(FIVE_PAGES);
    let bytes = std::fs::read(path).expect("a committed document");
    let journal: Journal = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&journal);
    let face = Arc::new(Projected::new(
        Vfs::new(
            Box::new(MemoryBacking::new(FIVE_PAGES, bytes)),
            workers,
            Config::default(),
        ),
        Box::new(move |sentence: &str| {
            sink.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(sentence.to_owned());
        }),
    ));
    let root = root(name);
    let projection = Projection::start(&root, Arc::clone(&face) as Arc<dyn Provider>)
        .expect("a projection: is Client-ProjFS turned on?");
    (root, face, projection, journal)
}

fn stopped(root: &std::path::Path, face: &Projected, projection: Projection) {
    let forgotten = face.clear(root, &projection);
    drop(projection);
    forgotten.expect("every name is forgotten while the provider runs");
    std::fs::remove_dir_all(root).expect("the root is removed once the projection stops");
}

/// The root's listing and the first page's bytes, through the file system, against the core.
fn reads_as_the_core_answers(root: &std::path::Path, face: &Projected) {
    let mut listed: Vec<String> = std::fs::read_dir(root)
        .expect("the root lists")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let mut core: Vec<String> = face
        .vfs()
        .list("/")
        .expect("the core's root")
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    listed.sort();
    core.sort();
    assert_eq!(listed, core);

    let page = face
        .vfs()
        .open("/pages/0001.pdf")
        .expect("the core's first page");
    let wanted = page
        .read(0, usize::try_from(page.len()).expect("small"))
        .to_vec();
    assert_eq!(
        std::fs::read(root.join("pages").join("0001.pdf")).expect("the first page reads"),
        wanted
    );
    assert_eq!(
        std::fs::read(root.join("PAGES").join("0001.PDF")).expect("and without regard to case"),
        wanted
    );
    assert_eq!(
        std::fs::metadata(root.join("pages").join("0002.pdf"))
            .expect("a page never read")
            .len(),
        face.vfs()
            .open("/pages/0002.pdf")
            .expect("the second page")
            .len()
    );
}

#[test]
fn a_projected_folder_reads_as_the_core_answers() {
    let (root, face, projection, _) = started("reads", Box::new(InProcessWorkers));
    reads_as_the_core_answers(&root, &face);
    stopped(&root, &face, projection);
}

#[test]
fn a_confined_worker_answers_the_projection() {
    // `Profile::Interpreter`'s start, on Windows: the worker is in its container under its job
    // before the projection's first question reaches it (ADR 5389). The layers are read back from
    // a worker started the way the face's are, since the face holds its workers behind the core.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../doc")
        .join(FIVE_PAGES);
    let bytes = pdf_syntax::FileBytes::from(std::fs::read(path).expect("a committed document"));
    let worker = ConfinedWorkers::start(
        &bytes,
        None,
        pdf_transform::Policy::default(),
        pdf_transform::Budget::default(),
        pdf_vfs::MachineFaces::Withheld,
    )
    .expect("a confined worker starts");
    let confinement = worker.confinement();
    assert_eq!(
        confinement.system_calls,
        pdf_sandbox::lockdown::SystemCalls::Windows(pdf_sandbox::lockdown::WindowsLayers {
            app_container: true,
            win32k_refused: true,
            restricted_token: true,
        }),
        "every layer, the container where this build directory grants it (ADR 5197)"
    );
    assert_eq!(
        confinement.address_space_limit,
        4 << 30,
        "an interpreter's ceiling is four times a decoder's"
    );
    drop(worker);

    let (root, face, projection, journal) =
        started("confined", Box::new(ConfinedWorkers::default()));
    reads_as_the_core_answers(&root, &face);
    let journal = journal.lock().expect("journal").clone();
    stopped(&root, &face, projection);
    assert!(journal.is_empty(), "{journal:?}");
}

/// `command` run by `cmd` in a process of its own: Windows asks the provider nothing about what
/// the provider's own process does in the root, so a write this test made itself would go
/// through unasked, and a person's never does.
fn elsewhere(command: &str) {
    use std::os::windows::process::CommandExt as _;
    // The outcome is read from the file system and the journal, not from `cmd`'s status, which
    // `del` leaves at zero whatever happened.
    let _ = std::process::Command::new("cmd")
        .arg("/c")
        .raw_arg(command)
        .output()
        .expect("cmd runs");
}

#[test]
fn every_write_is_refused_and_its_sentence_logged() {
    let (root, face, projection, journal) = started("writes", Box::new(InProcessWorkers));
    let page = |number: u32| root.join("pages").join(format!("{number:04}.pdf"));
    let core = |number: u32| {
        let handle = face
            .vfs()
            .open(&format!("/pages/{number:04}.pdf"))
            .expect("the core's page");
        handle
            .read(0, usize::try_from(handle.len()).expect("small"))
            .to_vec()
    };
    let path = |number: u32| page(number).display().to_string();

    elsewhere(&format!("del /q \"{}\"", path(1)));
    elsewhere(&format!("ren \"{}\" first.pdf", path(2)));
    elsewhere(&format!("echo x>>\"{}\"", path(3)));
    elsewhere(&format!("echo x>\"{}\"", path(6)));

    let journal = journal.lock().expect("journal").clone();
    let logged = |verb: &str| {
        journal
            .iter()
            .any(|line| line.contains(&format!("{verb} refused")))
    };
    let mut wrong = Vec::new();
    if std::fs::read(page(1)).ok() != Some(core(1)) || !logged("delete") {
        wrong.push("delete");
    }
    if std::fs::read(page(2)).ok() != Some(core(2))
        || root.join("pages").join("first.pdf").exists()
        || !logged("rename")
    {
        wrong.push("rename");
    }
    if std::fs::read(page(3)).ok() != Some(core(3)) || !logged("write") {
        wrong.push("write");
    }
    // Windows reports a new file once it exists: it stays in the folder, outside the document,
    // until the projection is cleared.
    if !page(6).exists() || !logged("create") || face.vfs().stat("/pages/0006.pdf").is_ok() {
        wrong.push("create");
    }
    assert!(wrong.is_empty(), "{wrong:?} with the journal {journal:?}");
    stopped(&root, &face, projection);
}

#[test]
fn a_changed_document_is_forgotten_and_read_again() {
    let (root, face, projection, _) = started("forget", Box::new(InProcessWorkers));
    std::fs::read(root.join("pages").join("0001.pdf")).expect("the first page reads");
    face.forget_all(&projection)
        .expect("every name is forgotten");
    // Forgotten means asked again: the listing and the bytes are the core's still.
    reads_as_the_core_answers(&root, &face);
    stopped(&root, &face, projection);
}
