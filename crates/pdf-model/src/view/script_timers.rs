//! The timers a document's scripts set, run on the host's ticks, and the sounds they ask for
//! (ADR 1702).
//!
//! Adobe's *JavaScript for Acrobat API Reference*, "app methods", cited and never quoted:
//! `setInterval` runs an expression every time its period elapses and `setTimeOut` once after it,
//! each answering an object that `clearInterval` or `clearTimeOut` stops; a timer ends with its
//! document; `beep` asks the system for one of five sounds. None of it is ISO 32000-2's, which
//! hands the object model to another standard, so every rule below is a documented choice under
//! principle 5 rather than a derivation.
//!
//! **A view state has no clock**, and neither has the viewer it sits in (`doc/ui-boundary.md`'s
//! rule 3). So a timer is counted down in the milliseconds a host's `Tick` says passed, and a host
//! asks [`ViewState::timer_due`] how long it may sleep before the next one is owed — which is also
//! what keeps a still window from waking at all: a document with no timer answers `None`, and a
//! host with nothing to tick sends nothing (`CLAUDE.md` principle 2).
//!
//! What is chosen rather than read:
//!
//! - **A period is at least [`MIN_PERIOD`]**, a sixtieth of a second: the reference states no
//!   floor, and a timer of 0 would ask a host to wake without pause. A frame is the finest change a
//!   person sees.
//! - **A late tick runs a timer once, never once per period it missed.** A host that slept through
//!   three periods of an interval runs it once and starts its next period then: the expression is
//!   a script's animation step, and replaying missed steps back to back draws nothing a person
//!   sees.
//! - **A timer runs until it is cleared or its document closes.** The reference warns that an
//!   object not held in a variable may be collected and its clock stop; that is its engine's
//!   collector rather than a rule, and a timer here does not depend on one.
//! - **At most [`MAX_TIMERS`] per document**, each expression held to the runner's script bound; a
//!   timer past either is refused by name in the run's notes.
//! - **The timers due at one tick are a sequence of scripts**, held to the view state's sequence
//!   budget as the open sequence and Table 224's walk are (ADR 3469): a tick stops once the budget
//!   is spent, says so, and the next tick begins with the first timer it did not reach, so a timer
//!   set late is not starved by the ones set before it (ADR 4354).
//! - **Timers take at most half of the window's time.** What their runs cost is a debt the host's
//!   ticks pay off at [`SCRIPT_SHARE`] of a millisecond per millisecond, and while one is owed no
//!   timer runs and [`ViewState::timer_due`] asks the host to sleep until it is paid, so a
//!   document cannot keep the window busy across ticks however its timers are set (ADR 4354).
//! - **A timer whose run holds the window past [`MAX_TIMER_RUN`] [`OVERLONG_RUNS`] times in a row is
//!   let go**, and said by its expression: a script's animation step that costs more than three
//!   frames every time it runs is a loop and not an animation, and a runner's budget that stops it
//!   each time would otherwise stop it for ever (ADR 4354).

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use pdf_syntax::Document;

use super::script_model::{ScriptSite, Sound};
use super::scripts::{MAX_SCRIPT_BYTES, ScriptEvent};
use super::{ScriptsRan, ViewState};

/// Shortest period a timer counts, in milliseconds: a sixtieth of a second.
pub const MIN_PERIOD: u32 = 16;

/// Most timers one document holds at once.
///
/// The census's scripts set one or two — a clock, a marquee and the timeout that stops it — and a
/// document that sets more is a loop; each due timer is a script run per tick.
pub const MAX_TIMERS: usize = 64;

/// The share of the window's time a document's timers may take, as the inverse: a millisecond of
/// script is paid off by this many milliseconds of the host's ticks (ADR 4354).
///
/// Two, which is half: a window busy half the time with a document's animation still answers a
/// key within a frame or two of the run that held it. The reference states no bound.
pub const SCRIPT_SHARE: u32 = 2;

/// The longest a timer's one run may hold the window before it counts towards being let go: three
/// frames of [`MIN_PERIOD`] (ADR 4354).
pub const MAX_TIMER_RUN: Duration = Duration::from_millis(50);

