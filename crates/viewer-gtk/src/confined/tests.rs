//! The confined window, through GTK under `Xvfb`: pages from the worker on both payload arms, a
//! turn, the reader's abort of the worker and of the drawing thread, and a worker killed mid-page
//! answered by another at the reader's view (ADR 5005); and page one's marks drawn on the graphics
//! device (ADR 5023).

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk4::glib;
use viewer_host::trace::Trace;

use super::{ConfinedDevice, ConfinedWindow, Confining, Content};

/// The hostile fan-out `viewer-confined`'s own cancel test draws (ADR 0241), one file for both.
#[path = "../../../viewer-confined/tests/support/amplification.rs"]
mod amplification;

/// The shared adapter's lock, held by the device test's device for its life (ADR 2675).
#[path = "../../../../tools/conformance/test-support/gpu_lock.rs"]
mod gpu_lock;
#[path = "../../../../tools/conformance/test-support/gpu_lock_hook.rs"]
mod gpu_lock_hook;

/// The window's loop, turned until `done` holds or two minutes pass.
fn turn_until(
    window: &Rc<RefCell<ConfinedWindow>>,
    what: &str,
    done: impl Fn(&ConfinedWindow) -> bool,
) {
    let began = Instant::now();
    let context = glib::MainContext::default();
    while !done(&window.borrow()) {
        assert!(
            began.elapsed() < Duration::from_mins(2),
            "the confined window never {what}"
        );
        if !context.iteration(false) {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

/// `bytes` written to a file of this test's own — the tests of a module run as threads of one
/// process, so a shared name would be two tests' document.
fn written(name: &str, bytes: &[u8]) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "viewer-gtk-confined-{}-{name}.pdf",
        std::process::id()
    ));
    std::fs::write(&path, bytes).expect("the temporary directory takes a test's document");
    path
}

/// A confined window on `path`, with nothing restricted, drawing marks on the processor.
fn a_window(path: &std::path::Path) -> Rc<RefCell<ConfinedWindow>> {
    a_window_on(path, None)
}

/// A confined window on `path`, with nothing restricted, offering marks to `device` first.
fn a_window_on(
    path: &std::path::Path,
    device: Option<ConfinedDevice>,
) -> Rc<RefCell<ConfinedWindow>> {
    crate::host::require_the_view_worker();
    let app = crate::host::test_application_registered();
    ConfinedWindow::open(
        &app,
        path,
        Confining {
            reader: viewer_host::ReaderWords::default(),
            restrictions: viewer_core::RestrictionPolicy::uniform(
                viewer_core::RestrictionLevel::Off,
            ),
        },
        device,
        Trace::off(Instant::now()),
    )
}

/// A two-page document: page one empty, which crosses as its marks, and page two ninety thousand
/// small fills, whose marks outweigh the window's pixels, so it crosses as the raster the worker
/// drew — ADR 0607's two arms, one per page.
fn a_page_of_each_arm() -> Vec<u8> {
    use std::fmt::Write as _;

    let mut marks = String::new();
    for y in 0..300_u32 {
        for x in 0..300_u32 {
            // Writing to a `String` cannot fail.
            let _ = writeln!(
                marks,
                "{} {} 0.4 0.4 re f",
                x.saturating_mul(2) / 3,
                y.saturating_mul(2) / 3
            );
        }
    }
    let page_two = format!("<< /Length {} >>\nstream\n{marks}endstream", marks.len());
    let objects: [&[u8]; 5] = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Count 2 /Kids [3 0 R 4 0 R] >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Contents 5 0 R >>",
        page_two.as_bytes(),
    ];
    let mut out = b"%PDF-2.0\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", index.saturating_add(1)).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(b"xref\n0 6\n0000000000 65535 f \n");
    for offset in offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!("trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").as_bytes(),
    );
    out
}

/// Whether `page` is on the screen as pixels.
fn shown(window: &ConfinedWindow, page: usize) -> bool {
    window
        .slots
        .iter()
        .any(|slot| slot.page == page && matches!(slot.content, Content::Pixels(..)))
        && window
            .pictures
            .iter()
            .any(gtk4::prelude::WidgetExt::is_visible)
}

