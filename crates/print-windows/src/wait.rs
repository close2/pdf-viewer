//! `--wait`: whether a spooled job left the queue, failed, or was still there at the ceiling
//! (RFC 0017 section 4.2, ADR 4543).
//!
//! Two things are observed. The Print Document Package API reports the job's number and its
//! `PrintDocumentPackageCompletion` to an `IPrintDocumentPackageStatusEvent` sink, and the queue
//! answers `GetJob` with the job's `JOB_STATUS_*` bits for as long as it holds the job. The `abi`
//! module gathers those into an [`Observation`]; this module decides what they mean, so the
//! decision is tested on any system.

use std::time::Duration;

/// `JOB_STATUS_PAUSED`.
pub const JOB_STATUS_PAUSED: u32 = 0x0001;
/// `JOB_STATUS_ERROR`.
pub const JOB_STATUS_ERROR: u32 = 0x0002;
/// `JOB_STATUS_DELETING`.
pub const JOB_STATUS_DELETING: u32 = 0x0004;
/// `JOB_STATUS_OFFLINE`.
pub const JOB_STATUS_OFFLINE: u32 = 0x0020;
/// `JOB_STATUS_PAPEROUT`.
pub const JOB_STATUS_PAPEROUT: u32 = 0x0040;
/// `JOB_STATUS_PRINTED`.
pub const JOB_STATUS_PRINTED: u32 = 0x0080;
/// `JOB_STATUS_DELETED`.
pub const JOB_STATUS_DELETED: u32 = 0x0100;
/// `JOB_STATUS_BLOCKED_DEVQ`.
pub const JOB_STATUS_BLOCKED_DEVQ: u32 = 0x0200;
/// `JOB_STATUS_USER_INTERVENTION`.
pub const JOB_STATUS_USER_INTERVENTION: u32 = 0x0400;

/// The ceiling `--wait` holds to where the reader names none.
pub const DEFAULT_CEILING: Duration = Duration::from_secs(600);

/// How often the queue is asked.
pub const POLL: Duration = Duration::from_millis(500);

/// `PrintDocumentPackageCompletion`, as the status event reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Completion {
    /// `PrintDocumentPackageCompletion_InProgress`: "The print job is running."
    InProgress,
    /// `PrintDocumentPackageCompletion_Completed`: "The print operation completed without error."
    Completed,
    /// `PrintDocumentPackageCompletion_Canceled`: "The print operation was canceled."
    Canceled,
    /// `PrintDocumentPackageCompletion_Failed`: "The print operation failed."
    Failed,
}

/// One look at the job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observation {
    /// The job's `JOB_STATUS_*` bits where the queue still holds it, `None` where `GetJob` says
    /// the queue has no such job.
    pub queued: Option<u32>,
    /// The last completion the status event reported, if any.
    pub completion: Option<Completion>,
}

/// How a wait ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended {
    /// The queue marked the job printed, or the job left the queue with nothing saying it failed;
    /// the sentence says which.
    Printed(String),
    /// The status event or the queue said the job failed or was cancelled, named.
    Failed(String),
    /// The ceiling passed with the job still in the queue: its state, named.
    StillQueued(String),
}

/// What one observation means, given the bits the queue last showed: `None` while the job is
/// still on its way.
#[must_use]
pub fn ended(now: &Observation, last_bits: u32) -> Option<Ended> {
    match now.completion {
        Some(Completion::Failed) => {
            return Some(Ended::Failed(
                "the print system reports it failed".to_owned(),
            ));
        }
        Some(Completion::Canceled) => {
            return Some(Ended::Failed("the job was cancelled".to_owned()));
        }
        _ => {}
    }
    match now.queued {
        Some(bits)
            if bits & (JOB_STATUS_ERROR | JOB_STATUS_DELETED | JOB_STATUS_BLOCKED_DEVQ) != 0 =>
        {
            Some(Ended::Failed(format!("the queue shows it {}", names(bits))))
        }
        Some(bits) if bits & JOB_STATUS_PRINTED != 0 => {
            Some(Ended::Printed("the queue marks it printed".to_owned()))
        }
        Some(_) => None,
        None if last_bits & JOB_STATUS_DELETING != 0 => Some(Ended::Failed(
            "it was being deleted when it left the queue".to_owned(),
        )),
        None => Some(Ended::Printed(match now.completion {
            Some(Completion::Completed) => {
                "it left the queue, and the print system reports it completed".to_owned()
            }
            _ => "it left the queue, and nothing reported a failure".to_owned(),
        })),
    }
}

/// Looks at the job every [`POLL`] until [`ended`] says how it ended or `ceiling` passes.
/// `observe` is the `abi` module's look; `sleep` is `std::thread::sleep` outside a test.
pub fn wait(
    ceiling: Duration,
    mut observe: impl FnMut() -> Observation,
    mut sleep: impl FnMut(Duration),
) -> Ended {
    let mut waited = Duration::ZERO;
    let mut last_bits = 0_u32;
    loop {
        let now = observe();
        if let Some(end) = ended(&now, last_bits) {
            return end;
        }
        last_bits = now.queued.unwrap_or(last_bits);
        if waited >= ceiling {
            return Ended::StillQueued(format!(
                "after {} s it is still in the queue, {}",
                waited.as_secs(),
                names(last_bits)
            ));
        }
        sleep(POLL);
        waited = waited.saturating_add(POLL);
    }
}

