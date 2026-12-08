//! What the confined worker last answered, held on this side as the viewer the window asks
//! (ADR 5069).
//!
//! The window cannot ask the worker on GTK's thread — the pipe is the courier's, and GTK's thread
//! never waits on it (ADR 5005) — so the courier asks the questions a repaint and a copy need after
//! every batch, in the same exchange as the frame, and this holds the answers.
//! [`viewer_host::answering::Answering`] lends them back in `viewer-core`'s shapes, so
//! [`viewer_host::answering::marked`] and [`viewer_host::copying::copy_command`] read them exactly
//! as they read the in-process viewer.
//!
//! **The positional questions are asked at one point** (ADR 5101): `LinkAt`, `TextAt` and
//! `FieldAt` depend on where the pointer is, so no answer to them can be held ahead of time. The
//! window sends the pointer's last point with each batch, the courier asks the three about that
//! point after the batch's commands — which is when the in-process window asks them, after the
//! pointer's command — and they are answered here for that point only, as the find bar's places
//! are for its needle. Any other point is [`Answer::None`] until the next exchange.
//!
//! **The fields and the open popups are asked every exchange** (ADRs 5141, 5142), whole, as the
//! in-process window asks its viewer on every refresh: what the controls over the page and
//! §12.5.6.14's windows show is read from them.

use std::borrow::Cow;

use pdf_model::view::{FieldName, ShownValue};
use pdf_syntax::ObjectId;
use viewer_confined::{Confined, ConfinedError, Reply};
use viewer_core::{Answer, FormField, PopupWindow, Query, Selected};
use viewer_host::answering::Answering;

/// The answers that crossed with the last exchange.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Heard {
    /// [`Query::Selection`]: the text, in page content order, and its shapes.
    selected: Option<(String, Vec<[f32; 8]>)>,
    /// [`Query::Find`] of the needle the window held when the batch went out, and its answer.
    found: Option<(String, Vec<Vec<[f32; 8]>>)>,
    /// [`Query::Highlight`].
    highlighted: Vec<[f32; 8]>,
    /// [`Query::Focus`].
    focus: Option<(ObjectId, [f32; 8])>,
    /// The three positional questions, at the point the batch carried.
    pointed: Option<Pointed>,
    /// [`Query::Fields`]: the form fields with a widget on the page shown, which the window's
    /// controls are placed over (ADR 5141).
    fields: Vec<FormField>,
    /// [`Query::Popups`]: §12.5.6.14's windows open on the page shown (ADR 5142).
    popups: Vec<PopupWindow>,
    /// [`Query::SaveReadsTypingLanguage`]: whether a save now would state the language the person
    /// types in, asked only while the document holds an unsaved edit, since a save of an
    /// unedited document writes nothing a person typed (ADR 5167).
    save_reads_typing_language: bool,
    /// The four answers a panel of one answer is built from, asked only in a batch that wanted
    /// them (ADR 5189).
    panels: Option<Box<Panels>>,
}

/// §12.3.3's outline, §8.11.4.3's layers, §12.4.3's threads and §14.3.3's properties, owned as
/// they crossed, which `viewer_host::panel::rows` reads as the in-process viewer's own answers.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Panels {
    outline: pdf_model::outline::Outline,
    layers: Vec<viewer_core::Layer>,
    articles: Vec<pdf_model::article::Thread>,
    information: pdf_model::metadata::Information,
    metadata: Option<Result<pdf_model::xmp::Xmp, pdf_model::xmp::XmpError>>,
}

impl Panels {
    /// Asks the four questions.
    ///
    /// **Not every exchange**: a panel is chrome a person opens, and these answers change only
    /// when the document does or a layer is turned — so they are asked when the panel is shown
    /// and after a press on one of its rows, never in front of page one (`CLAUDE.md` principle 2's
    /// "nothing eager").
    fn ask(confined: &mut Confined) -> Result<Self, ConfinedError> {
        let outline = match confined.query(Query::Outline)? {
            Reply::Outline(outline) => outline,
            _ => pdf_model::outline::Outline::default(),
        };
        let layers = match confined.query(Query::Layers)? {
            Reply::Layers(layers) => layers,
            _ => Vec::new(),
        };
        let articles = match confined.query(Query::Articles)? {
            Reply::Articles(threads) => threads,
            _ => Vec::new(),
        };
        let (information, metadata) = match confined.query(Query::Properties)? {
            Reply::Properties {
                information,
                metadata,
            } => (*information, metadata),
            _ => (pdf_model::metadata::Information::default(), None),
        };
        Ok(Self {
            outline,
            layers,
            articles,
            information,
            metadata,
        })
    }
}

