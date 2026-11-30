//! A sentence for the reader, typed by whether the reader's `warn` level owes it.
//!
//! `CLAUDE.md`'s four levels make `warn` a promise: the act goes ahead and the reader is told so.
//! A window has two ways to say a sentence. [`crate::native_window::NativeWindow::say`] puts it on
//! the status line, which Table 147's `/HideWindowUI` and full screen hide; and
//! [`crate::native_window::NativeWindow::tell`] puts the line back first ([`crate::Presenting::heard`],
//! ADR 3981). A warning said the first way while a document hides the line is a warning nobody
//! reads — the document has turned the reader's `warn` into `off`.
//!
//! Which way a sentence goes was decided at every call site, and the call sites that composed a
//! warning into a longer sentence — a server's answer, a clip handed over, a launched file — went
//! the first way (review 2388 finding Y19). So the decision is the type's (ADR 4062): a level's
//! warning is a [`Warning`], a sentence built around one is a [`Said`] that remembers it, and a
//! window says a [`Said`] through [`crate::native_window::NativeWindow::speak`], which tells a
//! warning and says the rest. A [`Warning`] is not a `&str`, so it cannot be handed to `say`
//! without a deliberate step a census test looks for
//! (`crates/viewer-host/tests/every_warning_is_told.rs`).

use std::fmt;

/// The sentence a reader's `warn` level owes them: what was done without asking, and why.
///
/// Its words reach a window only through [`crate::native_window::NativeWindow::warn`] or
/// [`crate::native_window::NativeWindow::speak`], or — in a host that has no status line a
/// document can hide, such as one that prints to a terminal — through [`fmt::Display`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning(String);

impl Warning {
    /// The warning in `sentence`'s words.
    #[must_use]
    pub fn new(sentence: String) -> Self {
        Self(sentence)
    }

    /// The words a window tells: read by the `tell` path, and by nothing that says a sentence on
    /// a line a document may hide.
    #[must_use]
    pub fn told(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Warning {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// A sentence for the reader, and whether a [`Warning`] is in it.
///
/// A sentence built around a warning — a server's answer naming that the form was sent without
/// asking, a clip's hand-over naming that nobody was asked — carries the warning's obligation
/// with it, so the window that says it tells it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    /// The words.
    sentence: String,
    /// Whether a [`Warning`] is among them.
    warns: bool,
}

impl Said {
    /// A sentence no level owes, said where the window says everything.
    #[must_use]
    pub fn plain(sentence: String) -> Self {
        Self {
            sentence,
            warns: false,
        }
    }

    /// `sentence`, followed by `warning` after a dash where there is one.
    #[must_use]
    pub fn with(sentence: String, warning: Option<&Warning>) -> Self {
        match warning {
            Some(warning) => Self {
                sentence: format!("{sentence} — {}", warning.told()),
                warns: true,
            },
            None => Self::plain(sentence),
        }
    }

    /// This sentence, then `after` following a dash where there is one; a warning where either
    /// is one.
    #[must_use]
    pub fn followed_by(mut self, after: Option<&Said>) -> Self {
        if let Some(after) = after {
            self.sentence.push_str(" — ");
            self.sentence.push_str(&after.sentence);
            self.warns |= after.warns;
        }
        self
    }

    /// Whether a [`Warning`] is in it, so a window tells it.
    #[must_use]
    pub fn warns(&self) -> bool {
        self.warns
    }

    /// The words. A window says them through
    /// [`crate::native_window::NativeWindow::speak`], which asks [`Self::warns`] first; a host
    /// with no status line a document can hide — a terminal, a log — prints them.
    #[must_use]
    pub fn words(&self) -> &str {
        &self.sentence
    }

    /// The words, for a caller that hands them to its own host as they are — a record a C caller
    /// reads, a terminal — rather than to a window's status line.
    #[must_use]
    pub fn into_words(self) -> String {
        self.sentence
    }

    /// `more` after the sentence, which stays a warning where it was one.
    pub fn push_str(&mut self, more: &str) {
        self.sentence.push_str(more);
    }

    /// The same sentence with `before` in front of it, still a warning where it was one.
    #[must_use]
    pub fn after(mut self, before: &str) -> Self {
        self.sentence.insert_str(0, before);
        self
    }
}

impl From<Warning> for Said {
    fn from(warning: Warning) -> Self {
        Self {
            sentence: warning.0,
            warns: true,
        }
    }
}

/// `write!` onto a sentence, as onto a `String`: the words grow and a warning stays one.
impl fmt::Write for Said {
    fn write_str(&mut self, more: &str) -> fmt::Result {
        self.push_str(more);
        Ok(())
    }
}

/// For a host with no status line a document can hide — a terminal, a log — and for a test's
/// message.
impl fmt::Display for Said {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.sentence)
    }
}
