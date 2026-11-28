//! An `ICCBased` profile whose header claims ICC.2's iccMAX, answered by what this reader drew
//! through it (`doc/adr/3914`).
//!
//! ISO 19005-2 section 6.2.4.2 names four ICC specifications, every one an edition of ICC.1, and
//! a header version of 5 or more names iccMAX instead. Where this reader cannot draw through such
//! a profile, ISO 32000-2 §8.6.5.5's Table 65 alternate is what the page showed, and writing it
//! states the page as it was shown; where it draws through it, the requirement is refused.

use super::*;

const ROW: &str = "graphics/icc-profiles-claim-a-permitted-edition";

/// The shipped sRGB profile, its header's major version set to 5.
fn srgb_claiming_iccmax() -> Vec<u8> {
    let mut profile = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/icc/sRGB2014.icc"
    ))
    .expect("the shipped profile is in the tree");
    profile[8] = 5;
    profile
}

/// The same, with the connection space iccMAX leaves zero where a spectral one is used, which
/// this reader does not draw through.
fn an_iccmax_profile_this_reader_cannot_draw() -> Vec<u8> {
    let mut profile = srgb_claiming_iccmax();
    profile[20..24].copy_from_slice(&[0; 4]);
    assert!(pdf_model::icc::Profile::parse(&profile).is_none());
    profile
}

#[test]
fn an_iccmax_profile_this_reader_cannot_draw_through_is_written_as_its_alternate() {
    let alternate = "/Alternate [/CalRGB << /WhitePoint [0.9505 1 1.089] >>]";
    let source = an_icc_space(&an_iccmax_profile_this_reader_cannot_draw(), alternate);
    assert!(
        holds(&source, Target::Two(Level::B))
            .failures()
            .any(|failed| failed.id == ROW),
        "the witness fails the row before anything is converted"
    );
    let (report, output) = to_part_two(&source);
    assert!(
        matches!(
            decision(&report, ROW),
            Decision::Stated {
                rewrite: Rewrite::ProfileAlternateWritten,
                ..
            }
        ),
        "{:?}",
        decision(&report, ROW)
    );
    let output = output.unwrap_or_else(|| panic!("{}", conversion(&report).render()));
    let held = holds(&output, Target::Two(Level::B));
    assert_eq!(held.verdict(), Verdict::Conforms, "{}", held.render());
    let text = String::from_utf8_lossy(&output);
    assert!(!text.contains("ICCBased") && text.contains("CalRGB"));
    assert_eq!(drawn(&source), drawn(&output));
}

#[test]
fn an_iccmax_profile_this_reader_draws_through_is_refused() {
    let profile = srgb_claiming_iccmax();
    assert!(pdf_model::icc::Profile::parse(&profile).is_some());
    let (report, output) = to_part_two(&an_icc_space(&profile, ""));
    let Decision::Refused(Because::NotBuiltYet(sentence)) = decision(&report, ROW) else {
        panic!("refused: {:?}", decision(&report, ROW));
    };
    assert!(sentence.contains("iccMAX"), "{sentence}");
    assert!(output.is_none());
}
