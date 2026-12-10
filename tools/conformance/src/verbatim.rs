//! Whether each quotation in a ledger note is the standard's words, read against the printed
//! standard as well as against its conversion.
//!
//! # Why a second reader of the same quotations
//!
//! [`crate::prose`]'s sweep reads the ledger's notes too, and it reports one shape: a quotation
//! that matches the standard for [`crate::prose::MIN_MATCH`] words and then diverges. Everything
//! else is `Unrelated` there, and that is where the misses rounds kept finding by hand live — a
//! sentence attributed to §7.4.7 that is §7.4.10's, a four-word quotation no clause contains, a
//! `"For"` quoted mid-sentence as `"for"`. Rereading the oldest settled rows, the rounds that
//! read them each wrote a script of their own in a scratchpad to find those, and each script was
//! the same four repairs retyped: hyphens, apostrophes, a bracketed letter whose case the writer
//! changed, and the page furniture that interrupts a sentence in the PDF. This module is that
//! script, kept (ADR 5837).
//!
//! # Two bodies of text, because each one loses something
//!
//! - **`doc/md/`** breaks words and drops content, which [`crate::prose`] documents.
//! - **The PDF in `doc/specs/`, through `pdftotext`**, holds every word but sets a running
//!   header, a footer and the distributor's licence line between the last line of one page and
//!   the first of the next. [`printed`] takes those lines out, so that a sentence that crosses a
//!   page is one sentence again.
//!
//! A quotation is verbatim where **either** body holds every one of its segments in order — never
//! a segment from one and the next from the other, which would let two extractions together vouch
//! for a sentence neither contains.
//!
//! # What is folded, and the one thing that is not
//!
//! Everything [`crate::prose::folded`] folds is folded here: layout, Markdown markup, quotation
//! marks and apostrophes of every shape, every dash (so a hyphen the PDF set at a line break and
//! the hyphen of a compound both come out), square brackets and mathematical alphanumerics — and a
//! table's cell walls, which `doc/md/` writes as `|` and the PDF does not print.
//!
//! **Case is not folded, except inside square brackets.** `CLAUDE.md`'s own convention for a
//! sentence quoted inside another one is `"[t]he implementation …"`: the bracket is the writer
//! saying *this letter is mine*. A letter outside brackets is a claim that the standard printed
//! it, so `"for"` where §9.6.5.1 prints `For` is [`Verdict::Case`] — words right, a mark missing.
//! The search itself is made over lowercased text, so a case miss is told apart from a word miss.

use std::path::Path;

use crate::{prose, quote};

/// How a body of the standard was extracted, for the report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// A Markdown conversion under `doc/md/`.
    Conversion,
    /// `pdftotext` over the printed PDF, with its page furniture taken out by [`printed`].
    Printed,
}

/// One extraction of the standard, indexed for a case-aware search.
#[derive(Debug)]
pub struct Body {
    /// Which extraction this is.
    source: Source,
    /// The text after [`quote::normalise`], which is what a finding prints.
    spaced: String,
    /// Every character [`prose::folded_char`] keeps, case kept.
    cased: String,
    /// [`Self::cased`] lowercased character by character, so that a byte offset into one is the
    /// same byte offset into the other.
    lower: String,
    /// For each byte of [`Self::cased`], the byte of [`Self::spaced`] it was folded from.
    origin: Vec<u32>,
}

/// One character as both sides of the comparison keep it: [`prose::folded_char`], and a table's
/// cell wall dropped as well.
///
/// `doc/md/` writes a table row as `| UseOutlines | Document outline visible |` and the printed
/// PDF sets the same cells side by side with nothing between them, so a note quoting a row of
/// Table 25 — the key, then its meaning — is the standard's words in one extraction only if the
/// wall is taken out of the other.
fn kept(character: char) -> Option<char> {
    prose::folded_char(character).filter(|folded| *folded != '|')
}

/// A character lowercased only where that keeps its length in bytes, so that [`Body::cased`] and
/// [`Body::lower`] stay aligned byte for byte.
///
/// The handful of characters whose lowercase is longer or is two characters (`İ` is the one the
/// standard could print) are left as they are: a quotation holding one is compared by case there,
/// which can only report a finding a person then reads, never hide one.
fn lowered(character: char) -> char {
    let mut lower = character.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(single), None) if single.len_utf8() == character.len_utf8() => single,
        _ => character,
    }
}

