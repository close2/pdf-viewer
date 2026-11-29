//! What a host does with a worker's words and a worker's bytes before it shows or believes them.
//!
//! A confined worker reads a document nobody vouched for, so every host reads what comes back as
//! a compromised worker's (RFC 0015 section 4.7, review 2339's U07, review 2385). Two of the
//! things that come back are not checked by any protocol's decoder, because no decoder can know
//! where they go next, and they are here once rather than in each host:
//!
//! - **A sentence that reaches a terminal or a window title** — a refusal, a dying worker's last
//!   words, a script's alert. [`sentence`] and [`said`] write every character of [`ESCAPED`]'s set
//!   as its escape and cut the whole at a bound the caller names, so no worker and no document
//!   writes an escape sequence to the reader's terminal or reorders what it shows (ADR 4040).
//! - **An update a worker computed of the document it was given.** ISO 32000-2 §7.5.6 makes an
//!   incremental update an append, and [`appended`] checks that the bytes begin with the
//!   document's own, byte for byte and **without reading either as a PDF** — so the check stays on
//!   the host's side of the line the worker exists to hold (ADR 4039).

use std::borrow::Cow;
use std::ops::Range;

/// The character set [`sentence`] and [`said`] escape: every character of general category `Cc`
/// (C0, DEL and C1, which hold every escape sequence's introducer) and every character of the
/// `Bidi_Control` property of Unicode Standard Annex #9 — U+061C, U+200E, U+200F, U+202A to
/// U+202E and U+2066 to U+2069 — which reorder what a terminal or a status line shows around them
/// without being controls in the `Cc` sense.
#[must_use]
pub fn escaped(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
        )
}

/// The bound a host puts on a worker's sentence where it has no narrower one, in bytes: a
/// sentence a person reads is a line or two, and four kilobytes is far past both (the bound
/// RFC 0015 section 4.7 gave the media worker's refusals).
pub const SENTENCE_BYTES: usize = 4096;

/// The one-line description of [`escaped`]'s set, for a doc comment or a sentence that needs it.
pub const ESCAPED: &str = "general category Cc and Unicode's Bidi_Control characters";

/// A worker's bytes as a sentence a host may show: read as UTF-8 with every malformed sequence
/// replaced, then [`said`].
#[must_use]
pub fn sentence(payload: &[u8], bound: usize) -> String {
    said(&String::from_utf8_lossy(payload), bound)
}

/// `text` with every [`escaped`] character written as its Rust escape (`\u{1b}`), cut on a
/// character boundary so that the result is at most `bound` bytes; a cut sentence ends `…`.
///
/// An escape is never split: a character whose escape does not fit ends the sentence there.
#[must_use]
pub fn said(text: &str, bound: usize) -> String {
    const CUT: &str = "…";
    let mut out = String::with_capacity(text.len().min(bound));
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        let mut buffer = [0; 4];
        let escape;
        let piece: &str = if escaped(character) {
            escape = character.escape_default().to_string();
            &escape
        } else {
            character.encode_utf8(&mut buffer)
        };
        // The mark of a cut must fit as well, unless this is the last character.
        let reserve = if characters.peek().is_some() {
            CUT.len()
        } else {
            0
        };
        let room = bound.saturating_sub(out.len());
        if piece.len().saturating_add(reserve) > room {
            if CUT.len() <= room {
                out.push_str(CUT);
            }
            break;
        }
        out.push_str(piece);
    }
    out
}

/// A worker's text that is a run of lines rather than a sentence — a log, or a verb's output —
/// with every [`escaped`] character but the line feed and the tab written as its escape. No bound
/// here: the caller's frame is one, and a verb's output is as long as the verb makes it.
#[must_use]
pub fn lines(payload: &[u8]) -> String {
    String::from_utf8_lossy(payload)
        .split_inclusive('\n')
        .map(|line| {
            let (body, end) = line
                .strip_suffix('\n')
                .map_or((line, ""), |body| (body, "\n"));
            let shown: String = body
                .split('\t')
                .map(|cell| said(cell, usize::MAX))
                .collect::<Vec<_>>()
                .join("\t");
            shown + end
        })
        .collect()
}

