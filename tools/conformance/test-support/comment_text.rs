//! The tree's Rust, C and C++ sources, walked, and the text of their comments, lexed.
//!
//! Shared by the two gates that read what a comment says rather than what code does:
//! `round_numbers.rs`, which holds a round named by number at zero, and `retired_sentences.rs`,
//! which holds the comments that narrate their own history, or their code's, at a ratchet (ADR
//! 1023 section 5). One reader for both, so that what counts as a comment is decided once.
//!
//! # What it reads as a comment
//!
//! The source is lexed, not grepped, because the rule is about comments and a grep cannot tell a
//! comment from a string. A `//` comment of any kind and a `/* */` comment, nested, are read; a
//! string literal — plain, byte or C, and raw with any number of `#` — and a character literal are
//! skipped, so a fixture that writes the phrase as data is code, as `doc/adr/1680` section 4 rules
//! of the write-side corpus walk's title string. A lifetime is told from a character literal by the
//! quote that closes the literal and that a lifetime never has.
//!
//! A C source or header (`.c`, `.h`) is lexed by the same reader in C's own terms: a `/* */`
//! comment does not nest, there is no raw string, and the ` * ` a block comment's continuation line
//! opens with is decoration rather than text, so a word wrapped onto such a line still follows
//! the one before it. The C files are the boundary's teaching programs and headers, read by a
//! person as closely as the Rust is, and the rule is the same for them. C++ implementation files
//! (`.cpp`) use the same non-nesting comments; their raw strings are skipped through the matching
//! delimiter, including embedded quotes and comment markers.

use std::fs;
use std::path::{Path, PathBuf};

/// The directories whose Rust, C and C++ sources the rule reaches.
pub(crate) const ROOTS: [&str; 4] = ["crates", "tools", "raster", "fuzz"];

/// The extensions of the sources the walk reads, each lexed as the language it names.
pub(crate) const EXTENSIONS: [&str; 4] = ["rs", "c", "h", "cpp"];

/// Where the repository root is, relative to this crate's manifest.
pub(crate) fn repository_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the manifest directory of a workspace member has two ancestors")
}

/// Every source under `directory` whose extension is one of [`EXTENSIONS`], build output and hidden
/// directories left out.
pub(crate) fn sources_under(directory: &Path, into: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries {
        let path = entry.expect("a directory entry is readable").path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if name.starts_with('.') || name == "target" {
            continue;
        }
        if path.is_dir() {
            sources_under(&path, into);
        } else if path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| EXTENSIONS.contains(&extension))
        {
            into.push(path);
        }
    }
}

/// Whether `character` can continue an identifier, which is what decides where a word starts.
pub(crate) fn is_identifier(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

/// The language a source is lexed as, which decides the two places Rust, C and C++ read differently.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dialect {
    /// Rust: block comments nest, and a raw string is a literal.
    Rust,
    /// C: a block comment ends at its first `*/`, there is no raw string, and a block comment's
    /// continuation line opens with a ` * ` that is not part of its text.
    C,
    /// C++: C comments, with raw string literals skipped as one token.
    Cpp,
}

/// Where the lexer is: in code, in a comment, or inside a literal it skips.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    /// Outside every comment and literal.
    Code,
    /// Inside a `//` comment, until the end of the line.
    LineComment,
    /// Inside a `/* */` comment, at this depth of nesting.
    BlockComment(usize),
    /// Inside a string literal that takes escapes.
    Text,
    /// Inside a raw string literal closed by a quote and this many `#`.
    Raw(usize),
}

/// The number of `#` a raw string opens with, if a raw string's `r` is at `at`: the `r` starts a
/// token (or follows a `b` or `c` that does), and the `#` run after it ends in a quote. A raw
/// identifier, `r#name`, has no quote there.
fn raw_opening(chars: &[char], at: usize) -> Option<usize> {
    let before = at
        .checked_sub(1)
        .and_then(|index| chars.get(index))
        .copied();
    let starts = match before {
        None => true,
        Some('b' | 'c') => at
            .checked_sub(2)
            .and_then(|index| chars.get(index))
            .is_none_or(|previous| !is_identifier(*previous)),
        Some(previous) => !is_identifier(previous),
    };
    if !starts {
        return None;
    }
    let hashes = chars
        .get(at.saturating_add(1)..)?
        .iter()
        .take_while(|character| **character == '#')
        .count();
    (chars.get(at.saturating_add(1).saturating_add(hashes)) == Some(&'"')).then_some(hashes)
}

/// C++ raw strings end at `)` followed by their delimiter and a quote; quotes and comment
/// markers inside them are data. Keep the skipped newlines in the caller's source coordinates.
fn cpp_raw_span(chars: &[char], at: usize) -> Option<(usize, usize)> {
    let start = at.checked_add(2)?;
    let rest = chars.get(start..)?;
    let delimiter_len = rest.iter().position(|&character| character == '(')?;
    let delimiter = rest.get(..delimiter_len)?;
    if delimiter_len > 16
        || delimiter
            .iter()
            .any(|&character| character.is_whitespace() || matches!(character, ')' | '\\'))
    {
        return None;
    }
    let body = start.checked_add(delimiter_len)?.checked_add(1)?;
    let ending: Vec<char> = std::iter::once(')')
        .chain(delimiter.iter().copied())
        .chain(std::iter::once('"'))
        .collect();
    let offset = chars
        .get(body..)?
        .windows(ending.len())
        .position(|window| window == ending)?;
    let end = body.checked_add(offset)?.checked_add(ending.len())?;
    let newlines = chars.get(at..end)?.iter().filter(|&&c| c == '\n').count();
    Some((end.checked_sub(at)?, newlines))
}