/// How many runs in a row past [`MAX_TIMER_RUN`] let a timer go (ADR 4354).
pub const OVERLONG_RUNS: u8 = 3;

/// Most sounds a view state holds until a host takes them.
const MAX_BEEPS: usize = 16;

/// One timer a script set.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Timer {
    /// The expression, as text.
    script: String,
    /// The period, in milliseconds, at least [`MIN_PERIOD`].
    period: u32,
    /// Milliseconds of ticks until it is next due.
    left: u32,
    /// Whether it runs again after it has run.
    repeat: bool,
    /// How many of its runs in a row held the window past [`MAX_TIMER_RUN`].
    overlong: u8,
}

/// The timers and the sounds scripts asked for, held beside the edit log.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Timers {
    /// Each timer by the realm's number for it, which is also the order they were set in.
    held: BTreeMap<u32, Timer>,
    /// Each sound asked for and not yet taken by a host, in order.
    beeps: Vec<Sound>,
    /// The number of the first timer a tick stopped by its budget did not reach, where the next
    /// tick begins; `0` is the order the timers were set in.
    resume_at: u32,
    /// What the timers' runs cost and the host's ticks have not yet paid off, at [`SCRIPT_SHARE`].
    debt: Duration,
}

impl Timers {
    /// Holds a timer, replacing one of the same number; answers the sentence that refuses it where
    /// it is past a bound.
    pub(super) fn set(
        &mut self,
        id: u32,
        script: &str,
        period: u32,
        repeat: bool,
    ) -> Result<(), String> {
        if script.len() > MAX_SCRIPT_BYTES {
            return Err(format!(
                "a script set a timer whose expression is {} bytes, past the {MAX_SCRIPT_BYTES} \
                 a script may be; it was not set (ADR 1702)",
                script.len()
            ));
        }
        if !self.held.contains_key(&id) && self.held.len() >= MAX_TIMERS {
            return Err(format!(
                "a script set a timer while its document held {MAX_TIMERS}, the most one may; it \
                 was not set (ADR 1702)"
            ));
        }
        let period = period.max(MIN_PERIOD);
        self.held.insert(
            id,
            Timer {
                script: script.to_owned(),
                period,
                left: period,
                repeat,
                overlong: 0,
            },
        );
        Ok(())
    }

    /// Stops the timer of that number, where there is one.
    pub(super) fn clear(&mut self, id: u32) {
        self.held.remove(&id);
    }

    /// Holds a sound for a host, dropping it past [`MAX_BEEPS`] untaken.
    pub(super) fn beep(&mut self, sound: Sound) {
        if self.beeps.len() < MAX_BEEPS {
            self.beeps.push(sound);
        }
    }

    /// Counts every timer down by `millis` and answers the number of each one now due, from the
    /// one a stopped tick did not reach and round to it again, which is the order they were set in
    /// where no tick was stopped.
    fn elapse(&mut self, millis: u32) -> Vec<u32> {
        let mut after = Vec::new();
        let mut before = Vec::new();
        for (id, timer) in &mut self.held {
            timer.left = timer.left.saturating_sub(millis);
            if timer.left == 0 {
                if *id >= self.resume_at {
                    after.push(*id);
                } else {
                    before.push(*id);
                }
            }
        }
        after.extend(before);
        after
    }

    /// The expression of the due timer `id`, with its next period started, or with it let go
    /// where it is a timeout; `None` where a script ran before it cleared it.
    fn take(&mut self, id: u32) -> Option<String> {
        let timer = self.held.get_mut(&id)?;
        timer.left = timer.period;
        let script = timer.script.clone();
        if !timer.repeat {
            self.held.remove(&id);
        }
        Some(script)
    }

