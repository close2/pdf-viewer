//! Which forms a `Do` need not read: decided once per form, bottom-up over the forms each one
//! reaches, and held for the rest of the interpretation.
//!
//! # Why a form may go unread
//!
//! ISO 32000-2 §8.10.1 lists what `Do` performs on a form, and its first and last steps are a save
//! and a restore:
//!
//! > a) Saves the current graphics state, as if by invoking the q operator (see 8.4.4, "Graphics
//! > state operators")
//!
//! > e) Restores the saved graphics state, as if by invoking the Q operator
//!
//! So nothing a form sets outlives it, and what a reading of it leaves behind is only what it
//! painted. Two questions follow, and each is asked of a form's bytes rather than of one reading
//! of it, so that the answer holds in every state the form is invoked in — which is what lets it be
//! held for the rest of the interpretation and lets a fan-out of `Do`s be read in time linear in
//! its forms rather than in its paths through them (review 2307's S04, `doc/questions/A1135`).
//!
//! - **Does it mark at all?** ([`Question::Markless`], ADR 4075.) A form whose operators only set
//!   state, build a path and end it unpainted, and invoke forms of which the same is true, leaves
//!   nothing — no mark, no text, no report entry — wherever it is invoked, and is not read.
//! - **Does it leave anything but marks?** ([`Question::MarksOnly`], ADR 4076.) Step c) of the same
//!   list clips the form to its `/BBox`, and §8.5.4 makes a clip an
//!   intersection, so where the box, where the CTM puts it, and the clip in force do not meet,
//!   nothing the form paints lands anywhere. A form whose only effects are marks is then not read;
//!   one that shows text, opens marked content or names a structure parent is, because its text
//!   and its structure are a reader's whether or not its ink is visible.
//!
//! # What "decided from the bytes" has to mean
//!
//! A form is not read where reading it could have left something, in any state. So every operator
//! [`Question::Markless`] admits is admitted only with the operands Table 50's own table gives it —
//! a number where a number is wanted and exactly as many as it takes — because the interpreter
//! reports anything else, and a report is something a reading leaves. Likewise the dictionary of
//! every form *reached* is held to what its `Do` reads without a report: a `/Matrix` of six
//! numbers, a `/BBox` of four, no `/Group`, `/Measure`, `/OC`, `/Ref` or structure entry. The form
//! a page invokes is read up to its content by its own `Do` as always — its dictionary's effects
//! are that `Do`'s — and only its content is what is not read. A stream ended short, damaged, lexed
//! with a repair, or holding a cycle answers no to both questions, and is read.
//!
//! What either answer misses is a form that is read: the price of a missed answer is time, and the
//! time a hostile file can spend that way is the reader's to stop (ADR 1809, ADR 4077).

use std::collections::HashMap;
use std::sync::Arc;

use pdf_syntax::{Dictionary, Name, Object, Stream};

use super::reader::{NestedContent, Operator, Strings, inline_dictionary};
use super::run::{Step, next_step};
use super::{Interpreter, MAX_FORM_DEPTH, MAX_OPERANDS, MAX_STATE_DEPTH};

/// Which of the two questions a scan answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Question {
    /// Whether a form leaves nothing at all wherever it is invoked (ADR 4075).
    Markless,
    /// Whether everything a form leaves is a mark its `/BBox` confines (ADR 4076).
    MarksOnly,
}

/// What the scan of one form found, for one question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    /// Yes, and the longest chain of forms below it that a reading would have entered: a form
    /// reaching none is `0`. [`Interpreter::run`] reports a nesting past [`MAX_FORM_DEPTH`], so a
    /// reading at a depth that would have reached it is a reading that leaves a report.
    Yes { below: usize },
    /// No — or not decidable from the bytes, which is the same answer.
    No,
    /// Being decided further up this scan's own stack: a form reached again is a cycle, and a
    /// cycle is read, which is where it is reported.
    Deciding,
}

/// A form as it is remembered: the stream, held so that no other allocation can take its address
/// while the answer stands, and the dictionary its names were looked up in.
#[derive(Debug, Clone)]
struct Known {
    /// Held, not read: the key is this allocation's address.
    _stream: Arc<Stream>,
    /// Held for the same reason, where the form names the page's resources by omitting its own.
    _resources: Arc<Dictionary>,
    /// The answer, or [`Answer::Deciding`] while it is being reached.
    answer: Answer,
}

