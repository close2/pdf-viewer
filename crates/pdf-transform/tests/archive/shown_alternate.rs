//! An image whose alternate this viewer draws is written as that alternate (review 2390 Q04,
//! `doc/adr/4143`).
//!
//! ISO 32000-2 §8.9.5.4, as Errata Collection 3's Issue #79 amends it: step d) draws "the first
//! alternate containing an OC entry specifying that its content is visible" in place of a base
//! image stating no `/OC`, and step c) the `DefaultForPrinting` alternate in print. ISO 19005-4
//! section 6.2.7.1 removes `/Alternates`; where an alternate is what was drawn, removing the entry
//! alone draws the base instead.

use super::*;

/// A 1 × 1 `DeviceRGB` image of one colour, as an object body.
fn one_colour(rgb: [u8; 3], extra: &str) -> String {
    String::from_utf8_lossy(&stream(
        &format!(
            "/Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceRGB \
             /BitsPerComponent 8 {extra} /Length 3"
        ),
        &rgb,
    ))
    .into_owned()
}

const BLUE: [u8; 3] = [0, 0, 255];
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];

/// Whether red is the strongest channel by a clear margin, whatever the output intent does to it.
fn reddest([r, g, b]: [u8; 3]) -> bool {
    r > g.saturating_add(32) && r > b.saturating_add(32)
}

/// Whether blue is the strongest channel by a clear margin.
fn bluest([r, g, b]: [u8; 3]) -> bool {
    b > r.saturating_add(32) && b > g.saturating_add(32)
}

/// A page drawing image 6 over the whole page: blue, stating `alternates`, beside a red image 7,
/// an optional content group 8 that `on` decides, and a green image 9.
fn an_image_with(alternates: &str, on: bool) -> Vec<u8> {
    let state = if on { "/ON [8 0 R]" } else { "/OFF [8 0 R]" };
    Conforming {
        catalog: format!("/OCProperties << /OCGs [8 0 R] /D << /Name (Default) {state} >> >>"),
        objects: vec![
            one_colour(BLUE, &format!("/Alternates {alternates}")),
            one_colour(RED, ""),
            "<< /Type /OCG /Name (Red) >>".to_owned(),
            one_colour(GREEN, ""),
        ],
        resources: "/XObject << /Im0 6 0 R >>".to_owned(),
        contents: Some((String::new(), b"q 612 0 0 792 0 0 cm /Im0 Do Q".to_vec())),
        ..Conforming::default()
    }
    .build()
}

/// The colour at the middle of the page as this viewer draws it on screen.
fn middle(bytes: &[u8]) -> [u8; 3] {
    use pdf_render::Rasterizer as _;
    let document = Document::open(bytes.to_vec()).expect("document");
    let page = pdf_model::Pages::new(&document).get(0).expect("page");
    let drawn = pdf_model::interpret(&document, &page);
    let target =
        pdf_render::TargetSpec::for_page(&drawn.display_list, 0.1, 32 << 20).expect("target");
    let raster = render_cpu::CpuRasterizer::new()
        .rasterize(&drawn.display_list, target)
        .expect("raster");
    let width = usize::try_from(raster.width).expect("a width in memory");
    let height = usize::try_from(raster.height).expect("a height in memory");
    let pixel = raster
        .data
        .chunks_exact(width.saturating_mul(4))
        .nth(height / 2)
        .and_then(|row| row.as_chunks::<4>().0.get(width / 2))
        .expect("the middle pixel");
    [pixel[0], pixel[1], pixel[2]]
}

const ROW: &str = "graphics/no-image-alternates-or-opi";

#[test]
fn the_alternate_drawn_on_screen_and_paper_takes_the_base_images_place() {
    let source = an_image_with("[<< /Image 7 0 R /OC 8 0 R >>]", true);
    let drawn = middle(&source);
    assert!(
        reddest(drawn),
        "the source draws the red alternate: {drawn:?}"
    );
    let (report, output) = to_part_four(&source);
    assert!(
        matches!(
            decision(&report, ROW),
            Decision::Stated {
                rewrite: Rewrite::ImageAlternatesAndOpi,
                ..
            }
        ),
        "{:?}",
        decision(&report, ROW)
    );
    let output = output.unwrap_or_else(|| panic!("{}", conversion(&report).render()));
    let held = holds(&output, Target::Four(Flavour::Plain));
    assert_eq!(held.verdict(), Verdict::Conforms, "{}", held.render());
    assert_eq!(
        middle(&output),
        drawn,
        "the archive draws what the source drew"
    );
}

#[test]
fn where_the_base_is_drawn_removing_the_entry_is_mechanical() {
    // The group is off, so step d) finds no visible alternate and step e) draws the base.
    let source = an_image_with("[<< /Image 7 0 R /OC 8 0 R >>]", false);
    let drawn = middle(&source);
    assert!(bluest(drawn), "the source draws the blue base: {drawn:?}");
    let (report, output) = to_part_four(&source);
    assert_eq!(
        decision(&report, ROW),
        Decision::Mechanical(Rewrite::ImageAlternatesAndOpi)
    );
    let output = output.unwrap_or_else(|| panic!("{}", conversion(&report).render()));
    assert_eq!(middle(&output), drawn);
}

#[test]
fn an_alternate_with_no_oc_is_never_shown_and_the_base_stays() {
    // Step d): "Alternates that have no OC entry shall not be shown."
    let source = an_image_with("[<< /Image 7 0 R >>]", true);
    let (report, output) = to_part_four(&source);
    assert_eq!(
        decision(&report, ROW),
        Decision::Mechanical(Rewrite::ImageAlternatesAndOpi)
    );
    assert!(bluest(middle(&output.expect("converts"))));
}

#[test]
fn screen_and_paper_drawing_different_renditions_is_refused_by_name() {
    // On screen step d) draws the red alternate; in print step c) draws the green one, which is
    // DefaultForPrinting. The archive can hold one image at that object.
    let source = an_image_with(
        "[<< /Image 7 0 R /OC 8 0 R >> << /Image 9 0 R /DefaultForPrinting true >>]",
        true,
    );
    let (report, output) = to_part_four(&source);
    let decided = decision(&report, ROW);
    let Decision::Refused(because) = decided else {
        panic!("refused by name: {decided:?}");
    };
    assert!(
        because.sentence().contains("on screen than in print"),
        "{}",
        because.sentence()
    );
    assert!(output.is_none());
}