    /// Counts one run of timer `id` that held the window for `spent`, and answers the sentence
    /// that lets it go where this was its [`OVERLONG_RUNS`]th run in a row past [`MAX_TIMER_RUN`].
    fn ran(&mut self, id: u32, script: &str, spent: Duration) -> Option<String> {
        self.debt = self.debt.saturating_add(spent);
        let timer = self.held.get_mut(&id)?;
        // The expression it ran: a script that replaced its own timer has a new one to judge.
        if timer.script != script {
            return None;
        }
        if spent <= MAX_TIMER_RUN {
            timer.overlong = 0;
            return None;
        }
        timer.overlong = timer.overlong.saturating_add(1);
        if timer.overlong < OVERLONG_RUNS {
            return None;
        }
        self.held.remove(&id);
        Some(format!(
            "the timer running {:?} was let go: its last {OVERLONG_RUNS} runs each held the \
             window past {} ms (ADR 4354)",
            preview(script),
            MAX_TIMER_RUN.as_millis()
        ))
    }

    /// Pays `millis` of the host's ticks off what the timers' runs cost, and answers whether
    /// anything is still owed.
    fn pay(&mut self, millis: u32) -> bool {
        // not a repair: `SCRIPT_SHARE` is a constant other than zero, so the division answers;
        //   no value of the file is read here.
        let paid = Duration::from_millis(u64::from(millis))
            .checked_div(SCRIPT_SHARE)
            .unwrap_or_default();
        self.debt = self.debt.saturating_sub(paid);
        self.debt >= Duration::from_millis(1)
    }

    /// Milliseconds of ticks until what the timers' runs cost is paid off.
    fn owed(&self) -> u32 {
        let millis = self.debt.saturating_mul(SCRIPT_SHARE).as_millis();
        // not a repair: a debt past `u32::MAX` milliseconds is as long a wait as a host can be
        //   told; no value of the file is read here.
        u32::try_from(millis).unwrap_or(u32::MAX)
    }
}

/// The first characters of a timer's expression, which is what names it in a sentence: the
/// realm's number for it is nothing a person has seen.
fn preview(script: &str) -> String {
    const SHOWN: usize = 60;
    let mut shown: String = script.chars().take(SHOWN).collect();
    if script.chars().nth(SHOWN).is_some() {
        shown.push('…');
    }
    shown
}

impl ViewState {
    /// Milliseconds of ticks until a timer a script set is next due, or `None` where none is set.
    ///
    /// What a host asks after every command to decide whether to tick at all: `None` is a window
    /// that sends no `Tick` and arms no timer, and `Some(0)` is one owed now (ADR 1702).
    #[must_use]
    pub fn timer_due(&self) -> Option<u32> {
        let timers = &self.scripting.timers;
        let next = timers.held.values().map(|timer| timer.left).min()?;
        // A document whose timers are owed time waits for it to be paid, which is what keeps a
        // host from ticking without pause for timers that will not run (ADR 4354).
        Some(next.max(timers.owed()))
    }

    /// Counts the timers scripts set down by `millis` of a host's ticks and runs every one now due,
    /// at page `page`, the page the host shows: answers how many scripts were handed to the runner
    /// and whether what they edited can have changed what a page draws, as the event and page
    /// runners answer (ADR 1762), so a host draws the page again only where one did.
    ///
    /// Each due expression runs as a script of its own, held to the runner's budget, with what it
    /// edits applied as any script's edits are; an interval due again runs again at a later tick,
    /// never twice in one. The tick as a whole is held to the sequence budget, the timers' runs to
    /// [`SCRIPT_SHARE`] of the window's time, and a timer whose runs are each past
    /// [`MAX_TIMER_RUN`] is let go; each stop is said (ADR 4354). With no runner supplied a timer
    /// cannot have been set, so this does nothing.
    pub fn run_timers(&mut self, document: &Document, millis: u32, page: usize) -> ScriptsRan {
        if self.runner.0.is_none() || self.scripting.timers.held.is_empty() {
            return ScriptsRan::default();
        }
        let owed = self.scripting.timers.pay(millis);
        let due = self.scripting.timers.elapse(millis);
        // Owed time: the due timers stay due, and run at the tick that has paid for them.
        if due.is_empty() || owed {
            return ScriptsRan::default();
        }
        let table = super::widgets_by_field_name(document);
        let started = Instant::now();
        let (mut handed, mut changed, mut calculate, mut drawn) = (0_usize, false, false, false);
        self.scripting.timers.resume_at = 0;
        for (index, id) in due.iter().enumerate() {
            if started.elapsed() > self.sequence_budget {
                // The ones not reached stay due, and the next tick begins with them.
                self.scripting.timers.resume_at = *id;
                self.report_stop(format!(
                    "the timers due at one tick were stopped at timer {} of {}: they ran longer \
                     than their budget of {} ms, and the rest run at the next tick (ADR 4354)",
                    index.saturating_add(1),
                    due.len(),
                    self.sequence_budget.as_millis()
                ));
                break;
            }
            let Some(script) = self.scripting.timers.take(*id) else {
                continue;
            };
            let event = ScriptEvent {
                script: &script,
                page,
                ..ScriptEvent::at(ScriptSite::Timer, "")
            };
            let began = Instant::now();
            let ran = self.run_event(document, &table, event);
            if let Some(gone) = self.scripting.timers.ran(*id, &script, began.elapsed()) {
                self.report(gone);
            }
            if let Some((result, applied)) = ran {
                handed = handed.saturating_add(1);
                changed |= applied.values;
                calculate |= applied.calculate;
                drawn |= applied.drawn;
                self.report_each("a timer's expression", result.report);
            }
        }
        // Table 224's order is walked "when the value of any field changes", and a timer's
        // change is a change, as it is at every other site.
        if changed || calculate {
            self.recalculate_scripts(document, &table, "");
        }
        self.refresh_formatted(document, &table);
        // A timer's expression is no action of a chain, so there is no refusal a host would say.
        ScriptsRan {
            handed,
            changed: drawn,
            said: 0,
        }
    }

