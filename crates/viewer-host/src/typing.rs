//! The language a reader types in, for the text a save writes from what they typed.
//!
//! ISO 14289-1 section 7.2: "Natural language shall be declared as discussed in ISO 32000-1:2008,
//! 14.9.2", and "\[c]hanges in natural language shall be declared". A note a person types into a
//! document claiming the part is filed under an element of its own, and that element states the
//! language as ISO 32000-2 §14.9.2.2's `/Lang` where what it inherits says another or none (ADR
//! 4941). The core knows nothing of the person, so the language is a host's statement,
//! [`viewer_core::Command::TypingLanguage`], and this module is where every window decides it.
//!
//! # Where the language comes from
//!
//! **The reader's own word first**: [`TYPING_LANGUAGE`] on the command line, or the C ABI's
//! `quorra_typing_language`, states a tag or, given the empty text, states none at all.
//!
//! **Otherwise what the platform says text is entered in** ([`platform`]): POSIX's `LC_CTYPE`
//! category, which is the locale an input method is chosen by and the character classes text is
//! typed in, read in the order POSIX gives it — `LC_ALL`, then `LC_CTYPE`, then `LANG`. Never
//! `LC_MESSAGES`, which is the language the menus are shown in: ADR 4603's reason that a menu's
//! language says nothing about what a person typed holds for that category, and this reading is
//! of the other (ADR 4957). A locale of `C` or `POSIX` names no language, and a platform that sets
//! none of the three — Windows, whose input language is its keyboard layout's — states none here;
//! its host states one through the C ABI.
//!
//! # When it is read
//!
//! **On the way to a save, and never at launch.** [`Typing::before`] answers the command for
//! [`viewer_core::Command::Save`] alone, as `crate::modification::before` answers the clock, and
//! [`platform`] reads the environment the first time it is asked and keeps what it read for the
//! process's life. A window that never saves never reads it, and the launch path sends nothing
//! (`CLAUDE.md` principle 2).

use std::sync::OnceLock;

use pdf_model::view::LanguageTag;
use viewer_core::Command;

/// The word a reader types to state the language they type in: a BCP 47 tag
/// ([`LanguageTag::stated`]), or the empty text to state none and keep the platform's unread.
/// Its value reaches the save as [`viewer_core::Command::TypingLanguage`]. ADR 4957.
pub const TYPING_LANGUAGE: &str = "--typing-language";

/// Where a window's typing language comes from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Typing {
    /// Nothing was said: what [`platform`] reads, the first time a save asks.
    #[default]
    Platform,
    /// The reader stated it — a tag, or `None` for no language at all.
    Stated(Option<LanguageTag>),
}

impl Typing {
    /// The value after [`TYPING_LANGUAGE`].
    ///
    /// # Errors
    ///
    /// The value is not a language tag's shape: the sentence that refuses the word.
    pub fn word(value: &str) -> Result<Self, String> {
        LanguageTag::stated(value)
            .map(Self::Stated)
            .map_err(|refused| format!("{TYPING_LANGUAGE} {value:?}: {refused}"))
    }

    /// The value after [`TYPING_LANGUAGE`] on a command line, where one follows it.
    ///
    /// # Errors
    ///
    /// No value follows, or it is not a language tag's shape: the sentence that refuses the word.
    pub fn after<W: Into<std::ffi::OsString>>(value: Option<W>) -> Result<Self, String> {
        let value = value
            .map(|value| value.into().to_string_lossy().into_owned())
            .ok_or_else(|| {
                format!("{TYPING_LANGUAGE} wants a language tag, or the empty text for none")
            })?;
        Self::word(&value)
    }

    /// The language this states, reading the platform's where nothing else was said.
    #[must_use]
    pub fn language(&self) -> Option<LanguageTag> {
        match self {
            Self::Platform => platform().cloned(),
            Self::Stated(language) => language.clone(),
        }
    }

    /// The command a host runs *before* one a person gave, where the language is what that one
    /// writes: [`viewer_core::Command::TypingLanguage`] before [`viewer_core::Command::Save`], and
    /// nothing before any other command.
    ///
    /// Sent before every save rather than once, so that a document opened later, a viewer on the
    /// opening thread and a preference changed in between all hear the same answer — a save is
    /// rare, and the platform's reading is kept after the first.
    #[must_use]
    pub fn before(&self, command: &Command) -> Option<Command> {
        matches!(command, Command::Save).then(|| Command::TypingLanguage(self.language()))
    }
}

/// What this machine's platform says text is entered in, read from the environment the first
/// time it is asked ([`from_locale`] over POSIX's order for the `LC_CTYPE` category).
#[must_use]
pub fn platform() -> Option<&'static LanguageTag> {
    static READ: OnceLock<Option<LanguageTag>> = OnceLock::new();
    READ.get_or_init(|| {
        ["LC_ALL", "LC_CTYPE", "LANG"]
            .into_iter()
            .filter_map(|name| std::env::var(name).ok())
            .find(|value| !value.is_empty())
            .and_then(|value| from_locale(&value))
    })
    .as_ref()
}

/// The language a POSIX locale name states, as a BCP 47 tag: `language[_territory][.codeset]
/// [@modifier]`, the language and territory joined by a hyphen, the codeset and the modifier
/// dropped. `None` for `C` and `POSIX`, which name no language, and for a name that does not make
/// a tag's shape.
///
/// **The modifier is dropped, and that is a choice.** BCP 47 writes a script where some modifiers
/// name one (`sr_RS@latin` is `sr-Latn-RS`) and nothing where others do not (`de_DE@euro` names a
/// currency); no clause maps the one vocabulary onto the other, and the language and territory are
/// what §14.9.2.2's tag is read for.
#[must_use]
pub fn from_locale(name: &str) -> Option<LanguageTag> {
    let name = name.split(['.', '@']).next().unwrap_or_default();
    if name == "C" || name == "POSIX" {
        return None;
    }
    LanguageTag::stated(&name.replace('_', "-")).ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A locale's language and territory are the tag; its codeset and modifier are not, and the
    /// locales that name no language state none.
    #[test]
    fn a_locale_names_its_language_and_territory() {
        let tag = |name: &str| from_locale(name).map(|tag| tag.as_str().to_owned());
        assert_eq!(tag("de_AT.UTF-8").as_deref(), Some("de-AT"));
        assert_eq!(tag("fr").as_deref(), Some("fr"));
        assert_eq!(tag("sr_RS@latin").as_deref(), Some("sr-RS"));
        assert_eq!(tag("C.UTF-8"), None);
        assert_eq!(tag("POSIX"), None);
        assert_eq!(tag(""), None);
        assert_eq!(tag("not a locale"), None);
    }

    /// The reader's word is the language a save hears, and only a save hears it; the empty word
    /// states none, and a word of the wrong shape is refused by name.
    #[test]
    fn the_word_states_the_language_a_save_hears() {
        let typing = Typing::word("en-GB").expect("a tag");
        assert!(matches!(
            typing.before(&Command::Save),
            Some(Command::TypingLanguage(Some(tag))) if tag.as_str() == "en-GB"
        ));
        assert!(
            typing
                .before(&Command::Close(viewer_core::DocumentId(1)))
                .is_none()
        );
        assert!(matches!(
            Typing::word("").expect("none").before(&Command::Save),
            Some(Command::TypingLanguage(None))
        ));
        let refused = Typing::word("en GB").expect_err("not a tag");
        assert!(refused.contains(TYPING_LANGUAGE), "{refused}");
    }
}
