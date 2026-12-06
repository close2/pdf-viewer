//! The open sequence's first run, made in this process so that callgrind can count it: the launch
//! gate's counted script stage (ADR 3934).
//!
//! ```text
//! cargo build --release -p pdf-script-worker --features engine --bins --example script_first_run
//! valgrind --tool=callgrind --toggle-collect='*the_script_stage_s_first_run*' \
//!     target/release/examples/script_first_run <file.pdf>
//! ```
//!
//! **Why not the worker itself.** The worker confines itself before it reads anything, and under
//! valgrind that fails: valgrind does not handle Landlock's system calls, and it keeps descriptors
//! of its own past the `RLIMIT_NOFILE` the worker lowers to, so the worker's `setrlimit` is refused
//! and it exits with no greeting. A worker that skipped its confinement to be counted would be a
//! program no window starts. So the run is made here: the document opened, its view state handed
//! a runner, and RFC 0008 section 6.5's open sequence run (`ViewState::run_open_scripts`, which a
//! viewer calls at its first present). The runner builds the [`Request`] as the worker's host does
//! (`Request::of`) and does with the first run what the worker's `answer` does — the realm
//! constructed under [`Budget::FIELD_EVENT`]'s ceilings with the bridge installed, and the run —
//! inside one function, [`the_script_stage_s_first_run`], which callgrind collects inside alone.
//! The process, its confinement and the frames both ways are the clocks' and are not here.
//!
//! **A program of its own, not a phase of the launch gate's test binary**, because that binary
//! stands for a viewer host, and a host does not link the engine: it starts the worker, which
//! does. Linking the engine there doubled the binary's relocated read-only data (410 to 824 KB of
//! `.data.rel.ro`), which the dynamic loader writes at every start. The gate's banded figures no
//! longer count those pages, since `open_anon_mib` is taken beyond what its child held before the
//! open (ADR 4055), but the whole-process figures printed beside them do, and they would then
//! describe a program no reader runs.
//!
//! **The budget is the worker's with its wall ceiling lifted, and nothing else changed** (ADR
//! 4729). The engine reads the clock between fixed slices of its own steps, so how often it reads
//! it is a function of the script and the step count alone; what the clock decides is only
//! whether the run stops there. Under callgrind a run takes some fifty times its wall time, and on
//! a machine at a load of forty more again, so the worker's 100 ms ceiling stopped the counted run
//! at a point the load chose, and the gate read `finished=0`. The step ceiling and every other
//! ceiling still bind, so a script that would not end still ends, at a count no machine moves.
//!
//! Prints one line, `measured pages=<n> runs=<n> finished=<0|1>`: the gate checks that the open
//! sequence ran a script and that the first run finished, because a stage that ran nothing would
//! count nothing and read as a win (trap 16).

#![expect(clippy::print_stdout, reason = "an example prints what it measured")]

use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use pdf_model::view::{ScriptEvent, ScriptResult, ScriptRunner, ViewState};
use pdf_script::{Budget, Ending, Nobody, Outcome, Realm, Request};

/// The worker's own budget, [`Budget::FIELD_EVENT`], with no wall ceiling: an instrument that
/// runs the program tens of times slower than a reader's machine would otherwise end the counted
/// run at a moment the instrument and the load choose (ADR 4729).
///
/// **The ceiling is hidden from the optimiser**, and that is what keeps the count the worker's. A
/// wall of `Duration::MAX` known at compile time lets the comparison against it be folded to false
/// and the clock reads before it dropped: such a build counts 1.8 thousand instructions fewer than
/// the same run under the worker's budget. Through [`std::hint::black_box`] the clock is read and
/// compared where the worker reads and compares it, and the collected total is within 27
/// instructions of the worker's budget's, on a band 30 thousand wide.
fn counted_budget() -> Budget {
    Budget {
        wall: std::hint::black_box(Duration::MAX),
        ..Budget::FIELD_EVENT
    }
}

/// The moment every run is told it is, so that the count is not a function of the date:
/// 2024-01-05, as `pdf-script`'s own tests give it.
const COUNTED_MOMENT: u64 = 1_704_465_015_000;

/// A runner that makes the worker's runs in this process, the first of them in
/// [`the_script_stage_s_first_run`].
///
/// A realm is not `Send` and a runner is, so none is kept: each later run gets a realm of its own,
/// outside the counted function. Only the first run is the figure, and only its realm is the one a
/// worker would have constructed.
#[derive(Debug, Default)]
struct HereRunner {
    /// How many runs it has made.
    runs: AtomicUsize,
    /// One where the first run finished, zero where it did not or has not run.
    first_finished: AtomicUsize,
}

impl ScriptRunner for HereRunner {
    fn run(&self, event: &ScriptEvent<'_>) -> ScriptResult {
        let request = Request::of(event, COUNTED_MOMENT, 0);
        let outcome = if self.runs.fetch_add(1, Ordering::Relaxed) == 0 {
            let (realm, outcome) = the_script_stage_s_first_run(&request);
            if outcome.ending == Ending::Finished {
                self.first_finished.store(1, Ordering::Relaxed);
            }
            // Dropped here, outside the counted function: a worker's realm lives on after its
            // first run, so its teardown is no part of that run.
            drop(realm);
            outcome
        } else {
            match Realm::with_asker(counted_budget(), Rc::new(Nobody)) {
                Ok(mut realm) => realm.run(&request),
                Err(why) => Outcome::unchanged(Ending::Declined(why)),
            }
        };
        outcome.result()
    }
}

/// What `pdf-script-worker`'s `answer` does with a document's first run: the realm, constructed
/// under the worker's budget (its wall ceiling lifted, [`counted_budget`]) with the bridge
/// installed, and the run.
///
/// **Never inlined**, because callgrind collects inside this function by its name and an inlined
/// body has none. The realm is returned rather than dropped so that its teardown is not counted.
/// The asker is `Nobody`'s where the worker's is its pipe: no row's open sequence asks a question.
#[inline(never)]
fn the_script_stage_s_first_run(request: &Request) -> (Option<Realm>, Outcome) {
    match Realm::with_asker(counted_budget(), Rc::new(Nobody)) {
        Ok(mut realm) => {
            let outcome = realm.run(request);
            (Some(realm), outcome)
        }
        Err(why) => (None, Outcome::unchanged(Ending::Declined(why))),
    }
}

fn main() {
    let Some(path) = std::env::args().nth(1) else {
        println!("failed give a PDF file");
        return;
    };
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            println!("failed {path} cannot be read: {error}");
            return;
        }
    };
    let document = match pdf_syntax::Document::open(bytes) {
        Ok(document) => document,
        Err(error) => {
            println!("failed {path} does not open: {error}");
            return;
        }
    };
    let pages = pdf_model::Pages::new(&document).len();
    let runner = Arc::new(HereRunner::default());
    let mut view = ViewState::of(&document);
    view.run_scripts_with(Some(Arc::clone(&runner) as Arc<dyn ScriptRunner>));
    // The sequence's one-second deadline lifted as well, for the line's `runs`: under callgrind on
    // a loaded machine it stopped the sequence after one or two of the three scripts a reader's
    // machine runs (ADR 4729, the corpus walk's ADR 3469). Each run stays held to its steps.
    view.hold_sequences_to(Duration::MAX);
    view.run_open_scripts(&document, 0);
    println!(
        "measured pages={pages} runs={} finished={}",
        runner.runs.load(Ordering::Relaxed),
        runner.first_finished.load(Ordering::Relaxed)
    );
}
