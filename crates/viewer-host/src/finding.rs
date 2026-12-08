//! A search through the document: the command a find bar sends, and the sentence each step of it
//! says (ADR 5069).
//!
//! The search itself is `viewer-core`'s plan ([`viewer_core::Command::Find`]), a page at a time,
//! and it crosses a confined worker's pipe as any command does. What a window adds is a needle, a
//! direction and a sentence per [`viewer_core::Event::Searched`] — the same in every window, so it
//! is written here once rather than once per window, which is where two windows stop agreeing.

use viewer_core::{Command, Find, FindDirection, Found};

/// The command that starts a search for `needle`, or nothing where the needle is empty.
#[must_use]
pub fn start(needle: &str, backward: bool) -> Option<Command> {
    if needle.is_empty() {
        return None;
    }
    Some(Command::Find(Find::Start {
        needle: needle.to_owned(),
        direction: if backward {
            FindDirection::Backward
        } else {
            FindDirection::Forward
        },
    }))
}

/// What a step of the search for `needle` says: where it found the needle, that the document does
/// not hold it, or how many pages are left to read.
#[must_use]
pub fn searched(needle: &str, found: Option<&Found>, remaining: usize, wrapped: bool) -> String {
    match found {
        Some(found) => format!(
            "found {needle:?} on page {}{}",
            found.page.saturating_add(1),
            if wrapped { " (wrapped)" } else { "" }
        ),
        None if remaining == 0 => format!("{needle:?} is not in this document"),
        None => format!("searching for {needle:?}: {remaining} page(s) left"),
    }
}

#[cfg(test)]
mod tests {
    use viewer_core::{Command, Find, FindDirection, Found};

    use super::{searched, start};

    /// An empty needle starts nothing; a needle starts a search the way the bar points.
    #[test]
    fn a_needle_starts_a_search_and_an_empty_one_does_not() {
        assert!(start("", false).is_none());
        assert!(matches!(
            start("word", true),
            Some(Command::Find(Find::Start { needle, direction: FindDirection::Backward }))
                if needle == "word"
        ));
    }

    /// The three things a step can say, page numbers counted from one.
    #[test]
    fn each_step_says_where_it_is() {
        let found = Found {
            page: 2,
            range: (0, 4),
        };
        assert_eq!(
            searched("word", Some(&found), 0, true),
            "found \"word\" on page 3 (wrapped)"
        );
        assert_eq!(
            searched("word", None, 0, false),
            "\"word\" is not in this document"
        );
        assert_eq!(
            searched("word", None, 7, false),
            "searching for \"word\": 7 page(s) left"
        );
    }
}