/// The `JOB_STATUS_*` bits a report names, or "waiting" where none of them is set.
#[must_use]
pub fn names(bits: u32) -> String {
    let named: Vec<&str> = [
        (JOB_STATUS_PAUSED, "paused"),
        (JOB_STATUS_ERROR, "in error"),
        (JOB_STATUS_DELETING, "being deleted"),
        (JOB_STATUS_OFFLINE, "with the printer offline"),
        (JOB_STATUS_PAPEROUT, "with the printer out of paper"),
        (JOB_STATUS_PRINTED, "printed"),
        (JOB_STATUS_DELETED, "deleted"),
        (JOB_STATUS_BLOCKED_DEVQ, "blocked by the driver"),
        (
            JOB_STATUS_USER_INTERVENTION,
            "waiting for the person at the printer",
        ),
    ]
    .into_iter()
    .filter(|(bit, _)| bits & bit != 0)
    .map(|(_, name)| name)
    .collect();
    if named.is_empty() {
        "waiting".to_owned()
    } else {
        named.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn queued(bits: u32) -> Observation {
        Observation {
            queued: Some(bits),
            completion: Some(Completion::InProgress),
        }
    }

    const GONE: Observation = Observation {
        queued: None,
        completion: None,
    };

    #[test]
    fn a_job_that_leaves_the_queue_quietly_printed_and_one_being_deleted_did_not() {
        assert!(matches!(ended(&GONE, 0), Some(Ended::Printed(_))));
        assert!(matches!(
            ended(&GONE, JOB_STATUS_DELETING),
            Some(Ended::Failed(_))
        ));
        assert!(matches!(
            ended(
                &Observation {
                    queued: None,
                    completion: Some(Completion::Canceled)
                },
                0
            ),
            Some(Ended::Failed(_))
        ));
    }

    #[test]
    fn the_queue_says_printed_or_failed_and_otherwise_the_job_is_on_its_way() {
        assert!(matches!(
            ended(&queued(JOB_STATUS_PRINTED), 0),
            Some(Ended::Printed(_))
        ));
        assert!(matches!(
            ended(&queued(JOB_STATUS_ERROR), 0),
            Some(Ended::Failed(_))
        ));
        assert_eq!(ended(&queued(JOB_STATUS_PAPEROUT), 0), None);
        assert_eq!(ended(&queued(0), 0), None);
        assert!(matches!(
            ended(
                &Observation {
                    queued: Some(0),
                    completion: Some(Completion::Failed)
                },
                0
            ),
            Some(Ended::Failed(_))
        ));
    }

    #[test]
    fn the_ceiling_ends_a_wait_with_the_jobs_state() {
        let mut slept = Duration::ZERO;
        let end = wait(
            Duration::from_secs(2),
            || queued(JOB_STATUS_PAPEROUT),
            |step| slept += step,
        );
        assert_eq!(
            end,
            Ended::StillQueued(
                "after 2 s it is still in the queue, with the printer out of paper".to_owned()
            )
        );
        assert_eq!(slept, Duration::from_secs(2));
    }

    #[test]
    fn a_wait_ends_when_the_job_leaves_and_remembers_it_was_being_deleted() {
        let mut looks = [queued(0), queued(JOB_STATUS_DELETING), GONE].into_iter();
        let end = wait(DEFAULT_CEILING, || looks.next().unwrap_or(GONE), |_| {});
        assert!(matches!(end, Ended::Failed(_)), "{end:?}");
        let mut looks = [queued(0), GONE].into_iter();
        let end = wait(DEFAULT_CEILING, || looks.next().unwrap_or(GONE), |_| {});
        assert!(matches!(end, Ended::Printed(_)), "{end:?}");
    }

    /// The numbers above are `winspool.h`'s, checked against Microsoft's bindings on Windows.
    #[cfg(windows)]
    #[test]
    fn the_numbers_are_winspools() {
        use windows::Win32::Graphics::Printing as spool;
        assert_eq!(JOB_STATUS_PAUSED, spool::JOB_STATUS_PAUSED);
        assert_eq!(JOB_STATUS_ERROR, spool::JOB_STATUS_ERROR);
        assert_eq!(JOB_STATUS_DELETING, spool::JOB_STATUS_DELETING);
        assert_eq!(JOB_STATUS_OFFLINE, spool::JOB_STATUS_OFFLINE);
        assert_eq!(JOB_STATUS_PAPEROUT, spool::JOB_STATUS_PAPEROUT);
        assert_eq!(JOB_STATUS_PRINTED, spool::JOB_STATUS_PRINTED);
        assert_eq!(JOB_STATUS_DELETED, spool::JOB_STATUS_DELETED);
        assert_eq!(JOB_STATUS_BLOCKED_DEVQ, spool::JOB_STATUS_BLOCKED_DEVQ);
        assert_eq!(
            JOB_STATUS_USER_INTERVENTION,
            spool::JOB_STATUS_USER_INTERVENTION
        );
    }
}
