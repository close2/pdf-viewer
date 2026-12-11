//! How long the parent waits for one answer from the worker: the worker's processor time, and a
//! wall-clock ceiling behind it (ADR 3133).
//!
//! **A decode's outcome is the page's, so the budget that ends it is counted in work.** The same
//! image decoded on an idle machine and on one whose load is two hundred costs the worker the same
//! processor time and a very different wall time: `issue19517.pdf`'s JPEG 2000 scan spends under
//! three seconds of processor on either, and at `nice 19` beside a loaded machine it took more
//! than thirty seconds of wall clock, so a wall-clock budget drew the page without its image on
//! one run in several — the page was a fact about the machine. ADR 1507 declined a clock inside
//! `interpret` for this reason; a decode whose output is all-or-nothing is the same case.
//!
//! The processor time is the worker's, read by the parent from `/proc/<pid>/stat` (`utime` and
//! `stime`), so the worker is not trusted to time itself, and it is the time spent **on this
//! request**, the reading when it was sent subtracted, so a long-lived worker that has decoded a
//! great deal is never charged for its past.
//!
//! **The wall clock stays, as a ceiling and as its own refusal.** A worker that neither answers
//! nor computes — stopped, starved of the processor, or subverted into waiting — spends no
//! processor time, and principle 3 wants every wait bounded. So a request also ends at
//! [`STALL_FACTOR`] times its processor budget of wall clock, as [`SandboxError::Stalled`]: a
//! refusal that says the machine decided it, which a caller that must be a function of the bytes —
//! the golden, the oracle — can tell from the image's own refusal ([`crate::wall_clock_refusals`]).
//! Where the worker's processor time cannot be read — a platform with no `/proc`, or a parent not
//! allowed to read it — the wall clock is the whole budget, the processor budget's length as
//! before, and its refusal is the same `Stalled`, because that is what it is.
//!
//! **The in-process path is held to the same two bounds** ([`crate::in_process`]): its decode runs
//! on one thread of this process, whose processor time `/proc/self/task/<tid>/stat` reads the same
//! way, and the thread names itself through the `/proc/thread-self` link, so no system call is
//! made that the standard library does not make safely (ADR 3150). There the refusals are
//! [`SandboxError::Exhausted`] and [`SandboxError::Overran`], because a thread is abandoned where a
//! worker is killed; [`Ended`] is what both paths share.
//!
//! **The clock is read no more often than it can refuse** (ADR 6318). A reading is an open, a
//! formatted `stat` and a close, about fifteen microseconds, and a page of small images decoded
//! one request after another — `GHOSTSCRIPT-688696-0.pdf`'s sixteen-pixel CCITT tiles, three
//! readings each — spent a seventh of its time in them. So a wait reads nothing until as much
//! wall clock has passed as the budget could have been spent in, which a request answered sooner
//! never reaches; and a request sent within one [`TICK`] of the worker's last reading starts from
//! that reading ([`Readings`]), which charges it at most one tick per thread of the worker's
//! past — the resolution `/proc` counts in, which a fresh reading is no closer than.

use std::time::{Duration, Instant};

use crate::SandboxError;

/// How many times its processor budget of wall clock a request is waited for before the parent
/// gives up on a worker that has not spent that budget.
///
/// Ten is a statement about the machine, and the sentence it makes is the refusal's: a worker that
/// has had less than a tenth of one processor for the whole of its wait has been stalled, and
/// what it was decoding is not known to be at fault. `issue19517.pdf`'s worker was measured under a
/// load of 155 to 258 at less than a tenth of a processor for thirty seconds (ADR 3133), so the
/// ceiling sits where the ordinary worker's three hundred seconds no longer turn on one bad minute
/// of a shared machine.
pub(crate) const STALL_FACTOR: u32 = 10;

/// Whose processor time an allowance reads.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Whose {
    /// A worker process, by its pid.
    Process(u32),
    /// A thread of this process, by its thread id.
    Thread(u32),
}

/// Why a wait ended without an answer: the work's own budget, or the machine's ceiling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// The processor budget was spent: the image's refusal.
    Spent,
    /// The wall-clock ceiling passed first, after this long: the machine's refusal.
    Ceiling {
        /// The wall-clock length of the wait.
        after: Duration,
    },
}

/// A worker's request ends as the worker's refusals say it: killed for its budget, or stalled.
impl From<Ended> for SandboxError {
    fn from(ended: Ended) -> Self {
        match ended {
            Ended::Spent => Self::TimedOut,
            Ended::Ceiling { after } => Self::Stalled { after },
        }
    }
}

