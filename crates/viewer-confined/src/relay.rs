//! The worker's half of a document's scripts: a runner that asks the window's (ADRs 5382, 5397).
//!
//! **This process can start no process** — `execve`, `fork` and `vfork` are on none of its lists —
//! so the runner a reader's level makes, which starts `pdf-script-worker`, kills it at its
//! deadline and starts another after a loss, is the window's. What the worker's viewer is handed
//! instead is a [`Relay`] per document, numbered, whose every call is an exchange with the window
//! inside the command that made it: `pdf_sandbox`'s lists gain nothing, and the levels, `warn`'s
//! sentence, the deadline, the respawn and the death bound stay one implementation, the
//! in-process window's (ADR 1616 §1).
//!
//! **Only while the window waits.** The command loop marks its exchanges
//! (`confined_transport::link::while_the_host_waits`), and a viewer runs a script only inside a
//! command, so a call is written only to a window that is reading for that command's answer.
//!
//! **A relay that has asked for no run polls nothing** (ADR 5416). The viewer polls each scripted
//! document's runner after every command, and each poll was a call: six per page turned, each a
//! round trip, which made a turn three to five times dearer at `on` than at `off`
//! (`examples/relay_cost.rs`). The window makes a runner only at a number's first run and answers
//! every other call on a number with none as a runner that holds nothing, so until this relay has
//! asked for a run it already knows each poll's answer, and gives it without asking.
//!
//! **Nor does one whose runner holds nothing** (ADR 5447). Each answer from the window ends with
//! whether its runner holds nothing — no script waiting on a person, no question, no finished run
//! untaken, no withdrawal unsaid — and only a run changes that; so once a run has finished and been
//! answered, the relay knows each poll's answer again until its next run.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use pdf_model::view::{Resumed, ScriptEvent, ScriptResult, ScriptRunner};
use viewer_core::{ScriptAnswer, ScriptAsks, ScriptQuestion, ScriptRunners};

use crate::protocol::script_calls::{Answered, Call, decode_answered, encode_call};
use crate::protocol::{FRAME_REFUSAL, FRAME_SCRIPT, FRAME_SCRIPT_ANSWER};

/// Largest answer a relay reads, in bytes.
///
/// A run carries at most `pdf_script_worker::wire::MAX_RUN_BYTES` in, and what comes back is the
/// event's value and change, the fields the script assigned and its sentences: sixteen mebibytes
/// is more than a form's worth of each. An answer past it is read past rather than held, and the
/// run is reported as one the window did not answer.
const MOST_ANSWER: usize = 16 << 20;

/// The number the next relay is given: one sequence for the worker's life, so that a relay made
/// under a level sent again never shares a number with one the window still holds a runner for.
static NEXT: AtomicU64 = AtomicU64::new(0);

/// What makes a [`Relay`] per document: the maker the worker's viewer is handed for `ask`, `warn`
/// and `on` when the level crosses as a command.
#[derive(Debug)]
pub(crate) struct Relays;

impl Relays {
    /// A maker, as `viewer_core::Scripting` holds one.
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self)
    }
}

impl ScriptRunners for Relays {
    fn runner(&self) -> Arc<dyn ScriptRunner> {
        self.runner_that_asks().0
    }

    /// The relay is its own desk, as the window's script worker is: a question is held where the
    /// script runs, and it is the window's runner that holds it (ADR 1628).
    fn runner_that_asks(&self) -> (Arc<dyn ScriptRunner>, Option<Arc<dyn ScriptAsks>>) {
        let relay = Arc::new(Relay {
            number: NEXT.fetch_add(1, Ordering::Relaxed),
            ran: AtomicBool::new(false),
        });
        let desk: Arc<dyn ScriptAsks> = Arc::clone(&relay) as Arc<dyn ScriptAsks>;
        (relay, Some(desk))
    }
}

/// One document's runner in the worker: every call is asked of the runner the window made for the
/// same number.
#[derive(Debug)]
pub(crate) struct Relay {
    /// Which of the window's runners answers this document's calls.
    number: u64,
    /// Whether the window's runner for [`Self::number`] may hold something a poll is answered with:
    /// set by a run, and cleared when an answer says the runner holds nothing (ADR 5447). Before
    /// the first run the window holds no runner for the number at all, which holds nothing.
    ran: AtomicBool,
}

