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
//!
//! # A document held to the part it claims
//!
//! ```sh
//! printf '%s\n' a.pdf b.pdf | cargo run --release -p pdf-archive --example judge -- --claimed
//! ```
//!
//! With `--claimed` each line of standard input is a path alone, and the target is the one the
//! document claims: the identification schema's `part` and `conformance` properties in the
//! catalog's XMP packet (ISO 19005-2 section 6.6.4, ISO 19005-4 section 6.7.3), under either
//! spelling of the namespace the validator accepts (`doc/adr/2051`). `tools/pdfa-claims-census.py`
//! puts every file of the tree's corpora that claims a part through this and through veraPDF at
//! the same part (ADR 6557). Each path's first line is
//!
//! ```text
//! <path> <TAB> claims <TAB> <part, or -> <TAB> <conformance, or -> <TAB> <target, or why none>
//! ```
//!
//! and where the claim names one of the six targets the lines above follow, with its word. A
//! conformance value is matched without regard to case, so that a packet stating `b` is held to
//! `2b` and its identification row judges the spelling; a part this crate does not hold (1, 3)
//! names no target.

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
use pdf_model::xmp::Xmp;
use pdf_syntax::{Document, FileBytes};

/// The two spellings of the identification schema's namespace the validator accepts
/// (`doc/adr/2051`): part 2's `http` and part 4's `https`, which erratum #123 permits beside it.
const IDENTIFICATION: [&str; 2] = [
    "http://www.aiim.org/pdfa/ns/id/",
    "https://www.aiim.org/pdfa/ns/id/",
];

/// The document at `path`, or why it could not be opened.
fn opened(path: &str) -> Result<Document, String> {
    let bytes = FileBytes::on_disk(Path::new(path)).map_err(|error| error.to_string())?;
    Document::open(bytes).map_err(|error| error.to_string())
}

/// One pair's lines, every one ending in a newline.
fn judged(path: &str, word: &str) -> String {
    let mut out = String::new();
    let Some(target) = Target::parse(word) else {
        let _ = writeln!(out, "{path}\t{word}\tverdict\tunreadable\tno such target");
        return out;
    };
    match opened(path) {
        Ok(document) => out.push_str(&verdict_lines(path, word, &document, target)),
        Err(error) => {
            let _ = writeln!(out, "{path}\t{word}\tverdict\tunreadable\t{error}");
        }
    }
    out
}

/// One identification property as the catalog's packet states it, trimmed.
fn identification(packet: &Xmp, local: &str) -> Option<String> {
    IDENTIFICATION
        .iter()
        .find_map(|namespace| packet.text(namespace, local))
        .map(|text| text.trim().to_owned())
}

/// The target a stated part and conformance name, or why they name none.
fn claimed_target(part: Option<&str>, conformance: Option<&str>) -> Result<&'static str, String> {
    let conformance = conformance.map(str::to_ascii_uppercase);
    match (part, conformance.as_deref()) {
        (Some("2"), Some("A")) => Ok("2a"),
        (Some("2"), Some("B")) => Ok("2b"),
        (Some("2"), Some("U")) => Ok("2u"),
        (Some("4"), None) => Ok("4"),
        (Some("4"), Some("E")) => Ok("4e"),
        (Some("4"), Some("F")) => Ok("4f"),
        (None, _) => Err("states no part".to_owned()),
        (Some(part @ ("2" | "4")), Some(other)) => {
            Err(format!("part {part} has no conformance {other}"))
        }
        (Some("2"), None) => Err("part 2 states no conformance".to_owned()),
        (Some(part), _) => Err(format!("part {part} is not one this crate holds")),
    }
}

/// One path's lines when the target is the one the document claims.
fn judged_as_claimed(path: &str) -> String {
    let mut out = String::new();
    let document = match opened(path) {
        Ok(document) => document,
        Err(error) => {
            let _ = writeln!(out, "{path}\tclaims\t-\t-\tunreadable: {error}");
            return out;
        }
    };
    let packet = match Xmp::document(&document) {
        Some(Ok(packet)) => packet,
        Some(Err(error)) => {
            let _ = writeln!(out, "{path}\tclaims\t-\t-\tpacket unreadable: {error}");
            return out;
        }
        None => {
            let _ = writeln!(out, "{path}\tclaims\t-\t-\tno packet");
            return out;
        }
    };
    let part = identification(&packet, "part");
    let conformance = identification(&packet, "conformance");
    let shown = |value: &Option<String>| value.clone().unwrap_or_else(|| "-".to_owned());
    let named = claimed_target(part.as_deref(), conformance.as_deref());
    let _ = writeln!(
        out,
        "{path}\tclaims\t{}\t{}\t{}",
        shown(&part),
        shown(&conformance),
        named
            .as_ref()
            .map_or_else(Clone::clone, |word| (*word).to_owned())
    );
    if let Ok(word) = named
        && let Some(target) = Target::parse(word)
    {
        out.push_str(&verdict_lines(path, word, &document, target));
    }
    out
}

/// The verdict line and every failed and unchecked requirement of one document held to `target`.
fn verdict_lines(path: &str, word: &str, document: &Document, target: Target) -> String {
    let mut out = String::new();
    let report = check(document, target);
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
    let mut as_claimed = false;
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        if argument == "--threads" {
            threads = arguments
                .next()
                .and_then(|count| count.parse().ok())
                .filter(|&count| count > 0)
                .unwrap_or(1);
        } else if argument == "--claimed" {
            as_claimed = true;
        } else {
            println!(
                "usage: judge [--threads <n>] < <path TAB target lines>\n       \
                 judge --claimed [--threads <n>] < <path lines>"
            );
            return;
        }
    }
    // A `None` target is the one the document claims.
    let pairs: Vec<(String, Option<String>)> = std::io::stdin()
        .lock()
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| {
            if as_claimed {
                return (!line.is_empty()).then_some((line, None));
            }
            let (path, word) = line.split_once('\t')?;
            Some((path.to_owned(), Some(word.trim().to_owned())))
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
                    let lines = match word {
                        Some(word) => judged(path, word),
                        None => judged_as_claimed(path),
                    };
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