/// The allowance one request is waited for under.
#[derive(Debug)]
pub struct Allowance {
    /// The worker or the thread whose processor time is read, and its reading when the request
    /// began; `None` where it cannot be read, and the wall clock is then the whole bound.
    reading: Option<(Whose, Duration)>,
    /// The processor time the request may spend.
    processor: Duration,
    /// The wall-clock length of the wait, for the refusal's sentence.
    wall: Duration,
    /// When the request began: until its processor budget's length of wall clock (divided among
    /// the worker's threads) has passed from here, no reading could refuse it.
    began: Instant,
    /// When the wait ends whatever the worker has spent.
    wall_deadline: Instant,
    /// How many threads the worker may spend its processor time on at once: one, unless it decodes
    /// in bands on a pool of its own (ADR 4303).
    threads: u32,
}

impl Allowance {
    /// Starts the allowance of a request sent now to the worker `pid`, which may spend
    /// `processor` of processor time on it.
    #[must_use]
    pub fn start(pid: u32, processor: Duration) -> Self {
        Self::start_on(pid, processor, 1)
    }

    /// [`Allowance::start`] for a worker that may spend its processor time on `threads` threads at
    /// once, so that a wait is cut to what is left divided among them ([`Allowance::next_wait`]).
    #[must_use]
    pub fn start_on(pid: u32, processor: Duration, threads: u32) -> Self {
        let whose = Whose::Process(pid);
        let reading = processor_time(whose).map(|at_start| (whose, at_start));
        Self {
            threads: threads.max(1),
            ..Self::since(reading, processor, Instant::now())
        }
    }

    /// The allowance of a request that `began` at that instant, whose decoder and its processor
    /// time then are `reading` — `None` where it could not be read, and the wall clock is then the
    /// whole bound, `processor` long.
    pub(crate) fn since(
        reading: Option<(Whose, Duration)>,
        processor: Duration,
        began: Instant,
    ) -> Self {
        let wall = if reading.is_some() {
            processor.saturating_mul(STALL_FACTOR)
        } else {
            processor
        };
        Self {
            reading,
            processor,
            wall,
            threads: 1,
            began,
            // `checked_add` because an `Instant` that cannot represent the ceiling is not
            // reachable on a real clock; if it were, the safe reading is "already out of time",
            // not "never".
            wall_deadline: began.checked_add(wall).unwrap_or(began),
        }
    }

    /// How long the parent may wait for the worker's next bytes before it looks again, or the
    /// refusal that ends the request.
    ///
    /// **The wait is the processor time left, not a polling interval.** A worker on one thread
    /// cannot spend more processor time than the wall time that passes, so a wait as long as what
    /// is left of its budget cannot overshoot it; an idle parent wakes once per budget it could
    /// have been spent in, not on a timer. A worker on `threads` threads can spend that many times
    /// the wall time (ADR 4303), so the wait is what is left divided among them. The floor is one tick of the clock `/proc` counts in, below which a reading cannot
    /// have moved and a shorter wait would only spin.
    ///
    /// # Errors
    ///
    /// [`Ended`], saying which bound ended the request.
    pub fn next_wait(&self) -> Result<Duration, Ended> {
        let wall_left = self.wall_deadline.saturating_duration_since(Instant::now());
        if wall_left.is_zero() {
            return Err(Ended::Ceiling { after: self.wall });
        }
        let Some((whose, at_start)) = self.reading else {
            return Ok(wall_left);
        };
        // **Nothing is read before the budget could have been spent.** The worker spends at most
        // `threads` times the wall time that passes, so until `processor / threads` of it has
        // passed since the request began no reading could refuse it, and the wait is the time
        // until one could; a request answered sooner never reads the clock again (ADR 6318).
        let unspendable = self
            .processor
            .checked_div(self.threads)
            .unwrap_or(self.processor)
            .saturating_sub(Instant::now().saturating_duration_since(self.began));
        if !unspendable.is_zero() {
            return Ok(unspendable.max(TICK).min(wall_left));
        }
        // A worker whose reading is gone mid-request has ended; the pipe says how, so the wait
        // goes on to the ceiling and the read that follows it reports the death.
        let Some(now) = processor_time(whose) else {
            return Ok(wall_left);
        };
        let spent = now.saturating_sub(at_start);
        if spent >= self.processor {
            return Err(Ended::Spent);
        }
        let processor_left = self
            .processor
            .saturating_sub(spent)
            .checked_div(self.threads)
            .unwrap_or(TICK)
            .max(TICK);
        Ok(processor_left.min(wall_left))
    }
}

