//! The tokens of a packet's root element and of what follows it, each character read once.
//!
//! [`super::parse`] took every token from `xmlparser`, which reads character data a character at a
//! time: each one decoded from UTF-8, tested against XML 1.0's `Char` production and then against
//! the caller's stop condition, and a text that holds a `>` read again for `]]>`. On
//! `xfa_dhl_shipment`, whose 4.3 MB template is 1.9 MB of scripts and 0.5 MB of images held as
//! character data, that tokenizer was 43 % of the read's instructions (ADR 4107). Here each byte
//! is one lookup in a table of 256 entries made for the construct being read, and only the bytes
//! the table marks — the construct's own delimiters, the C0 controls and the lead byte of U+FFFE
//! and U+FFFF — take a branch; a name's ASCII bytes are the same kind of lookup. That alone took
//! `xfa_dhl_shipment`'s read from 262 to 222 million instructions, and the other three forms of
//! ADR 4099 by 10 to 15 % (ADR 4211).
//!
//! **What is accepted is what `xmlparser` accepted**, so that no packet reads differently: the
//! same productions of XML 1.0 (fifth edition) — section 2.2's `Char`, 2.3's `S`, `NameStartChar`
//! and `NameChar`, 2.4's rule that character data holds no `]]>`, 2.5's comments, 2.6's processing
//! instructions, 2.7's CDATA sections, 3.1's tags and attributes — and the same leniencies, which
//! `xmlparser`'s own tokens have and the test `the_tokens_are_xmlparsers` holds this reader to:
//! a qualified name is split at its one colon, a name is checked character by character but a
//! reference is not checked at all, and duplicate attributes are left to the reader, which
//! refuses them ([`super::parse`]).
//!
//! The prolog — the XML declaration, a document type declaration and its internal subset, the
//! comments and processing instructions around them — stays `xmlparser`'s: it is a few hundred
//! bytes of a packet, and its grammar is most of that tokenizer. [`super::parse`] hands this
//! reader the position of the root element's `<`.

use std::fmt;
use std::ops::Range;

/// One token of the root element or of what follows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Token<'text> {
    /// `<` and a name begin a start tag or an empty-element tag (XML 1.0 section 3.1).
    ElementStart {
        /// The local name: what follows the colon, or the whole name where there is none.
        local: &'text str,
        /// The name as written.
        qualified: &'text str,
        /// The `<` and the name.
        span: Range<usize>,
    },
    /// One attribute of the open tag, its value as written, references unexpanded.
    Attribute {
        /// What precedes the colon; empty where there is none.
        prefix: &'text str,
        /// What follows the colon, or the whole name.
        local: &'text str,
        /// Between the quotes.
        value: &'text str,
        /// Whether the value holds a `&`, so that a reader with nothing to expand copies it.
        references: bool,
    },
    /// The `>` that ends a start tag.
    Open {
        /// The `>`.
        span: Range<usize>,
    },
    /// The `/>` that ends an empty-element tag.
    Empty {
        /// The `/>`.
        span: Range<usize>,
    },
    /// An end tag.
    Close {
        /// What precedes the colon; empty where there is none.
        prefix: &'text str,
        /// What follows the colon, or the whole name.
        local: &'text str,
        /// From `</` to `>`.
        span: Range<usize>,
    },
    /// Character data as written, references unexpanded (XML 1.0 section 2.4).
    Text {
        /// The characters.
        text: &'text str,
        /// Whether they hold a `&`.
        references: bool,
    },
    /// What a CDATA section holds (XML 1.0 section 2.7).
    Cdata(&'text str),
    /// A processing instruction's target and what follows it (XML 1.0 section 2.6).
    Instruction {
        /// The target.
        target: &'text str,
        /// Everything after the target's trailing white space, where there is anything.
        content: Option<&'text str>,
    },
    /// A comment (XML 1.0 section 2.5), whose text no reader keeps.
    Comment,
}

/// Why the packet's text is not the XML its markup claims, and the byte where that was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TokenError {
    /// What was wrong.
    what: &'static str,
    /// The byte offset into the packet.
    at: usize,
}

impl fmt::Display for TokenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} at byte {}", self.what, self.at)
    }
}

