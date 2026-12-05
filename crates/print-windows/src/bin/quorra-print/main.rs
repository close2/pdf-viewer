//! `quorra-print`: a PDF printed on Windows with no window, through the Print Document Package
//! API (RFC 0017 section 4.2 and section 4.3's silent mode, ADRs 4526 and 4527).
//!
//! ```text
//! quorra-print [options] FILE.pdf...
//! ```
//!
//! Each document is one job: read by `viewer-core` under the print intent, its losses decided at
//! the reader's level (ADR 4512), written by `print-job` as one XPS package, and handed to the
//! named or the default queue — or, under `--dry-run OUT`, written to a file on any system. The
//! report goes to standard output; the exit status is RFC 0017 section 4.2's, and for several documents
//! the largest of theirs. `--choose` and the other options RFC 0017 section 6 places in a later phase answer
//! status 9 and name the phase, rather than printing as though they had been honoured.
//!
//! This program holds no `unsafe`: it reads the document, and every Windows call is the
//! library's (`print_windows::spool` and the queue reads), which take only bytes this program
//! wrote, names and settings.
#![forbid(unsafe_code)]
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a command-line program: its report and its usage are its output"
)]

mod job;
mod options;
mod status;

use options::Refusal;
use status::Status;

/// RFC 0017 section 4.4's stated loss, said on every run: what confines this program here.
#[cfg(windows)]
pub(crate) const CONFINEMENT: &str = "Windows confinement is not installed (RFC 0017 section 4.4): \
    decoders run in the worker process under the request deadline and MAX_PIXELS, and the \
    document is interpreted in this process";

/// RFC 0017 section 4.4's line where the program is built for another system, which spools nothing.
#[cfg(not(windows))]
pub(crate) const CONFINEMENT: &str = "Windows confinement is not installed (RFC 0017 section 4.4), and \
    this build is not for Windows: decoders run in the worker process, and the document is \
    interpreted in this process";

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let options = match options::parse(&arguments) {
        Ok(options) => options,
        Err(Refusal::Help) => {
            println!("{}", options::USAGE);
            std::process::exit(Status::Printed.code());
        }
        Err(Refusal::Usage(why)) => {
            eprintln!("quorra-print: {why}\n{}", options::USAGE);
            std::process::exit(Status::Usage.code());
        }
        Err(Refusal::NotBuilt { option, phase }) => {
            eprintln!(
                "quorra-print: {option} is not built yet: RFC 0017 section 6 builds it in phase {phase}, \
                 and nothing was printed"
            );
            std::process::exit(Status::NotBuilt.code());
        }
    };
    let mut worst = Status::Printed;
    for file in &options.files {
        let outcome = job::run(file, &options);
        for line in &outcome.lines {
            println!("{line}");
        }
        println!("status: {}", outcome.status.code());
        worst = worst.max(outcome.status);
    }
    std::process::exit(worst.code());
}
