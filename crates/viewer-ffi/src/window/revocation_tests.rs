//! Shift + R fetches the focused document's signers' revocation status at each of the network
//! level's answers, and Ctrl + Shift + R saves what came back into the document's §12.8.4.3 store,
//! as every window carries them out (`viewer_host::WindowAct::FetchRevocation` and
//! `SaveRevocation`, ADR 4216).
//!
//! The document is `viewer-core`'s `fixtures/fetched_revocation_loopback/`, whose signer's
//! certificate names a distribution point and a responder on this machine's loopback at a fixed
//! port; its `generate.sh` (beside `fetched_revocation/`) made it with keys it discarded. The
//! server is a `TcpListener` bound to that port and read by hand, so nothing reaches the network.

use std::io::{BufRead as _, BufReader, Write as _};
use std::net::TcpListener;
use std::path::{Path, PathBuf};

use viewer_host::{ActLevel, Key, Modifiers, Submissions};

use super::{ActKind, OwedKind, Window};

const SIGNED: &[u8] =
    include_bytes!("../../../viewer-core/tests/fixtures/fetched_revocation_loopback/signed.pdf");
const ROOT: &[u8] =
    include_bytes!("../../../viewer-core/tests/fixtures/fetched_revocation_loopback/root.der");
const CRL: &[u8] =
    include_bytes!("../../../viewer-core/tests/fixtures/fetched_revocation_loopback/crl.der");
const OCSP: &[u8] = include_bytes!(
    "../../../viewer-core/tests/fixtures/fetched_revocation_loopback/ocsp-response.der"
);
/// Where the fixture's certificate says its status is published.
const SERVER: &str = "127.0.0.1:47391";
const DISTRIBUTION_POINT: &str = "http://127.0.0.1:47391/root.crl";
const RESPONDER: &str = "http://127.0.0.1:47391/responder/";

/// A window on the fixture whose reader named its root with `--trust-anchors`, at `level`.
fn window(name: &str, level: Submissions) -> (Window, PathBuf, PathBuf) {
    let base =
        std::env::temp_dir().join(format!("quorra-revocation-{}-{name}", std::process::id()));
    // A directory left by an earlier run is the one thing to clear; its absence is the usual case.
    let _ = std::fs::remove_dir_all(&base);
    let anchors = base.join("anchors");
    std::fs::create_dir_all(&anchors).expect("a temporary directory");
    std::fs::write(anchors.join("root.der"), ROOT).expect("the anchor");
    let path = base.join("signed.pdf");
    std::fs::write(&path, SIGNED).expect("the document");
    let mut words = viewer_host::policy::Words::default();
    words
        .take(
            std::ffi::OsStr::new(viewer_host::policy::TRUST_ANCHORS),
            &mut std::iter::once(anchors.as_os_str().to_owned()),
        )
        .expect("the directory is one");
    let mut window = Window::open(&path, None, words).expect("open");
    window.resize(400, 400, 1.0).expect("resize");
    window.state.restrictions = window.state.restrictions.with(ActLevel::Submissions(level));
    let _ = window.take_owed();
    (window, path, base)
}

/// Every sentence and every question the window owes since it was last asked, in order.
fn owed(window: &mut Window) -> (Vec<String>, Vec<String>) {
    let owed = window.take_owed();
    let mut said = Vec::new();
    let mut asked = Vec::new();
    for index in 0..owed.len() {
        let text = owed.text(index).map(str::to_owned);
        match (owed.kind(index), text) {
            (Some(OwedKind::Said), Ok(text)) => said.push(text),
            (Some(OwedKind::Question), Ok(text)) => asked.push(text),
            _ => {}
        }
    }
    (said, asked)
}

/// Shift + R, as `quorra_window_press` takes it.
fn press(window: &mut Window) -> (ActKind, f32) {
    window.press(Key::R, Modifiers::SHIFT)
}