/// A byte the scan passes over without a branch.
const ORDINARY: u8 = 0;
/// A byte that ends the construct being scanned.
const STOP: u8 = 1;
/// A byte that may begin a character XML 1.0 section 2.2's `Char` excludes: a C0 control other
/// than tab, line feed and carriage return, or `0xEF`, the lead byte of U+FFFE and U+FFFF. A
/// packet's text is UTF-8 already, so no surrogate can occur and these are the only ones.
const CHECK: u8 = 2;

/// The table for a construct whose delimiters are `stops`.
const fn classes(stops: &[u8]) -> [u8; 256] {
    let mut table = [ORDINARY; 256];
    let mut byte: usize = 0;
    while byte < 0x20 {
        if byte != b'\t' as usize && byte != b'\n' as usize && byte != b'\r' as usize {
            table[byte] = CHECK;
        }
        byte = byte.saturating_add(1);
    }
    table[0xEF] = CHECK;
    let mut stop: usize = 0;
    while stop < stops.len() {
        table[stops[stop] as usize] = STOP;
        stop = stop.saturating_add(1);
    }
    table
}

/// Character data: ended by `<`; `>` stops it to test for `]]>` and `&` to note a reference.
const TEXT: [u8; 256] = classes(b"<>&");
/// An attribute value: ended by either quote or by `<`, which a value may not hold (XML 1.0
/// section 3.1's `AttValue`); `&` to note a reference.
const VALUE: [u8; 256] = classes(b"<&\"'");
/// A comment's text, stopped by each `-`.
const COMMENT: [u8; 256] = classes(b"-");
/// A CDATA section's text, stopped by each `]`.
const CDATA: [u8; 256] = classes(b"]");
/// A processing instruction's text, stopped by each `?`.
const INSTRUCTION: [u8; 256] = classes(b"?");

/// A byte no name holds.
const NOT_NAME: u8 = 0;
/// An ASCII byte XML 1.0 section 2.3's `NameChar` admits other than the colon: a letter, a digit,
/// `_`, `-` or `.`.
const NAME_BYTE: u8 = 1;
/// The colon, which a qualified name holds once.
const COLON: u8 = 2;
/// A byte that begins a character of more than one byte, which is decoded and tested.
const WIDE: u8 = 3;

/// What a name makes of each byte.
const NAME: [u8; 256] = {
    let mut table = [NOT_NAME; 256];
    let mut byte: u8 = 0;
    loop {
        table[byte as usize] = if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.')
        {
            NAME_BYTE
        } else if byte == b':' {
            COLON
        } else if byte >= 0x80 {
            WIDE
        } else {
            NOT_NAME
        };
        if byte == u8::MAX {
            break;
        }
        byte = byte.saturating_add(1);
    }
    table
};

/// Where a run of name characters ends, and where its first colon is.
#[derive(Debug, Clone, Copy)]
struct Spelled {
    /// Just past the last name character.
    end: usize,
    /// The first colon.
    colon: Option<usize>,
    /// How many colons there are.
    colons: usize,
}

/// Where the reader is in the grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Between tags inside the root element (XML 1.0's `content`).
    Content,
    /// After a start tag's name, among its attributes.
    Tag,
    /// After the root element: only `Misc`, white space, comments and processing instructions
    /// (XML 1.0 section 2.8's `document`).
    After,
    /// Past an error; nothing more is read.
    Done,
}

/// The tokens from a root element's `<` to the packet's end.
#[derive(Debug)]
pub(super) struct Tokens<'text> {
    /// The whole packet.
    text: &'text str,
    /// The next byte to read.
    at: usize,
    /// Where in the grammar `at` is.
    state: State,
    /// How many elements are open.
    depth: usize,
}

impl<'text> Tokens<'text> {
    /// The tokens of `text` from `root`, the `<` of its root element's start tag.
    pub(super) fn from_root(text: &'text str, root: usize) -> Self {
        Self {
            text,
            at: root,
            state: State::Content,
            depth: 0,
        }
    }

    /// The byte at `at`.
    fn byte(&self, at: usize) -> Option<u8> {
        self.text.as_bytes().get(at).copied()
    }

