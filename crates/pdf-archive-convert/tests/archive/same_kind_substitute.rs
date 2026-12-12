//! A face Table 124 admits under the dictionary's own subtype is embedded under the file's own
//! dictionary, and the font as written selects, code by code, the glyph the window drew the font
//! from (ISO 32000-2 §9.6.5.2, §9.6.5.4; review 2380 finding V05).
//!
//! The window reaches a substitute's glyphs by the substitute's route — a code's name, through the
//! encoding, looked up in the face. Once the face is embedded a reader selects by §9.6.5.4 under
//! the file's own `/Flags` and `/Encoding` instead. The two agree where the dictionary is
//! non-symbolic and every name it reaches is one the face's Unicode `cmap` answers; these tests
//! hold the output to that agreement, and hold a dictionary on which they would part to a refusal
//! rather than a page whose letters change.

use super::*;

/// A page showing every code from 32 to 255 in an unembedded simple font of `subtype` named
/// `base`, its descriptor's `/Flags` `flags`, its dictionary stating `encoding`.
fn showing_every_code(subtype: &str, base: &str, flags: u32, encoding: &str) -> Vec<u8> {
    let mut shown = String::new();
    for code in 32_u8..=255 {
        let _ = write!(shown, "\\{code:03o}");
    }
    let widths = vec!["500"; 224].join(" ");
    Conforming {
        resources: "/Font << /F1 6 0 R >> /ColorSpace << /CS0 [/CalGray << /WhitePoint \
                    [0.9505 1.0 1.089] >>] >>"
            .to_owned(),
        contents: Some((
            String::new(),
            format!("/CS0 cs 0 sc BT /F1 12 Tf 10 100 Td ({shown}) Tj ET").into_bytes(),
        )),
        objects: vec![
            format!(
                "<< /Type /Font /Subtype /{subtype} /BaseFont /{base} /FirstChar 32 /LastChar 255 \
                 /Widths [{widths}] /FontDescriptor 7 0 R {encoding} >>"
            ),
            format!(
                "<< /Type /FontDescriptor /FontName /{base} /Flags {flags} \
                 /FontBBox [-665 -325 2000 1006] /ItalicAngle 0 /Ascent 905 /Descent -212 \
                 /CapHeight 716 /StemV 80 >>"
            ),
        ],
        ..Conforming::part_two()
    }
    .build()
}

/// The font `F1` (object 6) of `bytes` as the window loads it.
fn loaded(bytes: &[u8]) -> (pdf_font::LoadedFont, bool) {
    let document = Document::open_with_limits(bytes.to_vec(), Limits::DEFAULT).expect("it opens");
    let font = document.get(ObjectId::new(6, 0));
    let font = font.as_dict().expect("object 6 is the font");
    let loaded = pdf_font::LoadedFont::load(&document, font, "F1").expect("the font loads");
    let substituted = loaded.is_substituted();
    (loaded, substituted)
}

/// The outline `font` draws `code` with, wound one way and with its horizontal coordinates divided
/// by `stretch`: the window winds a substitute's glyphs counter-clockwise and leaves an embedded
/// program's as drawn (ADR 0396), §8.5.3.3's two rules paint a lone glyph alike either way, and
/// the scale the window fits a substitute at to the file's widths is the loss `substitute-stretch`
/// that embedding the face removes (`doc/adr/2262`), not a glyph of another shape.
fn wound(font: &pdf_font::LoadedFont, code: u8, stretch: f32) -> Option<Vec<[f32; 2]>> {
    use pdf_render::PathCommand;
    font.outline(pdf_font::Code::single_byte(code)).map(|path| {
        let path = if path.signed_area() < 0.0 {
            path.reversed()
        } else {
            pdf_render::Path::clone(&path)
        };
        let mut points = Vec::new();
        for command in path.commands().iter().copied() {
            match command {
                PathCommand::MoveTo(point) | PathCommand::LineTo(point) => points.push(point),
                PathCommand::CurveTo(one, two, point) => points.extend([one, two, point]),
                PathCommand::Close => points.push(pdf_render::Point {
                    x: f32::NAN,
                    y: f32::NAN,
                }),
            }
        }
        points
            .into_iter()
            .map(|point| [point.x / stretch, point.y])
            .collect()
    })
}

