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
//!   nothing — no mark, no text, no report entry — wherever it is invoked, and is not read. One
//!   whose reading leaves besides a report the file earns the same way at every invocation is
//!   read once a page to say it and not again ([`Reading::ReadOnce`], ADR 4103).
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
//! # Which reports a form decided once may leave
//!
//! A report is a statement about the file, and the page's report and repair log are sets, so a
//! report said at one invocation is said for every invocation that would say it again. What makes
//! a report safe to say once is that it would be said again: that it depends on the form's bytes
//! and on what names it, and on nothing the invocation brings. Three kinds are, and are admitted
//! (ADR 4103):
//!
//! - a `Do` whose name the resources do not define, or define as something other than a stream
//!   (Table 86's operand, which `draw_xobject` reports whatever the state, since a form decided
//!   here opens no marked content and states no `/OC` that could hide it);
//! - a reached form whose `/Matrix` or `/BBox` is not the numbers Table 93 asks for, or whose
//!   `/Resources` is not a dictionary — a repair logged at the content that invoked it;
//! - a keyword Table 50 does not list, which §7.8.2 makes an error outside a compatibility section,
//!   and a compatibility section is the stream's own (`BX` and `EX` are not admitted here).
//!
//! The reports that do depend on the invocation are left to the reading: the nesting past
//! [`MAX_FORM_DEPTH`], which depends on where the form is invoked and is answered by
//! [`Answer::Yes`]'s depth; `Text`'s count of operations shown with no font, which counts
//! invocations (and text is read anyway); and a marked-content sequence's record that a refusal
//! happened inside it, which belongs to the sequence that invokes the form — so a form not read
//! raises in the sequence what its one reading raised.
//!
//! What either answer misses is a form that is read: the price of a missed answer is time, and the
//! time a hostile file can spend that way is the reader's to stop (ADR 1809, ADR 4077).

use std::collections::HashMap;
use std::sync::Arc;

use pdf_syntax::{Dictionary, Name, Object, ObjectId, Stream};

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
    ///
    /// `reports` is whether a reading leaves a report the file earns the same way at every
    /// invocation (ADR 4103) — the module's three kinds, here or in a form below.
    Yes { below: usize, reports: bool },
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

/// The form a `Do` names, as the page's reports of its one reading know it: the stream's address and
/// the page resources' address, as [`FormVerdicts`] keys them, and the object the `Do` reached it
/// through, which is the content site the reading's own `Do`s log at.
type SaidKey = (usize, usize, Option<ObjectId>);

/// What a `Do` does with a form's content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Reading {
    /// Read it, as every form not decided here is read.
    Read,
    /// Leave it unread: it leaves nothing, or nothing this page does not hold already.
    Unread,
    /// Read it this once: it leaves reports the file earns at every invocation and nothing else,
    /// and this page holds none of them yet. [`Interpreter::said`] records the reading.
    ReadOnce(SaidKey),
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
    /// The forms read once for their reports (ADR 4103), each with how many notes its reading
    /// raised. No stream is held here: a key is in this table only once [`Self::markless`] holds
    /// its stream and its resources under the same two addresses.
    said: HashMap<SaidKey, usize>,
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
    /// Whether a reading leaves a report the file earns at every invocation (ADR 4103).
    reports: bool,
}

