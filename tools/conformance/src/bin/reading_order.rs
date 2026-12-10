//! Prints the ledger's reading list: every row with a note, oldest note first.
//!
//! ```sh
//! cargo run -q -p conformance --bin reading_order            # 7, 8, 9 and 11, then the rest
//! cargo run -q -p conformance --bin reading_order -- 8 9     # only those clause families
//! ```
//!
//! `doc/todo/01`'s standing task, which was a paragraph — `git blame --line-porcelain`, keyed by
//! each `note = ` line — made a program so that two rounds quoting a rank quote one order (ADR
//! 5629). [`conformance::reading_order`] places the rows; this bin runs `git blame` in the
//! workspace root and prints one line per row: its rank, the date and commit that last wrote its
//! note, the clause, its status and that commit's subject. A rank is a property of the tree it
//! was printed on: a round resuming another's reading names the clause, never the rank alone.

#![expect(
    clippy::print_stdout,
    reason = "the report is the whole output of the program"
)]

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::process::{Command, ExitCode};

use conformance::ledger::Ledger;
use conformance::reading_order;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("reading_order: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Why the order could not be printed.
#[derive(Debug, thiserror::Error)]
enum Error {
    /// The ledger could not be read.
    #[error(transparent)]
    Ledger(#[from] conformance::ledger::LedgerError),
    /// An argument is not a clause family's number.
    #[error("{0:?} is not a clause family; give top-level numbers such as 8 or 11")]
    Family(String),
    /// `git` could not be started.
    #[error("git blame could not be started: {0}")]
    Spawn(#[from] std::io::Error),
    /// `git blame` or `git log` ran and refused.
    #[error("git failed: {0}")]
    Blame(String),
    /// The blame could not be placed against the ledger.
    #[error(transparent)]
    Order(#[from] reading_order::Error),
}

fn run() -> Result<(), Error> {
    let families = std::env::args()
        .skip(1)
        .map(|argument| argument.parse::<u16>().map_err(|_| Error::Family(argument)))
        .collect::<Result<Vec<_>, _>>()?;
    let root = conformance::workspace_root();
    let ledger = Ledger::read(&root.join(conformance::LEDGER))?;
    let output = Command::new("git")
        .current_dir(&root)
        .args(["blame", "--line-porcelain", "--", conformance::LEDGER])
        .output()?;
    if !output.status.success() {
        return Err(Error::Blame(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    let porcelain = String::from_utf8_lossy(&output.stdout);
    let placed = reading_order::order(&ledger, &porcelain, &families)?;
    let dates = commit_dates(&root, &placed)?;
    for (rank, row) in (1_usize..).zip(&placed) {
        println!(
            "{:>4} {} {} §{} {} — {}",
            rank,
            dates.get(&row.commit).map_or("uncommitted", String::as_str),
            row.commit.get(..9).unwrap_or(&row.commit),
            row.clause,
            row.status.as_str(),
            row.summary
        );
    }
    println!();
    println!(
        "{} rows with a note, ranked by the commit that last wrote it. A reading that changed \
         nothing left no commit, so a rank is where the oldest unrewritten note is, not proof \
         that nobody has read it.",
        placed.len()
    );
    Ok(())
}

/// Each placed commit's committer date, `YYYY-MM-DD`, as `git log` writes it.
fn commit_dates(
    root: &Path,
    placed: &[reading_order::Placed],
) -> Result<HashMap<String, String>, Error> {
    // `git blame` names a line not yet committed by the all-zero hash, which `git log` refuses.
    let commits: BTreeSet<&str> = placed
        .iter()
        .map(|row| row.commit.as_str())
        .filter(|commit| commit.bytes().any(|byte| byte != b'0'))
        .collect();
    if commits.is_empty() {
        return Ok(HashMap::new());
    }
    let output = Command::new("git")
        .current_dir(root)
        .args(["log", "--no-walk=unsorted", "--format=%H %cs"])
        .args(commits)
        .output()?;
    if !output.status.success() {
        return Err(Error::Blame(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(commit, date)| (commit.to_owned(), date.to_owned()))
        .collect())
}