/// The process id of the worker the window holds now.
fn the_workers_process(window: &ConfinedWindow) -> Option<u32> {
    window
        .worker
        .as_ref()
        .and_then(|worker| worker.canceller.process_id())
}

/// Whether the process `pid` has ended and been reaped.
fn gone(pid: u32) -> bool {
    !std::path::Path::new(&format!("/proc/{pid}")).exists()
}

/// **Page one and page two come out of the worker, one on each payload arm**, and a key turns
/// from one to the other: page one's marks drawn by this side, page two's pixels as the worker
/// drew them (ADR 0607).
#[gtk4::test]
fn both_payload_arms_reach_the_screen_and_a_key_turns_the_page() {
    let path = written("arms", &a_page_of_each_arm());
    let window = a_window(&path);
    turn_until(&window, "showed page one", |window| shown(window, 0));
    let crossed = window.borrow().crossed;
    assert!(
        crossed[0] == 0 && crossed[1] > 0,
        "page one crosses as its marks: {crossed:?}"
    );
    assert!(window.borrow().stopped.is_none());
    window.borrow_mut().pressed(gtk4::gdk::Key::Page_Down);
    turn_until(&window, "turned to page two", |window| {
        shown(window, 1) && window.at.as_ref().is_some_and(|at| at.0 == 1)
    });
    let crossed = window.borrow().crossed;
    assert!(
        crossed[0] > 0,
        "page two crosses as the worker's pixels: {crossed:?}"
    );
    assert_eq!(window.borrow().workers, 1);
    let _ = std::fs::remove_file(&path);
}

/// **Escape ends a worker busy drawing a page that will not finish, without waiting for it**: the
/// key returns at once, the window takes no more commands and says why, and the worker is killed
/// and reaped behind it (ADRs 0241, 0729).
#[gtk4::test]
fn escape_ends_a_busy_worker_without_blocking() {
    let path = written(
        "busy",
        &amplification::document(amplification::LEVELS, amplification::BRANCH),
    );
    let window = a_window(&path);
    turn_until(&window, "sent the page to a worker", |window| {
        window.viewport.is_some()
            && window.worker.as_ref().is_some_and(|worker| worker.busy)
            && window
                .worker
                .as_ref()
                .is_some_and(|worker| worker.canceller.process_id().is_some())
    });
    let pid = the_workers_process(&window.borrow()).expect("the worker is running");
    let pressed = Instant::now();
    window.borrow_mut().pressed(gtk4::gdk::Key::Escape);
    let took = pressed.elapsed();
    assert!(
        took < Duration::from_millis(250),
        "the abort waited {took:?} for a worker it was ending"
    );
    assert!(window.borrow().stopped.is_some());
    assert!(window.borrow().worker.is_none());
    turn_until(&window, "let the killed worker be reaped", |_| gone(pid));
    assert_eq!(
        window.borrow().workers,
        1,
        "a worker the reader ended is not restarted"
    );
    let _ = std::fs::remove_file(&path);
}

/// **Escape takes the drawing thread back from a page whose marks crossed and will not finish
/// drawing here**: the draw this side does for the marks arm is the host's, outside the
/// confinement, and the interrupt is what reaches it (ADR 0650).
#[gtk4::test]
fn escape_takes_the_drawing_thread_back() {
    let path = written(
        "drawing",
        &amplification::document(
            amplification::LEVELS.saturating_sub(1),
            amplification::BRANCH,
        ),
    );
    let window = a_window(&path);
    turn_until(&window, "began drawing the page's marks", |window| {
        window.drawing.inside().is_some()
    });
    let pressed = Instant::now();
    window.borrow_mut().pressed(gtk4::gdk::Key::Escape);
    assert!(pressed.elapsed() < Duration::from_millis(250));
    let began = Instant::now();
    turn_until(&window, "took the drawing thread back", |window| {
        window.drawing.inside().is_none()
    });
    assert!(
        began.elapsed() < Duration::from_secs(5),
        "the drawing thread came back after {:?}",
        began.elapsed()
    );
    assert!(window.borrow().stopped.is_some());
    let _ = std::fs::remove_file(&path);
}

