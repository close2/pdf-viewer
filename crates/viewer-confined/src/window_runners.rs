//! The window's half of a confined document's scripts: the runners a reader's level made, and the
//! answer to each call the worker's relays make of them (ADRs 5382, 5397).
//!
//! **The runner is the window's, and so are its budgets.** What answers a run is the runner
//! `viewer_host::scripting` made for the level — `pdf_script_worker::ScriptWorker` at `on`, `warn`
//! and an answered `ask` — which starts the script worker at the document's first trigger, kills
//! it at its deadline, starts another after a loss and stops after its last; the worker adds no
//! budget of its own, and a run the window's runner stops answers like any run it refused.
//!
//! **A script reaches what it reaches in process, and nothing else.** A run crosses as the request
//! the view state's event makes — the event, the fields and the document state, the window's view
//! — and comes back as the result whose edits the worker's view state applies. CLAUDE.md's
//! JavaScript exclusion bounds both, and neither wire carries anything else.
//!
//! **Each answer says whether the runner holds nothing** (ADR 5447), so that a relay whose
//! document's scripts have run and finished stops asking this window its polls until its next run.

use std::collections::BTreeMap;
use std::sync::Arc;

use pdf_model::view::{ScriptResult, ScriptRunner};
use viewer_core::{Command, ScriptAsks, ScriptRunners, Scripting};

use crate::protocol::script_calls::{Answered, Call, decode_call, encode_answered};

/// Most documents a window holds a runner for at once.
///
/// A runner is made at a document's first run, and one document is one runner; a worker whose
/// relays named more numbers than this is asking for processes rather than for a document's
/// scripts, and a run past it is refused by name rather than given another script worker.
pub(crate) const MAX_RUNNERS: usize = 64;

/// One document's runner on this side, and where its scripts' questions wait.
#[derive(Debug, Clone)]
struct Held {
    /// What runs the document's scripts.
    runner: Arc<dyn ScriptRunner>,
    /// Where a script's question waits on the person, where the runner keeps one.
    asks: Option<Arc<dyn ScriptAsks>>,
}

/// The runners this window made for the worker's documents, by the number the worker's relay
/// carries.
#[derive(Debug, Default)]
pub(crate) struct WindowRunners {
    /// What makes a runner, at the levels that run scripts; `None` at `off`.
    maker: Option<Arc<dyn ScriptRunners>>,
    /// Every runner made under [`Self::maker`], made at its relay's first run.
    held: BTreeMap<u64, Held>,
    /// How many calls the worker's relays have made of this window.
    calls: usize,
}

impl WindowRunners {
    /// Takes the level a command sends: the maker it holds becomes the one runners are made by,
    /// and every runner made under the level before is let go — the worker's viewer hands every
    /// open document a relay of a new number for the new level, as an in-process viewer hands it
    /// a new runner.
    pub(crate) fn told(&mut self, command: &Command) {
        if let Command::Scripts(scripting) = command {
            self.maker = match scripting {
                Scripting::Off => None,
                Scripting::Ask(maker) | Scripting::Run(maker) => Some(Arc::clone(maker)),
            };
            self.held.clear();
        }
    }

    /// Whether a command may make the worker call this window: whether a level that runs scripts
    /// or asks to was sent.
    pub(crate) fn may_be_called(&self) -> bool {
        self.maker.is_some()
    }

    /// How many calls the worker's relays have made of this window.
    pub(crate) fn calls(&self) -> usize {
        self.calls
    }

    /// Answers one call the worker made: the frame kind and the payload to write back.
    ///
    /// A call this window cannot read is answered with a refusal naming why, so that the relay
    /// waiting on it says so in the run's report rather than waiting for ever.
    pub(crate) fn answer(&mut self, payload: &[u8]) -> (u8, Vec<u8>) {
        self.calls = self.calls.saturating_add(1);
        match decode_call(payload) {
            Ok((number, call)) => {
                let answered = self.answered(number, call);
                (
                    crate::protocol::FRAME_SCRIPT_ANSWER,
                    encode_answered(&answered, self.holds_nothing(number)),
                )
            }
            Err(unreadable) => (
                crate::protocol::FRAME_REFUSAL,
                format!("this window cannot read the script call: {unreadable}").into_bytes(),
            ),
        }
    }

    /// What the runner held for `number` answers `call` with. Only a run makes a runner: every
    /// other call on a number no run has named is answered as a runner that holds nothing.
    fn answered(&mut self, number: u64, call: Call) -> Answered {
        let asks = |runners: &Self| runners.held.get(&number).and_then(|held| held.asks.clone());
        match call {
            Call::Run(request) => Answered::Ran(match self.runner_for(number) {
                Ok(held) => held.runner.run(&request.event()),
                Err(why) => refused(&why),
            }),
            Call::Waiting => Answered::Waiting(
                self.held
                    .get(&number)
                    .is_some_and(|held| held.runner.waiting()),
            ),
            Call::TakeResumed => Answered::Resumed(
                self.held
                    .get(&number)
                    .and_then(|held| held.runner.take_resumed()),
            ),
            Call::TakeQuestion => {
                Answered::Question(asks(self).and_then(|asks| asks.take_question()))
            }
            Call::Answer(answer) => {
                if let Some(asks) = asks(self) {
                    asks.answer(answer);
                }
                Answered::Taken
            }
            Call::Withdrawn => Answered::Withdrawn(asks(self).is_some_and(|asks| asks.withdrawn())),
        }
    }

    /// Whether the runner for `number` holds nothing a poll would be answered with, as its desk
    /// says (ADR 5447). A number with no runner holds nothing, since every call on it is answered
    /// as a runner that holds nothing; a runner with no desk puts no question, so it holds nothing
    /// while no run waits.
    fn holds_nothing(&self, number: u64) -> bool {
        self.held.get(&number).is_none_or(|held| match &held.asks {
            Some(asks) => asks.holds_nothing(),
            None => !held.runner.waiting(),
        })
    }

    /// The runner for `number`, made by the level's maker at its first run.
    fn runner_for(&mut self, number: u64) -> Result<Held, String> {
        if let Some(held) = self.held.get(&number) {
            return Ok(held.clone());
        }
        let Some(maker) = &self.maker else {
            return Err("this window's level for scripts is off".to_owned());
        };
        if self.held.len() >= MAX_RUNNERS {
            return Err(format!(
                "this window runs the scripts of at most {MAX_RUNNERS} documents at once"
            ));
        }
        let (runner, asks) = maker.runner_that_asks();
        let held = Held { runner, asks };
        self.held.insert(number, held.clone());
        Ok(held)
    }
}

/// A run this window did not hand a runner: the field as it was, and why.
fn refused(why: &str) -> ScriptResult {
    ScriptResult {
        rc: true,
        value: None,
        change: None,
        edits: Vec::new(),
        report: vec![format!("not run: {why}")],
    }
}