impl Body {
    /// Indexes one extraction.
    #[must_use]
    pub fn of(source: Source, text: &str) -> Self {
        let spaced = quote::normalise(text);
        let mut cased = String::with_capacity(spaced.len());
        let mut lower = String::with_capacity(spaced.len());
        let mut origin = Vec::with_capacity(spaced.len());
        for (at, character) in spaced.char_indices() {
            let Some(folded) = kept(character) else {
                continue;
            };
            cased.push(folded);
            lower.push(lowered(folded));
            origin.resize(cased.len(), u32::try_from(at).unwrap_or(u32::MAX));
        }
        Self {
            source,
            spaced,
            cased,
            lower,
            origin,
        }
    }

    /// Which extraction this is.
    #[must_use]
    pub fn source(&self) -> Source {
        self.source
    }

    /// The spaced text from folded byte `from` to folded byte `to`, widened by `past` folded
    /// bytes after it — what a person reads beside a finding.
    fn reading(&self, from: usize, to: usize, past: usize) -> String {
        let start = self.origin.get(from).map_or(0, |byte| *byte as usize);
        let end = self
            .origin
            .get(to.saturating_add(past))
            .map_or(self.spaced.len(), |byte| *byte as usize);
        let mut text = self
            .spaced
            .get(start..end.max(start))
            .unwrap_or_default()
            .trim()
            .to_owned();
        if past > 0 {
            text.push('\u{2026}');
        }
        text
    }

    /// Where `needle` first occurs at or after folded byte `from`, and whether some occurrence
    /// there agrees with it in case: `(at, cased)`, the first case-agreeing occurrence preferred.
    fn find(&self, needle: &Needle, from: usize) -> Option<(usize, bool)> {
        let mut first = None;
        let mut search = from;
        while let Some(found) = self
            .lower
            .get(search..)
            .and_then(|rest| rest.find(&needle.lower))
        {
            let at = search.saturating_add(found);
            if needle.agrees(self.cased.get(at..).unwrap_or_default()) {
                return Some((at, true));
            }
            first.get_or_insert(at);
            search = at.saturating_add(1);
            while search < self.lower.len() && !self.lower.is_char_boundary(search) {
                search = search.saturating_add(1);
            }
        }
        first.map(|at| (at, false))
    }
}

/// One segment of a quotation, folded the way a [`Body`] is, with the letters the writer
/// bracketed marked free to differ in case.
#[derive(Debug)]
struct Needle {
    /// The folded characters, each with whether it sat inside square brackets.
    marked: Vec<(char, bool)>,
    /// The same characters lowercased, as one string to search for.
    lower: String,
}

impl Needle {
    /// Folds one segment.
    fn of(segment: &str) -> Self {
        let mut marked = Vec::with_capacity(segment.len());
        let mut bracketed = false;
        for character in segment.chars() {
            match character {
                '[' => bracketed = true,
                ']' => bracketed = false,
                _ => {}
            }
            if let Some(folded) = kept(character) {
                marked.push((folded, bracketed));
            }
        }
        let lower = marked
            .iter()
            .map(|(character, _)| lowered(*character))
            .collect();
        Self { marked, lower }
    }

    /// Whether `text` begins with this needle letter for letter, a bracketed letter's case aside.
    fn agrees(&self, text: &str) -> bool {
        let mut printed = text.chars();
        self.marked.iter().all(|(written, free)| {
            printed.next().is_some_and(|printed| {
                printed == *written || (*free && lowered(printed) == lowered(*written))
            })
        })
    }
}

/// What the comparison concludes about one quotation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Every segment occurs, in order, letter for letter, in one body.
    Verbatim,
    /// Every segment occurs in order in one body, but a letter outside square brackets differs in
    /// case from what the standard printed.
    Case {
        /// The standard's own words where the first case-disagreeing segment matched.
        standard: String,
    },
    /// A segment matches the standard for at least [`prose::MIN_MATCH`] words and half its
    /// length, and then stops — ADR 0249's discriminator, which [`crate::prose`] uses too.
    Diverges {
        /// How many words of the segment matched.
        matched: usize,
        /// How many words the segment has.
        total: usize,
        /// The standard's words from the match on, past where the two part.
        standard: String,
    },
    /// No body holds it, and none holds enough of its longest missing segment to diverge: a
    /// quotation of something other than the standard, or of the standard's sense rather than its
    /// words.
    Absent,
}

