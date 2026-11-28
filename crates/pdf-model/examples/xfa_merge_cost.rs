//! What XFA 3.3's merge would add to page one of a dynamic form, beside what page one costs
//! today (`doc/todo/78` section 5, ADR 3918).
//!
//! The processing model puts the whole merge before the first page (XFA 3.3 pages 181 and 288),
//! so before any layout is written the merge is priced against the page one this program shows
//! now for the same document: the producer's own page, opened and interpreted into a display
//! list. Rasterising it is left out of both columns — the merge adds nothing to it, and the
//! device's share of page one is the launch gate's to measure.
//!
//! ```sh
//! cargo build --release -p pdf-model --example xfa_merge_cost
//! <target>/release/examples/xfa_merge_cost < paths            # one line a document
//! <target>/release/examples/xfa_merge_cost --only merge < one  # one stage, for /usr/bin/time
//! ```
//!
//! Each line: the path, the open, today's page one (page tree to page one and its
//! interpretation), the merge (the resource's packets decoded and parsed, the template read, the
//! data merged), the merge alone over what `Resource::read` read (only without `--only`, and only
//! where the resource has a `datasets` packet), all in milliseconds; the process's peak resident
//! set in KiB; then the Form DOM's nodes, its bound nodes, whether the merge was empty, its
//! `initialize` scripts not run, and the constructions it declined. `--only` runs one stage after
//! the open so that a process's peak memory is that stage's.

#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "an example whose entire output is a measurement"
)]

use std::io::BufRead as _;
use std::time::Instant;

use pdf_syntax::Document;

/// This process's peak resident set (`VmHWM`), in KiB; `-` where `/proc` does not say.
fn peak_kib() -> String {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find_map(|line| line.strip_prefix("VmHWM:"))
                .and_then(|kib| kib.split_whitespace().next().map(str::to_owned))
        })
        .unwrap_or_else(|| "-".to_owned())
}

fn main() {
    let mut arguments = std::env::args().skip(1);
    let mut only: Option<String> = None;
    while let Some(argument) = arguments.next() {
        if argument == "--only" {
            only = arguments.next();
        } else {
            eprintln!("usage: xfa_merge_cost [--only open|page|merge] < paths");
            std::process::exit(2);
        }
    }
    for path in std::io::stdin().lock().lines().map_while(Result::ok) {
        let Ok(bytes) = std::fs::read(&path) else {
            println!("{path}\tunreadable");
            continue;
        };
        let began = Instant::now();
        let Ok(document) = Document::open(bytes) else {
            println!("{path}\tunopened");
            continue;
        };
        let open = began.elapsed();
        let page =
            (only.as_deref() != Some("merge") && only.as_deref() != Some("open")).then(|| {
                let began = Instant::now();
                let page = pdf_model::Pages::new(&document).get(0);
                let list = page.map(|page| pdf_model::interpret(&document, &page));
                std::hint::black_box(&list);
                began.elapsed()
            });
        let merge =
            (only.as_deref() != Some("page") && only.as_deref() != Some("open")).then(|| {
                let began = Instant::now();
                let merged = pdf_model::xfa::merged(&document);
                (began.elapsed(), merged)
            });
        // `Resource::read` decodes and parses the same packets and reads the same template, and
        // stops before the merge; the merge over what it read is then timed alone.
        let own = only.is_none().then(|| {
            let resource = pdf_model::xfa::Resource::read(&document)?.ok()?;
            let began = Instant::now();
            std::hint::black_box(pdf_model::xfa::FormDom::merge(
                &resource.template,
                Some(&resource.datasets),
            ))
            .ok()?;
            Some(began.elapsed())
        });
        let read = own.flatten();
        let ms = |d: Option<std::time::Duration>| {
            d.map_or_else(
                || "-".to_owned(),
                |d| format!("{:.2}", d.as_secs_f64() * 1e3),
            )
        };
        let (merge_time, summary) = match merge {
            None => (None, "-".to_owned()),
            Some((time, None)) => (Some(time), "no-resource".to_owned()),
            Some((time, Some(Err(error)))) => (Some(time), format!("refused: {error}")),
            Some((time, Some(Ok(form)))) => {
                let declined: Vec<String> = form
                    .declined()
                    .iter()
                    .map(|d| format!("{}: {}", d.container, d.reason))
                    .collect();
                (
                    Some(time),
                    format!(
                        "{}\t{}\t{}\t{}\t{}",
                        form.len(),
                        form.bound(),
                        form.is_empty_merge(),
                        form.unrun_initializers(),
                        declined.join(" | ")
                    ),
                )
            }
        };
        println!(
            "{path}\t{}\t{}\t{}\t{}\t{}\t{summary}",
            ms(Some(open)),
            ms(page),
            ms(merge_time),
            ms(read),
            peak_kib()
        );
    }
}
