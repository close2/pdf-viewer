//! One reference walk (review 2498's construction C2, ADR 4395).
//!
//! # Why one walk
//!
//! A PDF file is a graph: an indirect reference (ISO 32000-2 §7.3.10) may name any object, any
//! number of times, from anywhere — itself included. A reader that follows references therefore
//! walks a graph, and a walk over a graph a hostile file wrote needs two things a depth bound
//! does not give it: **a record of what it has entered**, without which a DAG of k-wide levels
//! is k^depth visits from k × depth objects, and **an allowance charged on entry**, before the
//! object is resolved, without which a walk that never stops making new paths is bounded by
//! nothing. The hostile-input audits found the same walk written a dozen times without one or
//! the other (review 2498, entry R01). [`Walk`] is it written once.
//!
//! # The two modes
//!
//! - [`Mode::Once`]: every object is entered at most once. A second reference to it is
//!   [`Visit::Seen`]. This is the walk for a reader collecting a set — the structure elements on
//!   the way to a page, the fields of an FDF file, the groups an expression names.
//! - [`Mode::Paths`]: an object may be entered again along another path, and each entry is
//!   charged; only an object met beneath itself is refused, as [`Visit::Cycle`]. This is the
//!   page tree's reading under ADR 1496 — a node shared by two parents stands for its pages
//!   twice, and one met beneath itself stands for none — and an evaluation's, where the same
//!   operand under two operators is two operands. With a memo ([`Walk::remembered`]) the second
//!   entry costs a lookup instead of a re-evaluation.
//!
//! In both modes an object already on the current path is [`Visit::Cycle`], because a reader
//! that entered it again would never leave.
//!
//! # The ending
//!
//! Two bounds end a walk, each a [`Cut`] of the [`BoundClass`] the walk was given: the node
//! allowance, an [`Allowance`] of objects entered and charged before each is resolved, and the
//! [`Depth`], kept as a stack guard. Once either has cut, every later visit is [`Visit::Cut`], so
//! a reader unwinds without asking again. [`Walk::end`] records the cut on the document's
//! channel (`doc/questions/A1746`) and hands it back for the reader's own report.

use std::collections::{HashMap, HashSet};

use crate::allowance::Allowance;
use crate::document::Document;
use crate::object::ObjectId;
use crate::repair::{BoundClass, Cut, Site};

/// The objects one walk of a reader may enter, unless its reader argues another figure (ADR 4396).
///
/// 2^20, the owner's figure for a host-side read (`doc/questions/A1743`: "a generous work
/// allowance (e.g. 2^20 objects entered …)"). It is far above any real document's walk — the
/// largest structure tree, outline or field tree a person can use is in the tens of thousands —
/// and far below a hang: a walk that enters a million objects resolves each once from the cache,
/// which is under a second. Not tuned to a corpus: it bounds the work of one walk, and a valid
/// file that needs more is past what any interface could present from one walk anyway.
pub const WALK_ENTRIES: u64 = 1 << 20;

/// Whether a walk enters an object once, or once per path that reaches it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Every object at most once; a second reference to it is [`Visit::Seen`].
    Once,
    /// Every path; an object reached again along another path is entered and charged again.
    Paths,
}

/// The depth a walk nests to, kept as a guard on the reader's stack.
#[derive(Debug, Clone, Copy)]
pub struct Depth {
    /// The bound a cut at this depth names.
    pub bound: &'static BoundClass,
    /// How many levels may be open at once.
    pub limit: usize,
}

/// What became of one step of a walk.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "a step that was not entered was not read; the caller decides what that means"]
pub enum Visit<T> {
    /// The object was entered and the body ran, with this result.
    Entered(T),
    /// [`Walk::remembered`]: the object was evaluated on an earlier path, and this is its value.
    Remembered(T),
    /// [`Mode::Once`]: the object was entered on an earlier path, and is not entered again.
    Seen,
    /// The object is on the current path: following it would never return.
    Cycle,
    /// The walk has ended at one of its bounds; see [`Walk::cut`].
    Cut,
}