/// Ticks until every fetch is in, as a caller's timer would, and answers what was said.
fn answered(window: &mut Window) -> Vec<String> {
    let mut said = Vec::new();
    for _ in 0..400 {
        window.tick();
        said.extend(owed(window).0);
        if window.state.answers_interval().is_none() {
            return said;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    panic!("the fetches did not come back: {said:?}");
}

/// The fixture's server: `connections` requests, each answered with the CRL or the response its
/// path asks for, and the request lines handed back.
fn serve(connections: usize) -> std::thread::JoinHandle<Vec<String>> {
    let listener = TcpListener::bind(SERVER).expect("the fixture's port is free on the loopback");
    std::thread::spawn(move || {
        let mut lines = Vec::new();
        for _ in 0..connections {
            let (stream, _) = listener.accept().expect("a connection arrives");
            let mut reader = BufReader::new(stream.try_clone().expect("the stream clones"));
            let mut line = String::new();
            reader.read_line(&mut line).expect("a request line");
            loop {
                let mut header = String::new();
                reader.read_line(&mut header).expect("a header line");
                if header.trim_end().is_empty() {
                    break;
                }
            }
            let (media, body) = if line.starts_with("GET /root.crl ") {
                ("application/pkix-crl", CRL)
            } else {
                ("application/ocsp-response", OCSP)
            };
            let mut stream = stream;
            // A client that refused the answer part-way closes the connection; the write that
            // fails is that refusal arriving rather than a fault in the test.
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: {media}\r\nContent-Length: {}\r\n\
                 Connection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(body);
            lines.push(line.trim_end().to_owned());
        }
        lines
    })
}

fn remove(base: &Path) {
    std::fs::remove_dir_all(base).expect("the fixture is removed");
}

/// `refuse` sends nothing and says why, and the window is owed no act.
#[test]
fn refuse_sends_nothing_and_says_why() {
    let (mut window, _, base) = window("refuse", Submissions::Refuse);
    assert_eq!(press(&mut window), (ActKind::Nothing, 0.0));
    let (said, asked) = owed(&mut window);
    assert!(asked.is_empty(), "{asked:?}");
    assert!(
        said.iter()
            .any(|line| line.starts_with("revocation: not fetched")
                && line.contains("send nothing to a server")),
        "{said:?}"
    );
    assert!(window.state.answers_interval().is_none(), "no thread");
    remove(&base);
}

/// `ask` owes a question naming both locations, and a `no` fetches nothing and says so.
#[test]
fn ask_names_every_location_and_a_no_fetches_nothing() {
    let (mut window, _, base) = window("ask", Submissions::Ask);
    assert_eq!(press(&mut window), (ActKind::Nothing, 0.0));
    let (_, asked) = owed(&mut window);
    let [question] = asked.as_slice() else {
        panic!("one question: {asked:?}");
    };
    assert!(question.contains(DISTRIBUTION_POINT), "{question}");
    assert!(question.contains(RESPONDER), "{question}");
    window.answer(false).expect("a question was waiting");
    let (said, _) = owed(&mut window);
    assert!(
        said.iter()
            .any(|line| line.starts_with("revocation: not fetched — you answered")),
        "{said:?}"
    );
    assert!(window.state.answers_interval().is_none(), "no thread");
    remove(&base);
}

/// `send` fetches both locations from the loopback, each answer is handed to the document, and
/// Ctrl + Shift + R then writes the document with its store extended: the producer's bytes first,
/// and the fetched material in the store after them.
#[test]
fn send_fetches_and_the_save_writes_the_store() {
    let server = serve(2);
    let (mut window, path, base) = window("send", Submissions::Send);
    assert_eq!(press(&mut window), (ActKind::Nothing, 0.0));
    let said = answered(&mut window);
    let mut lines = server.join().expect("the server ran");
    lines.sort();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0].starts_with("GET /responder/"),
        "Appendix A.1's GET: {lines:?}"
    );
    assert_eq!(lines[1], "GET /root.crl HTTP/1.1");
    assert!(
        said.iter()
            .any(|line| line.contains("handed to the document's validation")),
        "{said:?}"
    );

    window.press(
        Key::R,
        Modifiers {
            shift: true,
            ctrl: true,
        },
    );
    let (said, _) = owed(&mut window);
    assert!(
        said.iter()
            .any(|line| line.contains("document security store")),
        "{said:?}"
    );
    // Beside the document as `<stem>.edited.pdf`, never over it (`viewer_host::saving::saved`).
    let written = std::fs::read(path.with_file_name("signed.edited.pdf")).expect("the saved file");
    assert_eq!(
        std::fs::read(&path).expect("the document"),
        SIGNED,
        "the document itself is not written over"
    );
    assert!(written.starts_with(SIGNED), "§7.5.6: appended");
    let store = pdf_signature::signature::security_store(
        &pdf_syntax::Document::open(written).expect("the saved file reads"),
    );
    assert!(
        !(store.revocation_lists.is_empty() && store.ocsp_responses.is_empty()),
        "the store holds what was fetched"
    );
    remove(&base);
}