    /// Whether the text at `at` begins with `prefix`.
    fn starts(&self, at: usize, prefix: &[u8]) -> bool {
        self.text
            .as_bytes()
            .get(at..)
            .is_some_and(|rest| rest.starts_with(prefix))
    }

    /// The text from `from` to `to`; empty where that is not a range of it on character
    /// boundaries, which no caller passes.
    fn slice(&self, from: usize, to: usize) -> &'text str {
        // not a repair: every caller passes a range this reader found on character boundaries,
        // so the empty default is never taken; no value of the file's is replaced.
        self.text.get(from..to).unwrap_or_default()
    }

    /// An error at `at`, after which the reader reads nothing.
    fn fail<T>(&mut self, what: &'static str, at: usize) -> Result<T, TokenError> {
        self.state = State::Done;
        Err(TokenError { what, at })
    }

    /// Past every character from `from` that `table` does not stop at: where the first stop is,
    /// or the text's end. Each byte is one lookup; a byte the table marks `CHECK` is then tested
    /// against XML 1.0 section 2.2's `Char`.
    fn to_stop(&self, from: usize, table: &[u8; 256]) -> Result<usize, TokenError> {
        let bytes = self.text.as_bytes();
        let mut at = from;
        loop {
            // not a repair: `at` never passes the text's end, which this reader's own scans
            // stop at; no value of the file's is replaced.
            let rest = bytes.get(at..).unwrap_or_default();
            // A slice iterator's `position` checks no index against the text's length, so a
            // byte costs a load, the lookup and a compare: written as a loop over `get`, the
            // same scan cost 9 million more of `xfa_dhl_shipment`'s 222 million instructions
            // (ADR 4211).
            let Some(offset) = rest
                .iter()
                .position(|&byte| table[usize::from(byte)] != ORDINARY)
            else {
                return Ok(at.saturating_add(rest.len()));
            };
            at = at.saturating_add(offset);
            // not a repair: `position` found the byte at `offset`, so it is there.
            let byte = rest.get(offset).copied().unwrap_or_default();
            if table[usize::from(byte)] == STOP {
                return Ok(at);
            }
            // 0xEF 0xBF 0xBE and 0xEF 0xBF 0xBF are U+FFFE and U+FFFF; any other sequence led
            // by 0xEF is a character `Char` admits.
            let excluded = byte != 0xEF
                || matches!(
                    bytes.get(at.saturating_add(1)..at.saturating_add(3)),
                    Some([0xBF, 0xBE | 0xBF])
                );
            if excluded {
                return Err(TokenError {
                    what: "a character XML does not allow",
                    at,
                });
            }
            at = at.saturating_add(1);
        }
    }

    /// Past XML 1.0's `S` from `at`.
    fn spaces(&self, mut at: usize) -> usize {
        while matches!(self.byte(at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            at = at.saturating_add(1);
        }
        at
    }

    /// A name from `at` (XML 1.0 section 2.3's `Name`), and where it ends.
    fn name(&self, at: usize) -> Result<(&'text str, usize), TokenError> {
        let end = self.name_characters(at).end;
        let name = self.slice(at, end);
        if name.chars().next().is_some_and(is_name_start) {
            Ok((name, end))
        } else {
            Err(TokenError {
                what: "a name that does not begin with a name character",
                at,
            })
        }
    }

    /// Past every `NameChar` from `at`, the colon included, noting the colons on the way so
    /// that a qualified name is split without a second pass over it (ADR 4211).
    fn name_characters(&self, mut at: usize) -> Spelled {
        let bytes = self.text.as_bytes();
        let mut spelled = Spelled {
            end: at,
            colon: None,
            colons: 0,
        };
        while let Some(&byte) = bytes.get(at) {
            match NAME[usize::from(byte)] {
                NAME_BYTE => at = at.saturating_add(1),
                COLON => {
                    spelled.colon.get_or_insert(at);
                    spelled.colons = spelled.colons.saturating_add(1);
                    at = at.saturating_add(1);
                }
                WIDE => match self.text.get(at..).and_then(|rest| rest.chars().next()) {
                    Some(character) if is_name(character) => {
                        at = at.saturating_add(character.len_utf8());
                    }
                    _ => break,
                },
                _ => break,
            }
        }
        spelled.end = at;
        spelled
    }

    /// A qualified name from `at`: its prefix (empty where there is no colon), its local part,
    /// and where it ends. Namespaces in XML 1.0 section 4's `QName` admits one colon; a part
    /// before it must begin as a name does, and so must the part after it.
    fn qualified(&self, at: usize) -> Result<(&'text str, &'text str, usize), TokenError> {
        let spelled = self.name_characters(at);
        let (prefix, local) = match spelled.colon {
            Some(colon) if spelled.colons == 1 => (
                self.slice(at, colon),
                self.slice(colon.saturating_add(1), spelled.end),
            ),
            None => ("", self.slice(at, spelled.end)),
            Some(_) => {
                return Err(TokenError {
                    what: "a qualified name of more than one colon",
                    at,
                });
            }
        };
        // An ASCII first byte, every name of a template, is decided without decoding it.
        let starts_well = |part: &str| match part.as_bytes().first() {
            None => true,
            Some(&byte) if byte.is_ascii() => byte.is_ascii_alphabetic() || byte == b'_',
            Some(_) => part.chars().next().is_some_and(is_name_start),
        };
        if local.is_empty() || !starts_well(prefix) || !starts_well(local) {
            return Err(TokenError {
                what: "a malformed qualified name",
                at,
            });
        }
        Ok((prefix, local, spelled.end))
    }

    /// The token at `self.at` between tags.
    fn content(&mut self) -> Result<Token<'text>, TokenError> {
        let at = self.at;
        if self.byte(at) != Some(b'<') {
            return self.text_token(at);
        }
        let next = at.saturating_add(1);
        match self.byte(next) {
            Some(b'!') if self.starts(at, b"<!--") => self.comment(at),
            Some(b'!') if self.starts(at, b"<![CDATA[") => self.cdata(at),
            Some(b'?') if !self.starts(at, b"<?xml ") => self.instruction(at),
            Some(b'/') => self.close(at),
            Some(b'!' | b'?') | None => self.fail("markup this reader does not know", at),
            Some(_) => {
                let (_, local, end) = match self.qualified(next) {
                    Ok(name) => name,
                    Err(error) => return self.fail(error.what, error.at),
                };
                self.at = end;
                self.state = State::Tag;
                Ok(Token::ElementStart {
                    local,
                    qualified: self.slice(next, end),
                    span: at..end,
                })
            }
        }
    }

    /// Character data from `from` to the next `<`, refused where it holds `]]>`.
    fn text_token(&mut self, from: usize) -> Result<Token<'text>, TokenError> {
        let mut at = from;
        let mut references = false;
        loop {
            at = match self.to_stop(at, &TEXT) {
                Ok(stop) => stop,
                Err(error) => return self.fail(error.what, error.at),
            };
            match self.byte(at) {
                Some(b'&') => references = true,
                Some(b'>')
                    if at >= from.saturating_add(2) && self.starts(at.saturating_sub(2), b"]]") =>
                {
                    return self.fail("character data that holds ]]>", at.saturating_sub(2));
                }
                Some(b'>') => {}
                _ => break,
            }
            at = at.saturating_add(1);
        }
        self.at = at;
        Ok(Token::Text {
            text: self.slice(from, at),
            references,
        })
    }

    /// The text from `from` up to the first `end`, a delimiter whose first byte is `table`'s one
    /// stop, and where the delimiter ends.
    fn delimited(
        &mut self,
        from: usize,
        table: &[u8; 256],
        end: &[u8],
    ) -> Result<(&'text str, usize), TokenError> {
        let mut at = from;
        loop {
            at = match self.to_stop(at, table) {
                Ok(stop) => stop,
                Err(error) => return self.fail(error.what, error.at),
            };
            if self.byte(at).is_none() {
                return self.fail("markup left unclosed", from);
            }
            if self.starts(at, end) {
                return Ok((self.slice(from, at), at.saturating_add(end.len())));
            }
            at = at.saturating_add(1);
        }
    }

    /// `<!--` to `-->`, refused where its text holds `--` or ends with `-`.
    fn comment(&mut self, at: usize) -> Result<Token<'text>, TokenError> {
        let from = at.saturating_add(4);
        let (text, end) = self.delimited(from, &COMMENT, b"-->")?;
        if text.contains("--") || text.ends_with('-') {
            return self.fail("a comment that holds --", from);
        }
        self.at = end;
        Ok(Token::Comment)
    }

    /// `<![CDATA[` to `]]>`.
    fn cdata(&mut self, at: usize) -> Result<Token<'text>, TokenError> {
        let (text, end) = self.delimited(at.saturating_add(9), &CDATA, b"]]>")?;
        self.at = end;
        Ok(Token::Cdata(text))
    }

    /// `<?`, a target, white space and anything up to `?>`.
    fn instruction(&mut self, at: usize) -> Result<Token<'text>, TokenError> {
        let (target, after) = match self.name(at.saturating_add(2)) {
            Ok(name) => name,
            Err(error) => return self.fail(error.what, error.at),
        };
        let from = self.spaces(after);
        let (content, end) = self.delimited(from, &INSTRUCTION, b"?>")?;
        self.at = end;
        Ok(Token::Instruction {
            target,
            content: (!content.is_empty()).then_some(content),
        })
    }

    /// `</`, a qualified name, white space and `>`.
    fn close(&mut self, at: usize) -> Result<Token<'text>, TokenError> {
        self.depth = self.depth.saturating_sub(1);
        self.state = if self.depth == 0 {
            State::After
        } else {
            State::Content
        };
        let (prefix, local, end) = match self.qualified(at.saturating_add(2)) {
            Ok(name) => name,
            Err(error) => return self.fail(error.what, error.at),
        };
        let closing = self.spaces(end);
        if self.byte(closing) != Some(b'>') {
            return self.fail("an end tag not closed by >", closing);
        }
        self.at = closing.saturating_add(1);
        Ok(Token::Close {
            prefix,
            local,
            span: at..self.at,
        })
    }

    /// An attribute, `>` or `/>` inside a start tag.
    fn tag(&mut self) -> Result<Token<'text>, TokenError> {
        let at = self.spaces(self.at);
        let spaced = at > self.at;
        match self.byte(at) {
            Some(b'>') => {
                self.depth = self.depth.saturating_add(1);
                self.state = State::Content;
                self.at = at.saturating_add(1);
                return Ok(Token::Open { span: at..self.at });
            }
            Some(b'/') => {
                if self.byte(at.saturating_add(1)) != Some(b'>') {
                    return self.fail("a / in a tag not followed by >", at);
                }
                self.state = if self.depth == 0 {
                    State::After
                } else {
                    State::Content
                };
                self.at = at.saturating_add(2);
                return Ok(Token::Empty { span: at..self.at });
            }
            _ if !spaced => return self.fail("an attribute not preceded by white space", at),
            _ => {}
        }
        let (prefix, local, end) = match self.qualified(at) {
            Ok(name) => name,
            Err(error) => return self.fail(error.what, error.at),
        };
        let equals = self.spaces(end);
        if self.byte(equals) != Some(b'=') {
            return self.fail("an attribute with no =", equals);
        }
        let open = self.spaces(equals.saturating_add(1));
        let Some(quote @ (b'"' | b'\'')) = self.byte(open) else {
            return self.fail("an attribute value not in quotes", open);
        };
        let from = open.saturating_add(1);
        let mut stop = from;
        let mut references = false;
        loop {
            stop = match self.to_stop(stop, &VALUE) {
                Ok(stop) => stop,
                Err(error) => return self.fail(error.what, error.at),
            };
            match self.byte(stop) {
                Some(b'&') => references = true,
                Some(byte) if byte == quote => break,
                Some(b'"' | b'\'') => {}
                Some(_) => return self.fail("an attribute value that holds <", stop),
                None => return self.fail("an attribute value left unclosed", from),
            }
            stop = stop.saturating_add(1);
        }
        self.at = stop.saturating_add(1);
        Ok(Token::Attribute {
            prefix,
            local,
            value: self.slice(from, stop),
            references,
        })
    }

    /// The token at `self.at` after the root element, or `None` at the text's end.
    fn after(&mut self) -> Option<Result<Token<'text>, TokenError>> {
        let at = self.spaces(self.at);
        self.at = at;
        self.byte(at)?;
        Some(if self.starts(at, b"<!--") {
            self.comment(at)
        } else if self.starts(at, b"<?") && !self.starts(at, b"<?xml ") {
            self.instruction(at)
        } else {
            self.fail("content after the root element", at)
        })
    }
}