impl Relay {
    /// Asks the window `call`, and answers what the window's runner answered or the sentence
    /// saying why it could not be asked.
    fn ask(&self, call: &Call) -> Result<Answered, String> {
        let payload = encode_call(self.number, call);
        // The window may have written its next commands before it read this call — a batch
        // crosses at once (ADR 5486) — so the answer is the first frame that is one, and the
        // commands before it are held for the worker's reader.
        let (kind, bytes, descriptors) = confined_transport::link::exchange_with_the_host_holding(
            FRAME_SCRIPT,
            &payload,
            MOST_ANSWER,
            &[FRAME_SCRIPT_ANSWER, FRAME_REFUSAL],
        )
        .map_err(|error| error.to_string())?;
        // A script's answer carries no descriptor, and dropping one would kill this process:
        // `OwnedFd::drop` asks `fcntl(F_GETFD)` first, which is off the allow-list (trap 32, ADR
        // 0880). One a window should never have sent is leaked, bounded by `RLIMIT_NOFILE`. Off
        // Unix nothing can arrive, and the vector is empty by construction.
        #[cfg(unix)]
        for arrived in descriptors {
            std::mem::forget(arrived);
        }
        #[cfg(not(unix))]
        drop(descriptors);
        if kind == FRAME_REFUSAL {
            return Err(String::from_utf8_lossy(&bytes).into_owned());
        }
        if kind != FRAME_SCRIPT_ANSWER {
            return Err(format!("the window answered with a frame of kind {kind}"));
        }
        let (answered, holds_nothing) =
            decode_answered(call, &bytes).map_err(|error| error.to_string())?;
        // The window's runner holds nothing, and only this relay's next run can change that: every
        // poll until then answers what the window would (ADR 5447).
        if holds_nothing {
            self.ran.store(false, Ordering::Release);
        }
        Ok(answered)
    }

    /// Asks the window `call`, a poll or an answer, and gives `take` of what it answered; or, where
    /// this relay has asked for no run, gives what the window would answer without asking — a
    /// runner that holds nothing, `T::default()` (ADR 5416).
    fn polled<T: Default>(&self, call: &Call, take: impl FnOnce(Answered) -> T) -> T {
        if !self.ran.load(Ordering::Acquire) {
            return T::default();
        }
        holds_nothing(self.ask(call), take)
    }
}

/// What a call that could not be asked answers with, where the call is not a run.
///
/// **A call that cannot be asked is a socket that has failed**: the worker's own answer to the
/// command is written to the same socket next and fails with it, and the window starts a worker
/// again (`crate::resume`). Until then the call answers as a runner that holds nothing does —
/// nothing waits, nothing has finished, no question is out — and a run says why it did not run.
fn holds_nothing<T>(answered: Result<Answered, String>, take: impl FnOnce(Answered) -> T) -> T
where
    T: Default,
{
    match answered {
        Ok(answered) => take(answered),
        Err(_) => T::default(),
    }
}

impl ScriptRunner for Relay {
    /// The event crosses as the request `pdf_script::Request::of` builds from it. The moment and
    /// the offset `Date` reads are the window's runner's to state, since it builds its own request
    /// from the event this one carries, so they cross as zero.
    fn run(&self, event: &ScriptEvent<'_>) -> ScriptResult {
        // Before the call, so that a run whose call fails still has every later poll asked.
        self.ran.store(true, Ordering::Release);
        match self.ask(&Call::Run(Box::new(pdf_script::Request::of(event, 0, 0)))) {
            Ok(Answered::Ran(result)) => result,
            Ok(other) => not_run(&format!("the window answered another call: {other:?}")),
            Err(why) => not_run(&why),
        }
    }

    fn waiting(&self) -> bool {
        self.polled(&Call::Waiting, |answered| {
            matches!(answered, Answered::Waiting(true))
        })
    }

    fn take_resumed(&self) -> Option<Resumed> {
        self.polled(&Call::TakeResumed, |answered| match answered {
            Answered::Resumed(resumed) => resumed,
            _ => None,
        })
    }
}

impl ScriptAsks for Relay {
    fn take_question(&self) -> Option<ScriptQuestion> {
        self.polled(&Call::TakeQuestion, |answered| match answered {
            Answered::Question(question) => question,
            _ => None,
        })
    }

    fn answer(&self, answer: ScriptAnswer) {
        // An answer that could not be delivered is the failed socket `holds_nothing` describes:
        // the window's runner withdraws the question when its wait runs out, as it does for an
        // answer nobody gave.
        self.polled(&Call::Answer(answer), |_| ());
    }

    fn withdrawn(&self) -> bool {
        self.polled(&Call::Withdrawn, |answered| {
            matches!(answered, Answered::Withdrawn(true))
        })
    }
}

/// A run the window did not answer: the field as it was, and the sentence saying why.
fn not_run(why: &str) -> ScriptResult {
    ScriptResult {
        rc: true,
        value: None,
        change: None,
        edits: Vec::new(),
        report: vec![format!(
            "not run: the window did not answer for this script: {why}"
        )],
    }
}
