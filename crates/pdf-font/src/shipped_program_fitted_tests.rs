//! The fitted copy of a shipped face a filled field's font is given where its widths are not the
//! face's (`doc/questions/A2116`, ADR 5341), read back through this crate's own reader.

use std::borrow::Cow;
use std::collections::BTreeSet;

use skrifa::MetadataProvider as _;
use skrifa::string::StringId;

use super::{ShippedProgram, for_an_unembedded_font, loaded_as_written};
use crate::fixture::font_dictionary;
use crate::{Code, LoadedFont};

/// A `TrueType` Arial, described without a program, every code from 32 to 126 stated `width`
/// wide: not Liberation Sans' advances, which differ letter by letter.
fn arial_at(width: &str) -> String {
    format!(
        "/Subtype /TrueType /BaseFont /Arial /Encoding /WinAnsiEncoding /FirstChar 32 \
         /LastChar 126 /Widths [{}] /FontDescriptor << /Type /FontDescriptor /FontName /Arial \
         /Flags 32 /FontBBox [-665 -325 2000 1006] /ItalicAngle 0 /Ascent 905 /Descent -212 \
         /CapHeight 716 /StemV 80 >>",
        [width; 95].join(" ")
    )
}

/// The `name` records OpenType makes a font's identity — family, subfamily, unique, full and
/// PostScript names, and the typographic family — as the program states them.
fn identity_names(program: &[u8]) -> Vec<String> {
    let font = skrifa::FontRef::new(program).expect("the written program is an sfnt");
    [
        StringId::FAMILY_NAME,
        StringId::UNIQUE_ID,
        StringId::FULL_NAME,
        StringId::POSTSCRIPT_NAME,
        StringId::TYPOGRAPHIC_FAMILY_NAME,
    ]
    .into_iter()
    .flat_map(|id| {
        font.localized_strings(id)
            .map(|string| string.chars().collect::<String>())
            .collect::<Vec<_>>()
    })
    .collect()
}

/// The program given, the font as the save would write it read back, and the source as the
/// window draws it.
fn given(entries: &str, shown: &[u8]) -> (ShippedProgram, LoadedFont, LoadedFont) {
    let shown: BTreeSet<u8> = shown.iter().copied().collect();
    let (document, dict) = font_dictionary(entries);
    let program = for_an_unembedded_font(&document, &dict, "F1", &shown)
        .expect("a fitted copy of the face is given");
    let written =
        loaded_as_written(&document, &dict, "F1", &program).expect("the written font reads back");
    let source = LoadedFont::load(&document, &dict, "F1").expect("the source loads");
    (program, written, source)
}

/// ISO 14289-1 section 7.21.5, read back: every glyph the value shows is advanced by the program
/// as the dictionary states — no more than 1/1000 unit apart — and the dictionary's width is the
/// producer's, the one the window laid the text out at.
fn advances_are_the_widths(written: &LoadedFont, source: &LoadedFont, shown: &[u8], width: f32) {
    for &byte in shown {
        let code = Code::single_byte(byte);
        let own = written
            .program_advance(code)
            .expect("the written program advances every shown glyph");
        assert!(
            (own - written.advance(code)).abs() <= 0.001,
            "code {byte}: the program's {own} against the dictionary's {}",
            written.advance(code)
        );
        assert_eq!(
            written.advance(code).to_bits(),
            source.advance(code).to_bits()
        );
        assert_eq!(written.advance(code).to_bits(), width.to_bits());
    }
}

/// A2116: the viewer draws Liberation Sans fitted to widths of 500 — ADR 0358's one scale, the
/// median ratio — and the font is given a copy of the face with that fitting written into its
/// outlines and each shown glyph's advance restated to 500. The copy is this program's own: no
/// identity record names the face, whose licence reserves "Liberation" for the unmodified program.
#[test]
fn a_font_the_window_fits_is_given_the_face_fitted_and_renamed() {
    let shown = b"Jane Doe";
    let (program, written, source) = given(&arial_at("500"), shown);
    assert!(source.stretch() < 1.0, "the window draws the face fitted");
    assert!(
        matches!(program.program, Cow::Owned(_)),
        "a copy, not the face"
    );
    assert_eq!((program.key, program.length1), ("FontFile2", true));
    advances_are_the_widths(&written, &source, shown, 0.5);
    let names = identity_names(&program.program);
    assert!(!names.is_empty(), "the copy states its identity");
    assert!(
        names.iter().all(|name| !name.contains("Liberation")),
        "{names:?}"
    );
    assert!(
        identity_names(include_bytes!(
            "../../../data/standard-fonts/LiberationSans-Regular.ttf"
        ))
        .iter()
        .any(|name| name.contains("Liberation")),
        "the face itself is named Liberation"
    );
}

/// Widths wider than the face's, which the window draws at the face's own shapes (ADR 0358
/// condenses only): the copy's outlines are the face's, and its advances the widths.
#[test]
fn a_font_laid_out_wider_than_the_face_is_given_its_widths_at_the_faces_shapes() {
    let shown = b"Jane";
    let (program, written, source) = given(&arial_at("700"), shown);
    assert_eq!(source.stretch().to_bits(), 1.0_f32.to_bits());
    assert!(matches!(program.program, Cow::Owned(_)));
    advances_are_the_widths(&written, &source, shown, 0.7);
    for &byte in shown {
        let code = Code::single_byte(byte);
        let (before, after) = (
            source.outline(code).expect("the window draws the glyph"),
            written.outline(code).expect("the copy draws the glyph"),
        );
        // The embedded program is wound as a `glyf` program states it; the nonzero rule fills
        // either winding alike, and `draws_as_written` at no distance compares the points.
        assert!(
            crate::fitted::draws_as_written(&before, &after, 0.0),
            "code {byte}: restating an advance moves no point"
        );
    }
}

/// One program states one advance per glyph: two shown codes reaching one glyph at two widths
/// cannot both be the program's, and the font is refused.
#[test]
fn two_codes_reaching_one_glyph_at_two_widths_are_refused() {
    let mut widths = vec!["500"; 95];
    // `/Differences` sends code 66 to `A` as well, stated wider than code 65.
    widths[66 - 32] = "600";
    let entries = format!(
        "/Subtype /TrueType /BaseFont /Arial /Encoding << /Type /Encoding /BaseEncoding \
         /WinAnsiEncoding /Differences [66 /A] >> /FirstChar 32 /LastChar 126 /Widths [{}] \
         /FontDescriptor << /Type /FontDescriptor /FontName /Arial /Flags 32 /FontBBox [-665 \
         -325 2000 1006] /ItalicAngle 0 /Ascent 905 /Descent -212 /CapHeight 716 /StemV 80 >>",
        widths.join(" ")
    );
    let (document, dict) = font_dictionary(&entries);
    assert_eq!(
        for_an_unembedded_font(&document, &dict, "F1", &BTreeSet::from(*b"AB")).err(),
        Some(super::NotEmbedded::WidthsNotTheFaces)
    );
}