impl<'text> Iterator for Tokens<'text> {
    type Item = Result<Token<'text>, TokenError>;

    fn next(&mut self) -> Option<Self::Item> {
        // The text's end ends the tokens in any state, as it ends `xmlparser`'s: an element left
        // open is the caller's to refuse, which `super::parse` does.
        self.byte(self.at)?;
        match self.state {
            State::Content => Some(self.content()),
            State::Tag => Some(self.tag()),
            State::After => self.after(),
            State::Done => None,
        }
    }
}

/// XML 1.0 section 2.3's `NameStartChar`.
fn is_name_start(character: char) -> bool {
    matches!(character,
        ':' | 'A'..='Z' | '_' | 'a'..='z'
        | '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{F6}' | '\u{F8}'..='\u{2FF}'
        | '\u{370}'..='\u{37D}' | '\u{37F}'..='\u{1FFF}' | '\u{200C}'..='\u{200D}'
        | '\u{2070}'..='\u{218F}' | '\u{2C00}'..='\u{2FEF}' | '\u{3001}'..='\u{D7FF}'
        | '\u{F900}'..='\u{FDCF}' | '\u{FDF0}'..='\u{FFFD}' | '\u{10000}'..='\u{EFFFF}')
}

/// XML 1.0 section 2.3's `NameChar`.
fn is_name(character: char) -> bool {
    is_name_start(character)
        || matches!(character,
            '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}')
}

