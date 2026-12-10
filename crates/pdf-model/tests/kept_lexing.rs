//! A reader asked to keep its lexing hands over, for each part of a page's `/Contents` it read as a
//! lexer of that part alone reads it, what that lexer finds — and nothing for a part it did not
//! (ADR 6221, ADR 6142's four conditions).
//!
//! The expected values are a [`Lexer`]'s over each part's bytes alone: ISO 32000-2 §7.3.4.3's
//! hexadecimal strings as [`pdf_syntax::HexadecimalStrings`] counts them, and §7.3.5's names.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly"
)]

use std::collections::BTreeSet;
use std::fmt::Write as _;

use pdf_model::content::reader::{ContentReader, PartLexing};
use pdf_model::{Page, Pages};
use pdf_syntax::{Dictionary, Document, HexadecimalStrings, Lexer, ObjectId, Token};

/// A one-page document whose `/Contents` is an array of the given streams, objects 4 onwards.
fn page_of(parts: &[&str]) -> Document {
    let mut body = String::new();
    let listed: Vec<String> = (0..parts.len())
        .map(|at| format!("{} 0 R", at.saturating_add(4)))
        .collect();
    let _ = write!(
        body,
        "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n\
         2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n\
         3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] \
         /Contents [{}] /Resources << >> >>\nendobj\n",
        listed.join(" ")
    );
    for (at, part) in parts.iter().enumerate() {
        let _ = write!(
            body,
            "{} 0 obj\n<< /Length {} >>\nstream\n{part}\nendstream\nendobj\n",
            at.saturating_add(4),
            part.len()
        );
    }
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for object in body.split_inclusive("endobj\n") {
        offsets.push(out.len());
        out.push_str(object);
    }
    let xref_at = out.len();
    let size = offsets.len().saturating_add(1);
    let _ = writeln!(out, "xref\n0 {size}\n0000000000 65535 f ");
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    Document::open(out.into_bytes()).expect("the fixture is a valid PDF")
}

/// The document's one page.
fn first(document: &Document) -> Page {
    Pages::new(document)
        .every()
        .into_iter()
        .flatten()
        .next()
        .expect("the fixture has a page")
}

/// Reads every token, stepping over an inline image where a `BI` is read as a validator's walk
/// does — the scan from the end of `BI`, then the reader moved past what it took — unless
/// `images` is false. Stops after `most` tokens.
fn read<const KEEPS: bool>(
    reader: &mut ContentReader<'_, KEEPS>,
    document: &Document,
    images: bool,
    most: usize,
) {
    for _ in 0..most {
        let step = reader.with_token(|token| match token {
            None => None,
            Some(Token::Keyword(b"BI")) => Some(true),
            Some(_) => Some(false),
        });
        match step {
            None => return,
            Some(true) if images => {
                let (ahead, complete) = reader.lookahead(1 << 16);
                let resume =
                    pdf_model::inline_image::scan(document, ahead, 0, &Dictionary::new(), complete)
                        .resume;
                reader.skip(resume);
            }
            Some(_) => {}
        }
    }
}

/// What a lexer of `data` alone finds, stepping over inline images as the hexadecimal walk does.
fn alone(document: &Document, data: &[u8]) -> (HexadecimalStrings, BTreeSet<Vec<u8>>) {
    let mut lexer = Lexer::new(data);
    let mut names = BTreeSet::new();
    while let Some(token) = lexer.next_token() {
        match token {
            Token::Name(name) => {
                names.insert(name);
            }
            Token::Keyword(b"BI") => {
                let at = lexer.position();
                let scan =
                    pdf_model::inline_image::scan(document, data, at, &Dictionary::new(), true);
                lexer.seek(scan.resume);
            }
            _ => {}
        }
    }
    (lexer.hexadecimal_strings(), names)
}