/// Whether two outlines from [`wound`] are one shape, to the rounding a quadratic outline's
/// elevation to cubics and one division leave (`pdf_font::fitted::ELEVATION_ROUNDING`).
fn same_shape(before: Option<&[[f32; 2]]>, after: Option<&[[f32; 2]]>) -> bool {
    let near = |a: f32, b: f32| (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-3;
    match (before, after) {
        (None, None) => true,
        (Some(before), Some(after)) => {
            before.len() == after.len()
                && before
                    .iter()
                    .zip(after)
                    .all(|(a, b)| near(a[0], b[0]) && near(a[1], b[1]))
        }
        _ => false,
    }
}

/// Holds the font as written in `output` to the font the window drew from `before`, code by code.
fn draws_as_the_window_drew(before: &pdf_font::LoadedFont, output: &[u8], target: Target) {
    let (after, substituted) = loaded(output);
    assert!(!substituted, "{target}: the face is embedded");
    for code in 32_u8..=255 {
        let (was, is) = (
            wound(before, code, before.stretch()),
            wound(&after, code, after.stretch()),
        );
        assert!(
            same_shape(was.as_deref(), is.as_deref()),
            "{target}: code {code} draws another glyph once embedded: {was:?} became {is:?}"
        );
    }
}

/// The encoding the review's first test names: `/WinAnsiEncoding` with two `/Differences`.
const WIN_ANSI_AND_TWO: &str = "/Encoding << /Type /Encoding /BaseEncoding /WinAnsiEncoding \
                                /Differences [128 /Euro 150 /endash] >>";

/// Converts `source` to both targets, the losses of embedding a shipped face authorised, and
/// holds each output to the window's drawing of it; returns each target's conversion report.
fn converted_as_drawn(source: &[u8]) -> Vec<Converted> {
    let (before, substituted) = loaded(source);
    assert!(substituted, "the source embeds no program");
    let mut reports = Vec::new();
    for target in [Target::Two(Level::B), Target::Four(Flavour::Plain)] {
        let (report, output) = convert(source, target, the_face_losses_authorised());
        let output = written(&report, output);
        assert_eq!(
            holds(&output, target).verdict(),
            Verdict::Conforms,
            "{target}"
        );
        draws_as_the_window_drew(&before, &output, target);
        reports.push(report);
    }
    reports
}

/// The review's first test: Liberation under the file's own non-symbolic `TrueType` dictionary,
/// read by §9.6.5.4's names through the face's (3, 1) subtable.
#[test]
fn a_same_kind_face_draws_every_code_the_window_drew() {
    converted_as_drawn(&showing_every_code(
        "TrueType",
        "Arial",
        32,
        WIN_ANSI_AND_TWO,
    ));
}

/// The review's candidate: the same dictionary flagged symbolic, whose `/Encoding` §9.6.5.4 then
/// ignores.
#[test]
fn a_symbolic_dictionary_given_a_same_kind_face_draws_every_code_the_window_drew() {
    converted_as_drawn(&showing_every_code(
        "TrueType",
        "Arial",
        4,
        WIN_ANSI_AND_TWO,
    ));
}

/// A `Type1` dictionary given the shipped Compact Font Format face, read by §9.6.5.2's names in
/// the program's own charset, with names Annex D does not hold and one the face lacks.
#[test]
fn a_type1_dictionary_given_a_same_kind_face_draws_every_code_the_window_drew() {
    converted_as_drawn(&showing_every_code(
        "Type1",
        "Helvetica",
        32,
        "/Encoding << /Type /Encoding /BaseEncoding /WinAnsiEncoding /Differences [65 /uni0042 \
         66 /afii10017 67 /g12 68 /foo 69 /Zcaron 70 /f_f] >>",
    ));
}

/// A non-symbolic `TrueType` dictionary stating no `/Encoding`: the window reaches code 0o361's
/// `ae` through the standard encoding, and the face as written would reach the glyph its (1, 0)
/// subtable gives the code (§9.6.5.4's route "when the font has no Encoding entry"). The face is
/// written beside the restatement of its `cmap` that sends every code back to the face's own glyph,
/// and only there (`doc/adr/6685`).
#[test]
fn a_face_whose_stated_route_reaches_other_glyphs_is_written_beside_its_restated_cmap() {
    let reports = converted_as_drawn(&showing_every_code("TrueType", "Arial", 32, ""));
    for report in &reports {
        assert!(
            conversion(report).decided.iter().any(|decided| matches!(
                decided.decision,
                Decision::Stated {
                    rewrite: Rewrite::TrueTypeCmapRestated,
                    ..
                }
            )),
            "the route is restated"
        );
    }
}

/// A page showing `shown` in an unembedded `Type1` standard font named `base`, its descriptor
/// symbolic (`/Flags 4`), its dictionary stating no `/Encoding` and no `/Widths`: Isartor
/// `6-3-4-t01-fail-f`'s font, on one page.
fn a_symbolic_standard_font_with_no_encoding(base: &str, shown: &[u8]) -> Vec<u8> {
    let mut text = String::new();
    for code in shown {
        let _ = write!(text, "\\{code:03o}");
    }
    Conforming {
        resources: "/Font << /F1 6 0 R >> /ColorSpace << /CS0 [/CalGray << /WhitePoint \
                    [0.9505 1.0 1.089] >>] >>"
            .to_owned(),
        contents: Some((
            String::new(),
            format!("/CS0 cs 0 sc BT /F1 40 Tf 10 100 Td ({text}) Tj ET").into_bytes(),
        )),
        objects: vec![
            format!("<< /Type /Font /Subtype /Type1 /BaseFont /{base} /FontDescriptor 7 0 R >>"),
            format!(
                "<< /Type /FontDescriptor /FontName /{base} /Flags 4 /FontBBox [-1 -143 981 820] \
                 /ItalicAngle 0 /Ascent 800 /Descent -200 /CapHeight 700 /StemV 90 >>"
            ),
        ],
        ..Conforming::part_two()
    }
    .build()
}

/// Converts `source` to both targets, the losses of embedding a shipped face authorised, and
/// holds each code of `shown` to the window's drawing of it; returns each target's output.
///
/// Only the shown codes, because only they are drawn: an unshown code is named by no
/// `/Differences` entry and reaches whatever the program's built-in encoding gives it, which no
/// mark on the page asks about.
fn shown_codes_as_drawn(source: &[u8], shown: &[u8]) -> Vec<Vec<u8>> {
    let (before, substituted) = loaded(source);
    assert!(substituted, "the source embeds no program");
    let mut outputs = Vec::new();
    for target in [Target::Two(Level::B), Target::Four(Flavour::Plain)] {
        let (report, output) = convert(source, target, the_face_losses_authorised());
        let output = written(&report, output);
        assert_eq!(
            holds(&output, target).verdict(),
            Verdict::Conforms,
            "{target}"
        );
        let font = conversion(&report).substituted.first().expect("one font");
        assert_eq!(
            font.described,
            Some(pdf_archive_convert::Described::ShownNamesStated),
            "{target}"
        );
        let (after, substituted) = loaded(&output);
        assert!(!substituted, "{target}: the face is embedded");
        for code in shown.iter().copied() {
            let (was, is) = (
                wound(&before, code, before.stretch()),
                wound(&after, code, after.stretch()),
            );
            assert!(was.is_some(), "{target}: the window drew code {code}");
            assert!(
                same_shape(was.as_deref(), is.as_deref()),
                "{target}: code {code} draws another glyph once embedded: {was:?} became {is:?}"
            );
        }
        outputs.push(output);
    }
    outputs
}

/// The `/Differences` the written font `F1` states, as (code, name) pairs.
fn stated_differences(output: &[u8]) -> Vec<(u8, String)> {
    let document = Document::open_with_limits(output.to_vec(), Limits::DEFAULT).expect("it opens");
    let font = document.get(ObjectId::new(6, 0));
    let font = font.as_dict().expect("object 6 is the font");
    let encoding = document.get_key(font, "Encoding");
    let encoding = encoding
        .as_dict()
        .expect("an encoding dictionary is stated");
    assert!(
        document.get_key(encoding, "BaseEncoding").is_null(),
        "no base encoding is stated"
    );
    let differences = document.get_key(encoding, "Differences");
    let mut pairs = Vec::new();
    let mut code = 0_u8;
    for item in differences.as_array().expect("an array") {
        match item {
            pdf_syntax::object::Object::Integer(at) => code = u8::try_from(*at).expect("a code"),
            pdf_syntax::object::Object::Name(name) => {
                pairs.push((code, String::from_utf8_lossy(name.as_bytes()).into_owned()));
                code = code.wrapping_add(1);
            }
            other => panic!("not a code or a name: {other:?}"),
        }
    }
    pairs
}

/// `ZapfDingbats` symbolic with no `/Encoding`, showing six check-box marks (a check, a cross, a
/// circle, a square, a diamond, a star; ISO 32000-2 Annex D.6 gives their codes): the shipped
/// face is a Compact Font Format program with no encoding of its own, so §9.6.5.2 would reach
/// `four` for code 52 where the window drew `a20`. The font states the names the window drew each
/// shown code from, and those alone, and is written (`doc/adr/6773`).
#[test]
fn a_symbolic_standard_font_with_no_encoding_states_the_names_it_was_drawn_by() {
    let shown = b"48lnuH";
    let source = a_symbolic_standard_font_with_no_encoding("ZapfDingbats", shown);
    let (before, _) = loaded(&source);
    let mut expected: Vec<(u8, String)> = shown
        .iter()
        .map(|code| {
            let name = before
                .selected_glyph_name(pdf_font::Code::single_byte(*code))
                .expect("the window drew a named glyph");
            (*code, name.to_owned())
        })
        .collect();
    expected.sort_unstable();
    assert_eq!(
        expected.first().map(|(_, name)| name.as_str()),
        Some("a20"),
        "§9.6.5.2 over ZapfDingbats' own encoding: code 52 is the check mark"
    );
    for output in shown_codes_as_drawn(&source, shown) {
        assert_eq!(stated_differences(&output), expected);
    }
}

/// The same for Symbol, whose shipped face's built-in standard encoding would reach `a`, `b` and
/// `g` where the window drew `alpha`, `beta` and `gamma`.
#[test]
fn a_symbolic_symbol_font_with_no_encoding_states_the_names_it_was_drawn_by() {
    let shown = b"abg\xd6";
    let source = a_symbolic_standard_font_with_no_encoding("Symbol", shown);
    for output in shown_codes_as_drawn(&source, shown) {
        let names: Vec<String> = stated_differences(&output)
            .into_iter()
            .map(|(_, name)| name)
            .collect();
        assert_eq!(names, ["alpha", "beta", "gamma", "radical"]);
    }
}