/// The standard, as every extraction of it this comparison reads.
#[derive(Debug)]
pub struct Standard {
    /// The extractions, each searched on its own.
    bodies: Vec<Body>,
}

impl Standard {
    /// The standard as the given extractions.
    #[must_use]
    pub fn new(bodies: Vec<Body>) -> Self {
        Self { bodies }
    }

    /// The extractions read.
    #[must_use]
    pub fn bodies(&self) -> &[Body] {
        &self.bodies
    }

    /// Judges one quotation.
    #[must_use]
    pub fn judge(&self, quotation: &str) -> Verdict {
        let needles: Vec<Needle> = prose::segments(quotation)
            .iter()
            .map(|segment| Needle::of(segment))
            .filter(|needle| !needle.marked.is_empty())
            .collect();
        let mut case = None;
        for body in &self.bodies {
            match in_order(body, &needles) {
                Held::Exactly => return Verdict::Verbatim,
                Held::Case(standard) => {
                    case.get_or_insert(standard);
                }
                Held::No => {}
            }
        }
        if let Some(standard) = case {
            return Verdict::Case { standard };
        }
        self.divergence(quotation)
    }

    /// The longest missing segment's longest matching prefix, over every body.
    fn divergence(&self, quotation: &str) -> Verdict {
        let Some(segment) = prose::segments(quotation)
            .into_iter()
            .filter(|segment| {
                let needle = Needle::of(segment);
                !self
                    .bodies
                    .iter()
                    .any(|body| body.lower.contains(&needle.lower))
            })
            .max_by_key(|segment| segment.split_whitespace().count())
        else {
            // Every segment occurs somewhere, but no one body holds them in order.
            return Verdict::Absent;
        };
        let words: Vec<&str> = segment.split_whitespace().collect();
        let total = words.len();
        let mut best: Option<(usize, &Body, usize)> = None;
        for body in &self.bodies {
            // The longest prefix that occurs, by bisection: folding a prefix of the words gives a
            // prefix of the folded segment, so the predicate is monotone.
            let mut low = 0usize;
            let mut high = total;
            let mut at = 0usize;
            while low < high {
                let middle = low.saturating_add(high.saturating_sub(low).saturating_add(1) / 2);
                let needle = Needle::of(&words.get(..middle).unwrap_or_default().join(" "));
                match body.lower.find(&needle.lower) {
                    Some(found) => {
                        at = found;
                        low = middle;
                    }
                    None => high = middle.saturating_sub(1),
                }
            }
            if best.is_none_or(|(matched, _, _)| low > matched) {
                best = Some((low, body, at));
            }
        }
        match best {
            Some((matched, body, at))
                if matched >= prose::MIN_MATCH && matched.saturating_mul(2) >= total =>
            {
                let length = Needle::of(&words.get(..matched).unwrap_or_default().join(" "))
                    .lower
                    .len();
                Verdict::Diverges {
                    matched,
                    total,
                    standard: body.reading(at, at.saturating_add(length), length.clamp(60, 200)),
                }
            }
            _ => Verdict::Absent,
        }
    }
}

/// How one body holds a quotation's segments.
#[derive(Debug)]
enum Held {
    /// Not every segment, in order.
    No,
    /// Every segment in order, letter for letter.
    Exactly,
    /// Every segment in order, the first case-disagreeing one's words beside it.
    Case(String),
}

/// Whether `body` holds every needle in order, and in what case.
fn in_order(body: &Body, needles: &[Needle]) -> Held {
    let mut from = 0usize;
    let mut case = None;
    for needle in needles {
        let Some((at, cased)) = body.find(needle, from) else {
            return Held::No;
        };
        let end = at.saturating_add(needle.lower.len());
        if !cased && case.is_none() {
            case = Some(body.reading(at, end, 0));
        }
        from = end;
    }
    case.map_or(Held::Exactly, Held::Case)
}