/// Why a worker's update is not an append of the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotAppended {
    /// The update is shorter than the document, so it cannot hold it.
    Shorter,
    /// The update differs from the document inside the document's own bytes.
    Differs,
}

impl std::fmt::Display for NotAppended {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let detail = match self {
            Self::Shorter => "it is shorter than the file",
            Self::Differs => "they differ inside the file's own bytes",
        };
        write!(
            f,
            "the update the worker computed does not have the document as its prefix ({detail}), \
             and §7.5.6 makes an update \"appended to the end of the file, leaving its original \
             contents intact\""
        )
    }
}

/// Whether `update` begins with the `length` bytes `read` answers for the document, compared a
/// window at a time so that a large document is never held twice.
///
/// ISO 32000-2 §7.5.6:
///
/// > When updating a PDF file incrementally, changes shall be appended to the end of the file,
/// > leaving its original contents intact.
///
/// # Errors
///
/// [`NotAppended`], where the update is shorter than the document or differs inside it.
pub fn appended<'a>(
    length: usize,
    mut read: impl FnMut(Range<usize>) -> Cow<'a, [u8]>,
    update: &[u8],
) -> Result<(), NotAppended> {
    /// How much is compared at a time.
    const WINDOW: usize = 1 << 16;

    if update.len() < length {
        return Err(NotAppended::Shorter);
    }
    let mut at = 0;
    while at < length {
        let end = at.saturating_add(WINDOW).min(length);
        let window = read(at..end);
        if update.get(at..end) != Some(window.as_ref()) {
            return Err(NotAppended::Differs);
        }
        at = end;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review 2385's W02 and W07: an escape sequence's introducer, the bell that ends an OSC, a C1
    /// control and a right-to-left override all reach the sentence as their escapes.
    #[test]
    fn controls_and_bidi_formatting_are_written_as_escapes() {
        let shown = sentence(
            b"a\x1b]52;c;aGk=\x07b\xc2\x9bc\xe2\x80\xaed\xe2\x81\xa6e",
            4096,
        );
        assert!(
            !shown.chars().any(escaped),
            "no escaped character survives: {shown:?}"
        );
        assert_eq!(
            shown,
            "a\\u{1b}]52;c;aGk=\\u{7}b\\u{9b}c\\u{202e}d\\u{2066}e"
        );
    }

    #[test]
    fn lines_keep_their_line_feeds_and_tabs_and_lose_the_rest() {
        assert_eq!(
            lines(b"one\tcell\x1b]0;t\x07\ntwo\r\n"),
            "one\tcell\\u{1b}]0;t\\u{7}\ntwo\\r\n"
        );
    }

    #[test]
    fn a_sentence_is_cut_at_its_bound_and_says_so() {
        let shown = sentence(&vec![b'x'; 1 << 20], 64);
        assert!(shown.len() <= 64, "{} bytes", shown.len());
        assert!(shown.ends_with('…'));
        assert_eq!(said("short", 64), "short");
        let escapes = sentence(&[0x1b; 100], 20);
        assert!(escapes.len() <= 20 && escapes.ends_with('…'), "{escapes:?}");
    }

    #[test]
    fn an_update_must_begin_with_the_document() {
        let document = b"%PDF-1.7 original";
        let read = |range: Range<usize>| Cow::Borrowed(&document[range]);
        assert_eq!(
            appended(document.len(), read, b"%PDF-1.7 original\nmore"),
            Ok(())
        );
        assert_eq!(
            appended(document.len(), read, b"%PDF-1.7 origin"),
            Err(NotAppended::Shorter)
        );
        assert_eq!(
            appended(document.len(), read, b"%PDF-1.7 ORIGINAL and more"),
            Err(NotAppended::Differs)
        );
    }
}
