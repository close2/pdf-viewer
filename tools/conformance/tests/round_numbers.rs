//! No comment in the tree's Rust, C and C++ sources, and no line of `doc/running-the-viewer.md`, names a
//! round by its number.
//!
//! Not a conformance question; it lives here for `state_sections.rs`'s reason — this is the crate
//! whose gates read the repository's own files rather than a PDF.
//!
//! # What it guards
//!
//! `CLAUDE.md`'s comment rule ("Where knowledge lives") says a comment carries the current reason
//! and the ADR that argued it, never the round that changed it (ADR 1023). `CLAUDE.md`'s grep and
//! `spelled_ordinals.rs` hold the spelled ordinal and the capitalised `Session` form, and the
//! tree's own spelling of a round's history is neither: it is the word `round` followed by the
//! session's digits, as a parenthesis after a finding or as the subject of "measured" (ADR 1680
//! section 4). This sweep names every comment line that holds it — the word `round` or `rounds`,
//! in either case, at the start of a word, then whitespace, then three or four digits that end a
//! word. The whitespace may be a line break inside one comment, because a wrapped paragraph puts
//! the word at the end of one line and the number at the start of the next, and the tree had two
//! sites of exactly that shape when the sweep was written.
//!
//! # What it reads
//!
//! The source is lexed, not grepped, because the rule is about comments and a grep cannot tell a
//! comment from a string: `test-support/comment_text.rs` is the reader, shared with
//! `retired_sentences.rs`, and its module comment says what it reads as a comment in Rust, C and
//! C++. `doc/running-the-viewer.md` is prose throughout, so every character of it is read; it is
//! the document a person opens to run the programs, and a sentence there that dates a feature by
//! its round is the history the rule keeps out of what a reader meets first.
//!
//! # The held list
//!
//! A site in a file another round owns while this sweep lands stays for that file's owner, one
//! crate per round as ADR 1023 section 5 asks. Each is held by its count, with `==`, so a fall is
//! written down rather than banked (ADR 1637) and a file not on the list fails at its first site.
//! The list may only shrink: an entry whose count reaches zero leaves it.

#![expect(
    clippy::expect_used,
    clippy::print_stdout,
    reason = "test code: a gate that cannot read its own repository has not found a defect, and \
              reporting that as one would be worse than stopping"
)]

use std::fs;
use std::path::Path;

#[path = "../test-support/comment_text.rs"]
mod comment_text;

use comment_text::{Dialect, ROOTS, comment_text, is_identifier, repository_root, sources_under};

/// The files whose sites are their owners' to rewrite, with the count of comment lines each holds.
const HELD: [(&str, usize); 0] = [];

/// The documents read as prose, every character of them, relative to the repository root.
const PROSE: [&str; 1] = ["doc/running-the-viewer.md"];

/// Every character of `source` as prose, each with its line, the line breaks joined by a space.
fn prose_text(source: &str) -> Vec<Option<(char, usize)>> {
    let mut found = Vec::new();
    for (index, line) in source.lines().enumerate() {
        let number = index.saturating_add(1);
        found.push(Some((' ', number)));
        found.extend(line.chars().map(|character| Some((character, number))));
    }
    found
}

/// The lines of `source`, a Rust source, on which a comment names a round by number, in order and
/// each once.
fn round_numbers(source: &str) -> Vec<usize> {
    round_numbers_in(&comment_text(source, Dialect::Rust))
}

/// The lines `path` names a round by number on, read as its extension or as prose.
fn sites(path: &Path, source: &str) -> Vec<usize> {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("rs") => round_numbers(source),
        Some("c" | "h") => round_numbers_in(&comment_text(source, Dialect::C)),
        Some("cpp") => round_numbers_in(&comment_text(source, Dialect::Cpp)),
        _ => round_numbers_in(&prose_text(source)),
    }
}

/// The lines of `text` on which it names a round by number, in order and each once.
fn round_numbers_in(text: &[Option<(char, usize)>]) -> Vec<usize> {
    let character = |index: usize| -> Option<char> {
        text.get(index)
            .copied()
            .flatten()
            .map(|(character, _)| character.to_ascii_lowercase())
    };
    let mut lines: Vec<usize> = Vec::new();
    for (start, entry) in text.iter().enumerate() {
        let Some((_, line)) = entry else { continue };
        let starts_a_word = start
            .checked_sub(1)
            .and_then(character)
            .is_none_or(|previous| !is_identifier(previous));
        let word = "round"
            .chars()
            .enumerate()
            .all(|(offset, expected)| character(start.saturating_add(offset)) == Some(expected));
        if !starts_a_word || !word {
            continue;
        }
        let mut cursor = start.saturating_add(5);
        if character(cursor) == Some('s') {
            cursor = cursor.saturating_add(1);
        }
        let space_starts = cursor;
        while character(cursor).is_some_and(char::is_whitespace) {
            cursor = cursor.saturating_add(1);
        }
        let digits_start = cursor;
        while character(cursor).is_some_and(|digit| digit.is_ascii_digit()) {
            cursor = cursor.saturating_add(1);
        }
        let digits = cursor.saturating_sub(digits_start);
        let ends_a_word = character(cursor).is_none_or(|after| !is_identifier(after));
        if digits_start > space_starts
            && (3..=4).contains(&digits)
            && ends_a_word
            && lines.last() != Some(line)
        {
            lines.push(*line);
        }
    }
    lines
}