/// One interpretation's answers, one table per question.
///
/// A key is the stream's address and the page resources' address. The second is there because
/// a form that omits `/Resources` looks its names up in the page's dictionary (Table 93), and an
/// imported page (§8.10.4) is read under another one; both are held in the entry, so neither
/// address can be reused while the answer stands.
#[derive(Debug, Clone, Default)]
pub(super) struct FormVerdicts {
    /// Answers to [`Question::Markless`].
    markless: HashMap<(usize, usize), Known>,
    /// Answers to [`Question::MarksOnly`].
    marks_only: HashMap<(usize, usize), Known>,
}

impl FormVerdicts {
    /// The table for `question`.
    fn table(&mut self, question: Question) -> &mut HashMap<(usize, usize), Known> {
        match question {
            Question::Markless => &mut self.markless,
            Question::MarksOnly => &mut self.marks_only,
        }
    }
}

/// An operand that is a number, as Table 50's operators that take numbers want it.
const fn is_number(operand: &Object) -> bool {
    matches!(operand, Object::Integer(_) | Object::Real(_))
}

/// `operands` is exactly `count` numbers.
fn numbers(operands: &[Object], count: usize) -> bool {
    operands.len() == count && operands.iter().all(is_number)
}

/// What one scan carries from operator to operator.
#[derive(Debug, Default)]
struct Scan {
    /// `q` without its `Q` so far.
    saved: usize,
    /// Whether a path is being built: §8.5.2's path object, which `n` ends.
    in_path: bool,
    /// Whether `W` or `W*` waits for the operator that ends the path.
    clip_pending: bool,
    /// The longest chain of forms below this one.
    below: usize,
}

