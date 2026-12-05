//! Windows' print system for a package `print-job` wrote: the queues, a queue's defaults, and the
//! Print Document Package API's silent print (RFC 0017 section 4.1 and section 4.3, ADRs 4525 and 4526).
//!
//! **One responsibility: hand finished bytes to Windows.** What crosses this library's signature
//! is a package's bytes, a print ticket's markup, a printer's name and a job's name — never a byte
//! of a PDF. The document is read by `viewer-core` under the print intent (ADR 4339), its display
//! list is written by `print-job` as native XPS with fonts rebuilt from outlines and images
//! re-encoded from samples (ADRs 4421, 4422, 4426), and only then does anything here run. So the
//! parsers Windows runs outside this tree's confinement — the XPS object model's, its font
//! loader's, its image decoders' — see only bytes this tree wrote.
//!
//! ```text
//!   quorra-print ──► viewer-core (PrintPage) ──► print_job::xps::write ──► package bytes
//!                                                                              │
//!                              printers / default_printer / queue_defaults     ▼
//!                                         └──────────────► spool(Job) ──► abi (unsafe, Windows)
//! ```
//!
//! **This crate holds `unsafe`, and only in its `abi` module, on Windows.** Every Windows call is
//! made through Microsoft's `windows` crate inside an `unsafe fn` of that one module, and the
//! crate root denies the permission everywhere else; `tests/unsafe_position.rs` counts every token
//! (ADR 4525). On every other target the module is not compiled and each call answers
//! [`Error::NotWindows`], so the workspace builds, lints and tests everywhere.
#![deny(unsafe_code)]

// The only place in this crate the permission is used, and `tests/unsafe_position.rs` is what
// keeps that true. It is compiled for Windows alone; the functions below are its safe face.
#[cfg(windows)]
#[expect(unsafe_code)]
mod abi;

pub mod settings;

pub use print_job::ticket::{Duplex, Paper};

/// Why Windows' print system did not do what was asked.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// This build is not for Windows, so there is no print system to hand a job to.
    #[error(
        "this build has no Windows print system: a job spools on Windows only, and --dry-run \
         writes the package on any system"
    )]
    NotWindows,
    /// The printer named is not among the queues `EnumPrinters` lists.
    #[error("no printer queue is named {0:?}")]
    PrinterNotFound(String),
    /// No printer was named and the machine has no default printer.
    #[error("no printer was named and this machine has no default printer")]
    NoDefaultPrinter,
    /// A Windows call failed, with its `HRESULT` and the system's message for it.
    #[error("{call} failed: {message} (HRESULT {code:#010x})")]
    Call {
        /// The Windows function or method that failed.
        call: &'static str,
        /// Its `HRESULT`, as the bits Windows returns.
        code: u32,
        /// The system's message for it.
        message: String,
    },
}

/// What a queue's own `DEVMODE` states (RFC 0017 section 4.3: the last of a silent job's three sources),
/// and whether its driver takes XPS (ADR 4428 point 2: the run says which path it exercised).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct QueueDefaults {
    /// `dmCopies`, where `dmFields` states it.
    pub copies: Option<u32>,
    /// `dmDuplex`, where `dmFields` states it.
    pub duplex: Option<Duplex>,
    /// `dmPaperSize`, a `DMPAPER_*` number, where `dmFields` states it.
    pub paper: Option<i16>,
    /// Whether `GetPrinterDriver`'s level 8 sets `PRINTER_DRIVER_XPS`; `None` where the driver's
    /// information could not be read.
    pub xps_driver: Option<bool>,
}

/// The two package formats a Print Document Package target can take, by its target ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageTarget {
    /// `ID_DOCUMENTPACKAGETARGET_OPENXPS`: ECMA-388, the format `print-job` writes.
    OpenXps,
    /// `ID_DOCUMENTPACKAGETARGET_MSXPS`: Microsoft's XPS 1.0, which the XPS object model writes
    /// from the same pages where a queue offers no `OpenXPS` target.
    MsXps,
}

/// One job for [`spool`]: finished bytes, and the names they go under.
#[derive(Debug, Clone, Copy)]
pub struct Job<'a> {
    /// The queue, as `EnumPrinters` names it.
    pub printer: &'a str,
    /// The job's name in the queue; Windows cuts it to 63 characters.
    pub name: &'a str,
    /// The job-level Print Schema ticket (`print_job::ticket::Ticket::markup`).
    pub ticket: &'a str,
    /// The XPS package `print_job::xps::write` wrote.
    pub package: &'a [u8],
}