/// What the worker answered about one point of the viewport (ADR 5101).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Pointed {
    /// The point, in device pixels from the viewport's top-left corner.
    pub at: (f32, f32),
    /// [`Query::LinkAt`]: a §12.5.6.5 link would be followed by a press there.
    pub link: bool,
    /// [`Query::TextAt`]: a glyph of the page's text is there.
    pub text: bool,
    /// [`Query::FieldAt`]: the form field whose widget is there, and what it says now.
    pub field: Option<(FieldName, Option<ShownValue>)>,
}

impl Pointed {
    /// Asks `confined` the three questions about `at`.
    fn ask(confined: &mut Confined, at: (f32, f32)) -> Result<Self, ConfinedError> {
        let link = matches!(confined.query(Query::LinkAt(at))?, Reply::Link(true));
        let text = matches!(confined.query(Query::TextAt(at))?, Reply::OverText(true));
        let field = match confined.query(Query::FieldAt(at))? {
            Reply::Field {
                qualified,
                alternative,
                value,
            } => Some((
                FieldName {
                    qualified,
                    alternative,
                },
                value,
            )),
            _ => None,
        };
        Ok(Self {
            at,
            link,
            text,
            field,
        })
    }
}

impl Heard {
    /// Asks `confined` the questions the window reads between exchanges; `needle` is the find
    /// bar's, and an empty one is not asked about, and `point` is the pointer's last point over
    /// the pages, where it is over them. `dirty` is whether the document holds an unsaved edit,
    /// and `panels` whether the batch wanted the panels' answers.
    pub(crate) fn ask(
        confined: &mut Confined,
        needle: &str,
        point: Option<(f32, f32)>,
        dirty: bool,
        panels: bool,
    ) -> Result<Self, ConfinedError> {
        let selected = match confined.query(Query::Selection)? {
            Reply::Selected { text, quads } => Some((text, quads)),
            _ => None,
        };
        let found = if needle.is_empty() {
            None
        } else {
            match confined.query(Query::Find(needle))? {
                Reply::Found(occurrences) => Some((needle.to_owned(), occurrences)),
                _ => None,
            }
        };
        let highlighted = match confined.query(Query::Highlight)? {
            Reply::Highlighted(quads) => quads,
            _ => Vec::new(),
        };
        let focus = match confined.query(Query::Focus)? {
            Reply::Focus { object, quad } => Some((object, quad)),
            _ => None,
        };
        let pointed = point.map(|at| Pointed::ask(confined, at)).transpose()?;
        // Every exchange, as the in-process window asks its viewer on every refresh: a field's
        // value, a widget's place and a window's opening are each a command's consequence, and the
        // command may be any of them — a scroll moves widgets, a click opens a window.
        let fields = match confined.query(Query::Fields)? {
            Reply::Fields(fields) => fields,
            _ => Vec::new(),
        };
        let popups = match confined.query(Query::Popups)? {
            Reply::Popups(popups) => popups,
            _ => Vec::new(),
        };
        let save_reads_typing_language = dirty
            && matches!(
                confined.query(Query::SaveReadsTypingLanguage)?,
                Reply::SaveReadsTypingLanguage(true)
            );
        let panels = if panels {
            Some(Box::new(Panels::ask(confined)?))
        } else {
            None
        };
        Ok(Self {
            selected,
            found,
            highlighted,
            focus,
            pointed,
            fields,
            popups,
            save_reads_typing_language,
            panels,
        })
    }

    /// Whether this exchange carried the panels' answers.
    pub(crate) const fn has_panels(&self) -> bool {
        self.panels.is_some()
    }

    /// What the worker answered about the point the last batch carried, where it carried one.
    pub(crate) fn pointed(&self) -> Option<&Pointed> {
        self.pointed.as_ref()
    }

    /// The selected text, where anything is selected.
    #[cfg(test)]
    pub(crate) fn selected_text(&self) -> Option<&str> {
        self.selected.as_ref().map(|(text, _)| text.as_str())
    }
}

