//! Windows' print system for a package `print-job` wrote: the queues, a queue's defaults, the
//! system's print dialog and its one question, and the Print Document Package API's print,
//! followed in the queue where asked (RFC 0017 sections 4.1–4.3, ADRs 4525, 4526 and 4541–4545).
//!
//! **Two responsibilities, kept on two sides of one line.** The [`job`] module is one document's
//! print job, as a library the executable and `viewer-ffi`'s `quorra_print_*` share (ADR 4585): it
//! reads the document through `viewer-core` under the print intent (ADR 4339), writes its display
//! list with `print-job` as native XPS with fonts rebuilt from outlines and images re-encoded from
//! samples (ADRs 4421, 4422, 4426), and checks it — and it forbids `unsafe`. The rest of the crate
//! hands finished bytes to Windows: what crosses into the `abi` module is a package's bytes, a print
//! ticket's markup, a printer's name and a job's name, never a byte of a PDF. So the parsers
//! Windows runs outside this tree's confinement — the XPS object model's, its font loader's, its
//! image decoders' — see only bytes this tree wrote.
//!
//! ```text
//!   quorra-print / quorra_print_* ──► job::PrintJob ──► viewer-core (PrintPage)
//!                                         │                    │
//!                                         │          print_job::xps::write ──► package bytes
//!                                         ▼                                         │
//!         printers / default_printer / queue_defaults / choose / ask               ▼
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

pub mod devmode;
pub mod dialog;
pub mod job;
pub mod settings;
pub mod wait;

// The documents the integration tests print, for the job's own tests (ADR 4569).
#[cfg(test)]
#[path = "../tests/support/fixtures.rs"]
#[expect(dead_code, reason = "the job's tests use one of the shared fixtures")]
mod fixtures;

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
    /// The queue's `PrintCapabilities` was read and is not a document this tree reads.
    #[error(transparent)]
    Capabilities(#[from] print_job::capabilities::CapabilitiesError),
}

/// What a queue's own `DEVMODE` states (RFC 0017 section 4.3: the last of a silent job's three
/// sources), the resolutions its driver lists, and whether its driver takes XPS (ADR 4428 point 2:
/// the run says which path it exercised).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QueueDefaults {
    /// The `DEVMODE`'s members this crate reads; [`devmode::Devmode::settings`] says which
    /// settings it states.
    pub devmode: devmode::Devmode,
    /// `DeviceCapabilities`' `DC_ENUMRESOLUTIONS`, `(x, y)` in dots per inch; empty where the
    /// driver lists none or the call failed.
    pub resolutions: Vec<(i32, i32)>,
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

/// The settings a job is spooled under.
#[derive(Debug, Clone, Copy)]
pub enum JobTicket<'a> {
    /// A job-level Print Schema ticket this tree wrote (`print_job::ticket::Ticket::markup`): a
    /// delta over the queue's defaults (ADR 4526).
    Markup(&'a str),
    /// The whole `DEVMODE` the print dialog returned, its driver's private part included,
    /// converted to the job's ticket by the print ticket provider (ADR 4541): the dialog's choice,
    /// all of it.
    Devmode(&'a [u8]),
}

/// One job for [`spool`]: finished bytes, the names they go under, and whether to follow it.
#[derive(Debug, Clone, Copy)]
pub struct Job<'a> {
    /// The queue, as `EnumPrinters` names it.
    pub printer: &'a str,
    /// The job's name in the queue; Windows cuts it to 63 characters.
    pub name: &'a str,
    /// The settings.
    pub ticket: JobTicket<'a>,
    /// The XPS package `print_job::xps::write` wrote.
    pub package: &'a [u8],
    /// `--wait`'s ceiling: follow the job until it leaves the queue, fails, or this long has
    /// passed (ADR 4543); `None` returns once the spooler holds it.
    pub wait: Option<std::time::Duration>,
}

/// What [`spool`] handed to the spooler, and, under a wait, how the job ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spooled {
    /// The fixed pages added to the job.
    pub pages: u32,
    /// The package format the queue was given.
    pub target: PackageTarget,
    /// The job's number in the queue, where the print system reported one (only a followed job
    /// listens for it).
    pub job: Option<u32>,
    /// How a followed job ended; `None` where it was not followed.
    pub waited: Option<wait::Ended>,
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

/// The input bins the queue's `PrintCapabilities` offers (`PTGetPrintCapabilities`, ADR 4949),
/// each a choice of the Print Schema's `JobInputBin`, `DocumentInputBin` or `PageInputBin`.
///
/// # Errors
///
/// [`Error::NotWindows`] off Windows; [`Error::Call`] where the provider cannot be opened or
/// answers nothing; [`Error::Capabilities`] where its answer is not a capabilities document.
pub fn input_bins(printer: &str) -> Result<Vec<print_job::capabilities::InputBin>, Error> {
    #[cfg(windows)]
    {
        let document = abi::print_capabilities(printer)?;
        Ok(print_job::capabilities::input_bins(&document)?)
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
/// closed, which is when the spooler holds the whole job — or, where `job.wait` is set, once the
/// job has left the queue, failed, or outlasted the ceiling (ADR 4543).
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

/// Opens the system's print dialog seeded with `request`, owned by a window that is never shown,
/// and returns the reader's answer (RFC 0017 section 4.3, ADR 4541).
///
/// # Errors
///
/// [`Error::NotWindows`] off Windows; [`Error::Call`] naming the first call that failed.
pub fn choose(request: &dialog::Request) -> Result<dialog::Answer, Error> {
    #[cfg(windows)]
    {
        abi::dialog::choose(request)
    }
    #[cfg(not(windows))]
    {
        let _ = request;
        Err(Error::NotWindows)
    }
}

/// Puts a yes-or-no question to the reader in a system dialog (ADR 4542): `true` for yes.
///
/// # Errors
///
/// [`Error::NotWindows`] off Windows; [`Error::Call`] where the dialog could not be shown.
pub fn ask(title: &str, question: &str, detail: &str) -> Result<bool, Error> {
    #[cfg(windows)]
    {
        abi::ask::ask(title, question, detail)
    }
    #[cfg(not(windows))]
    {
        let _ = (title, question, detail);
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
            ticket: JobTicket::Markup(""),
            package: &[],
            wait: None,
        };
        assert_eq!(spool(&job), Err(Error::NotWindows));
        let request = dialog::Request {
            printer: "x".to_owned(),
            seed: devmode::Seed::default(),
            tray_ticket: None,
            pages: 1,
            ranges: Vec::new(),
        };
        assert_eq!(choose(&request), Err(Error::NotWindows));
        assert_eq!(ask("t", "q", "d"), Err(Error::NotWindows));
    }
}
