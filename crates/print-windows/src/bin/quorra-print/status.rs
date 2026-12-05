//! RFC 0017 section 4.2's exit statuses, and the one this phase adds (ADR 4527).

/// How a run ended. The numbers are RFC 0017 section 4.2's table; its 6 (`--max-spool`) belongs to
/// an option a later phase builds, 9 is the answer to such an option (ADR 4527), and 10 is
/// `--wait`'s ceiling (ADR 4543).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Status {
    /// 0: spooled, or written by `--dry-run`, with no loss.
    Printed,
    /// 1: spooled with losses the reader's `warn` said.
    Warned,
    /// 2: usage.
    Usage,
    /// 3: the document cannot be opened, or needs a password.
    Unopened,
    /// 4: refused by a restriction: Table 22's, or `--restrictions=on` over a loss.
    Restricted,
    /// 5: refused for losses, each named.
    Refused,
    /// 7: the printer was not found, or refused the job, or the dry run's file was not written;
    /// under `--wait`, the job failed or was cancelled in the queue.
    Unsent,
    /// 8: the print dialog was cancelled, so nothing was printed.
    Cancelled,
    /// 9: an option RFC 0017 section 6 builds in a later phase, named.
    NotBuilt,
    /// 10: under `--wait`, the ceiling passed with the job still in the queue, its state named.
    StillQueued,
}

impl Status {
    /// The process's exit status.
    pub(crate) fn code(self) -> i32 {
        match self {
            Self::Printed => 0,
            Self::Warned => 1,
            Self::Usage => 2,
            Self::Unopened => 3,
            Self::Restricted => 4,
            Self::Refused => 5,
            Self::Unsent => 7,
            Self::Cancelled => 8,
            Self::NotBuilt => 9,
            Self::StillQueued => 10,
        }
    }
}
