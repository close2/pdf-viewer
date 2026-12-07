//! A refusal the opening thread finds reaches the window, not only the terminal (review 2392
//! finding Q09, trap 5). Drives the Qt host's Rust side without a `QApplication`, as the window's
//! first resize calls it.

use std::path::PathBuf;
use std::time::Instant;

use super::super::Host;
use pdf_model::view::WidgetAppearances;
use viewer_host::{ReaderWords, Settings, trace::Trace};

/// The file in the anchors directory that is not a certificate.
const NOT_AN_ANCHOR: &str = "not-a-certificate.der";

fn temporary(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("pdf-viewer-qt-{name}-{}", std::process::id()))
}

/// **A trust-anchors directory holding a file that is not a certificate is said in the status
/// line once the first size has joined the opening**, where a reader who started the window from
/// a desktop launcher sees it. Before the join nothing is said: the window takes the thread's
/// sentences in with its document.
#[test]
fn a_named_directorys_refusal_is_said_in_the_window() {
    let directory = temporary("launch-refusals");
    // A directory left by an earlier run is the one thing to clear; its absence is the usual case.
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("a temporary directory");
    std::fs::write(directory.join(NOT_AN_ANCHOR), b"plain words, not DER")
        .expect("the file that is not a certificate");

    let mut host = Host::open(
        &super::committed(),
        None,
        WidgetAppearances::Delegated,
        Settings {
            restrictions: viewer_core::RestrictionPolicy::uniform(
                viewer_core::RestrictionLevel::Off,
            ),
            links: viewer_host::Links::Refuse,
            remote_documents: viewer_host::RemoteDocuments::Refuse,
            embedded_documents: viewer_host::EmbeddedDocuments::Refuse,
            submissions: viewer_host::Submissions::Refuse,
            separations: false,
            scripts: viewer_host::Scripts::Off,
            launched_documents: viewer_host::LaunchedDocuments::Refuse,
            media_files: viewer_host::MediaFiles::Refuse,
            import_data: viewer_host::ImportedData::Ask,
            full_screen: viewer_host::FullScreen::Ask,
            print_losses: viewer_host::printing::PrintLosses::Ask,
        },
        ReaderWords {
            trust_anchors: Some(directory.clone()),
            ..ReaderWords::default()
        },
        Trace::off(Instant::now()),
    )
    .expect("the committed document opens in the Qt host");
    host.resized(400, 400, 1.0);
    super::drawn(&mut host);
    let said = host.message.clone();
    let _ = std::fs::remove_dir_all(&directory);
    assert!(
        said.contains(NOT_AN_ANCHOR),
        "the anchors directory's refusal is in the status line: {said:?}"
    );
}