impl Answering for Heard {
    fn query(&self, query: Query<'_>) -> Answer<'_> {
        match query {
            Query::Selection => match &self.selected {
                Some((text, quads)) => Answer::Selected(Selected {
                    text: Cow::Borrowed(text),
                    quads: quads.clone(),
                }),
                None => Answer::None,
            },
            // Only the needle that was asked: a needle typed since is answered by the next batch,
            // and an answer about another needle would draw the wrong word's places.
            Query::Find(needle) => match &self.found {
                Some((asked, occurrences)) if asked == needle => Answer::Found(occurrences.clone()),
                _ => Answer::None,
            },
            Query::Highlight => Answer::Highlighted(self.highlighted.clone()),
            Query::Focus => match self.focus {
                Some((object, quad)) => Answer::Focus { object, quad },
                None => Answer::None,
            },
            // Only the point that was asked, for the needle's reason: an answer about another
            // point would put a link's cursor over a picture.
            Query::LinkAt(at) => match &self.pointed {
                Some(pointed) if pointed.at == at => Answer::Link(pointed.link),
                _ => Answer::None,
            },
            Query::TextAt(at) => match &self.pointed {
                Some(pointed) if pointed.at == at => Answer::OverText(pointed.text),
                _ => Answer::None,
            },
            Query::FieldAt(at) => match &self.pointed {
                Some(Pointed {
                    at: asked,
                    field: Some((name, value)),
                    ..
                }) if *asked == at => Answer::Field {
                    name: name.clone(),
                    value: value.clone(),
                },
                _ => Answer::None,
            },
            Query::Fields => Answer::Fields(self.fields.clone()),
            Query::Popups => Answer::Popups(self.popups.clone()),
            Query::SaveReadsTypingLanguage => {
                Answer::SaveReadsTypingLanguage(self.save_reads_typing_language)
            }
            Query::Outline => self.panels.as_ref().map_or(Answer::None, |panels| {
                Answer::Outline(panels.outline.clone())
            }),
            Query::Layers => self
                .panels
                .as_ref()
                .map_or(Answer::None, |panels| Answer::Layers(panels.layers.clone())),
            Query::Articles => self.panels.as_ref().map_or(Answer::None, |panels| {
                Answer::Articles(panels.articles.clone())
            }),
            Query::Properties => {
                self.panels
                    .as_ref()
                    .map_or(Answer::None, |panels| Answer::Properties {
                        information: panels.information.clone(),
                        metadata: panels.metadata.clone(),
                    })
            }
            _ => Answer::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use viewer_core::{Answer, Query};
    use viewer_host::answering::{Answering, marked};

    use super::{Heard, Pointed};

    const QUAD: [f32; 8] = [1.0, 1.0, 9.0, 1.0, 9.0, 5.0, 1.0, 5.0];

    /// The held answers read as the in-process viewer's would, and a needle the worker was not
    /// asked about has no places.
    #[test]
    fn held_answers_lend_back_as_the_viewer_s_own() {
        let heard = Heard {
            selected: Some(("Hello".to_owned(), vec![QUAD])),
            found: Some(("Hello".to_owned(), vec![vec![QUAD]])),
            highlighted: Vec::new(),
            focus: None,
            pointed: None,
            fields: Vec::new(),
            popups: Vec::new(),
            save_reads_typing_language: false,
            panels: None,
        };
        let Answer::Selected(selected) = heard.query(Query::Selection) else {
            panic!("a held selection is answered");
        };
        assert_eq!(
            (&*selected.text, selected.quads.as_slice()),
            ("Hello", &[QUAD][..])
        );
        assert_eq!(marked(&heard, "Hello").matches, vec![QUAD]);
        assert_eq!(marked(&heard, "Help").matches, Vec::<[f32; 8]>::new());
        assert!(matches!(
            Heard::default().query(Query::Selection),
            Answer::None
        ));
    }

    /// The positional answers are the point's that was asked, and no other point's: a pointer
    /// that has moved on since is answered by the next exchange, not by this one (ADR 5101).
    #[test]
    fn positional_answers_are_for_the_point_asked_only() {
        use pdf_model::view::{FieldName, QualifiedName};

        let name = FieldName {
            qualified: QualifiedName::root("name"),
            alternative: Some("Your name".to_owned()),
        };
        let heard = Heard {
            pointed: Some(Pointed {
                at: (10.0, 20.0),
                link: true,
                text: false,
                field: Some((name.clone(), None)),
            }),
            ..Heard::default()
        };
        assert!(matches!(
            heard.query(Query::LinkAt((10.0, 20.0))),
            Answer::Link(true)
        ));
        assert!(matches!(
            heard.query(Query::TextAt((10.0, 20.0))),
            Answer::OverText(false)
        ));
        assert_eq!(viewer_host::field_at(&heard, (10.0, 20.0)), Some(name));
        assert_eq!(
            viewer_host::Under::at(&heard, (10.0, 20.0)),
            viewer_host::Under::Link
        );
        for elsewhere in [
            Query::LinkAt((10.0, 21.0)),
            Query::TextAt((11.0, 20.0)),
            Query::FieldAt((0.0, 0.0)),
        ] {
            assert!(matches!(heard.query(elsewhere), Answer::None));
        }
        assert_eq!(
            viewer_host::Under::at(&heard, (11.0, 20.0)),
            viewer_host::Under::Nothing
        );
    }
}