/// The index just past a character literal opening at `at`, or just past the quote where it opens a
/// lifetime or a label instead.
fn past_quote(chars: &[char], at: usize) -> usize {
    let next = at.saturating_add(1);
    if chars.get(next) == Some(&'\\') {
        let mut cursor = next.saturating_add(2);
        while let Some(character) = chars.get(cursor) {
            match character {
                '\'' => return cursor.saturating_add(1),
                // Not a literal after all; the line break is the lexer's to count.
                '\n' => return cursor,
                _ => cursor = cursor.saturating_add(1),
            }
        }
        return cursor;
    }
    if chars.get(next.saturating_add(1)) == Some(&'\'') {
        return next.saturating_add(2);
    }
    next
}

/// Every comment character of `source`, each with the line it is on, and a break between two
/// comments that are not on consecutive lines. A comment's own marker — `//`, a doc comment's third
/// character, `/*` and `*/` — is not part of it, and in C neither is the ` * ` that opens a block
/// comment's continuation line.
pub(crate) fn comment_text(source: &str, dialect: Dialect) -> Vec<Option<(char, usize)>> {
    let chars: Vec<char> = source.chars().collect();
    let mut found: Vec<Option<(char, usize)>> = Vec::new();
    let mut last_line = 0_usize;
    let mut keep = |found: &mut Vec<Option<(char, usize)>>, character: char, line: usize| {
        if line != last_line {
            if line != last_line.saturating_add(1) {
                found.push(None);
            }
            // The line break the comment's two lines were joined at.
            found.push(Some((' ', line)));
            last_line = line;
        }
        found.push(Some((character, line)));
    };
    let mut state = State::Code;
    let mut line = 1_usize;
    let mut at = 0_usize;
    while let Some(&character) = chars.get(at) {
        let next = chars.get(at.saturating_add(1)).copied();
        let mut step = 1_usize;
        match state {
            State::Code => match (character, next) {
                ('/', Some('/')) => {
                    state = State::LineComment;
                    step = if matches!(chars.get(at.saturating_add(2)), Some('/' | '!')) {
                        3
                    } else {
                        2
                    };
                }
                ('/', Some('*')) => {
                    state = State::BlockComment(1);
                    step = 2;
                }
                ('"', _) => state = State::Text,
                ('\'', _) => step = past_quote(&chars, at).saturating_sub(at),
                ('R', Some('"')) if dialect == Dialect::Cpp => {
                    if let Some((length, newlines)) = cpp_raw_span(&chars, at) {
                        line = line.saturating_add(newlines);
                        step = length;
                    }
                }
                ('r', _) if dialect == Dialect::Rust => {
                    if let Some(hashes) = raw_opening(&chars, at) {
                        state = State::Raw(hashes);
                        step = hashes.saturating_add(2);
                    }
                }
                _ => {}
            },
            State::LineComment => {
                if character == '\n' {
                    state = State::Code;
                } else {
                    keep(&mut found, character, line);
                }
            }
            State::BlockComment(depth) => match (character, next) {
                ('/', Some('*')) if dialect == Dialect::Rust => {
                    state = State::BlockComment(depth.saturating_add(1));
                    step = 2;
                }
                ('*', Some('/')) => {
                    state = if depth > 1 {
                        State::BlockComment(depth.saturating_sub(1))
                    } else {
                        State::Code
                    };
                    step = 2;
                }
                ('\n', _) if dialect != Dialect::Rust => step = decoration(&chars, at),
                ('\n', _) => {}
                _ => keep(&mut found, character, line),
            },
            State::Text => match character {
                '\\' => {
                    step = 2;
                    if next == Some('\n') {
                        line = line.saturating_add(1);
                    }
                }
                '"' => state = State::Code,
                _ => {}
            },
            State::Raw(hashes) => {
                let closes = character == '"'
                    && (1..=hashes)
                        .all(|offset| chars.get(at.saturating_add(offset)) == Some(&'#'));
                if closes {
                    state = State::Code;
                    step = hashes.saturating_add(1);
                }
            }
        }
        if character == '\n' {
            line = line.saturating_add(1);
        }
        at = at.saturating_add(step.max(1));
    }
    found
}

/// How far past the line break at `at` a C block comment's text resumes: over the indentation and
/// one `*` that is not the start of the closing `*/`. The `*` of a continuation line is the
/// comment's decoration, and reading it as text would stand between a word and a number wrapped
/// onto the next line.
fn decoration(chars: &[char], at: usize) -> usize {
    let mut cursor = at.saturating_add(1);
    while chars
        .get(cursor)
        .is_some_and(|character| *character == ' ' || *character == '\t')
    {
        cursor = cursor.saturating_add(1);
    }
    if chars.get(cursor) == Some(&'*') && chars.get(cursor.saturating_add(1)) != Some(&'/') {
        cursor = cursor.saturating_add(1);
    }
    cursor.saturating_sub(at)
}