impl Interpreter<'_> {
    /// Whether the content of `stream`, a form whose `Do` has read its dictionary, need not be read
    /// at the current depth (ADR 4075): it leaves nothing in any state it is invoked in.
    ///
    /// `false` wherever a ledger is kept: a ledger asks for every lookup every route makes, and a
    /// form not read makes none (ADR 1055).
    pub(super) fn reads_nothing(&mut self, stream: &Arc<Stream>) -> bool {
        if self.ledger.is_some() {
            return false;
        }
        match self.decide(Question::Markless, stream, 0) {
            // The form's own content is read at `self.nesting`, and the deepest form below it one
            // level per form further down; `run` reports a reading at `MAX_FORM_DEPTH`.
            Answer::Yes { below } => self.nesting.saturating_add(below) < MAX_FORM_DEPTH,
            Answer::No | Answer::Deciding => false,
        }
    }

    /// Whether the content of `stream` leaves nothing but marks its `/BBox` confines (ADR 4076).
    pub(super) fn leaves_only_marks(&mut self, stream: &Arc<Stream>) -> bool {
        if self.ledger.is_some() {
            return false;
        }
        matches!(
            self.decide(Question::MarksOnly, stream, 0),
            Answer::Yes { .. }
        )
    }

    /// The answer to `question` for `stream`, found at most once per interpretation.
    ///
    /// `depth` is how far below the form that asked this one is: past [`MAX_FORM_DEPTH`] a scan
    /// stops and answers no without remembering it, so the scan's own recursion is bounded as the
    /// interpreter's is, and a form reached only that deep is simply read.
    fn decide(&mut self, question: Question, stream: &Arc<Stream>, depth: usize) -> Answer {
        let page_resources = Arc::clone(&self.page_resources);
        let key = (
            Arc::as_ptr(stream) as usize,
            Arc::as_ptr(&page_resources) as usize,
        );
        if let Some(known) = self.forms.table(question).get(&key) {
            return known.answer;
        }
        if depth > MAX_FORM_DEPTH {
            return Answer::No;
        }
        self.forms.table(question).insert(
            key,
            Known {
                _stream: Arc::clone(stream),
                _resources: page_resources,
                answer: Answer::Deciding,
            },
        );
        let answer = self.scan(question, stream, depth);
        if let Some(known) = self.forms.table(question).get_mut(&key) {
            known.answer = answer;
        }
        answer
    }

    /// Reads `stream`'s content once, as tokens, and answers `question` of it.
    fn scan(&mut self, question: Question, stream: &Arc<Stream>, depth: usize) -> Answer {
        // The dictionary `draw_shown_xobject` would look the form's names up in: its own
        // `/Resources`, or the page's where it states none (Table 93; ADR 0255).
        let stated = self.document.get_key(&stream.dict, "Resources");
        // not a repair: Table 93's own fallback, the one `draw_shown_xobject` takes, which that
        //   `Do` logs where the entry is malformed.
        let resources = stated
            .as_dict()
            .cloned()
            .unwrap_or_else(|| self.page_resources.as_ref().clone());
        // not a repair: a form that does not decode is not decided, and its `Do` reads it and says so.
        let Ok(content) = NestedContent::of(self.document, stream, String::new()) else {
            return Answer::No;
        };
        if content.stated_damage().is_some() || content.identity().is_none() {
            return Answer::No;
        }
        let mut reader = content.reader();
        let mut pending: Vec<Object> = Vec::new();
        let mut array_depth = 0usize;
        let empty_string: Arc<[u8]> = Arc::from(&[][..]);
        let mut scan = Scan::default();
        let decided = loop {
            match next_step::<true>(
                &mut reader,
                Strings::Read,
                &mut pending,
                &mut array_depth,
                &empty_string,
            ) {
                Step::End => break true,
                Step::Operand => {}
                Step::Dictionary => {
                    if pending.len() >= MAX_OPERANDS {
                        break false;
                    }
                    pending.push(Object::Dictionary(inline_dictionary(&mut reader)));
                }
                // A keyword Table 50 does not list, one inside an array, or one operand too many:
                // each is a report where the stream is read.
                Step::Unknown(_) | Step::InsideAnArray(_) | Step::TooManyOperands => break false,
                Step::Operator(operator) => {
                    let admitted = match question {
                        Question::Markless => {
                            self.admits_unmarked(operator, &pending, &resources, &mut scan, depth)
                        }
                        Question::MarksOnly => {
                            self.admits_marks(operator, &pending, &resources, &mut scan, depth)
                        }
                    };
                    if !admitted {
                        break false;
                    }
                    pending.clear();
                }
            }
        };
        // What a windowed read met on the way — a bound reached, a filter that failed — and what
        // lexing it repaired are a reading's reports, so a stream that met either is read.
        let clean = reader.take_issues().is_empty() && reader.lexical_repairs().is_empty();
        let ended = pending.is_empty() && !scan.in_path && !scan.clip_pending;
        let whole = match question {
            // The interpreter reports a `Q` with nothing saved, and a `q` it could not save.
            Question::Markless => ended && scan.saved == 0,
            Question::MarksOnly => true,
        };
        if decided && clean && whole {
            Answer::Yes { below: scan.below }
        } else {
            Answer::No
        }
    }

    /// Whether `operator` with `operands` leaves nothing behind a form's restore (ADR 4075).
    ///
    /// The operators admitted, each with Table 50's operands and nothing else: §8.4.4's `q`, `Q`
    /// and `cm`; Table 56's `w`, `J`, `j`, `M` and `i`; Table 58's path construction; Table 59's
    /// `n`, which ends a path and paints nothing; Table 60's `W` and `W*`, whose clip §8.5.4 applies
    /// only to what is painted after it; and `Do` of a form of which all of this is true. What is
    /// left out is left out because it marks, because its reading can report something in some
    /// state (the colour operators inside §8.6.8's uncoloured contexts, a `gs` naming a resource), or
    /// because a reader can see it without ink (text, marked content).
    fn admits_unmarked(
        &mut self,
        operator: Operator,
        operands: &[Object],
        resources: &Dictionary,
        scan: &mut Scan,
        depth: usize,
    ) -> bool {
        // §8.5.2's path object: once begun, only path construction, a clip and `n` may follow.
        let path_operator = matches!(
            operator,
            Operator::MoveTo
                | Operator::LineTo
                | Operator::CurveTo
                | Operator::CurveInitialReplicated
                | Operator::CurveFinalReplicated
                | Operator::ClosePath
                | Operator::Rectangle
                | Operator::EndPath
                | Operator::Clip
                | Operator::ClipEvenOdd
        );
        if scan.in_path && !path_operator {
            return false;
        }
        match operator {
            Operator::Save => {
                scan.saved = scan.saved.saturating_add(1);
                operands.is_empty() && scan.saved < MAX_STATE_DEPTH
            }
            Operator::Restore => {
                let had = scan.saved;
                scan.saved = scan.saved.saturating_sub(1);
                operands.is_empty() && had > 0
            }
            Operator::Concatenate => numbers(operands, 6),
            Operator::LineWidth | Operator::MiterLimit | Operator::Flatness => numbers(operands, 1),
            Operator::LineCap | Operator::LineJoin => {
                matches!(operands, [Object::Integer(_)])
            }
            Operator::MoveTo | Operator::LineTo => {
                scan.in_path = true;
                numbers(operands, 2)
            }
            Operator::CurveTo => {
                scan.in_path = true;
                numbers(operands, 6)
            }
            Operator::CurveInitialReplicated
            | Operator::CurveFinalReplicated
            | Operator::Rectangle => {
                scan.in_path = true;
                numbers(operands, 4)
            }
            Operator::ClosePath => scan.in_path && operands.is_empty(),
            Operator::Clip | Operator::ClipEvenOdd => {
                scan.clip_pending = true;
                scan.in_path && operands.is_empty()
            }
            Operator::EndPath => {
                let ended = scan.in_path;
                scan.in_path = false;
                scan.clip_pending = false;
                ended && operands.is_empty()
            }
            Operator::XObject => {
                self.admits_form(Question::Markless, operands, resources, scan, depth)
            }
            _ => false,
        }
    }

    /// Whether `operator` leaves nothing but marks (ADR 4076).
    ///
    /// Excluded: Table 107's four text-showing operators, whose text a reader selects and searches
    /// whatever ink it makes; §14.6's marked-content operators, which are structure and optional
    /// content; `gs` and the pattern-setting `scn` and `SCN`, which read a soft mask's group or a
    /// pattern's cell whose text is not decided here; `BI`, whose data is not tokens; and `Do` of
    /// anything but an image or a form of which this is true.
    fn admits_marks(
        &mut self,
        operator: Operator,
        operands: &[Object],
        resources: &Dictionary,
        scan: &mut Scan,
        depth: usize,
    ) -> bool {
        match operator {
            Operator::ShowText
            | Operator::ShowTextAdjusted
            | Operator::NextLineShowText
            | Operator::NextLineShowTextSpaced
            | Operator::MarkPoint
            | Operator::MarkPointProperties
            | Operator::BeginMarked
            | Operator::BeginMarkedProperties
            | Operator::EndMarked
            | Operator::ExtGState
            | Operator::FillColourN
            | Operator::StrokeColourN
            | Operator::BeginImage
            | Operator::ImageData
            | Operator::EndImage => false,
            Operator::XObject => {
                self.admits_form(Question::MarksOnly, operands, resources, scan, depth)
            }
            _ => true,
        }
    }

    /// Whether a `Do` with `operands`, read under `resources`, invokes what `question` admits, and
    /// the chain below it recorded in `scan`.
    ///
    /// The name is looked up as `draw_xobject` looks it up, without the ledger's record — no scan
    /// runs where a ledger is kept.
    fn admits_form(
        &mut self,
        question: Question,
        operands: &[Object],
        resources: &Dictionary,
        scan: &mut Scan,
        depth: usize,
    ) -> bool {
        let [Object::Name(name)] = operands else {
            return false;
        };
        let Some(entry) = self.resource_entry_quietly(resources, name) else {
            return false;
        };
        let object = self.document.resolve(&entry);
        let Some(stream) = object.as_stream().cloned() else {
            return false;
        };
        let dict = &stream.dict;
        let subtype = self.document.get_key(dict, "Subtype");
        let subtype = subtype.as_name().map(Name::as_bytes);
        // A structure parent puts what the object draws into the structure tree (§14.7.5.3), and
        // a measure dictionary is recorded where the object lands (Table 95): both are a reading's
        // effects other than ink, and neither is one a scan may drop.
        let unclaimed = dict.get("StructParent").is_none() && dict.get("Measure").is_none();
        match (question, subtype) {
            (Question::MarksOnly, Some(b"Image")) => unclaimed,
            (_, Some(b"Form")) => {
                let quiet = unclaimed
                    && dict.get("StructParents").is_none()
                    && dict.get("Ref").is_none()
                    && match question {
                        Question::Markless => self.reads_quietly(dict),
                        Question::MarksOnly => true,
                    };
                if !quiet {
                    return false;
                }
                match self.decide(question, &stream, depth.saturating_add(1)) {
                    Answer::Yes { below } => {
                        scan.below = scan.below.max(below.saturating_add(1));
                        true
                    }
                    Answer::No | Answer::Deciding => false,
                }
            }
            _ => false,
        }
    }

    /// Whether a form's `Do` reads its dictionary without a report, a repair or a mark of its own:
    /// the entries `draw_xobject` and `draw_shown_xobject` read before the content, each as they
    /// read it.
    fn reads_quietly(&self, dict: &Dictionary) -> bool {
        let numbers_of = |key: &str, count: usize| match self.document.get_key(dict, key) {
            Object::Array(items) => {
                items.len() == count
                    && items
                        .iter()
                        .all(|item| is_number(&self.document.resolve(item)))
            }
            _ => false,
        };
        let matrix = matches!(self.document.get_key(dict, "Matrix"), Object::Null)
            || numbers_of("Matrix", 6);
        let resources = matches!(
            self.document.get_key(dict, "Resources"),
            Object::Null | Object::Dictionary(_)
        );
        // §8.11.3.3's `/OC` is asked at the `Do`, and §11.6.6's `/Group` is a group to composite:
        // neither is decided here, so a form stating either is read.
        matrix
            && numbers_of("BBox", 4)
            && resources
            && dict.get("OC").is_none()
            && dict.get("Group").is_none()
    }
}