#[cfg(test)]
mod tests {
    use super::{Token, Tokens};

    /// `xmlparser`'s tokens of `text` from its first element on, in this module's shape; `None`
    /// where it refuses the text.
    fn xmlparsers(text: &str) -> Option<Vec<Token<'_>>> {
        let mut tokens = Vec::new();
        for token in xmlparser::Tokenizer::from(text) {
            let token = match token.ok()? {
                xmlparser::Token::ElementStart { local, span, .. } => Token::ElementStart {
                    local: local.as_str(),
                    qualified: span.as_str().get(1..)?,
                    span: span.range(),
                },
                xmlparser::Token::Attribute {
                    prefix,
                    local,
                    value,
                    ..
                } => Token::Attribute {
                    prefix: prefix.as_str(),
                    local: local.as_str(),
                    value: value.as_str(),
                    references: value.as_str().contains('&'),
                },
                xmlparser::Token::ElementEnd { end, span } => match end {
                    xmlparser::ElementEnd::Open => Token::Open { span: span.range() },
                    xmlparser::ElementEnd::Empty => Token::Empty { span: span.range() },
                    xmlparser::ElementEnd::Close(prefix, local) => Token::Close {
                        prefix: prefix.as_str(),
                        local: local.as_str(),
                        span: span.range(),
                    },
                },
                xmlparser::Token::Text { text } => Token::Text {
                    text: text.as_str(),
                    references: text.as_str().contains('&'),
                },
                xmlparser::Token::Cdata { text, .. } => Token::Cdata(text.as_str()),
                xmlparser::Token::ProcessingInstruction {
                    target, content, ..
                } => Token::Instruction {
                    target: target.as_str(),
                    content: content.map(|content| content.as_str()),
                },
                xmlparser::Token::Comment { .. } => Token::Comment,
                _ => continue,
            };
            if tokens.is_empty() && !matches!(token, Token::ElementStart { .. }) {
                continue;
            }
            tokens.push(token);
        }
        Some(tokens)
    }

    /// This module's tokens of `text`, from the root `super::root` finds; `None` where either
    /// refuses the text.
    fn ours(text: &str) -> Option<Vec<Token<'_>>> {
        let Some(root) = super::super::root(text).ok()? else {
            return Some(Vec::new());
        };
        Tokens::from_root(text, root).collect::<Result<_, _>>().ok()
    }

    /// The packets both readers are held to: one of each construct, and each way of getting one
    /// wrong that a section of XML 1.0 names.
    const PACKETS: &[&str] = &[
        "<?xml version=\"1.0\"?><!DOCTYPE a [<!ENTITY e \"x\">]><!-- c --><?p q?>\n<a/>",
        "<x:a xmlns:x=\"u\" b='1' c = \"&amp;'\"><b>t &lt; u</b><![CDATA[<]]]]>\
         <?pi  some ? content?><!----><c\r\n/></x:a>\n<!-- after --> <?after?>\t",
        "<a>\u{e9}l\u{e8}ve<\u{e9}t\u{e9} \u{b7}x=\"\u{3001}\"/></a>",
        "<:a/>",
        "<a:/>",
        "<a::b/>",
        "<a:b:c/>",
        "<1a/>",
        "<a b=\"1\"c=\"2\"/>",
        "<a b=\"<\"/>",
        "<a b=1/>",
        "<a b/>",
        "<a / >",
        "<a>]]></a>",
        "<a>]]</a>",
        "<a>x>y</a>",
        "<a><!-- a -- b --></a>",
        "<a><!-- a ---></a>",
        "<a><!--- a --></a>",
        "<a><![CDATA[x]]</a>",
        "<a><?xml version=\"1.0\"?></a>",
        "<a><?xml?></a>",
        "<a><? x?></a>",
        "<a><?x</a>",
        "<a><!DOCTYPE a></a>",
        "<a></a ><b/>",
        "<a></a>text",
        "<a>\u{1}</a>",
        "<a>\u{fffe}</a>",
        "<a>\u{ffff}</a>",
        "<a>\u{fffd}\u{feff}\u{7f}</a>",
        "<a b=\"\u{b}\"/>",
        "<a></b>",
        "<a>",
        "<a",
        "<a b=\"1",
        "<a><",
        "<a></",
        "<a>&undefined; &#x41;</a>",
        "",
        "no element",
        "<a b=\"abcdefghijklmnopqrstuvwxyz\">abcdefghijklmnopqrstuvwxyz\u{e9}\u{e9}\u{e9}abcdefgh\
         ]]x>yz<![CDATA[abcdefghijklmnop]]><!-- abcdefghijklmnop --><?abc defghijklmnop?></a>",
    ];

    #[test]
    fn the_tokens_are_xmlparsers() {
        for packet in PACKETS {
            assert_eq!(ours(packet), xmlparsers(packet), "{packet:?}");
        }
        // A character `Char` excludes, and one beside it that it admits, at every offset of a
        // run long enough to be read eight bytes at a time.
        for character in ['\u{fffe}', '\u{ffff}', '\u{fffd}', '\u{1f}', '\t'] {
            for offset in 0..20 {
                let run = "x".repeat(offset);
                for packet in [
                    format!("<a>{run}{character}yyyyyyyyyy</a>"),
                    format!("<a b=\"{run}{character}yyyyyyyyyy\"/>"),
                    format!("<a><!--{run}{character}yyyyyyyyyy--></a>"),
                ] {
                    assert_eq!(ours(&packet), xmlparsers(&packet), "{packet:?}");
                }
            }
        }
    }

    /// Every packet of `PACKETS` with one byte taken out or replaced by a delimiter, a control,
    /// or a letter: a few thousand malformed packets, each read the same by both.
    #[test]
    fn every_damaged_packet_reads_as_xmlparser_reads_it() {
        const REPLACEMENTS: &[u8] = b"<>&\"'-]?/=: \t\x01xA";
        let mut compared = 0usize;
        for packet in PACKETS {
            let bytes = packet.as_bytes();
            for at in 0..bytes.len() {
                let mut variants = vec![[&bytes[..at], &bytes[at + 1..]].concat()];
                variants.extend(
                    REPLACEMENTS
                        .iter()
                        .map(|&byte| [&bytes[..at], &[byte], &bytes[at + 1..]].concat()),
                );
                for variant in variants {
                    let Ok(text) = std::str::from_utf8(&variant) else {
                        continue;
                    };
                    assert_eq!(ours(text), xmlparsers(text), "{text:?}");
                    compared += 1;
                }
            }
        }
        assert!(compared > 5000, "{compared}");
    }
}
