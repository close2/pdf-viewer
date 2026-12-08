//! What the confined worker last answered, held on this side as the viewer the window asks
//! (ADR 5069).
//!
//! The window cannot ask the worker on GTK's thread — the pipe is the courier's, and GTK's thread
//! never waits on it (ADR 5005) — so the courier asks the questions a repaint and a copy need after
//! every batch, in the same exchange as the frame, and this holds the answers.
//! [`viewer_host::answering::Answering`] lends them back in `viewer-core`'s shapes, so
//! [`viewer_host::answering::marked`] and [`viewer_host::copying::copy_command`] read them exactly
//! as they read the in-process viewer.

use std::borrow::Cow;

use pdf_syntax::ObjectId;
use viewer_confined::{Confined, ConfinedError, Reply};
use viewer_core::{Answer, Query, Selected};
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
}

impl Heard {
    /// Asks `confined` the questions the window reads between exchanges; `needle` is the find
    /// bar's, and an empty one is not asked about.
    pub(crate) fn ask(confined: &mut Confined, needle: &str) -> Result<Self, ConfinedError> {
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
        Ok(Self {
            selected,
            found,
            highlighted,
            focus,
        })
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
            _ => Answer::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use viewer_core::{Answer, Query};
    use viewer_host::answering::{Answering, marked};

    use super::Heard;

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
}