/// The kept lexing of every part, read to the end.
fn kept(document: &Document) -> Vec<PartLexing> {
    let page = first(document);
    let mut reader = ContentReader::for_page(document, &page)
        .with_runs_as_written()
        .keeping_lexing();
    read(&mut reader, document, true, usize::MAX);
    reader.take_lexing()
}

/// The object numbers of the parts handed over.
fn numbers(lexing: &[PartLexing]) -> Vec<u32> {
    lexing.iter().map(|part| part.object.number).collect()
}

#[test]
fn each_part_is_what_a_lexer_of_it_alone_finds() {
    let parts = [
        "BT /F1 12 Tf <901FA> Tj ET",
        "<41 G2> Tj /Name#20One gs <4142> Tj",
        "q BI /W 1 /H 1 /CS /G /BPC 8 ID \u{3c} EI Q /After gs (x) Tj",
    ];
    let document = page_of(&parts);
    let lexing = kept(&document);
    assert_eq!(numbers(&lexing), [4, 5, 6]);
    for (part, data) in lexing.iter().zip(parts) {
        let (strings, names) = alone(&document, data.as_bytes());
        assert_eq!(part.hexadecimal, strings, "part {}", part.object.number);
        assert_eq!(part.names, names, "part {}", part.object.number);
    }
    // The image is stepped over from the end of its `BI`, where the walk's own scan resumes.
    let third = lexing.get(2).expect("three parts");
    let from = parts[2].find("BI").expect("a BI") + 2;
    let to = pdf_model::inline_image::scan(
        &document,
        parts[2].as_bytes(),
        from,
        &Dictionary::new(),
        true,
    )
    .resume;
    assert_eq!(third.stepped_over, [(from, to)]);
}

#[test]
fn a_string_running_into_the_next_part_hands_over_neither() {
    // Read as one stream the first part's string runs on through Table 31's white space and
    // swallows the second part's hexadecimal string, which a lexer of the second alone reads.
    let document = page_of(&["q /A gs (abc", "<901> ) Tj Q", "/B gs <901> Tj"]);
    let lexing = kept(&document);
    assert_eq!(numbers(&lexing), [6]);
}

#[test]
fn a_bi_read_past_hands_over_its_part_only() {
    let parts = ["q /A gs BI /W 1 /H 1 /CS /G /BPC 8 ID 0 EI", "Q /B gs"];
    let document = page_of(&parts);
    let page = first(&document);
    let mut reader = ContentReader::for_page(&document, &page).keeping_lexing();
    read(&mut reader, &document, false, usize::MAX);
    assert_eq!(numbers(&reader.take_lexing()), [5]);
}

#[test]
fn a_reading_that_stops_short_hands_over_nothing() {
    let document = page_of(&["/A gs /B gs", "/C gs"]);
    let page = first(&document);
    let mut reader = ContentReader::for_page(&document, &page).keeping_lexing();
    read(&mut reader, &document, true, 3);
    assert_eq!(reader.take_lexing(), Vec::new());
}

#[test]
fn a_stream_kept_as_no_object_keeps_nothing() {
    let document = page_of(&["q"]);
    let mut reader = ContentReader::over(b"/A gs").keeping_lexing_as(None);
    read(&mut reader, &document, true, usize::MAX);
    assert_eq!(reader.take_lexing(), Vec::new());
}

#[test]
fn one_stream_read_whole_is_kept_as_its_object() {
    let data = b"/A gs <ABC> Tj /B#41 gs";
    let document = page_of(&["q"]);
    let object = ObjectId::new(9, 0);
    let mut reader = ContentReader::over(data).keeping_lexing_as(Some(object));
    read(&mut reader, &document, true, usize::MAX);
    let lexing = reader.take_lexing();
    let (strings, names) = alone(&document, data);
    assert_eq!(lexing.len(), 1);
    let part = lexing.first().expect("one part");
    assert_eq!(part.object, object);
    assert_eq!(part.hexadecimal, strings);
    assert_eq!(part.names, names);
}
