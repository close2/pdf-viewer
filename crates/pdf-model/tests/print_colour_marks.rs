//! ADR 4618's side table of a print interpretation's `ICCBased` colours (ISO 32000-2 §8.6.5.5;
//! ADR 4619): which solid fills and strokes carry their own components and profile, and why the
//! others are left in sRGB.
//!
//! The expectations are ADR 4618 point 2's conditions read against the clauses they name — an
//! opaque `Normal` mark with no soft mask (§11.3, §11.6.4.3), no §10.5 transfer function, no
//! §8.6.7 overprint, Table 51's initial intent with §8.6.5.9's `Default` compensation, painted onto
//! the page's own components — and the components the content stream states (§8.6.8's `sc`).

#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "fixtures built here, of a known shape"
)]

use std::fmt::Write as _;
use std::sync::Arc;

use pdf_model::optional_content::Purpose;
use pdf_model::view::ViewState;
use pdf_render::{ColoursInSrgb, Command, Paint};
use pdf_syntax::Document;

const PROFILE: &[u8] = include_bytes!("../../../data/icc/sRGB2014.icc");

fn hex_stream(dictionary: &str, data: &[u8]) -> String {
    let mut hex = String::new();
    for byte in data {
        write!(hex, "{byte:02X}").expect("write string");
    }
    format!(
        "<< {dictionary} /Filter /ASCIIHexDecode /Length {} >>\nstream\n{hex}>\nendstream",
        hex.len() + 1
    )
}

/// One page whose `/A` is `ICCBased` over sRGB2014, `/R` the same profile under a `/Range` other
/// than the unit interval, and `/I` an `Indexed` space over `/A`.
fn document(content: &str) -> Vec<u8> {
    let resources = "/ColorSpace << /A [/ICCBased 5 0 R] /R [/ICCBased 6 0 R] \
         /I [/Indexed [/ICCBased 5 0 R] 1 <000000336699>] >> \
         /ExtGState << /Half << /ca 0.5 /CA 0.5 >> /Over << /op true /OP true >> \
         /Off << /UseBlackPtComp /OFF >> /Mul << /BM /Multiply >> >> \
         /Font << /F << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> >>";
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << {resources} >> \
             /Contents 4 0 R >>"
        ),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len() + 1
        ),
        hex_stream("/N 3", PROFILE),
        hex_stream("/N 3 /Range [0 2 0 1 0 1]", PROFILE),
    ];
    let mut out = String::from("%PDF-2.0\n");
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        writeln!(out, "{} 0 obj\n{object}\nendobj", index + 1).expect("write object");
    }
    let xref = out.len();
    writeln!(out, "xref\n0 {}\n0000000000 65535 f ", objects.len() + 1).expect("xref");
    for offset in offsets {
        writeln!(out, "{offset:010} 00000 n ").expect("offset");
    }
    write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    )
    .expect("trailer");
    out.into_bytes()
}

fn interpret(content: &str, purpose: Purpose) -> pdf_model::content::Interpretation {
    let document = Document::open(document(content)).expect("the fixture parses");
    assert!(!document.was_recovered(), "the fixture's offsets are exact");
    let page = pdf_model::Pages::new(&document).get(0).expect("one page");
    let mut view = ViewState::of(&document);
    view.set_purpose(purpose);
    pdf_model::content::interpret_with(&document, &page, &view)
}

/// Every top-level fill and stroke, with whether it strokes.
fn painted(
    list: &pdf_render::DisplayList,
) -> Vec<(&Arc<pdf_render::Path>, pdf_render::Color, bool)> {
    list.commands()
        .iter()
        .filter_map(|command| match command {
            Command::Fill {
                path,
                paint: Paint::Solid(colour),
                ..
            } => Some((path, *colour, false)),
            Command::Stroke {
                path,
                paint: Paint::Solid(colour),
                ..
            } => Some((path, *colour, true)),
            _ => None,
        })
        .collect()
}

