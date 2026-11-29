//! The operators a page spends reading nested streams that keep nothing, and the bound on them.
//!
//! # Why a reading that keeps nothing has a bound of its own
//!
//! What a run keeps is charged to [`super::MAX_LIST_BYTES`], and no count of operators refuses a
//! page (ADR 1809): a page that keeps something pays for it in memory, and a page that is merely
//! long is the person's to stop. A *nested* stream that keeps nothing falls through both. ISO
//! 32000-2 §8.10.1 makes a form "a self-contained description of any sequence of graphics
//! objects" that "may be painted multiple times", and nothing stops a form whose description draws
//! nothing from painting another such form twice: forty levels of `/F Do /F Do` are 2^40 readings in
//! a few kilobytes of file, which `MAX_FORM_DEPTH` cannot see because the chain is forty deep, and
//! which the list bound cannot see because nothing is kept (review 2307, S04). That is not a long
//! page; it is one no person waits out and no machine finishes.
//!
//! # What is charged, and what spending it does
//!
//! [`super::Interpreter::run`] takes [`super::list_budget::Kept`] before a nested stream is read and
//! again after it. A reading that kept nothing charges the operators it dispatched — itself and
//! everything it invoked — and nothing else does: a reading that kept something is the memory
//! bound's, and the page's own stream is bounded by its bytes. A reading inside another that also
//! kept nothing is not charged twice, because the outer one's charge replaces the inner one's.
//!
//! Past [`MAX_BARREN_OPERATIONS`], a stream already found to keep nothing **is not read again**, and
//! the skip is reported once as `Unsupported::LimitReached` naming the bound. The page is not
//! stopped: a stream not yet found to keep nothing is still read, so what the page marks after the
//! fan-out is drawn, and the fan-out itself unwinds in about one reading per level. A stream is
//! remembered as a [`Reading`]: its identity (`NestedContent::identity`), and the two parts of the
//! state it was read in that make a whole reading keep nothing by design — whether a hiding section
//! of §8.11 was open around it, and the text rendering mode, since a Type 3 glyph shown in Table
//! 104's mode 3, "Neither fill nor stroke text (invisible)", keeps nothing where the same glyph in
//! mode 0 keeps its marks.
//!
//! **The cost, and it is a stated one**: §8.10.1 makes a form's result "subject only to the
//! graphics state at the time it is invoked", so a stream that kept nothing in one state may keep
//! something in another for a reason the key does not hold — an inherited clip that leaves its marks
//! nowhere, say — and past the bound such a reading is skipped. That happens only on a page whose
//! readings that kept nothing have already spent the bound, and it is said in the report.
//!
//! The remembering starts only once the bound is spent, so a page inside it pays one comparison of
//! a handful of lengths per nested reading and nothing else.

use std::collections::HashSet;

/// Most operators one interpretation may spend reading nested streams that keep nothing, before a
/// stream already found to keep nothing is skipped rather than read again (ADR 3929).
///
/// **What it admits, measured**: `examples/barren_work_census` over 50 144 corpus documents found
/// 239 385 on the largest page and 21 390 on the next, so the bound is 4.4 times the one and 49
/// times the other (ADR 3929). A fan-out of forms reaches it in about 6.5 µs a reading, seconds
/// rather than never. A page past it still draws everything a stream not yet found to keep nothing
/// marks.
pub(super) const MAX_BARREN_OPERATIONS: usize = 1 << 20;

/// A nested reading as the bound remembers it: the stream's identity, whether a hiding section was
/// open around it, and the text rendering mode it was read under.
pub(super) type Reading = (usize, bool, i64);

/// What one interpretation has spent on nested readings that kept nothing.
#[derive(Debug, Clone, Default)]
pub(super) struct BarrenWork {
    /// Operators dispatched by nested readings that kept nothing, each counted once.
    charged: usize,
    /// Which readings were found to keep nothing once the bound was spent.
    found: HashSet<Reading>,
}

impl BarrenWork {
    /// Operators charged so far — [`crate::Interpretation::barren_operators`].
    pub(super) const fn charged(&self) -> usize {
        self.charged
    }

    /// Whether the bound is spent.
    const fn spent(&self) -> bool {
        self.charged >= MAX_BARREN_OPERATIONS
    }

    /// Whether the stream `key` names is to be skipped rather than read: the bound is spent and
    /// the stream was found to keep nothing after it was.
    pub(super) fn skips(&self, key: Option<Reading>) -> bool {
        self.spent() && key.is_some_and(|key| self.found.contains(&key))
    }

    /// Settles a nested reading that kept nothing: `before` is what was charged when it began and
    /// `operations` what it dispatched, its own and its nested readings' together, so the charge
    /// its nested readings made is replaced rather than added to.
    pub(super) fn kept_nothing(&mut self, before: usize, operations: usize, key: Option<Reading>) {
        self.charged = before.saturating_add(operations);
        if self.spent()
            && let Some(key) = key
        {
            self.found.insert(key);
        }
    }

    /// Adds a later piece's charge and findings to this one's, for a divided read (ADR 1880).
    pub(super) fn absorb(&mut self, piece: Self) {
        self.charged = self.charged.saturating_add(piece.charged);
        self.found.extend(piece.found);
    }
}