/// **A worker killed mid-page is a breach of one page, not the end of the reading** (ADR 0734):
/// the worker is killed with `SIGKILL` while it is drawing the hostile fan-out's raster — the
/// viewport is the one at which `viewer-confined`'s own cancel test asserts the page crosses as
/// pixels the worker draws, for seconds — and the window starts another worker, opens the file
/// again at the reader's view and asks for the page there, without a word from the reader. The
/// reader's Escape then ends the second worker, which is not restarted.
#[gtk4::test]
fn a_worker_killed_mid_page_is_replaced_at_the_readers_view() {
    let path = written(
        "breach",
        &amplification::document(amplification::LEVELS, amplification::BRANCH),
    );
    let window = a_window(&path);
    turn_until(&window, "was sized and opened the document", |window| {
        window.viewport.is_some() && window.at.is_some()
    });
    // GTK sizes the area once under `Xvfb`, so this is the last size the worker is told.
    window.borrow_mut().resized(500, 700, 1.0);
    turn_until(&window, "sent the page at the viewport", |window| {
        window.viewport == Some((500, 700, 1.0))
            && window.held.is_empty()
            && window.worker.as_ref().is_some_and(|worker| worker.busy)
    });
    // Long enough for the worker to be inside the page, which it is for seconds.
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        window
            .borrow()
            .worker
            .as_ref()
            .is_some_and(|worker| worker.busy),
        "the premise: the worker is still drawing the page"
    );
    let pid = the_workers_process(&window.borrow()).expect("the worker is running");
    let killed = std::process::Command::new("kill")
        .args(["-KILL", &pid.to_string()])
        .status()
        .expect("kill runs");
    assert!(killed.success());
    turn_until(&window, "started a second worker on the page", |window| {
        window.workers == 2 && the_workers_process(window).is_some_and(|second| second != pid)
    });
    assert!(
        window.borrow().stopped.is_none(),
        "{:?}",
        window.borrow().stopped
    );
    assert_eq!(
        window.borrow().at.as_ref().map(|at| at.0),
        Some(0),
        "the restart goes back to the reader's page"
    );
    turn_until(&window, "let the killed worker be reaped", |_| gone(pid));
    let second = the_workers_process(&window.borrow()).expect("the second worker is running");
    window.borrow_mut().pressed(gtk4::gdk::Key::Escape);
    assert!(window.borrow().stopped.is_some());
    turn_until(&window, "let the second worker be reaped", |_| gone(second));
    assert_eq!(
        window.borrow().workers,
        2,
        "a worker the reader ended is not restarted"
    );
    let _ = std::fs::remove_file(&path);
}

/// **Page one's marks are drawn on the graphics device** (`CLAUDE.md` principle 2, ADR 5023): the
/// confined window offers the marks that crossed to the device's read-back lane before its drawing
/// thread, as the in-process window offers the viewer's requests, and the page is put up from what
/// the device read back. Page one is empty, so nothing the device was priced at sends it to the
/// processor; where no device comes up the lane hands every page back, and the page is still shown.
///
/// Run on the adapter the environment selects — the software one with `WGPU_BACKEND=vulkan` and
/// `lvp_icd.json`, the hardware one otherwise — and printed, because the adapter is the record of
/// which device it drew on (ADR 2663). A hardware device holds the shared lock for its life.
#[gtk4::test]
fn page_one_s_marks_are_drawn_on_the_graphics_device() {
    gpu_lock_hook::install();
    let path = written("device", &a_page_of_each_arm());
    let window = a_window_on(&path, Some(ConfinedDevice::bring_up()));
    turn_until(&window, "showed page one", |window| shown(window, 0));
    let crossed = window.borrow().crossed;
    assert!(
        crossed[0] == 0 && crossed[1] > 0,
        "page one crosses as its marks: {crossed:?}"
    );
    let adapter = window
        .borrow()
        .lane
        .as_ref()
        .and_then(|lane| lane.adapter().map(str::to_owned));
    println!("the confined window's device: {adapter:?}");
    if adapter.is_some() {
        assert!(
            window.borrow().on_the_device > 0,
            "page one's marks were drawn on the device that came up"
        );
    }
    assert!(window.borrow().stopped.is_none());
    let _ = std::fs::remove_file(&path);
}