    /// Every sound a script's `app.beep` asked for since a host last took them, in order (ADR
    /// 1702).
    ///
    /// The sound is the host's to play, as the focus and the page are the host's to move; a host
    /// with no sound to play says so rather than dropping it.
    pub fn take_beeps(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.scripting.timers.beeps)
    }
}

#[cfg(test)]
mod tests {
    use super::{MIN_PERIOD, Timers};

    /// A timeout runs once and is let go; an interval runs every period and starts its next one
    /// when it runs, never catching up on periods a late tick missed.
    #[test]
    fn a_timeout_runs_once_and_an_interval_every_period() {
        let mut timers = Timers::default();
        timers
            .set(1, "once()", 500, false)
            .expect("under the bounds");
        timers
            .set(2, "again()", 200, true)
            .expect("under the bounds");
        assert_eq!(timers.elapse(100), Vec::<u32>::new());
        assert_eq!(timers.elapse(100), vec![2]);
        assert_eq!(timers.take(2).as_deref(), Some("again()"));
        assert_eq!(
            timers.elapse(900),
            vec![1, 2],
            "a late tick runs each due timer once"
        );
        assert_eq!(timers.take(1).as_deref(), Some("once()"));
        assert_eq!(timers.take(2).as_deref(), Some("again()"));
        assert_eq!(timers.held.len(), 1, "the timeout is gone");
        assert_eq!(
            timers.elapse(100),
            Vec::<u32>::new(),
            "the interval's period began again"
        );
        timers.clear(2);
        assert!(timers.held.is_empty());
    }

    /// A period of nothing is a sixtieth of a second, so a host is never asked to wake without
    /// pause.
    #[test]
    fn a_period_is_at_least_a_frame() {
        let mut timers = Timers::default();
        timers.set(1, "spin()", 0, true).expect("under the bounds");
        assert_eq!(
            timers.held.get(&1).map(|timer| timer.left),
            Some(MIN_PERIOD)
        );
    }

    /// A document holds at most [`super::MAX_TIMERS`]; the next is refused by name, and setting an
    /// existing number again replaces it.
    #[test]
    fn a_timer_past_the_bound_is_refused_by_name() {
        let mut timers = Timers::default();
        for id in 0..u32::try_from(super::MAX_TIMERS).expect("a small number") {
            timers
                .set(id, "tick()", 100, true)
                .expect("under the bound");
        }
        let refused = timers.set(999, "tick()", 100, true);
        assert!(refused.is_err_and(|sentence| sentence.contains("the most one may")));
        assert!(timers.set(0, "other()", 100, true).is_ok(), "a replacement");
    }
}
