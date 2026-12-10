//! The colour specification a `JPXDecode` image keeps is the one this viewer drew (review 2390
//! Q05, `doc/adr/4144`).
//!
//! ISO 32000-2 §7.4.9 has a processor "attempt to use the one with the highest precedence and best
//! approximation value", and this viewer draws by that order (`pdf_model`'s choice, ADR 1383). The
//! remedy keeps one box and removes the rest, so where it kept another than the drawn one the
//! output drew another colour; these fixtures rank by precedence where APPROX alone would choose
//! otherwise.

use super::*;

/// `METH` 1 with an enumerated space, Table I-9, at the given `PREC` and `APPROX`.
fn ranked_enumerated(precedence: i8, approximation: u8, space: u32) -> Vec<u8> {
    let mut payload = vec![1, precedence.to_be_bytes()[0], approximation];
    payload.extend_from_slice(&space.to_be_bytes());
    jp2_box(*b"colr", &payload)
}

/// Every `colr` box left in the output, as `(METH, PREC, APPROX, EnumCS)`.
fn kept_boxes(bytes: &[u8]) -> Vec<(u8, i8, u8, Option<u32>)> {
    let document =
        Document::open_with_limits(bytes.to_vec(), Limits::DEFAULT).expect("the output opens");
    for number in document.xref().object_numbers() {
        let pdf_syntax::object::Object::Stream(stream) = document.get(ObjectId::new(number, 0))
        else {
            continue;
        };
        if let Ok(headers) = pdf_model::jpeg2000::Headers::parse(&stream.data)
            && !headers.colour.is_empty()
        {
            return headers
                .colour
                .iter()
                .map(|colour| {
                    (
                        colour.method,
                        colour.precedence,
                        colour.approximation,
                        colour.enumerated,
                    )
                })
                .collect();
        }
    }
    panic!("the converted file still holds the JPXDecode image");
}

fn fallback_only() -> Authorisations {
    Authorisations {
        jpeg2000_colour_fallback: true,
        ..Authorisations::default()
    }
}

/// sRGB, sYCC and greyscale, ISO/IEC 15444-1 Table I-9's enumerated codes.
const SRGB: u32 = 16;
const GREYSCALE: u32 = 17;
const SYCC: u32 = 18;

#[test]
fn a_higher_precedence_outranks_the_box_marked_best() {
    // Box 1 is marked best (APPROX 1) at precedence 0; box 2 states precedence 1 at APPROX 2.
    // §7.4.9 puts precedence first, so the source draws box 2, sYCC; the third box's vendor method
    // is what fails the part's method row and sends the image to the remedy.
    let source = a_jpx_image_with(&[
        ranked_enumerated(0, 1, SRGB),
        ranked_enumerated(1, 2, SYCC),
        jp2_colour(4, 3, b"a vendor colour method"),
    ]);
    let source_data = jp2_file(&[
        ranked_enumerated(0, 1, SRGB),
        ranked_enumerated(1, 2, SYCC),
        jp2_colour(4, 3, b"a vendor colour method"),
    ]);
    assert_eq!(
        pdf_model::image::jpx_drawn_specification(&source_data),
        Some(1),
        "the viewer draws the second box"
    );
    let target = Target::Four(Flavour::Plain);
    let (report, output) = convert(&source, target, fallback_only());
    let output = output.unwrap_or_else(|| panic!("{}", conversion(&report).render()));
    assert_eq!(holds(&output, target).verdict(), Verdict::Conforms);
    assert_eq!(kept_boxes(&output), vec![(1, 1, 2, Some(SYCC))]);
}

#[test]
fn among_unmarked_boxes_the_higher_precedence_is_kept() {
    // Every APPROX is zero, so ISO/IEC 15444-1:2000 I.5.3.3's first-box rule would keep sRGB;
    // the second box's precedence 1 is what §7.4.9 ranks first, and what the window drew.
    let source = a_jpx_image_with(&[ranked_enumerated(0, 0, SRGB), ranked_enumerated(1, 0, SYCC)]);
    let target = Target::Four(Flavour::Plain);
    let (report, output) = convert(&source, target, fallback_only());
    let output = output.unwrap_or_else(|| panic!("{}", conversion(&report).render()));
    assert_eq!(holds(&output, target).verdict(), Verdict::Conforms);
    assert_eq!(kept_boxes(&output), vec![(1, 1, 0, Some(SYCC))]);
}

#[test]
fn two_boxes_marked_best_keep_the_one_this_viewer_drew() {
    // Equal precedence and approximation: §7.4.9 leaves the tie, and this viewer drew the first
    // in file order (ADR 1383). That choice was made when the source was drawn, so the output
    // keeps it rather than refusing.
    let source = a_jpx_image_with(&[
        ranked_enumerated(0, 1, SRGB),
        ranked_enumerated(0, 1, GREYSCALE),
    ]);
    let target = Target::Four(Flavour::Plain);
    let (report, output) = convert(&source, target, fallback_only());
    let output = output.unwrap_or_else(|| panic!("{}", conversion(&report).render()));
    assert_eq!(holds(&output, target).verdict(), Verdict::Conforms);
    assert_eq!(kept_boxes(&output), vec![(1, 0, 1, Some(SRGB))]);
}

#[test]
fn a_declared_colour_space_leaves_the_standards_rules_in_charge() {
    // §7.4.9: a dictionary's /ColorSpace sets every box aside, so no box was drawn and the box
    // marked best is the one kept, as before.
    let data = jp2_file(&[
        ranked_enumerated(0, 1, SRGB),
        ranked_enumerated(1, 2, SYCC),
        jp2_colour(4, 3, b"a vendor colour method"),
    ]);
    let source = Conforming {
        resources: "/XObject << /Im0 6 0 R >>".to_owned(),
        binary_objects: vec![stream(
            &format!(
                "/Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceRGB \
                 /Filter /JPXDecode /Length {}",
                data.len()
            ),
            &data,
        )],
        ..Conforming::default()
    }
    .build();
    let target = Target::Four(Flavour::Plain);
    let (report, output) = convert(&source, target, fallback_only());
    let output = output.unwrap_or_else(|| panic!("{}", conversion(&report).render()));
    assert_eq!(kept_boxes(&output), vec![(1, 0, 1, Some(SRGB))]);
}