impl Interpreter<'_> {
    /// Whether the content of `stream`, a form whose `Do` has read its dictionary and which the
    /// `Do` reached through `named`, is read at the current depth.
    ///
    /// Unread where it leaves nothing in any state it is invoked in (ADR 4075), or where it leaves
    /// besides only reports the file earns at every invocation and this page has read it once
    /// already, in which case the notes its reading raised are raised again for the sequence that
    /// encloses this `Do` (ADR 4103).
    ///
    /// Always read wherever a ledger is kept: a ledger asks for every lookup every route makes,
    /// and a form not read makes none (ADR 1055).
    pub(super) fn form_reading(
        &mut self,
        stream: &Arc<Stream>,
        named: Option<ObjectId>,
    ) -> Reading {
        if self.ledger.is_some() {
            return Reading::Read;
        }
        match self.decide(Question::Markless, stream, 0) {
            // The form's own content is read at `self.nesting`, and the deepest form below it one
            // level per form further down; `run` reports a reading at `MAX_FORM_DEPTH`.
            Answer::Yes { below, .. } if self.nesting.saturating_add(below) >= MAX_FORM_DEPTH => {
                Reading::Read
            }
            Answer::Yes { reports: false, .. } => Reading::Unread,
            Answer::Yes { reports: true, .. } => {
                let key = (
                    Arc::as_ptr(stream) as usize,
                    Arc::as_ptr(&self.page_resources) as usize,
                    named,
                );
                match self.forms.said.get(&key) {
                    Some(&raised) => {
                        self.notes_raised = self.notes_raised.saturating_add(raised);
                        Reading::Unread
                    }
                    None => Reading::ReadOnce(key),
                }
            }
            Answer::No | Answer::Deciding => Reading::Read,
        }
    }

    /// Records that the form [`Reading::ReadOnce`] named was read, raising `raised` notes: every
    /// later invocation on this page is left unread.
    pub(super) fn said(&mut self, key: SaidKey, raised: usize) {
        self.forms.said.insert(key, raised);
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
                // A keyword Table 50 does not list is §7.8.2's error, reported where no `BX` of
                // the stream's own is open — and none is, since `BX` is not admitted — and the
                // interpreter drops it with its operands: a report the file earns at every reading.
                Step::Unknown(_) if question == Question::Markless => {
                    scan.reports = true;
                    pending.clear();
                }
                // One unknown where only marks are asked about, one inside an array, or one operand
                // too many: each is a report where the stream is read.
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
            Answer::Yes {
                below: scan.below,
                reports: scan.reports,
            }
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
        // A name the resources do not define, or define as no stream, is Table 86's operand
        // missing, which `draw_xobject` reports in every state a form decided here is read in.
        let markless = question == Question::Markless;
        let Some(entry) = self.resource_entry_quietly(resources, name) else {
            scan.reports |= markless;
            return markless;
        };
        let object = self.document.resolve(&entry);
        let Some(stream) = object.as_stream().cloned() else {
            scan.reports |= markless;
            return markless;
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
                let read =
                    unclaimed && dict.get("StructParents").is_none() && dict.get("Ref").is_none();
                let repaired = match question {
                    Question::Markless => self.dictionary_repairs(dict),
                    Question::MarksOnly => Some(false),
                };
                let Some(repaired) = repaired.filter(|_| read) else {
                    return false;
                };
                match self.decide(question, &stream, depth.saturating_add(1)) {
                    Answer::Yes { below, reports } => {
                        scan.below = scan.below.max(below.saturating_add(1));
                        scan.reports |= reports || repaired;
                        true
                    }
                    Answer::No | Answer::Deciding => false,
                }
            }
            _ => false,
        }
    }

    /// Whether a form's `Do` reads its dictionary with a repair, where it reads it with nothing else
    /// of its own: the entries `draw_xobject` and `draw_shown_xobject` read before the content,
    /// each as they read it. `None` where the dictionary states an entry whose effect is not
    /// decided here.
    ///
    /// A `/Matrix` or a `/BBox` that is not Table 93's numbers, and a `/Resources` that is not a
    /// dictionary, are each read as far as they go and logged at the content that invoked the form
    /// (ADR 4103): the same content, and so the same log entry, at every invocation.
    fn dictionary_repairs(&self, dict: &Dictionary) -> Option<bool> {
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
        (dict.get("OC").is_none() && dict.get("Group").is_none())
            .then(|| !(matrix && numbers_of("BBox", 4) && resources))
    }
}