impl<T> Visit<T> {
    /// The same step, with an entered or remembered result passed through `f`.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Visit<U> {
        match self {
            Self::Entered(value) => Visit::Entered(f(value)),
            Self::Remembered(value) => Visit::Remembered(f(value)),
            Self::Seen => Visit::Seen,
            Self::Cycle => Visit::Cycle,
            Self::Cut => Visit::Cut,
        }
    }
}

/// One walk over a document's references: what it entered, the path it is on, and what it may
/// still spend (ADR 4395).
#[derive(Debug)]
pub struct Walk {
    /// Whether an object is entered once or once per path.
    mode: Mode,
    /// Every object entered so far, for [`Mode::Once`].
    entered: HashSet<ObjectId>,
    /// The objects open from the root to here.
    path: Vec<ObjectId>,
    /// How many levels are open, direct ones included.
    depth: usize,
    /// The depth bound.
    max_depth: Depth,
    /// The node allowance, one unit an entry.
    nodes: Allowance,
    /// The first bound the walk ran out of, after which it enters nothing.
    cut: Option<Cut>,
}

impl Walk {
    /// A walk in `mode` that may enter `nodes` objects and nest `depth` levels.
    #[must_use]
    pub fn new(mode: Mode, nodes: Allowance, depth: Depth) -> Self {
        Self {
            mode,
            entered: HashSet::new(),
            path: Vec::new(),
            depth: 0,
            max_depth: depth,
            nodes,
            cut: None,
        }
    }

    /// Enters `object` — an indirect object, or `None` for a direct one that nests all the same
    /// — and runs `body` inside it, or says why it did not.
    ///
    /// The order is the construction's: a walk already cut enters nothing; an object on the path
    /// is a cycle and one entered before is seen (in [`Mode::Once`]), neither charged; then the
    /// depth and the node allowance are charged, **before** `body` resolves anything.
    pub fn enter<T>(
        &mut self,
        object: Option<ObjectId>,
        body: impl FnOnce(&mut Self) -> T,
    ) -> Visit<T> {
        if self.cut.is_some() {
            return Visit::Cut;
        }
        if let Some(id) = object {
            if self.path.contains(&id) {
                return Visit::Cycle;
            }
            if self.mode == Mode::Once && self.entered.contains(&id) {
                return Visit::Seen;
            }
        }
        let at = object
            .or_else(|| self.path.last().copied())
            .map_or(Site::WholeFile, Site::Object);
        if self.depth >= self.max_depth.limit {
            // not a repair: the two widenings are of this walk's own counts, never a value the
            // file states, and a usize past u64 does not exist on any target this builds for.
            self.cut = Some(Cut {
                bound: self.max_depth.bound,
                at,
                spent: u64::try_from(self.depth.saturating_add(1)).unwrap_or(u64::MAX),
                limit: u64::try_from(self.max_depth.limit).unwrap_or(u64::MAX),
            });
            return Visit::Cut;
        }
        if let Err(cut) = self.nodes.charge(1, at) {
            self.cut = Some(cut);
            return Visit::Cut;
        }
        if let Some(id) = object {
            if self.mode == Mode::Once {
                self.entered.insert(id);
            }
            self.path.push(id);
        }
        self.depth = self.depth.saturating_add(1);
        let result = body(self);
        self.depth = self.depth.saturating_sub(1);
        if object.is_some() {
            self.path.pop();
        }
        Visit::Entered(result)
    }

    /// [`Self::enter`] for an evaluation: an object evaluated on an earlier path answers from
    /// `memo` without being entered or charged, and one entered here leaves its value there.
    /// `body` is handed the memo back, for the operands beneath it.
    ///
    /// Review 2491's Q07 is why: an optional content membership expression whose operands name
    /// one object twice, level after level, is 2^levels evaluations without it and `levels`
    /// with it.
    pub fn remembered<T: Clone>(
        &mut self,
        object: ObjectId,
        memo: &mut HashMap<ObjectId, T>,
        body: impl FnOnce(&mut Self, &mut HashMap<ObjectId, T>) -> T,
    ) -> Visit<T> {
        if let Some(value) = memo.get(&object) {
            return Visit::Remembered(value.clone());
        }
        let visit = self.enter(Some(object), |walk| body(walk, memo));
        if let Visit::Entered(value) = &visit {
            memo.insert(object, value.clone());
        }
        visit
    }