/// The text `pdftotext` makes of the printed standard, with the furniture of each page removed.
///
/// A page of ISO 32000-2 ends with a footer (`© ISO 2020 – All rights reserved` and the page
/// number), carries the distributor's two licence lines, and opens with the running header
/// `ISO 32000-2:2020(E)`. All of them sit between the last words of one page and the first of
/// the next, so a quotation of a sentence that crosses a page could not be found until they are
/// gone; and the licence lines name the copy's purchaser, which a report has no business
/// printing. A line holding only a page number goes too: what it costs is a quotation whose
/// own text is a bare number on a line of its own, which `doc/md/` still holds.
#[must_use]
pub fn printed(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let line =
            line.trim_matches(|character: char| character.is_whitespace() || character == '\u{c}');
        let furniture = line.contains("All rights reserved")
            || line.contains("Sold by the PDF Association")
            || line.starts_with("Single user only")
            || line == "ISO 32000-2:2020(E)"
            || (!line.is_empty() && line.bytes().all(|byte| byte.is_ascii_digit()));
        if !furniture {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// Reads every Markdown conversion directly under `directory` as one [`Body`] each.
///
/// # Errors
///
/// [`prose::Error::Unreadable`] where the directory or a file cannot be read, and
/// [`prose::Error::NoConversion`] where it holds no `.md` file.
pub fn conversions(directory: &Path) -> Result<Vec<Body>, prose::Error> {
    let unreadable = |source| prose::Error::Unreadable {
        path: directory.to_owned(),
        source,
    };
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(directory).map_err(unreadable)? {
        let path = entry.map_err(unreadable)?.path();
        if path.extension().is_some_and(|extension| extension == "md") {
            paths.push(path);
        }
    }
    paths.sort();
    if paths.is_empty() {
        return Err(prose::Error::NoConversion {
            path: directory.to_owned(),
        });
    }
    let mut bodies = Vec::with_capacity(paths.len());
    for path in paths {
        let text = std::fs::read_to_string(&path).map_err(|source| prose::Error::Unreadable {
            path: path.clone(),
            source,
        })?;
        bodies.push(Body::of(Source::Conversion, &text));
    }
    Ok(bodies)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page of "standard" with what the printed PDF does to a sentence: a hyphen at a line
    /// break, a curly apostrophe, and a page's furniture in the middle of a sentence.
    const PRINTED: &str = "The filter’s output shall be implementation-\n\
        dependent when the stream is\n\
        © ISO 2020 – All rights reserved                31\n\
        \u{c}Sold by the PDF Association to Somebody | July 24, 2026 |\n\
        Single user only, copying and networking prohibited.\n\
        ISO 32000-2:2020(E)\n\
        damaged. For each segment, the decoder reads its header.\n";

    fn standard() -> Standard {
        Standard::new(vec![Body::of(Source::Printed, &printed(PRINTED))])
    }

    #[test]
    fn the_standards_own_words_across_a_page_and_a_line_break_are_verbatim() {
        let standard = standard();
        for quotation in [
            "The filter's output shall be implementation-dependent when the stream is damaged",
            "[t]he filter's output … the decoder reads its header",
            "[f]or each segment, the decoder reads",
        ] {
            assert_eq!(standard.judge(quotation), Verdict::Verbatim, "{quotation}");
        }
    }

    #[test]
    fn a_letter_whose_case_was_changed_without_brackets_is_a_case_finding() {
        assert!(matches!(
            standard().judge("for each segment, the decoder reads"),
            Verdict::Case { .. }
        ));
        assert!(matches!(
            standard().judge("The Filter's output shall be"),
            Verdict::Case { .. }
        ));
    }

    #[test]
    fn a_changed_word_diverges_and_a_sentence_of_our_own_is_absent() {
        assert!(matches!(
            standard().judge(
                "the filter's output shall be implementation-dependent when the file is damaged"
            ),
            Verdict::Diverges {
                matched: 8,
                total: 11,
                ..
            }
        ));
        assert_eq!(
            standard().judge("a requirement on the writer that this reader does not need"),
            Verdict::Absent
        );
    }

    #[test]
    fn a_table_row_quoted_across_its_cells_is_verbatim() {
        let standard = Standard::new(vec![Body::of(
            Source::Conversion,
            "| UseNone | Neither document outline nor thumbnail images visible |\n\
             | UseOutlines | Document outline visible |",
        )]);
        assert_eq!(
            standard.judge("UseOutlines Document outline visible"),
            Verdict::Verbatim
        );
    }

    #[test]
    fn elided_segments_out_of_order_are_not_verbatim() {
        assert_ne!(
            standard().judge("the decoder reads its header … [t]he filter's output shall be"),
            Verdict::Verbatim
        );
    }

    #[test]
    fn the_page_furniture_and_the_purchaser_never_reach_a_report() {
        let text = printed(PRINTED);
        assert!(!text.contains("Somebody"));
        assert!(!text.contains("All rights reserved"));
        assert!(!text.contains("ISO 32000-2:2020(E)"));
    }
}
