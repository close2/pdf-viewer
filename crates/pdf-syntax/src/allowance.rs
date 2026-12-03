//! One allowance type, with its scope chosen by whoever owns the unit a hostile file repeats
//! (review 2498's construction C6, ADR 4394).
//!
//! # Why one type, and many instances
//!
//! `CLAUDE.md` principle 3: "Explicit memory and time budgets guard against decompression bombs,
//! xref cycles, and pathological content". The hostile-input audits found the bounds a reader
//! needs, and found them written by hand at each site, each with its own counter and its own idea
//! of when to charge and what to say when it runs out. What they got wrong was rarely the figure
//! and usually the **scope**: a bound per call where the attacker repeats the call, a bound per
//! glyph where a font has sixty-five thousand of them.
//!
//! So the type is shared and the instances are not. An [`Allowance`] is a figure in one unit and
//! a [`BoundClass`] naming it; the crate that owns the repeated unit — one imported FDF file, one
//! font program, one walk, one function tree — makes one instance per unit and threads it through
//! that unit's reading. One allowance for the whole document, threaded through every layer, is
//! what review 2498 argues against: it would refuse a large valid document over its life, couple
//! crates that each have one responsibility, and put a shared counter on the turn path.
//!
//! # What running out means
//!
//! A charge past the figure is refused with a [`Cut`], which the caller records on the document
//! ([`crate::Document::record_cut`]) and acts on — stopping the reading where it is, or refusing
//! the unit whole where a partial one would be wrong. A refused charge is not spent, so an
//! allowance of bytes still admits a smaller read after it refused a larger one.

use crate::repair::{BoundClass, Cut, Site};

/// What one unit of reading may spend, in one unit of measure (ADR 4394).
#[derive(Debug, Clone, Copy)]
pub struct Allowance {
    /// The bound this allowance is an instance of, which a cut names.
    bound: &'static BoundClass,
    /// The figure, in the bound's unit.
    limit: u64,
    /// What has been charged and admitted so far.
    spent: u64,
}

impl Allowance {
    /// A fresh allowance of `limit` units of `bound`.
    #[must_use]
    pub const fn new(bound: &'static BoundClass, limit: u64) -> Self {
        Self {
            bound,
            limit,
            spent: 0,
        }
    }

    /// Charges `units`, or refuses them with the cut that says so, placed at `at`.
    ///
    /// # Errors
    ///
    /// A [`Cut`] where the charge would take the total past the figure; nothing is spent then.
    pub fn charge(&mut self, units: u64, at: Site) -> Result<(), Cut> {
        let asked = self.spent.saturating_add(units);
        if asked > self.limit {
            return Err(Cut {
                bound: self.bound,
                at,
                spent: asked,
                limit: self.limit,
            });
        }
        self.spent = asked;
        Ok(())
    }

    /// What is left before a charge is refused.
    #[must_use]
    pub const fn remaining(&self) -> u64 {
        self.limit.saturating_sub(self.spent)
    }

    /// What has been charged and admitted.
    #[must_use]
    pub const fn spent(&self) -> u64 {
        self.spent
    }

    /// The figure.
    #[must_use]
    pub const fn limit(&self) -> u64 {
        self.limit
    }

    /// The bound this is an instance of.
    #[must_use]
    pub const fn bound(&self) -> &'static BoundClass {
        self.bound
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEST_BOUND: BoundClass = BoundClass {
        name: "syntax/test-bound",
        counts: "units, per test",
        not_read: "nothing; a test's bound",
    };

    /// A charge up to the figure is admitted; the one past it is refused, unspent, with a cut
    /// that names the bound and says how far the reading asked.
    #[test]
    fn a_charge_past_the_figure_is_a_cut_and_spends_nothing() {
        let mut allowance = Allowance::new(&TEST_BOUND, 10);
        assert_eq!(allowance.charge(7, Site::WholeFile), Ok(()));
        let cut = allowance.charge(4, Site::Offset(3)).expect_err("11 > 10");
        assert_eq!(cut.bound.name, "syntax/test-bound");
        assert_eq!((cut.spent, cut.limit, cut.at), (11, 10, Site::Offset(3)));
        assert_eq!((allowance.spent(), allowance.remaining()), (7, 3));
        assert_eq!(allowance.charge(3, Site::WholeFile), Ok(()));
        assert!(allowance.charge(1, Site::WholeFile).is_err());
    }
}