    /// The bound the walk ran out of, if it has.
    #[must_use]
    pub const fn cut(&self) -> Option<&Cut> {
        self.cut.as_ref()
    }

    /// Whether the walk has ended at a bound.
    #[must_use]
    pub const fn is_cut(&self) -> bool {
        self.cut.is_some()
    }

    /// How many objects the walk has entered and charged.
    #[must_use]
    pub const fn entries(&self) -> u64 {
        self.nodes.spent()
    }

    /// The node allowance as it stands, spent included, for a reading that hands one allowance
    /// from walk to walk — an FDF file's `/Fields` trees share one (review 2496, B03).
    #[must_use]
    pub const fn allowance(&self) -> Allowance {
        self.nodes
    }

    /// Ends the walk: records its cut, if it ran out, on `document`'s channel, and hands it back
    /// for the reader's own report.
    pub fn end(self, document: &Document) -> Option<Cut> {
        if let Some(cut) = self.cut {
            document.record_cut(cut);
        }
        self.cut
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    use crate::object::Object;

    static NODES: BoundClass = BoundClass {
        name: "syntax/test-walk-nodes",
        counts: "objects entered, per test walk",
        not_read: "nothing; a test's bound",
    };
    static DEPTH: BoundClass = BoundClass {
        name: "syntax/test-walk-depth",
        counts: "levels nested, per test walk",
        not_read: "nothing; a test's bound",
    };

    /// A file whose objects are `bodies`, numbered from 1, read by the cross-reference scan.
    fn document(bodies: &[&str]) -> Document {
        let mut pdf = String::from("%PDF-1.7\n");
        for (number, body) in (1..).zip(bodies) {
            let _ = write!(pdf, "{number} 0 obj\n{body}\nendobj\n");
        }
        pdf.push_str("%%EOF\n");
        Document::open(pdf.into_bytes()).expect("a scan finds the objects")
    }

    /// Follows every reference in arrays from `object`, counting the bodies that ran.
    fn follow(document: &Document, walk: &mut Walk, object: &Object, ran: &mut u64) {
        let Some(id) = object.as_reference() else {
            return;
        };
        let _ = walk.enter(Some(id), |walk| {
            *ran = ran.saturating_add(1);
            let resolved = document.get(id);
            for item in resolved.as_array().unwrap_or_default() {
                follow(document, walk, item, ran);
            }
        });
    }

    fn walk(mode: Mode, nodes: u64) -> Walk {
        Walk::new(
            mode,
            Allowance::new(&NODES, nodes),
            Depth {
                bound: &DEPTH,
                limit: 64,
            },
        )
    }

    /// Review 2498's R01 test: `1 0 obj [2 0 R 2 0 R]`, `2 0 obj [3 0 R 3 0 R]`, … — a DAG of
    /// 2^40 paths through 41 objects. In mode Once each is entered once and nothing is cut.
    #[test]
    fn mode_once_enters_each_object_of_a_dag_once() {
        let bodies: Vec<String> = (1..=40)
            .map(|n: u32| format!("[{next} 0 R {next} 0 R]", next = n.saturating_add(1)))
            .chain(std::iter::once("[]".to_owned()))
            .collect();
        let refs: Vec<&str> = bodies.iter().map(String::as_str).collect();
        let document = document(&refs);
        let mut walk = walk(Mode::Once, 1 << 20);
        let mut ran = 0;
        follow(
            &document,
            &mut walk,
            &Object::Reference(ObjectId::new(1, 0)),
            &mut ran,
        );
        assert_eq!(ran, 41);
        assert_eq!(walk.end(&document), None);
        assert_eq!(document.cuts(), Vec::<Cut>::new());
    }

    /// The same DAG in mode Paths re-enters along every path and ends at its allowance with one
    /// cut, on the document's channel.
    #[test]
    fn mode_paths_ends_a_dag_at_its_allowance_with_one_cut() {
        let bodies: Vec<String> = (1..=40)
            .map(|n: u32| format!("[{next} 0 R {next} 0 R]", next = n.saturating_add(1)))
            .chain(std::iter::once("[]".to_owned()))
            .collect();
        let refs: Vec<&str> = bodies.iter().map(String::as_str).collect();
        let document = document(&refs);
        let mut walk = walk(Mode::Paths, 1000);
        let mut ran = 0;
        follow(
            &document,
            &mut walk,
            &Object::Reference(ObjectId::new(1, 0)),
            &mut ran,
        );
        assert_eq!(ran, 1000);
        let cut = walk.end(&document).expect("the allowance ran out");
        assert_eq!(cut.bound.name, NODES.name);
        assert_eq!((cut.spent, cut.limit), (1001, 1000));
        assert_eq!(document.cuts(), vec![cut]);
    }

    /// `5 0 obj [5 0 R 5 0 R]`: an object beneath itself is a cycle in both modes, never
    /// entered twice and never a cut.
    #[test]
    fn an_object_beneath_itself_is_a_cycle() {
        let document = document(&["[1 0 R 1 0 R]"]);
        for mode in [Mode::Once, Mode::Paths] {
            let mut walk = walk(mode, 10);
            let mut cycles: u32 = 0;
            let visit = walk.enter(Some(ObjectId::new(1, 0)), |walk| {
                for _ in 0..2 {
                    if walk.enter(Some(ObjectId::new(1, 0)), |_| ()) == Visit::Cycle {
                        cycles = cycles.saturating_add(1);
                    }
                }
            });
            assert_eq!(visit, Visit::Entered(()));
            assert_eq!(cycles, 2);
            assert_eq!(walk.end(&document), None);
        }
    }

    /// A chain deeper than the depth bound is cut at the bound, by the depth's class.
    #[test]
    fn depth_past_the_guard_is_a_cut_of_the_depth_class() {
        fn down(walk: &mut Walk, left: u32) -> u32 {
            if left == 0 {
                return 0;
            }
            match walk.enter(None, |walk| down(walk, left.saturating_sub(1))) {
                Visit::Entered(below) => below.saturating_add(1),
                _ => 0,
            }
        }
        let mut walk = walk(Mode::Once, 1 << 20);
        assert_eq!(down(&mut walk, 100), 64);
        let cut = walk.cut().copied().expect("the guard cut");
        assert_eq!(cut.bound.name, DEPTH.name);
        assert_eq!((cut.spent, cut.limit), (65, 64));
    }

    /// A memo answers a second path from the first: `[/And E E]` nested 40 deep is 41
    /// evaluations, not 2^40.
    #[test]
    fn a_memo_makes_an_evaluation_of_a_dag_linear() {
        fn evaluate(
            walk: &mut Walk,
            memo: &mut HashMap<ObjectId, bool>,
            level: u32,
            ran: &mut u32,
        ) -> bool {
            let id = ObjectId::new(level, 0);
            let visit = walk.remembered(id, memo, |walk, memo| {
                *ran = ran.saturating_add(1);
                let below = level.saturating_sub(1);
                level == 0 || (evaluate(walk, memo, below, ran) && evaluate(walk, memo, below, ran))
            });
            matches!(visit, Visit::Entered(true) | Visit::Remembered(true))
        }
        let mut walk = walk(Mode::Paths, 1 << 20);
        let mut memo = HashMap::new();
        let mut ran: u32 = 0;
        assert!(evaluate(&mut walk, &mut memo, 40, &mut ran));
        assert_eq!(ran, 41);
    }
}
