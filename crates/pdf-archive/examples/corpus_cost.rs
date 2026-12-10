//! What holding a population of documents to every target costs, file by file and stage by stage.
//!
//! ```sh
//! cargo run --release -p pdf-archive --example corpus_cost -- doc/veraPDF-corpus doc/corpora
//! cargo run --release -p pdf-archive --example corpus_cost -- --threads 4 --top 30 doc/corpora
//! ```
//!
//! `CLAUDE.md` principle 2: the validator's cost is measured, never assumed. `cost` answers *where
//! one file's time goes*; this answers the question before it, *which files are worth asking*. For
//! every PDF under the paths it opens the document once and then, at each of the six targets,
//! times the stages `pdf_archive::check` is made of: the object population, the content survey,
//! each implemented predicate, and — once per file, since no target changes it — the survey of
//! constructs past ISO 32000-1. It prints one line
//! per file to standard output as it goes (`file`, milliseconds open, milliseconds in all, the
//! dearest stage and its milliseconds), and at the end the dearest files and the total by stage.
//!
//! A file that is not read or does not open has no report at all, which is a result rather than
//! an absence: it is printed as it goes (`file`, `does not open`, the reader's error) and counted
//! at the end, so a population whose files stop opening cannot look cheaper.
//!
//! `--threads` reads that many files at once; each file is still read by one thread, so a file's
//! figure is its own, but under contention every figure rises together. Timing with one thread is
//! the reading to quote, and more threads the way to find the files worth quoting.

#![expect(
    clippy::print_stdout,
    reason = "an example whose whole product is a measurement"
)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use pdf_archive::version_survey::VersionSurvey;
use pdf_archive::{Check, Examination, Findings, Target, table};
use pdf_syntax::{Document, FileBytes};

/// One file's reading.
struct Reading {
    path: PathBuf,
    open: Duration,
    total: Duration,
    /// Each stage's time over all six targets, by name.
    stages: BTreeMap<&'static str, Duration>,
}

fn main() {
    let mut threads = 1_usize;
    let mut top = 20_usize;
    let mut roots = Vec::new();
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--threads" => threads = arguments.next().and_then(|n| n.parse().ok()).unwrap_or(1),
            "--top" => top = arguments.next().and_then(|n| n.parse().ok()).unwrap_or(20),
            _ => roots.push(PathBuf::from(argument)),
        }
    }
    let mut files = Vec::new();
    for root in &roots {
        collect(root, &mut files);
    }
    files.sort();
    println!("{} files, {threads} thread(s)", files.len());

    let next = AtomicUsize::new(0);
    let readings = Mutex::new(Vec::new());
    let unopened = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            scope.spawn(|| {
                while let Some(path) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let Some(reading) = read(path) else {
                        unopened.fetch_add(1, Ordering::Relaxed);
                        continue;
                    };
                    let (stage, cost) = dearest(&reading.stages);
                    println!(
                        "{}\t{:.1}\t{:.1}\t{stage}\t{:.1}",
                        reading.path.display(),
                        milliseconds(reading.open),
                        milliseconds(reading.total),
                        milliseconds(cost)
                    );
                    readings
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .push(reading);
                }
            });
        }
    });

    let mut readings = readings
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    readings.sort_by_key(|reading| std::cmp::Reverse(reading.total));
    let all: Duration = readings.iter().map(|reading| reading.total).sum();
    println!(
        "\n{} files read in {:.1} s of checking, {} with no report; the {top} dearest:",
        readings.len(),
        all.as_secs_f64(),
        unopened.into_inner()
    );
    for reading in readings.iter().take(top) {
        let (stage, cost) = dearest(&reading.stages);
        println!(
            "  {:>9.1} ms  {stage} {:.1} ms  {}",
            milliseconds(reading.total),
            milliseconds(cost),
            reading.path.display()
        );
    }
    let mut by_stage: BTreeMap<&'static str, Duration> = BTreeMap::new();
    for reading in &readings {
        for (stage, cost) in &reading.stages {
            add(&mut by_stage, stage, *cost);
        }
    }
    let mut by_stage: Vec<_> = by_stage.into_iter().collect();
    by_stage.sort_by_key(|(_, cost)| std::cmp::Reverse(*cost));
    println!("\nthe stages over the population, the {top} dearest:");
    for (stage, cost) in by_stage.iter().take(top) {
        println!("  {:>9.1} s  {stage}", cost.as_secs_f64());
    }
}

/// Every `.pdf` under `path`, or `path` itself.
fn collect(path: &Path, files: &mut Vec<PathBuf>) {
    if path.is_dir() {
        let Ok(entries) = std::fs::read_dir(path) else {
            return;
        };
        for entry in entries.flatten() {
            collect(&entry.path(), files);
        }
    } else if path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
    {
        files.push(path.to_owned());
    }
}

/// One file at the six targets, stage by stage; `None`, said on standard output, where it is not
/// read or does not open.
fn read(path: &Path) -> Option<Reading> {
    let bytes = match FileBytes::on_disk(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            println!("{}\tis not read\t{error}", path.display());
            return None;
        }
    };
    let opening = Instant::now();
    let document = match Document::open(bytes) {
        Ok(document) => document,
        Err(error) => {
            println!("{}\tdoes not open\t{error}", path.display());
            return None;
        }
    };
    let open = opening.elapsed();
    let mut stages: BTreeMap<&'static str, Duration> = BTreeMap::new();
    let whole = Instant::now();
    for target in Target::ALL {
        let examination = Examination::new(&document, target);
        let at = Instant::now();
        let _ = examination.objects();
        add(&mut stages, "the object population", at.elapsed());
        let at = Instant::now();
        let _ = examination.survey();
        add(&mut stages, "the content survey", at.elapsed());
        for requirement in table::binding(target) {
            let Check::Implemented(predicate) = requirement.check else {
                continue;
            };
            let at = Instant::now();
            predicate(&examination, &mut Findings::default());
            add(&mut stages, requirement.id, at.elapsed());
        }
        // Once per file: the walk reads the trailer's graph, which no target changes, and
        // `check` does not run it — the converter asks it once, before it states a version.
        if target == Target::ALL[0] {
            let at = Instant::now();
            let _ = VersionSurvey::of(&examination);
            add(&mut stages, "the version survey", at.elapsed());
        }
    }
    Some(Reading {
        path: path.to_owned(),
        open,
        total: whole.elapsed(),
        stages,
    })
}

/// Adds `cost` to `stage`'s total; a sum of measured durations cannot reach `Duration::MAX`, and
/// saturating says so rather than trusting it.
fn add(stages: &mut BTreeMap<&'static str, Duration>, stage: &'static str, cost: Duration) {
    let total = stages.entry(stage).or_default();
    *total = total.saturating_add(cost);
}

/// The stage that cost the most.
fn dearest(stages: &BTreeMap<&'static str, Duration>) -> (&'static str, Duration) {
    stages
        .iter()
        .max_by_key(|(_, cost)| **cost)
        .map_or(("nothing", Duration::ZERO), |(stage, cost)| (*stage, *cost))
}

fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}