#[test]
fn the_reader_is_the_shape_it_states() {
    let planted = r##"fn planted<'a>(x: &'a str) -> char { // measured in round 911
    /// Round 908 stopped it there.
    // the subtraction is the
    // rounds
    // 935 and 938 made
    let title = "round 909 wrote this"; let raw = r#"round 101 "quoted" again"#;
    let bytes = b"round 102"; let quote = '"'; let tick = '\''; // round 1405's runs
    /* outer /* inner */ still a comment, round 923 */ let after = 1;
    // around 300 times, round 12, round 12345, rounding 400
    let r#type = 1; // RFC 0008 round 1371's shape
    // the end of the round
    let code = 1;
    // 902 is a number on a comment after code
}"##;
    assert_eq!(
        round_numbers(planted),
        [1, 2, 4, 7, 8, 10],
        "the reader is not the shape it states"
    );
}

#[test]
fn a_c_source_is_read_in_c_s_terms() {
    let planted = r#"/* measured in round 911 */
// round 912 in a line comment
const char *title = "round 909 wrote this"; char quote = '"';
/* outer /* not nested */ int width = 1; // round 913
#define round 915
/* the end of the round
 * 914, wrapped onto a decorated line */
int r = 1; const char *raw = r"round 916";
"#;
    assert_eq!(
        sites(Path::new("planted.c"), planted),
        [1, 2, 4, 6],
        "the reader does not read C as C"
    );
    assert_eq!(
        sites(Path::new("planted.rs"), planted),
        [1, 2, 4, 5, 8],
        "read as Rust, the planted C nests past both closings and loses the decorated wrap"
    );
}

#[test]
fn cpp_comments_are_read_but_raw_strings_are_not() {
    let planted = r#"// round 911 in a comment
const char* raw = R"tag(" // round 912 is data
/* round 913 is data too */ )tag";
/* round
 * 914 in a decorated comment */
const char* empty = u8R"(" // round 915 is data)";
// round 916 after both raw strings
"#;
    assert_eq!(sites(Path::new("planted.cpp"), planted), [1, 4, 7]);
}

#[test]
fn a_document_is_read_as_prose() {
    let planted = concat!(
        "**Since round 384** it does this.\n",
        "`round 385` in a code span\n",
        "the end of the round\n",
        "386 wrapped, around 300 times\n",
    );
    assert_eq!(
        sites(Path::new("planted.md"), planted),
        [1, 2, 3],
        "the reader does not read a document as prose"
    );
}

#[test]
fn no_comment_names_a_round_by_number() {
    let root = repository_root();
    let mut sources = Vec::new();
    for directory in ROOTS {
        sources_under(&root.join(directory), &mut sources);
    }
    sources.sort();
    sources.extend(PROSE.iter().map(|document| root.join(document)));
    let mut owed = Vec::new();
    let mut counted: Vec<(String, usize)> = Vec::new();
    let mut total = 0_usize;
    for path in &sources {
        let text = fs::read_to_string(path).expect("a source file of the tree is readable");
        let lines = sites(path, &text);
        if lines.is_empty() {
            continue;
        }
        let relative = path
            .strip_prefix(root)
            .unwrap_or(path)
            .display()
            .to_string();
        total = total.saturating_add(lines.len());
        let held = HELD.iter().any(|(file, _)| *file == relative);
        for number in &lines {
            let line = text
                .lines()
                .nth(number.saturating_sub(1))
                .unwrap_or_default()
                .trim();
            let located = format!("{relative}:{number}: {line}");
            if held {
                println!("  held  {located}");
            } else {
                owed.push(located);
            }
        }
        counted.push((relative, lines.len()));
    }
    println!(
        "{} source(s) read, Rust, C and C++ under {ROOTS:?} and {PROSE:?} as prose; {total} line(s) \
         name a round by number, {} of them in {} held file(s)",
        sources.len(),
        total.saturating_sub(owed.len()),
        HELD.len()
    );
    assert!(
        sources.len() > 1000,
        "{} source(s) read: the population is not the tree",
        sources.len()
    );
    assert!(
        sources
            .iter()
            .any(|path| path.extension().is_some_and(|extension| extension == "cpp")),
        "no C++ implementation read: the population must include the Qt host"
    );
    let c_sources = sources
        .iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "c" || extension == "h" || extension == "cpp")
        })
        .count();
    assert!(
        c_sources > 0,
        "no C source or header read: the population is not the tree's"
    );
    assert!(
        owed.is_empty(),
        "a comment carries the current reason and the ADR that argued it, never the round that \
         changed it (ADR 1023); rewrite these as what is, citing the ADR the round wrote:\n{}",
        owed.join("\n")
    );
    let moved: Vec<String> = HELD
        .iter()
        .filter_map(|(file, held)| {
            let now = counted
                .iter()
                .find(|(path, _)| path == file)
                .map_or(0, |(_, count)| *count);
            (now != *held).then(|| format!("{file}: held at {held}, counted {now}"))
        })
        .collect();
    assert!(
        moved.is_empty(),
        "a held file's count moved; write the new count down, and take a file at zero off the \
         list (ADR 1637):\n{}",
        moved.join("\n")
    );
}
