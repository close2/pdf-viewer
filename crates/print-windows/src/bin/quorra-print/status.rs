//! RFC 0017 section 4.2's exit statuses, and the one this phase adds (ADR 4527).

/// How a run ended. The numbers are RFC 0017 section 4.2's table; RFC 0017 section 4.2's 6 (`--max-spool`) and 8 (the dialog
/// cancelled) belong to options phase 3 builds, and 9 is this phase's answer to those options.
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
    /// 7: the printer was not found, or refused the job, or the dry run's file was not written.
    Unsent,
    /// 9: an option RFC 0017 section 6 builds in a later phase, named.
    NotBuilt,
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
            Self::NotBuilt => 9,
        }
    }
}
