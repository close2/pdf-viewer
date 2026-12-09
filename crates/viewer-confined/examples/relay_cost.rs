//! What a document's scripts cost every command through the confined worker (ADRs 5397, 5416,
//! 5447).
//!
//! ```sh
//! cargo build --release -p viewer-confined --bins
//! cargo run --release -p viewer-confined --example relay_cost -- [rounds]
//! ```
//!
//! While a level that runs is held, the worker's viewer polls each scripted document's runner
//! after every command — `take_resumed`, then the desk's `withdrawn` and `take_question` — and each
//! poll is a call the window answers across the socket; and `Confined::handle_all` sends a batch at
//! once, the worker's link holding the commands written ahead of a call's answer (ADR 5486).
//! Neither cost depends on a script running, so this measures them with none: a two-page form
//! whose one script is a calculation nothing here commits, opened at `off` and at `on`, and four
//! things a window does — a page turned, a key typed into a field, a batch of four scrolls, and the
//! same four scrolls one command at a time, which is what a batch cost while a level that runs
//! was held before ADR 5486 — each timed `rounds` times (default 400) and printed as the median and
//! the 90th percentile, with the calls the worker made per command beside them. The third arm is
//! `on` again after the calculation has run once (ADR 5447).

#![expect(
    clippy::print_stdout,
    clippy::expect_used,
    reason = "an example whose whole output is what it printed; a run that cannot do the thing \
              should stop loudly rather than print a number about something else"
)]

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use viewer_confined::Confined;
use viewer_core::{Command, DocumentId, Edit, PageTarget};
use viewer_host::Scripts;

/// A form of two pages: page one holds `A` and `Total`, whose §12.6.3 calculation doubles `A`, and
/// page two is empty, so that a turn has somewhere to go.
fn two_page_form() -> Vec<u8> {
    let bodies = [
        "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [4 0 R 5 0 R] /CO [5 0 R] >> >>",
        "<< /Type /Pages /Kids [3 0 R 6 0 R] /Count 2 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 400 400] /Annots [4 0 R 5 0 R] >>",
        "<< /Type /Annot /Subtype /Widget /FT /Tx /T (A) /V (1) /Rect [10 10 210 40] \
         /DA (/Helv 10 Tf 0 g) >>",
        "<< /Type /Annot /Subtype /Widget /FT /Tx /T (Total) /V (0) /Rect [10 50 210 80] \
         /DA (/Helv 10 Tf 0 g) /AA << /C << /S /JavaScript \
         /JS (event.value = String\\(Number\\(this.getField\\('A'\\).value\\) * 2\\);) >> >> >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 400 400] >>",
    ];
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (index, body) in bodies.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index.saturating_add(1));
    }
    let xref_at = out.len();
    let size = bodies.len().saturating_add(1);
    let _ = write!(out, "xref\n0 {size}\n0000000000 65535 f \n");
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    out.into_bytes()
}

/// The median and the 90th percentile of `took`, in milliseconds.
fn spread(took: &mut [Duration]) -> (f64, f64) {
    took.sort_unstable();
    let at = |share: usize| {
        let index = took.len().saturating_sub(1).saturating_mul(share) / 100;
        took.get(index).map_or(0.0, |one| one.as_secs_f64() * 1e3)
    };
    (at(50), at(90))
}

/// One of the three things, timed `rounds` times through `confined`.
fn timed(
    confined: &mut Confined,
    rounds: usize,
    mut one: impl FnMut(&mut Confined, usize),
) -> (f64, f64, f64) {
    let calls_before = confined.script_calls();
    let mut took = Vec::with_capacity(rounds);
    for round in 0..rounds {
        let at = Instant::now();
        one(confined, round);
        took.push(at.elapsed());
    }
    let calls = confined.script_calls().saturating_sub(calls_before);
    let (median, p90) = spread(&mut took);
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of calls far below 2^52, printed as a rate"
    )]
    let per = calls as f64 / rounds as f64;
    (median, p90, per)
}

fn main() {
    let rounds: usize = std::env::args()
        .nth(1)
        .map_or(400, |word| word.parse().expect("rounds is a count"));
    let bytes = two_page_form();
    println!("{rounds} rounds each; median and 90th percentile in ms, and script calls per round");
    for (level, ran) in [
        (Scripts::Off, false),
        (Scripts::On, false),
        (Scripts::On, true),
    ] {
        let mut confined = Confined::start().expect("a confined viewer starts");
        confined
            .handle_all(&[
                Command::Resize {
                    width: 400,
                    height: 400,
                    scale: 1.0,
                },
                Command::Scripts(viewer_host::scripting(level)),
                Command::Open {
                    id: DocumentId(1),
                    bytes: bytes.clone().into(),
                    password: None,
                    fragment: None,
                },
            ])
            .expect("the opening crosses");
        if ran {
            // The calculation run once, committed through the worker, so that the relay has asked
            // the window for a run and the window holds a runner for it (ADR 5447).
            confined
                .handle_all(&[
                    Command::Edit(Edit::SetField {
                        field: "A".into(),
                        value: pdf_model::view::Entered::Text("21".to_owned()),
                    }),
                    Command::CommitField {
                        field: "A".into(),
                        by: viewer_core::Committing::Enter,
                    },
                ])
                .expect("the commit crosses");
            assert!(confined.script_calls() > 0, "the calculation ran");
        }
        let turn = timed(&mut confined, rounds, |confined, round| {
            let target = if round % 2 == 0 {
                PageTarget::Next
            } else {
                PageTarget::Previous
            };
            confined
                .handle(&Command::GoTo(target))
                .expect("the turn crosses");
        });
        let key = timed(&mut confined, rounds, |confined, round| {
            confined
                .handle(&Command::Edit(Edit::SetField {
                    field: "A".into(),
                    value: pdf_model::view::Entered::Text(format!("{}", round % 10)),
                }))
                .expect("the key crosses");
        });
        let batch = timed(&mut confined, rounds, |confined, round| {
            let dy = if round % 2 == 0 { 1.0 } else { -1.0 };
            let scroll = || Command::Scroll { dx: 0.0, dy };
            confined
                .handle_all(&[scroll(), scroll(), scroll(), scroll()])
                .expect("the batch crosses");
        });
        let each = timed(&mut confined, rounds, |confined, round| {
            let dy = if round % 2 == 0 { 1.0 } else { -1.0 };
            for _ in 0..4 {
                confined
                    .handle(&Command::Scroll { dx: 0.0, dy })
                    .expect("the scroll crosses");
            }
        });
        let after = if ran {
            ", after the document's first run"
        } else {
            ""
        };
        println!("scripts {level:?}{after}:");
        for (what, (median, p90, per)) in [
            ("a page turned", turn),
            ("a key typed into a field", key),
            ("a batch of four scrolls", batch),
            ("four scrolls one at a time", each),
        ] {
            println!("  {what:<26} {median:7.3} {p90:7.3}   {per:4.1} calls");
        }
    }
}
