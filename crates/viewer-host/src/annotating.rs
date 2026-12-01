//! What a press on the page means while a person is putting an annotation on it: §12.5.6.6's free
//! text, drawn as a rectangle, and §12.5.6.15's file attachment, placed at a point.
//!
//! Both are gestures the core cannot see as such. `viewer_core::Edit::FreeText` takes the two
//! corners of a drag and `viewer_core::AttachHome::Page` a point, and between the key that arms the
//! gesture and the release that finishes it the presses belong to the gesture rather than to the
//! text selection. That is a state, and the two toolkit windows keep it here so that they keep it
//! alike (review 2392-Q08, ADR 4148); `quorra` keeps its own, because its editor is drawn on its own
//! page.
//!
//! **A press on a free text annotation this session added is the way back into it.**
//! `viewer_core::Query::FreeTextAt` answers only for one of those — a file's own free text is the
//! producer's object and `doc/todo/33`'s — so the press is taken for typing exactly where typing can
//! do something, and every other press goes to the page as before.

use pdf_syntax::ObjectId;
use viewer_core::{Answer, AttachHome, Command, Edit, PointerAction, Query, Viewer};

use crate::attaching::Chosen;

/// The colour a free text annotation's text is written in when a window creates one, as
/// `DeviceRGB` in Table 177's `/DA`.
///
/// **A choice**, and the same one the highlight's yellow is: `/DA` carries whatever a processor was
/// told and no clause states what to tell it. A dark red is what a note written on somebody else's
/// page is, and the three windows write with it alike.
pub const FREE_TEXT_INK: [f32; 3] = [0.7, 0.1, 0.1];

/// Where the gesture is.
#[derive(Debug, Default)]
pub struct Annotating {
    state: State,
}

/// The gesture's states.
#[derive(Debug, Default)]
enum State {
    /// No gesture: a press is the page's, unless it lands on a free text annotation to retype.
    #[default]
    Idle,
    /// `t` was pressed, and the next press is a corner of the rectangle.
    FreeTextArmed,
    /// The rectangle's first corner is down, and the release is its second.
    FreeTextFrom((f32, f32)),
    /// A file is chosen, and the next press is where its icon goes.
    Carrying(Box<Chosen>),
    /// A press was taken; the rest of its gesture goes nowhere until the release.
    Swallowing,
}

/// What the window does with a pointer event while [`Annotating`] holds it.
#[derive(Debug)]
pub enum Placed {
    /// Nothing is being placed: the event is the page's, as `viewer_core::Command::Pointer`.
    Page,
    /// The gesture took the event, and there is nothing to send.
    Taken,
    /// The rectangle is drawn: send `command`, then ask [`free_text_at`] at `middle` for the
    /// annotation it made, and put the editor up on it.
    FreeTextDrawn {
        /// `Edit::FreeText` with both corners.
        command: Command,
        /// A point inside the rectangle.
        middle: (f32, f32),
    },
    /// The file's icon is placed: send `command`, `Edit::Attach` at the press.
    Attached(Command),
    /// The press landed on a free text annotation this session added: put the editor up on it.
    Retype {
        /// The annotation, which `Edit::SetFreeText` names back.
        annotation: ObjectId,
        /// What it says now.
        text: String,
    },
}

impl Annotating {
    /// `t`: arm the free text rectangle, or put down whatever is armed.
    ///
    /// Answers the sentence the window says, since the mode changes nothing on the screen.
    pub fn toggle_free_text(&mut self) -> &'static str {
        match self.state {
            State::Idle | State::Swallowing => {
                self.state = State::FreeTextArmed;
                "drag out a rectangle for a free text annotation (ISO 32000-2 §12.5.6.6)"
            }
            State::Carrying(_) => {
                self.state = State::Idle;
                "not attaching that file after all"
            }
            State::FreeTextArmed | State::FreeTextFrom(_) => {
                self.state = State::Idle;
                "not drawing a free text annotation after all"
            }
        }
    }

    /// A file chosen for a page: the next press places its icon (§12.5.6.15).
    ///
    /// Replaces whatever was armed, because the person has just asked for this instead.
    pub fn carry(&mut self, chosen: Chosen) -> String {
        let said = format!(
            "press where {} goes on the page (ISO 32000-2 §12.5.6.15); `t` puts it down",
            chosen.name
        );
        self.state = State::Carrying(Box::new(chosen));
        said
    }

    /// Whether a gesture is armed, which is what a window shows in its pointer's shape.
    #[must_use]
    pub const fn is_armed(&self) -> bool {
        matches!(
            self.state,
            State::FreeTextArmed | State::FreeTextFrom(_) | State::Carrying(_)
        )
    }

    /// One pointer event at `at`, in device pixels of the viewport, before the page sees it.
    pub fn pointer(&mut self, viewer: &Viewer, at: (f32, f32), action: PointerAction) -> Placed {
        let pressed = matches!(action, PointerAction::Pressed);
        let released = matches!(action, PointerAction::Released);
        match std::mem::take(&mut self.state) {
            State::Idle if pressed => match free_text_at(viewer, at) {
                Some((annotation, text)) => {
                    self.state = State::Swallowing;
                    Placed::Retype { annotation, text }
                }
                None => Placed::Page,
            },
            State::Idle => Placed::Page,
            State::FreeTextArmed if pressed => {
                self.state = State::FreeTextFrom(at);
                Placed::Taken
            }
            // The mode ends with the release whether or not the rectangle has an area: the core
            // makes nothing of one that does not, and a mode left armed would seem stuck.
            State::FreeTextFrom(from) if released => Placed::FreeTextDrawn {
                command: Command::Edit(Edit::FreeText {
                    from,
                    to: at,
                    colour: FREE_TEXT_INK,
                }),
                middle: (f32::midpoint(from.0, at.0), f32::midpoint(from.1, at.1)),
            },
            State::Carrying(chosen) if pressed => {
                self.state = State::Swallowing;
                Placed::Attached(chosen.into_command(AttachHome::Page { at }))
            }
            State::Swallowing if released => Placed::Taken,
            kept => {
                self.state = kept;
                Placed::Taken
            }
        }
    }
}

/// §12.5.6.6's annotation this session added under `at`, and what it says now, or `None`.
#[must_use]
pub fn free_text_at(viewer: &Viewer, at: (f32, f32)) -> Option<(ObjectId, String)> {
    match viewer.query(Query::FreeTextAt { at }) {
        Answer::FreeText { annotation, text } => Some((annotation, text)),
        _ => None,
    }
}

/// What the window says where a rectangle made no annotation to type into.
pub const NO_FREE_TEXT: &str = "no free text annotation was made there: a rectangle with no area \
                                makes none, and a restriction the document asserts may be holding \
                                it (ISO 32000-2 §12.5.6.6)";

/// The edit that says what a free text annotation says.
#[must_use]
pub fn set_free_text(annotation: ObjectId, text: &str) -> Command {
    Command::Edit(Edit::SetFreeText {
        annotation,
        text: text.to_owned(),
    })
}