#[test]
fn an_opaque_iccbased_fill_carries_its_components_and_its_profile() {
    let print = interpret("/A cs 0.2 0.4 0.6 sc 10 10 50 50 re f", Purpose::Print);
    let [mark] = print.colour_marks.as_slice() else {
        panic!("one mark, not {:?}", print.colour_marks.len());
    };
    assert_eq!(mark.components, [0.2, 0.4, 0.6], "§8.6.8's operands");
    assert_eq!(
        &*mark.profile, PROFILE,
        "the stream's bytes after its filter"
    );
    assert!(!mark.stroke);
    let [(path, colour, false)] = painted(&print.display_list)[..] else {
        panic!("one fill");
    };
    assert!(
        Arc::ptr_eq(path, &mark.path),
        "the mark names the fill by identity"
    );
    assert_eq!(colour, mark.painted, "the colour the oracle painted");
    assert_eq!(print.colours_in_srgb, ColoursInSrgb::default());
}

#[test]
fn a_page_drawn_for_the_screen_records_no_colour() {
    let screen = interpret("/A cs 0.2 0.4 0.6 sc 10 10 50 50 re f", Purpose::View);
    assert_eq!(screen.colour_marks, []);
    assert_eq!(screen.colours_in_srgb, ColoursInSrgb::default());
}

#[test]
fn a_stroke_a_glyph_and_an_indexed_entry_are_marked() {
    let print = interpret(
        "/A CS 1 0 0 SC 2 w 10 10 m 100 100 l S \
         /A cs 0 1 0 sc BT /F 24 Tf 10 150 Td (H) Tj ET \
         /I cs 1 sc 120 10 30 30 re f",
        Purpose::Print,
    );
    let strokes: Vec<_> = print
        .colour_marks
        .iter()
        .filter(|mark| mark.stroke)
        .collect();
    assert_eq!(strokes.len(), 1);
    assert_eq!(strokes[0].components, [1.0, 0.0, 0.0]);
    // §8.6.6.3: entry 1 of the lookup string, `33 66 99`, over 255 in the base's components.
    let indexed = print
        .colour_marks
        .iter()
        .find(|mark| (mark.components[0] - f32::from(0x33_u8) / 255.0).abs() < 1e-6)
        .expect("the Indexed entry's base components");
    assert!((indexed.components[2] - f32::from(0x99_u8) / 255.0).abs() < 1e-6);
    assert!(
        print
            .colour_marks
            .iter()
            .any(|mark| !mark.stroke && mark.components == [0.0, 1.0, 0.0]),
        "the glyph's fill"
    );
    assert_eq!(print.colours_in_srgb.total(), 0);
}

#[test]
fn each_condition_of_adr_4618_point_2_leaves_the_colour_in_srgb_and_counts_why() {
    type Count = fn(&ColoursInSrgb) -> usize;
    let cases: [(&str, Count); 6] = [
        ("/Half gs", |counts| counts.transparency),
        ("/Mul gs", |counts| counts.transparency),
        ("/Over gs", |counts| counts.overprint),
        ("/Perceptual ri", |counts| counts.intent),
        ("/Off gs", |counts| counts.intent),
        ("", |counts| counts.profile),
    ];
    for (setting, count) in cases {
        let space = if setting.is_empty() { "/R" } else { "/A" };
        let print = interpret(
            &format!("{setting} {space} cs 0.2 0.4 0.6 sc 10 10 50 50 re f"),
            Purpose::Print,
        );
        assert!(
            print.colour_marks.is_empty(),
            "{setting:?} {space}: no mark"
        );
        assert_eq!(count(&print.colours_in_srgb), 1, "{setting:?} {space}");
        assert_eq!(
            print.colours_in_srgb.total(),
            1,
            "{setting:?} {space}: one reason"
        );
    }
}

#[test]
fn a_device_colour_is_neither_marked_nor_counted() {
    let print = interpret(
        "0.2 0.4 0.6 rg 10 10 50 50 re f 0 0 0 1 k 0 0 9 9 re f",
        Purpose::Print,
    );
    assert_eq!(print.colour_marks, []);
    assert_eq!(print.colours_in_srgb.total(), 0);
}