/// A worker's processor time as it was last read for a request's start, kept so that a request sent
/// within one [`TICK`] of it starts from it rather than from a reading of its own (ADR 6318).
///
/// **What sharing a reading costs a request is one tick per thread of the worker's past.** Between
/// the reading and the request the worker can have spent at most `threads` times the wall time
/// that passed — under one tick — on the requests before, and that is charged to this one. `/proc`
/// counts in ticks, so a reading of the request's own is no closer than that either; what is never
/// charged is more of the worker's past than its own clock can tell apart from the present.
#[derive(Debug)]
pub(crate) struct Readings {
    /// The worker's process id.
    pid: u32,
    /// When the worker's processor time was last read for a request's start, and what it was.
    last: Option<(Instant, Duration)>,
}

impl Readings {
    /// No reading yet of the worker `pid`.
    pub(crate) const fn of(pid: u32) -> Self {
        Self { pid, last: None }
    }

    /// [`Allowance::start_on`] for this worker, from the last reading where it is under one tick
    /// old, and from a new one, kept for the requests after it, where it is not.
    pub(crate) fn start_on(&mut self, processor: Duration, threads: u32) -> Allowance {
        let now = Instant::now();
        let whose = Whose::Process(self.pid);
        let at_start = match self.last {
            Some((read, reading)) if now.saturating_duration_since(read) < TICK => Some(reading),
            _ => {
                let reading = processor_time(whose);
                self.last = reading.map(|reading| (now, reading));
                reading
            }
        };
        Allowance {
            threads: threads.max(1),
            ..Allowance::since(at_start.map(|at| (whose, at)), processor, now)
        }
    }
}

/// One tick of the clock `/proc/<pid>/stat` counts processor time in: `USER_HZ`, which Linux
/// fixes at a hundred a second for every architecture this tree builds for.
const TICK: Duration = Duration::from_millis(10);

/// Whether this platform's `/proc` is the one `proc(5)` describes, which every reading below
/// assumes; elsewhere nothing is read, and the wall clock is the bound.
///
/// A constant rather than `#[cfg]` on each reader, so that the readers and every variant of
/// [`Whose`] are built and read on every target, and checked there, while no other platform's
/// `/proc`, whose `stat` has another layout, is ever parsed as Linux's.
const PROC_IS_LINUX: bool = cfg!(target_os = "linux");

/// The processor time `whose` has spent, user and system together, from its `stat` file under
/// `/proc`; `None` where it cannot be read.
///
/// Fields 14 and 15 (`utime`, `stime`) in `proc(5)`'s numbering, counted after the closing
/// parenthesis of field 2, the command name, which may itself hold spaces and parentheses. A
/// thread's `/proc/self/task/<tid>/stat` has the same fields, counted for that thread alone.
fn processor_time(whose: Whose) -> Option<Duration> {
    if !PROC_IS_LINUX {
        return None;
    }
    let path = match whose {
        Whose::Process(pid) => format!("/proc/{pid}/stat"),
        Whose::Thread(tid) => format!("/proc/self/task/{tid}/stat"),
    };
    stat_processor_time(&std::fs::read_to_string(path).ok()?)
}

/// `utime + stime` of one `stat` file's text.
fn stat_processor_time(stat: &str) -> Option<Duration> {
    let (_, after_name) = stat.rsplit_once(')')?;
    // `after_name` begins with field 3, the state, so field 14 is the twelfth after it.
    let mut fields = after_name.split_ascii_whitespace().skip(11);
    let user: u64 = fields.next()?.parse().ok()?;
    let system: u64 = fields.next()?.parse().ok()?;
    let ticks = user.checked_add(system)?;
    Some(TICK.saturating_mul(u32::try_from(ticks).unwrap_or(u32::MAX)))
}

/// The calling thread's id, from the `/proc/thread-self` link (`<pid>/task/<tid>`): the name its
/// processor time is read under from another thread, found without the `gettid` call a
/// `#![forbid(unsafe_code)]` crate cannot make (ADR 3150). `None` where `/proc` is not Linux's,
/// not there, or not readable.
pub(crate) fn this_thread() -> Option<Whose> {
    if !PROC_IS_LINUX {
        return None;
    }
    let link = std::fs::read_link("/proc/thread-self").ok()?;
    let tid = link.file_name()?.to_str()?.parse().ok()?;
    Some(Whose::Thread(tid))
}

