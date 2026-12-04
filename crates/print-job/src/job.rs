//! What a print job does with the losses its pages name, before the first sheet is spooled
//! (ADR 4337 point 5, ADR 4512).
//!
//! A loss is an annotation Table 167 prints that was not drawn, or a field whose value ADR 4340's
//! first check did not find on the page: a mark the producer specified that the paper would not
//! carry. What a job does about one is the reader's, at `CLAUDE.md`'s four levels, and asked here,
//! once, for the whole job — so a job is refused whole or printed whole, and no half job is left in
//! a queue. A silent job has nobody to ask, so its `ask` refuses; and **a silent job the reader
//! stated no level for refuses**, because a printer with no window that prints a page missing a
//! field's value has done pdfium issue 932's defect again with a log line beside it. A reader who
//! wants it printed anyway says so with a level, and the decision says it back.

/// The reader's level for a job's losses: `CLAUDE.md`'s four.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Print, and record each loss.
    Off,
    /// Print, and say each loss where the job reports.
    Warn,
    /// Ask the person before printing; a job with nobody to ask refuses.
    Ask,
    /// Refuse.
    On,
}

/// Whether the job has a person to ask: RFC 0017 §4.3's two modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// No window and no question.
    Silent,
    /// The system's dialog is up, so a question can be put.
    Dialog,
}

/// One loss: the page it is on (zero-based) and its sentence, which names the page and the object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loss {
    /// The page, zero-based.
    pub page: usize,
    /// What was lost, with the page and the object number.
    pub sentence: String,
}

/// What the job does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// Spool it. `said` is every loss, which the job's report carries; `warned` is whether the
    /// level asks them said to the reader and on the exit status (RFC 0017 §4.2's status 1).
    Print {
        /// The losses printed with.
        said: Vec<Loss>,
        /// Whether they are said to the reader rather than only recorded.
        warned: bool,
    },
    /// Ask the person whether to print with these losses.
    Ask(Vec<Loss>),
    /// Spool nothing, naming each loss (RFC 0017 §4.2's status 5 for a loss, 4 for `on`).
    Refuse(Vec<Loss>),
}

/// The decision for a job whose pages name `losses`, at the reader's `level` — `None` where the
/// reader stated none — in `mode`.
///
/// A job with no loss prints whatever the level. Otherwise the level decides; with none stated, a
/// dialog asks and a silent job refuses.
#[must_use]
pub fn decide(losses: Vec<Loss>, level: Option<Level>, mode: Mode) -> Decision {
    if losses.is_empty() {
        return Decision::Print {
            said: losses,
            warned: false,
        };
    }
    match (level, mode) {
        (Some(Level::Off), _) => Decision::Print {
            said: losses,
            warned: false,
        },
        (Some(Level::Warn), _) => Decision::Print {
            said: losses,
            warned: true,
        },
        (Some(Level::Ask) | None, Mode::Dialog) => Decision::Ask(losses),
        (Some(Level::Ask) | None, Mode::Silent) | (Some(Level::On), _) => Decision::Refuse(losses),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one() -> Vec<Loss> {
        vec![Loss {
            page: 0,
            sentence: "page 1: an annotation (object 6) was not drawn".to_owned(),
        }]
    }

    #[test]
    fn a_silent_job_with_no_level_refuses_a_loss() {
        assert_eq!(decide(one(), None, Mode::Silent), Decision::Refuse(one()));
        assert_eq!(
            decide(one(), Some(Level::Ask), Mode::Silent),
            Decision::Refuse(one())
        );
    }

    #[test]
    fn each_level_decides_as_adr_4337_states() {
        for mode in [Mode::Silent, Mode::Dialog] {
            assert_eq!(
                decide(one(), Some(Level::Off), mode),
                Decision::Print {
                    said: one(),
                    warned: false
                }
            );
            assert_eq!(
                decide(one(), Some(Level::Warn), mode),
                Decision::Print {
                    said: one(),
                    warned: true
                }
            );
            assert_eq!(
                decide(one(), Some(Level::On), mode),
                Decision::Refuse(one())
            );
        }
        assert_eq!(decide(one(), None, Mode::Dialog), Decision::Ask(one()));
    }

    #[test]
    fn a_job_with_no_loss_prints_at_every_level() {
        for level in [None, Some(Level::On), Some(Level::Ask)] {
            assert_eq!(
                decide(Vec::new(), level, Mode::Silent),
                Decision::Print {
                    said: Vec::new(),
                    warned: false
                }
            );
        }
    }
}
