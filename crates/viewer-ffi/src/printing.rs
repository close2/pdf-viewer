//! `quorra_print_*`'s safe half: the print job `print-windows` holds as a library, and what the C
//! entry points read of it as numbers and owned batches (RFC 0017 section 4.1, ADR 4586).
//!
//! The job is [`print_windows::job::PrintJob`] itself, handed to C as an opaque owning handle; this
//! module holds what the boundary adds — the numbers a C caller switches on, and the batch a job's
//! losses and restrictions are read from — so that `abi::print_job` turns pointers into these and
//! decides nothing.

use print_windows::Duplex;
use print_windows::job::{Level, PrintJob, Stage, Treatment};

use crate::kinds::{DuplexKind, RestrictKind};
use crate::status::Status;

/// The confinement line of a job whose document is read in this process (RFC 0017 section 4.4's
/// stated loss): what still bounds the reading, and what does not.
pub(crate) const READ_IN_THIS_PROCESS: &str = "the document is read in this process: no job \
    object, win32k refusal, restricted token or AppContainer holds its reading; decoders run in \
    their worker process under the request deadline and MAX_PIXELS";

/// `quorra_print_job_open`'s job (ADR 5254): on Windows held in `quorra-print-worker` beside this
/// process's program, confined as `quorra-print` confines its own (ADR 5199's default); elsewhere
/// read in this process, as `quorra-print` reads it there.
pub(crate) fn open_as_default(
    name: &str,
    bytes: &[u8],
    password: Option<&viewer_core::Secret>,
) -> PrintJob {
    if cfg!(windows) {
        PrintJob::open_confined(name, bytes, password, None)
    } else {
        PrintJob::open(name, bytes.to_vec(), password)
    }
}

/// What one entry of a [`PrintLosses`] batch is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u32)]
pub enum PrintFindingKind {
    /// ADR 4337's loss: a mark the producer specified that the paper would not carry, on a page.
    Loss = 0,
    /// A Table 22 restriction (bit 3 or bit 12) the viewer asked at the reader's level, printed
    /// past at `warn`.
    RestrictionWarned = 1,
    /// The same, held for the job's one question.
    RestrictionAsked = 2,
    /// The same, which refused the job.
    RestrictionRefused = 3,
}

/// The numbers `quorra_print_job_progress` answers: [`Stage`]'s own discriminants, named here so
/// the header test reads them from one place.
#[must_use]
pub(crate) const fn stage_code(stage: Stage) -> u32 {
    stage as u32
}

/// One entry of the batch.
#[derive(Debug, Clone)]
struct Finding {
    kind: PrintFindingKind,
    /// The page, zero-based, for a loss; a restriction is the document's, and has none.
    page: Option<usize>,
    sentence: String,
}

/// A job's losses and restrictions, copied out of the job so the caller may read them after the
/// job is freed (ADR 0247's owned batch): restrictions first, in the order the viewer asked, then
/// losses in page order.
#[derive(Debug, Clone)]
pub struct PrintLosses(Vec<Finding>);

impl PrintLosses {
    /// The batch of `job`'s findings so far.
    #[must_use]
    pub fn of(job: &PrintJob) -> Self {
        let restrictions = job.restrictions().iter().map(|restriction| Finding {
            kind: match restriction.treatment {
                Treatment::Warned => PrintFindingKind::RestrictionWarned,
                Treatment::Asked => PrintFindingKind::RestrictionAsked,
                Treatment::Refused => PrintFindingKind::RestrictionRefused,
            },
            page: None,
            sentence: restriction.note.clone(),
        });
        let losses = job.losses().iter().map(|loss| Finding {
            kind: PrintFindingKind::Loss,
            page: Some(loss.page),
            sentence: loss.sentence.clone(),
        });
        Self(restrictions.chain(losses).collect())
    }

    /// How many entries.
    #[must_use]
    pub fn count(&self) -> usize {
        self.0.len()
    }

    /// The entry's kind.
    ///
    /// # Errors
    ///
    /// [`Status::OutOfRange`] past the batch.
    pub fn kind(&self, index: usize) -> Result<PrintFindingKind, Status> {
        self.at(index).map(|finding| finding.kind)
    }

    /// The entry's page, zero-based.
    ///
    /// # Errors
    ///
    /// [`Status::OutOfRange`] past the batch; [`Status::WrongKind`] for a restriction, which is
    /// the document's and on no page.
    pub fn page(&self, index: usize) -> Result<usize, Status> {
        self.at(index)?.page.ok_or(Status::WrongKind)
    }

    /// The entry's sentence.
    ///
    /// # Errors
    ///
    /// [`Status::OutOfRange`] past the batch.
    pub fn sentence(&self, index: usize) -> Result<&str, Status> {
        self.at(index).map(|finding| finding.sentence.as_str())
    }

    fn at(&self, index: usize) -> Result<&Finding, Status> {
        self.0.get(index).ok_or(Status::OutOfRange)
    }
}

/// `QUORRA_DUPLEX_*` as the job's sides.
///
/// # Errors
///
/// [`Status::OutOfRange`] for a number this build does not define.
pub(crate) fn duplex(code: u32) -> Result<Duplex, Status> {
    Ok(match code {
        code if code == DuplexKind::Simplex as u32 => Duplex::Simplex,
        code if code == DuplexKind::FlipShortEdge as u32 => Duplex::FlipShortEdge,
        code if code == DuplexKind::FlipLongEdge as u32 => Duplex::FlipLongEdge,
        _ => return Err(Status::OutOfRange),
    })
}

/// `QUORRA_RESTRICT_*` as the reader's level for the job; `QUORRA_RESTRICT_INHERIT` is no level
/// stated, the job's own default (ADR 4512: a silent job refuses a loss, a job with a person asks).
///
/// # Errors
///
/// [`Status::OutOfRange`] for a number this build does not define.
pub(crate) fn level(code: u32, inherit: u32) -> Result<Option<Level>, Status> {
    if code == inherit {
        return Ok(None);
    }
    Ok(Some(
        match RestrictKind::from_code(code).ok_or(Status::OutOfRange)? {
            RestrictKind::On => Level::On,
            RestrictKind::Off => Level::Off,
            RestrictKind::Ask => Level::Ask,
            RestrictKind::Warn => Level::Warn,
        },
    ))
}
