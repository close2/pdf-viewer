//! Holds many documents, each to its own target, and prints every verdict as lines a script reads.
//!
//! ```sh
//! printf '%s\t%s\n' out.pdf 2b other.pdf 4 | cargo run --release -p pdf-archive --example judge -- --threads 8
//! ```
//!
//! `tools/archive-cross-check.py` puts every file the converter writes through two validators, this
//! crate's and veraPDF, and lists where they disagree (ADR 5821). This is this crate's half: one
//! `<path><TAB><target>` pair per line of standard input, the target in `--to`'s words (`2b`, `4f`),
//! and for each pair, in input order, lines of the form
//!
//! ```text
//! <path> <TAB> <target> <TAB> verdict   <TAB> conforms | fails | unreadable <TAB> <why, if unreadable>
//! <path> <TAB> <target> <TAB> failed    <TAB> <requirement id> <TAB> <citation>
//! <path> <TAB> <target> <TAB> unchecked <TAB> <requirement id> <TAB> <citation>
//! ```
//!
//! `unchecked` names a requirement the report could not hold the file to, so that a rule veraPDF
//! fails at that clause can be read as a gap in what was checked rather than a contrary reading.

#![expect(
    clippy::print_stdout,
    reason = "an example whose whole product is lines another program reads"
)]

use std::fmt::Write as _;
use std::io::BufRead;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use pdf_archive::{Target, check};
use pdf_syntax::{Document, FileBytes};

/// One pair's lines, every one ending in a newline.
fn judged(path: &str, word: &str) -> String {
    let mut out = String::new();
    let Some(target) = Target::parse(word) else {
        let _ = writeln!(out, "{path}\t{word}\tverdict\tunreadable\tno such target");
        return out;
    };
    let bytes = match FileBytes::on_disk(Path::new(path)) {
        Ok(bytes) => bytes,
        Err(error) => {
            let _ = writeln!(out, "{path}\t{word}\tverdict\tunreadable\t{error}");
            return out;
        }
    };
    let document = match Document::open(bytes) {
        Ok(document) => document,
        Err(error) => {
            let _ = writeln!(out, "{path}\t{word}\tverdict\tunreadable\t{error}");
            return out;
        }
    };
    let report = check(&document, target);
    let verdict = match report.verdict() {
        pdf_archive::Verdict::Conforms => "conforms",
        pdf_archive::Verdict::Fails => "fails",
    };
    let _ = writeln!(out, "{path}\t{word}\tverdict\t{verdict}\t");
    for judgement in report.failures() {
        let _ = writeln!(
            out,
            "{path}\t{word}\tfailed\t{}\t{}",
            judgement.id, judgement.citation
        );
    }
    for judgement in report.unchecked() {
        let _ = writeln!(
            out,
            "{path}\t{word}\tunchecked\t{}\t{}",
            judgement.id, judgement.citation
        );
    }
    out
}

fn main() {
    let mut threads = 1_usize;
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        if argument == "--threads" {
            threads = arguments
                .next()
                .and_then(|count| count.parse().ok())
                .filter(|&count| count > 0)
                .unwrap_or(1);
        } else {
            println!("usage: judge [--threads <n>] < <path TAB target lines>");
            return;
        }
    }
    let pairs: Vec<(String, String)> = std::io::stdin()
        .lock()
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| {
            let (path, word) = line.split_once('\t')?;
            Some((path.to_owned(), word.trim().to_owned()))
        })
        .collect();
    let next = AtomicUsize::new(0);
    let answers: Mutex<Vec<Option<String>>> = Mutex::new(vec![None; pairs.len()]);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some((path, word)) = pairs.get(index) else {
                        break;
                    };
                    let lines = judged(path, word);
                    answers
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)[index] = Some(lines);
                }
            });
        }
    });
    for lines in answers
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .into_iter()
        .flatten()
    {
        print!("{lines}");
    }
}
