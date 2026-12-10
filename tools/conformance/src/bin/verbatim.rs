//! Reads every quotation in the conformance ledger's notes against the printed standard and its
//! conversion, and lists each one that is not the standard's words letter for letter.
//!
//! ```sh
//! cargo run -q -p conformance --bin verbatim                 # every row
//! cargo run -q -p conformance --bin verbatim -- 7.4.7 8.6.5.7 # these rows
//! cargo run -q -p conformance --bin verbatim -- --self-test   # plant misses, and find them
//! ```
//!
//! [`conformance::verbatim`] says what is folded and what is not, and why the printed PDF is read
//! beside `doc/md/`. The PDF's text is `pdftotext` over `doc/specs/ISO_32000-2_sponsored_EC3.pdf`,
//! made once and kept beside this binary (half a minute; [`conformance::verbatim::printed`] has
//! already taken the page furniture out of what is kept), or read from `--pdf-text <file>`.
//!
//! It prints one block per quotation that is not verbatim — `case`, `diverges` or `absent` — and
//! ends with the counts over the rows it read. A finding is a question for a person reading the
//! clause, not a build failure: `absent` is as often a note quoting the owner or another row as a
//! misquotation. It exits non-zero only where it cannot read what it needs, or where `--self-test`
//! finds a planted miss called verbatim.
//!
//! # The self-test
//!
//! The first [`PLANTED`] quotations of six words or more that the run calls verbatim each have
//! three misses planted — two neighbouring words swapped, a word dropped, a letter's case changed
//! without brackets — and must be reported for every one; and each must still be verbatim with its
//! first letter's case changed inside brackets, `CLAUDE.md`'s own convention. A comparison that
//! folded too much would pass the first three, and one that folded too little would fail the last.

#![expect(
    clippy::print_stdout,
    reason = "the report is the whole output of the program"
)]

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use conformance::ledger::Ledger;
use conformance::prose;
use conformance::quote;
use conformance::verbatim::{self, Body, Source, Standard, Verdict};

/// The printed standard the ledger's rows are rows of.
const PDF: &str = "doc/specs/ISO_32000-2_sponsored_EC3.pdf";

/// How many verbatim quotations the self-test plants misses into.
const PLANTED: usize = 25;