/// What [`spool`] handed to the spooler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spooled {
    /// The fixed pages added to the job.
    pub pages: u32,
    /// The package format the queue was given.
    pub target: PackageTarget,
}

/// The names of this machine's printer queues, local and connected (`EnumPrinters`, level 4).
///
/// # Errors
///
/// [`Error::NotWindows`] off Windows; [`Error::Call`] where `EnumPrinters` fails.
pub fn printers() -> Result<Vec<String>, Error> {
    #[cfg(windows)]
    {
        abi::printers()
    }
    #[cfg(not(windows))]
    {
        Err(Error::NotWindows)
    }
}

/// The default printer's name (`GetDefaultPrinter`), or `None` where none is set.
///
/// # Errors
///
/// [`Error::NotWindows`] off Windows; [`Error::Call`] where the call fails for another reason.
pub fn default_printer() -> Result<Option<String>, Error> {
    #[cfg(windows)]
    {
        abi::default_printer()
    }
    #[cfg(not(windows))]
    {
        Err(Error::NotWindows)
    }
}

/// The queue's own `DEVMODE` and whether its driver takes XPS (`OpenPrinter`,
/// `DocumentProperties`, `GetPrinterDriver`).
///
/// # Errors
///
/// [`Error::NotWindows`] off Windows; [`Error::Call`] where the queue cannot be opened or read.
pub fn queue_defaults(printer: &str) -> Result<QueueDefaults, Error> {
    #[cfg(windows)]
    {
        abi::queue_defaults(printer)
    }
    #[cfg(not(windows))]
    {
        let _ = printer;
        Err(Error::NotWindows)
    }
}

/// The printer a job goes to: the one named, if it is among `known`, else the default.
///
/// # Errors
///
/// [`Error::PrinterNotFound`] for a name no queue has, [`Error::NoDefaultPrinter`] where none
/// was named and none is set.
pub fn choose_printer(
    named: Option<&str>,
    known: &[String],
    default: Option<String>,
) -> Result<String, Error> {
    match named {
        Some(name) => known
            .iter()
            .find(|queue| queue.as_str() == name)
            .cloned()
            .ok_or_else(|| Error::PrinterNotFound(name.to_owned())),
        None => default.ok_or(Error::NoDefaultPrinter),
    }
}

/// Hands `job` to the Print Document Package API: the package is loaded into the XPS object model
/// (`CreatePackageFromStream`) and its fixed pages are added, in order, to the package writer of a
/// print job on `job.printer` that carries `job.ticket` (ADR 4526). Returns once the writer is
/// closed, which is when the spooler holds the whole job.
///
/// # Errors
///
/// [`Error::NotWindows`] off Windows; [`Error::Call`] naming the first call that failed.
pub fn spool(job: &Job<'_>) -> Result<Spooled, Error> {
    #[cfg(windows)]
    {
        abi::spool(job)
    }
    #[cfg(not(windows))]
    {
        let _ = job;
        Err(Error::NotWindows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_named_printer_must_be_a_queue_and_none_named_is_the_default() {
        let known = vec!["Microsoft Print to PDF".to_owned(), "Office".to_owned()];
        assert_eq!(
            choose_printer(Some("Office"), &known, None),
            Ok("Office".to_owned())
        );
        assert_eq!(
            choose_printer(Some("office"), &known, Some("Office".to_owned())),
            Err(Error::PrinterNotFound("office".to_owned()))
        );
        assert_eq!(
            choose_printer(None, &known, Some("Office".to_owned())),
            Ok("Office".to_owned())
        );
        assert_eq!(
            choose_printer(None, &known, None),
            Err(Error::NoDefaultPrinter)
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn off_windows_every_call_says_there_is_no_print_system() {
        assert_eq!(printers(), Err(Error::NotWindows));
        assert_eq!(default_printer(), Err(Error::NotWindows));
        assert_eq!(queue_defaults("x"), Err(Error::NotWindows));
        let job = Job {
            printer: "x",
            name: "x",
            ticket: "",
            package: &[],
        };
        assert_eq!(spool(&job), Err(Error::NotWindows));
    }
}
