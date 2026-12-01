//! The pages an open document keeps off the screen: the one the reader has just left, and the one
//! read ahead of the reader while the screen was still (`doc/questions/A1203`, ADRs 4227, 4228).
//!
//! **Why only these two.** The owner's answer to Q1203 names them: the next page read in idle time
//! so that a turn forward finds it read, and "the page just left as well, so that a turn back is
//! free". Every other page is read when it arrives, as before; a person who jumps elsewhere pays
//! what a jump always cost.
//!
//! **What keeps one valid is what keeps a page on the screen valid.** An interpretation on the
//! screen is dropped by [`super::Open::stale`] — the ink moved: an edit, a layer, a field, a
//! widget policy — and by [`super::Open::reinterpret`] where §12.5.3's `NoZoom` makes the page a
//! function of the magnification. A kept page carries the ink and the magnification it was read
//! under and is used only where neither has moved for it; `stale` empties this outright.
//!
//! **What they may hold is the memo's budget, and the page left comes first.** Both are charged
//! what their interpretation charged its list and readback (`Interpretation::list_bytes`) against
//! the budget the host set for the document's memo (`Command::MemoBudget`, ADR 4171): the one
//! number a host already states for memory kept across pages, so a host that turns the memo off
//! turns these off with it. The page left is kept first and the page read ahead only into what
//! it leaves, so a speculation never displaces what a turn back would find (ADR 4228).

use pdf_model::Page;
use pdf_model::content::Replacement;

use super::{Interpreted, Read};

/// What one kept page holds.
pub(crate) enum Held {
    /// A page read ahead, exactly as its read came back: installed on arrival through the path a
    /// read made then would take (`Viewer::install`), so it says what such a read says.
    Ahead(Read),
    /// A page the arrangement let go of, as it stood on the screen.
    Left {
        /// Its interpretation.
        interpreted: Interpreted,
        /// What §12.5.3's annotations can be re-placed from, where the page held one.
        replaceable: Option<Replacement>,
        /// The page object.
        object: Page,
    },
}

impl std::fmt::Debug for Held {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Ahead(_) => "Ahead",
            Self::Left { .. } => "Left",
        })
    }
}

/// One page kept off the screen, with what decides whether it is still the page.
#[derive(Debug)]
pub(crate) struct KeptPage {
    /// The page's index.
    pub(crate) page: usize,
    /// What it holds.
    pub(crate) held: Held,
    /// [`super::Open::ink`] when it was read.
    ink: u64,
    /// The magnification its view stated when it was read.
    magnification: Option<f32>,
    /// Whether the magnification decides what it draws (§12.5.3's `NoZoom`).
    view_dependent: bool,
    /// What it is charged.
    bytes: usize,
}

impl KeptPage {
    /// A page read ahead under `ink` and `magnification`.
    pub(crate) fn ahead(page: usize, read: Read, ink: u64, magnification: Option<f32>) -> Self {
        Self {
            page,
            view_dependent: read.interpretation.view_dependent,
            bytes: read.interpretation.list_bytes,
            held: Held::Ahead(read),
            ink,
            magnification,
        }
    }

    /// A page the arrangement let go of, read under `ink` and `magnification`.
    pub(crate) fn left(
        page: usize,
        (interpreted, replaceable, object): (Interpreted, Option<Replacement>, Page),
        ink: u64,
        magnification: Option<f32>,
    ) -> Self {
        Self {
            page,
            view_dependent: interpreted.view_dependent,
            bytes: interpreted.bytes,
            held: Held::Left {
                interpreted,
                replaceable,
                object,
            },
            ink,
            magnification,
        }
    }

    /// Whether reading the page now, under `ink` and `magnification`, would read what it holds:
    /// the rule a page on the screen keeps its interpretation by.
    fn answers(&self, ink: u64, magnification: Option<f32>) -> bool {
        self.ink == ink && (!self.view_dependent || self.magnification == magnification)
    }
}

/// The page left and the page read ahead.
#[derive(Debug, Default)]
pub(crate) struct Kept {
    /// The page the arrangement let go of last.
    behind: Option<KeptPage>,
    /// The page read ahead.
    ahead: Option<KeptPage>,
}

impl Kept {
    /// Takes page `page` out, where it is kept and still answers for `ink` and `magnification`.
    /// A kept page that no longer answers is dropped here.
    pub(crate) fn take(
        &mut self,
        page: usize,
        ink: u64,
        magnification: Option<f32>,
    ) -> Option<KeptPage> {
        for slot in [&mut self.behind, &mut self.ahead] {
            if slot.as_ref().is_some_and(|kept| kept.page == page) {
                return slot.take().filter(|kept| kept.answers(ink, magnification));
            }
        }
        None
    }

    /// Whether page `page` is kept and answers for `ink` and `magnification`, so that reading it
    /// ahead would be reading it twice.
    pub(crate) fn holds(&self, page: usize, ink: u64, magnification: Option<f32>) -> bool {
        [&self.behind, &self.ahead]
            .into_iter()
            .flatten()
            .any(|kept| kept.page == page && kept.answers(ink, magnification))
    }

    /// Keeps the page just left in place of the one left before, where it fits `budget` alone,
    /// and lets the page read ahead go where the two no longer fit together.
    pub(crate) fn leave(&mut self, left: KeptPage, budget: usize) {
        if self
            .ahead
            .as_ref()
            .is_some_and(|ahead| ahead.page == left.page)
        {
            self.ahead = None;
        }
        self.behind = (left.bytes <= budget).then_some(left);
        self.fit(budget);
    }

    /// Keeps a page read ahead in place of the one read before, where it fits beside the page
    /// left; says whether it was kept.
    pub(crate) fn read_ahead(&mut self, ahead: KeptPage, budget: usize) -> bool {
        let beside = self.behind.as_ref().map_or(0, |behind| behind.bytes);
        if self
            .behind
            .as_ref()
            .is_some_and(|behind| behind.page == ahead.page)
            || beside.saturating_add(ahead.bytes) > budget
        {
            return false;
        }
        self.ahead = Some(ahead);
        true
    }

    /// Lets go of what no longer fits `budget`: the page read ahead first, then the page left.
    pub(crate) fn fit(&mut self, budget: usize) {
        let held = |kept: &Option<KeptPage>| kept.as_ref().map_or(0, |kept| kept.bytes);
        if held(&self.behind).saturating_add(held(&self.ahead)) > budget {
            self.ahead = None;
        }
        if held(&self.behind) > budget {
            self.behind = None;
        }
    }

    /// Lets go of both: what the screen's own interpretations were dropped for drops these.
    pub(crate) fn clear(&mut self) {
        self.behind = None;
        self.ahead = None;
    }
}