/// Why the comparison could not be run.
#[derive(Debug, thiserror::Error)]
enum Error {
    /// A conversion could not be read.
    #[error(transparent)]
    Prose(#[from] prose::Error),
    /// The ledger could not be read.
    #[error(transparent)]
    Ledger(#[from] conformance::ledger::LedgerError),
    /// The PDF's text could not be made or read.
    #[error("the printed standard's text ({path}): {reason}")]
    Printed {
        /// The file that was being made or read.
        path: PathBuf,
        /// What went wrong.
        reason: String,
    },
    /// An argument this program does not take.
    #[error("{0}: usage is `verbatim [--pdf-text <file>] [--self-test] [clause…]`")]
    Usage(String),
    /// The self-test found a planted miss called verbatim, or an allowed form reported.
    #[error("the self-test failed {0} of its checks")]
    SelfTest(usize),
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("verbatim: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The command line, read.
#[derive(Default)]
struct Arguments {
    /// A `pdftotext` output to read instead of the kept one.
    pdf_text: Option<PathBuf>,
    /// Whether to plant misses rather than report.
    self_test: bool,
    /// The rows to read; every row where empty.
    clauses: Vec<String>,
}

fn arguments() -> Result<Arguments, Error> {
    let mut read = Arguments::default();
    let mut given = std::env::args().skip(1);
    while let Some(argument) = given.next() {
        match argument.as_str() {
            "--pdf-text" => {
                let path = given.next().ok_or_else(|| Error::Usage(argument.clone()))?;
                read.pdf_text = Some(PathBuf::from(path));
            }
            "--self-test" => read.self_test = true,
            flag if flag.starts_with('-') => return Err(Error::Usage(argument)),
            _ => read.clauses.push(argument),
        }
    }
    Ok(read)
}

/// The printed standard's text with its page furniture out: read from `given`, or made by
/// `pdftotext` once and kept beside this binary, named by the PDF's length so that a new
/// printing is extracted anew.
fn printed_text(root: &Path, given: Option<&Path>) -> Result<String, Error> {
    let failed = |path: &Path, reason: String| Error::Printed {
        path: path.to_owned(),
        reason,
    };
    if let Some(path) = given {
        let text =
            std::fs::read_to_string(path).map_err(|error| failed(path, error.to_string()))?;
        return Ok(verbatim::printed(&text));
    }
    let pdf = root.join(PDF);
    let length = std::fs::metadata(&pdf)
        .map_err(|error| failed(&pdf, error.to_string()))?
        .len();
    let directory = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|parent| parent.join("verbatim-cache")))
        .unwrap_or_else(|| std::env::temp_dir().join("verbatim-cache"));
    let kept = directory.join(format!("ISO_32000-2.{length}.txt"));
    if let Ok(text) = std::fs::read_to_string(&kept) {
        return Ok(text);
    }
    std::fs::create_dir_all(&directory).map_err(|error| failed(&directory, error.to_string()))?;
    let raw = directory.join("pdftotext.out");
    eprintln!("verbatim: extracting {PDF} with pdftotext, once (about half a minute)");
    let status = Command::new("pdftotext")
        .arg(&pdf)
        .arg(&raw)
        .status()
        .map_err(|error| failed(&pdf, format!("pdftotext could not be started: {error}")))?;
    if !status.success() {
        return Err(failed(&pdf, format!("pdftotext exited with {status}")));
    }
    let text = std::fs::read_to_string(&raw).map_err(|error| failed(&raw, error.to_string()))?;
    // The raw extraction names the copy's purchaser on every page; only the cleaned text is kept.
    std::fs::remove_file(&raw).map_err(|error| failed(&raw, error.to_string()))?;
    let text = verbatim::printed(&text);
    std::fs::write(&kept, &text).map_err(|error| failed(&kept, error.to_string()))?;
    Ok(text)
}

/// What one run added up to.
#[derive(Default)]
struct Tally {
    /// Quotations read.
    read: usize,
    /// Found letter for letter.
    verbatim: usize,
    /// Found with a case difference outside brackets.
    case: usize,
    /// Matching for half their words and then stopping.
    diverges: usize,
    /// Sharing less than that with the standard.
    absent: usize,
}

fn run() -> Result<(), Error> {
    let arguments = arguments()?;
    let root = conformance::workspace_root();
    let mut bodies = verbatim::conversions(&root.join("doc/md"))?;
    bodies.push(Body::of(
        Source::Printed,
        &printed_text(&root, arguments.pdf_text.as_deref())?,
    ));
    let standard = Standard::new(bodies);
    let ledger = Ledger::read(&root.join(conformance::LEDGER))?;

    if arguments.self_test {
        return self_test(&standard, &ledger);
    }

    let mut tally = Tally::default();
    let mut notes = 0usize;
    for row in &ledger.rows {
        let clause = row.clause.to_string();
        if !arguments.clauses.is_empty() && !arguments.clauses.contains(&clause) {
            continue;
        }
        let Some(note) = &row.note else {
            continue;
        };
        notes = notes.saturating_add(1);
        for (_, quotation) in prose::quoted_spans(note) {
            tally.read = tally.read.saturating_add(1);
            let verdict = standard.judge(&quotation);
            let (label, standard) = match verdict {
                Verdict::Verbatim => {
                    tally.verbatim = tally.verbatim.saturating_add(1);
                    continue;
                }
                Verdict::Case { standard } => {
                    tally.case = tally.case.saturating_add(1);
                    ("case".to_owned(), Some(standard))
                }
                Verdict::Diverges {
                    matched,
                    total,
                    standard,
                } => {
                    tally.diverges = tally.diverges.saturating_add(1);
                    (
                        format!("diverges after {matched} of {total} words"),
                        Some(standard),
                    )
                }
                Verdict::Absent => {
                    tally.absent = tally.absent.saturating_add(1);
                    ("absent".to_owned(), None)
                }
            };
            println!("{}:{} §{clause} {label}", conformance::LEDGER, row.line);
            println!("    quoted:   {quotation}");
            if let Some(standard) = standard {
                println!("    standard: {standard}");
            }
        }
    }
    println!();
    println!(
        "{} quotations of {} words or more in {notes} notes, read against {} extractions of the \
         standard: {} verbatim, {} case, {} diverging, {} absent.",
        tally.read,
        quote::MIN_WORDS,
        standard.bodies().len(),
        tally.verbatim,
        tally.case,
        tally.diverges,
        tally.absent
    );
    Ok(())
}

/// Plants misses into verbatim quotations of the ledger's own and requires each to be found.
fn self_test(standard: &Standard, ledger: &Ledger) -> Result<(), Error> {
    let mut failures = 0usize;
    let mut planted = 0usize;
    let quotations = ledger
        .rows
        .iter()
        .filter_map(|row| row.note.as_deref())
        .flat_map(prose::quoted_spans)
        .map(|(_, quotation)| quotation)
        .filter(|quotation| {
            !quotation.contains(['[', ']', '\u{2026}'])
                && !quotation.contains("...")
                && quotation.split_whitespace().count() >= 6
        });
    for quotation in quotations {
        if planted >= PLANTED {
            break;
        }
        if standard.judge(&quotation) != Verdict::Verbatim {
            continue;
        }
        planted = planted.saturating_add(1);
        for (what, miss) in misses(&quotation) {
            if standard.judge(&miss) == Verdict::Verbatim {
                failures = failures.saturating_add(1);
                println!("planted miss called verbatim ({what}): {miss}");
            }
        }
        if let Some(allowed) = bracketed(&quotation)
            && standard.judge(&allowed) != Verdict::Verbatim
        {
            failures = failures.saturating_add(1);
            println!("bracketed first letter reported: {allowed}");
        }
    }
    println!(
        "self-test: {planted} verbatim quotations, three misses planted in each and a bracketed \
         first letter allowed in each; {failures} checks failed."
    );
    if planted == 0 {
        return Err(Error::SelfTest(1));
    }
    if failures > 0 {
        return Err(Error::SelfTest(failures));
    }
    Ok(())
}

/// Three misses planted in one quotation: neighbouring words swapped, a word dropped, and a
/// letter's case changed with no brackets round it.
fn misses(quotation: &str) -> Vec<(&'static str, String)> {
    let words: Vec<&str> = quotation.split_whitespace().collect();
    let middle = words.len() / 2;
    let mut found = Vec::new();

    // Swapped: the first neighbouring pair from the middle on that differs.
    if let Some(at) = (middle..words.len().saturating_sub(1)).find(|at| {
        words.get(*at).map(|word| word.to_lowercase())
            != words
                .get(at.saturating_add(1))
                .map(|word| word.to_lowercase())
    }) {
        let mut swapped = words.clone();
        swapped.swap(at, at.saturating_add(1));
        found.push(("swapped", swapped.join(" ")));
    }

    // Dropped: the longest word inside the quotation — never its first or last, because a
    // quotation cut short at either end is still the standard's words.
    if let Some((at, _)) = words
        .iter()
        .enumerate()
        .take(words.len().saturating_sub(1))
        .skip(1)
        .max_by_key(|(_, word)| word.len())
    {
        let mut dropped = words.clone();
        dropped.remove(at);
        found.push(("dropped", dropped.join(" ")));
    }

    // Case: the first lowercase letter that is not a word's first, made a capital.
    let mut changed = String::with_capacity(quotation.len());
    let mut done = false;
    let mut previous = ' ';
    for character in quotation.chars() {
        if !done && character.is_lowercase() && previous.is_alphabetic() {
            changed.extend(character.to_uppercase());
            done = true;
        } else {
            changed.push(character);
        }
        previous = character;
    }
    if done {
        found.push(("case", changed));
    }
    found
}

/// The quotation with its first letter's case changed inside brackets, which must stay verbatim.
fn bracketed(quotation: &str) -> Option<String> {
    let mut characters = quotation.chars();
    let first = characters.next().filter(|first| first.is_alphabetic())?;
    let swapped: String = if first.is_uppercase() {
        first.to_lowercase().collect()
    } else {
        first.to_uppercase().collect()
    };
    Some(format!("[{swapped}]{}", characters.as_str()))
}
