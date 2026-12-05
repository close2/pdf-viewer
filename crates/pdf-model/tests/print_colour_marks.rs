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

/// A CMYK profile of version 2, this tree's own assumed inks (`data/icc/PROVENANCE.md`).
const CMYK_PROFILE: &[u8] = include_bytes!("../../../data/icc/quorra-assumed-inks.icc");

/// Where a `DeviceCMYK` page states what its process colours mean.
#[derive(Clone, Copy)]
enum CmykMeaning {
    /// Nowhere: §10.4.2.5's conversion.
    Nothing,
    /// The catalog's `/OutputIntents` (§14.11.5), its one intent's `/DestOutputProfile` the CMYK
    /// profile.
    CatalogIntent,
    /// The catalog's `/OutputIntents` naming an RGB profile, and the page's own naming the CMYK
    /// one: the page-level intent "shall be used" (§14.11.5).
    PageIntent,
    /// The page's `/DefaultCMYK` (§8.6.5.6), over the same profile, and no intent.
    Default,
}

fn cmyk_document(content: &str, meaning: CmykMeaning) -> Vec<u8> {
    let intent = |profile: u32| {
        format!(
            "/OutputIntents [<< /Type /OutputIntent /S /GTS_PDFX \
             /OutputConditionIdentifier (Custom) /DestOutputProfile {profile} 0 R >>]"
        )
    };
    let (catalog, page, resources) = match meaning {
        CmykMeaning::Nothing => (String::new(), String::new(), String::new()),
        CmykMeaning::CatalogIntent => (intent(5), String::new(), String::new()),
        CmykMeaning::PageIntent => (intent(6), intent(5), String::new()),
        CmykMeaning::Default => (
            String::new(),
            String::new(),
            "/ColorSpace << /DefaultCMYK [/ICCBased 5 0 R] >>".to_owned(),
        ),
    };
    let objects = [
        format!("<< /Type /Catalog /Pages 2 0 R {catalog} >>"),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] {page} \
             /Resources << {resources} /ExtGState << /Half << /ca 0.5 >> >> >> /Contents 4 0 R >>"
        ),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len() + 1
        ),
        hex_stream("/N 4", CMYK_PROFILE),
        hex_stream("/N 3", PROFILE),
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

fn interpret_cmyk(content: &str, meaning: CmykMeaning) -> pdf_model::content::Interpretation {
    let document = Document::open(cmyk_document(content, meaning)).expect("the fixture parses");
    assert!(!document.was_recovered(), "the fixture's offsets are exact");
    let page = pdf_model::Pages::new(&document).get(0).expect("one page");
    let mut view = ViewState::of(&document);
    view.set_purpose(Purpose::Print);
    pdf_model::content::interpret_with(&document, &page, &view)
}

const CMYK_PAGE: &str = "0.6 0.2 0 0.1 k 10 10 50 50 re f 0 0.8 0.9 0 K 2 w 10 10 m 100 100 l S";

/// ADR 4621 point 2: a `DeviceCMYK` fill and stroke under a CMYK output intent carry their own
/// components (§8.6.8's `k` and `K`) and the intent's `/DestOutputProfile` bytes, and name the
/// commands the oracle painted.
#[test]
fn device_cmyk_under_a_cmyk_output_intent_carries_the_intents_profile() {
    for meaning in [CmykMeaning::CatalogIntent, CmykMeaning::PageIntent] {
        let print = interpret_cmyk(CMYK_PAGE, meaning);
        let [fill, stroke] = print.colour_marks.as_slice() else {
            panic!("two marks, not {:?}", print.colour_marks.len());
        };
        assert_eq!(
            fill.components,
            [0.6, 0.2, 0.0, 0.1],
            "§8.6.8's `k` operands"
        );
        assert!(!fill.stroke && stroke.stroke);
        assert_eq!(stroke.components, [0.0, 0.8, 0.9, 0.0]);
        for mark in [fill, stroke] {
            assert_eq!(&*mark.profile, CMYK_PROFILE, "the intent's profile");
        }
        let painted = painted(&print.display_list);
        assert_eq!(painted.len(), 2);
        assert!(Arc::ptr_eq(painted[0].0, &fill.path));
        assert_eq!(painted[0].1, fill.painted, "the colour the oracle painted");
        // Check 3's read-back converts the components under the profile with the oracle's own
        // default conversion (ADR 4626); the intent's colour must be that colour exactly.
        let profile = Arc::new(
            pdf_model::icc::Profile::parse(CMYK_PROFILE).expect("the CMYK profile parses"),
        );
        let read_back = pdf_model::colour::Conversion::new(
            pdf_model::colour::Compositing::Device,
            pdf_model::icc::Rendering::compensating(),
        )
        .paint(
            &pdf_model::colour::ColourSpace::Icc { profile },
            &fill.components,
        );
        assert_eq!(read_back, fill.painted, "the read-back's conversion");
        assert_eq!(print.colours_in_srgb, ColoursInSrgb::default());
    }
}

/// ADR 4621 point 3: with no output intent `DeviceCMYK` is §10.4.2.5's conversion, which no profile
/// states, so nothing is marked and nothing counted as left behind.
#[test]
fn device_cmyk_with_no_output_intent_is_neither_marked_nor_counted() {
    let print = interpret_cmyk(CMYK_PAGE, CmykMeaning::Nothing);
    assert_eq!(print.colour_marks, []);
    assert_eq!(print.colours_in_srgb.total(), 0);
}

/// ADR 4621 point 1: under `/DefaultCMYK` (§8.6.5.6) the colour is `ICCBased`, sent under the
/// default's own profile.
#[test]
fn device_cmyk_under_a_default_cmyk_carries_the_defaults_profile() {
    let print = interpret_cmyk(CMYK_PAGE, CmykMeaning::Default);
    assert_eq!(print.colour_marks.len(), 2);
    for mark in &print.colour_marks {
        assert_eq!(&*mark.profile, CMYK_PROFILE, "the default's profile");
    }
    assert_eq!(print.colour_marks[0].components, [0.6, 0.2, 0.0, 0.1]);
}

/// ADR 4618 point 2's conditions bind the intent's colours as they bind an `ICCBased` one.
#[test]
fn a_translucent_device_cmyk_under_an_intent_is_counted_not_marked() {
    let print = interpret_cmyk(
        "/Half gs 0.6 0.2 0 0.1 k 10 10 50 50 re f",
        CmykMeaning::CatalogIntent,
    );
    assert_eq!(print.colour_marks, []);
    assert_eq!(print.colours_in_srgb.transparency, 1);
    assert_eq!(print.colours_in_srgb.total(), 1);
}