/// The calling thread's own processor time, read as [`processor_time`] reads it from elsewhere.
pub(crate) fn this_threads_time() -> Option<Duration> {
    if !PROC_IS_LINUX {
        return None;
    }
    stat_processor_time(&std::fs::read_to_string("/proc/thread-self/stat").ok()?)
}

#[cfg(test)]
mod tests {
    use super::{Allowance, Ended, Whose, processor_time};
    use std::time::{Duration, Instant};

    /// Spins until this process's reading reaches `at_least`, and returns it; a wall-clock
    /// minute is a ceiling only on a reading that never moves, which is the failure.
    #[cfg(target_os = "linux")]
    fn spin_until(at_least: Duration) -> Duration {
        let pid = std::process::id();
        let started = Instant::now();
        let mut sum = 0_u64;
        loop {
            let now = processor_time(Whose::Process(pid))
                .expect("this process's own /proc/<pid>/stat is readable");
            if now >= at_least {
                return now;
            }
            assert!(
                started.elapsed() < Duration::from_mins(1),
                "a minute of busy work did not move the reading from {now:?}"
            );
            for _ in 0..1_000_000 {
                sum = std::hint::black_box(sum.wrapping_add(1));
            }
        }
    }

    /// This process's own reading is there, and it grows with work done: the order of two
    /// readings with work between them, and not a count of seconds, which a loaded machine
    /// stretches (ADR 3133).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_process_s_own_processor_time_is_read_and_grows_with_its_work() {
        let before = processor_time(Whose::Process(std::process::id())).expect("readable");
        let after = spin_until(before.saturating_add(super::TICK));
        assert!(after > before, "{before:?} to {after:?}");
    }

    /// A thread names itself, and another thread reads its processor time under that name and
    /// sees it grow with the thread's work — the in-process path's reading (ADR 3150).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_thread_is_named_and_its_processor_time_is_read_from_another() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, mpsc};

        let stop = Arc::new(AtomicBool::new(false));
        let (named, name) = mpsc::channel();
        let spinner = std::thread::spawn({
            let stop = Arc::clone(&stop);
            move || {
                named
                    .send(super::this_thread().expect("/proc/thread-self names this thread"))
                    .expect("the test is listening");
                let mut sum = 0_u64;
                while !stop.load(Ordering::Relaxed) {
                    sum = std::hint::black_box(sum.wrapping_add(1));
                }
                super::this_threads_time().expect("a thread reads its own time")
            }
        });
        let whose = name.recv().expect("the thread names itself");
        let Whose::Thread(tid) = whose else {
            panic!("a thread is named as a thread: {whose:?}");
        };
        assert_ne!(
            tid,
            std::process::id(),
            "a spawned thread is not the main thread"
        );
        // Read from this thread until the spinner's reading moves: an order of readings, with a
        // minute of wall clock as a ceiling only on a reading that never moves.
        let started = Instant::now();
        let seen = loop {
            let now = processor_time(whose).expect("a live thread's reading is there");
            if now >= super::TICK {
                break now;
            }
            assert!(
                started.elapsed() < Duration::from_mins(1),
                "a minute of the thread's busy work did not move its reading from {now:?}"
            );
            std::thread::yield_now();
        };
        stop.store(true, Ordering::Relaxed);
        let own = spinner.join().expect("the spinning thread returns");
        assert!(
            own >= seen,
            "its own reading {own:?} is at least what was read of it, {seen:?}"
        );
        // A joined thread's reading goes, but not at the join: the kernel wakes the joiner when it
        // clears the thread's id word, early in the thread's exit, and removes its task directory
        // only when the exit is done, so for a moment after `join` the reading is still there
        // (ADR 3181). An order again — the reading is gone at some point after the join — with a
        // minute of wall clock as a ceiling only on a directory that never goes.
        let joined = Instant::now();
        while let Some(still) = processor_time(whose) {
            assert!(
                joined.elapsed() < Duration::from_mins(1),
                "a minute after the join the ended thread's reading is still {still:?}"
            );
            std::thread::yield_now();
        }
    }

    /// A process that is gone has no reading, and an allowance for it is the wall clock alone.
    #[test]
    fn a_process_with_no_reading_is_held_to_the_wall_clock_alone() {
        // Past `/proc/sys/kernel/pid_max`'s largest value, so no process has it.
        let pid = 1 << 23;
        assert_eq!(processor_time(Whose::Process(pid)), None);
        let allowance = Allowance::start(pid, Duration::from_secs(30));
        assert_eq!(allowance.wall, Duration::from_secs(30));
        let wait = allowance.next_wait().expect("nothing is spent yet");
        assert!(wait <= Duration::from_secs(30), "{wait:?}");
    }

    /// A request whose worker has spent its processor budget is refused as the image's, however
    /// little wall clock has passed: this process is made to spend a tick first.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_request_that_spent_its_processor_budget_is_timed_out() {
        spin_until(super::TICK);
        let pid = std::process::id();
        let mut allowance = Allowance::start(pid, Duration::from_millis(1));
        assert_eq!(
            allowance.wall,
            Duration::from_millis(1).saturating_mul(super::STALL_FACTOR)
        );
        allowance.reading = Some((Whose::Process(pid), Duration::ZERO));
        allowance.wall_deadline = Instant::now() + Duration::from_secs(3600);
        // A worker spends no faster than the wall clock, so the request began at least its budget
        // ago; until then the clock is not read (ADR 6318).
        allowance.began = Instant::now()
            .checked_sub(Duration::from_millis(1))
            .expect("the clock has run a millisecond");
        let outcome = allowance.next_wait();
        assert!(
            matches!(outcome, Err(Ended::Spent)),
            "the budget is spent, so the refusal is the image's: {outcome:?}"
        );
    }

    /// **No reading before the budget could have been spent** (ADR 6318). The same request, whose
    /// reading would refuse it, is waited for unread while less wall clock has passed than its
    /// budget, and refused by the reading once that much has: a worker spends at most the wall
    /// time that passes.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_request_younger_than_its_budget_is_waited_for_without_a_reading() {
        spin_until(super::TICK);
        let pid = std::process::id();
        let budget = Duration::from_secs(5);
        let mut allowance = Allowance::start(pid, budget);
        // This process has spent at least a tick, so a reading from zero says the budget of one
        // tick is gone; a request of this budget cannot have spent it in the wall time it has had.
        allowance.reading = Some((Whose::Process(pid), Duration::ZERO));
        allowance.processor = super::TICK;
        // Begun a minute from now: no wall clock has passed, however slowly this test runs.
        allowance.began = Instant::now() + Duration::from_secs(60);
        let unread = allowance.next_wait();
        assert!(
            matches!(unread, Ok(wait) if wait >= super::TICK),
            "a request younger than its budget is waited for, unread: {unread:?}"
        );
        allowance.began = Instant::now()
            .checked_sub(super::TICK)
            .expect("the clock has run a tick");
        let read = allowance.next_wait();
        assert!(
            matches!(read, Err(Ended::Spent)),
            "once its budget's length has passed, the reading decides: {read:?}"
        );
    }

    /// A request sent within one tick of the worker's last reading starts from it, and one sent
    /// later reads the clock again (`Readings`, ADR 6318).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_request_within_a_tick_of_the_last_reading_starts_from_it() {
        let pid = std::process::id();
        let kept = Duration::from_secs(1_000_000);
        let mut readings = super::Readings::of(pid);
        readings.last = Some((Instant::now(), kept));
        let shared = readings.start_on(Duration::from_secs(5), 1);
        assert_eq!(
            shared.reading.map(|(_, at)| at),
            Some(kept),
            "a reading under a tick old is shared"
        );
        let old = Instant::now()
            .checked_sub(super::TICK.saturating_mul(2))
            .expect("the clock has run two ticks");
        readings.last = Some((old, kept));
        let fresh = readings.start_on(Duration::from_secs(5), 1);
        let read = fresh.reading.map(|(_, at)| at);
        assert!(
            read.is_some_and(|at| at < kept),
            "a reading two ticks old is read again: {read:?}"
        );
        assert_eq!(
            readings.last.map(|(_, at)| at),
            read,
            "and the new reading is kept for the requests after it"
        );
    }

    /// A request whose wall ceiling has passed is refused as the machine's, whatever its worker
    /// spent.
    #[test]
    fn a_request_past_its_wall_ceiling_is_stalled() {
        let mut allowance = Allowance::start(std::process::id(), Duration::from_secs(30));
        allowance.wall_deadline = Instant::now();
        let outcome = allowance.next_wait();
        assert!(
            matches!(outcome, Err(Ended::Ceiling { .. })),
            "the ceiling has passed, so the refusal is the machine's: {outcome:?}"
        );
    }
}
