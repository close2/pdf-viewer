//! ADR 4337 point 5 on GTK's dialogue route: the job's losses are counted in `begin-print`, over
//! the pages the dialogue chose, and the reader's `--print-losses=` decides before a page is drawn
//! (ADR 4797).

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk4::glib;
use gtk4::prelude::*;
use pdf_model::view::WidgetAppearances;
use viewer_core::{Command, Printing, Sheet};
use viewer_host::printing::{Held, PrintLosses};
use viewer_host::{ReaderWords, Settings, trace::Trace};

use super::printing::pages_to_print;
use super::{Host, Opening};

/// A file of `objects`, numbered from 1, with a cross-reference table and the first as root.
pub(super) fn written(objects: &[&str]) -> Vec<u8> {
    use std::fmt::Write as _;
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index.saturating_add(1));
    }
    let xref = out.len();
    let size = objects.len().saturating_add(1);
    let _ = write!(out, "xref\n0 {size}\n0000000000 65535 f \n");
    for offset in offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    );
    out.into_bytes()
}

/// ISO 32000-2 §12.5.5: a `Stamp` with no `/AP`, which no construction here draws (ADR 4337 point
/// 4), as object 4 with Table 167's Print flag (`/F 4`) set, on the first of two pages.
fn a_stamp_with_no_appearance() -> Vec<u8> {
    written(&[
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R 5 0 R] /Count 2 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 300] /Annots [4 0 R] >>",
        "<< /Type /Annot /Subtype /Stamp /F 4 /Rect [20 20 120 60] /Name /Draft >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 300] >>",
    ])
}

/// The GTK window over `bytes` at `level`, taken in, with a print operation granted.
fn printing(label: &str, bytes: &[u8], level: PrintLosses) -> Rc<RefCell<Host>> {
    let directory = std::env::temp_dir().join(format!(
        "quorra-gtk-print-losses-{label}-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).expect("a temporary directory");
    let document = directory.join("printed.pdf");
    std::fs::write(&document, bytes).expect("the document is written");
    let opening = Opening::start(
        Path::new(&document),
        None,
        WidgetAppearances::Delegated,
        Settings {
            print_losses: level,
            ..Settings::default()
        },
        ReaderWords::default(),
    )
    .expect("the document is on disk");
    let app = super::test_application::registered();
    let host = Host::open(&app, opening, Trace::off(Instant::now()));
    host.borrow_mut().resized(400, 400);
    let began = Instant::now();
    let context = glib::MainContext::default();
    while {
        let host = host.borrow();
        host.state.anticipated.is_some() || host.state.awaiting.is_some()
    } {
        assert!(
            began.elapsed() < Duration::from_mins(2),
            "the window never took the document"
        );
        if !context.iteration(false) {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    std::fs::remove_dir_all(&directory).expect("the temporary directory is removed");
    let granted: Vec<_> = host
        .borrow_mut()
        .state
        .viewer
        .handle(Command::Print(Printing::Start(Sheet {
            media: None,
            scale: 300.0 / 72.0,
            page_scale: 1.0,
        })))
        .collect();
    drop(granted);
    host
}

#[gtk4::test]
fn a_mark_the_page_cannot_draw_holds_the_job_at_ask_and_refuse_and_is_said_at_warn() {
    let bytes = a_stamp_with_no_appearance();
    let host = printing("ask", &bytes, PrintLosses::Ask);
    let Held::Ask { question, declined } = host.borrow().hold_the_job(vec![0, 1]) else {
        panic!("ask holds the job for a question");
    };
    assert!(
        question.reasons.contains("page 1") && question.reasons.contains("object 4"),
        "{}",
        question.reasons
    );
    assert!(declined.starts_with("nothing was printed"), "{declined}");
    assert_eq!(
        host.borrow().hold_the_job(vec![1]),
        Held::Print { said: None },
        "the page without the stamp loses nothing"
    );

    let host = printing("refuse", &bytes, PrintLosses::Refuse);
    let Held::Refuse(said) = host.borrow().hold_the_job(vec![0]) else {
        panic!("refuse holds the job");
    };
    assert!(said.contains("object 4"), "{said}");

    let host = printing("warn", &bytes, PrintLosses::Warn);
    let Held::Print { said: Some(said) } = host.borrow().hold_the_job(vec![0]) else {
        panic!("warn prints and says");
    };
    assert!(said.contains("object 4"), "{said}");
}

#[gtk4::test]
fn a_page_with_nothing_to_lose_prints_without_a_question() {
    let bytes = written(&[
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 300] >>",
    ]);
    let host = printing("none", &bytes, PrintLosses::Ask);
    assert_eq!(
        host.borrow().hold_the_job(vec![0]),
        Held::Print { said: None }
    );
}

/// The count is over the dialogue's ranges where it chose ranges, and over every page otherwise.
#[gtk4::test]
fn the_count_is_over_the_pages_the_dialogue_chose() {
    let operation = gtk4::PrintOperation::new();
    assert_eq!(pages_to_print(&operation, 3), vec![0, 1, 2]);
    let settings = gtk4::PrintSettings::new();
    settings.set_print_pages(gtk4::PrintPages::Ranges);
    settings.set_page_ranges(&[gtk4::PageRange::new(2, 5), gtk4::PageRange::new(0, 0)]);
    operation.set_print_settings(Some(&settings));
    assert_eq!(pages_to_print(&operation, 4), vec![0, 2, 3]);
    settings.set_print_pages(gtk4::PrintPages::Current);
    operation.set_print_settings(Some(&settings));
    assert_eq!(pages_to_print(&operation, 2), vec![0, 1]);
}

/// The level is a row of the restrictions menu, under the machine's acts with its four levels, and
/// the level picked there is the one the job is held at (ADR 4829): a window launched at `print`
/// refuses the job once a person picks `refuse`.
#[gtk4::test]
fn the_level_picked_in_the_restrictions_menu_is_the_one_the_job_is_held_at() {
    let bytes = a_stamp_with_no_appearance();
    let host = printing("menu", &bytes, PrintLosses::Print);
    let (me, restrictions) = {
        let host = host.borrow();
        (host.me.clone(), host.state.restrictions)
    };
    let (_, actions) = super::restrictions::restrictions_menu(&me, restrictions);
    assert_eq!(
        actions
            .action_state("printlosses")
            .and_then(|state| state.str().map(str::to_owned)),
        Some(PrintLosses::Print.as_str().to_owned()),
        "the menu ticks the level the window launched at"
    );
    actions.activate_action(
        "printlosses",
        Some(&PrintLosses::Refuse.as_str().to_variant()),
    );
    assert_eq!(
        host.borrow().state.restrictions.print_losses(),
        PrintLosses::Refuse
    );
    let Held::Refuse(said) = host.borrow().hold_the_job(vec![0]) else {
        panic!("the level the menu set refuses the job");
    };
    assert!(said.contains("object 4"), "{said}");
}
