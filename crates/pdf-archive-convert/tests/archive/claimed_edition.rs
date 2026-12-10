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

/// A part 2 page filling through two `ICCBased` spaces: one whose profile this reader does not
/// draw through and lacks the tags its edition requires, stating a `CalRGB` alternate, and one
/// claiming iccMAX that this reader draws through.
fn a_short_profile_beside_a_drawn_iccmax_one() -> Vec<u8> {
    let hex = |profile: &[u8]| {
        let mut hex = String::new();
        for byte in profile {
            let _ = write!(hex, "{byte:02X}");
        }
        hex.push('>');
        hex
    };
    let (short, claiming) = (
        hex(&a_profile_with_no_transform()),
        hex(&srgb_claiming_iccmax()),
    );
    Conforming {
        resources: "/ColorSpace << /C0 6 0 R /C1 8 0 R >>".to_owned(),
        objects: vec![
            "[/ICCBased 7 0 R]".to_owned(),
            format!(
                "<< /N 3 /Alternate [/CalRGB << /WhitePoint [0.9505 1 1.089] >>] /Filter \
                 /ASCIIHexDecode /Length {} >> stream\n{short}\nendstream",
                short.len()
            ),
            "[/ICCBased 9 0 R]".to_owned(),
            format!(
                "<< /N 3 /Filter /ASCIIHexDecode /Length {} >> stream\n{claiming}\nendstream",
                claiming.len()
            ),
        ],
        contents: Some((
            String::new(),
            b"/C0 cs 0.2 0.4 0.6 scn 10 10 50 50 re f /C1 cs 0.2 0.4 0.6 scn 70 70 50 50 re f"
                .to_vec(),
        )),
        ..Conforming::part_two()
    }
    .build()
}

/// Section 6.2.4.2's two readings share the alternate route, and each is answered or refused by
/// its own (2391-Y18): the short profile's tag row is answered by its alternate, and only the
/// edition row is refused, with the iccMAX sentence that is its own.
#[test]
fn one_readings_refusal_does_not_answer_for_the_other() {
    const TAGS: &str = "graphics/icc-profiles-carry-the-tags-a-permitted-edition-requires";
    let source = a_short_profile_beside_a_drawn_iccmax_one();
    let failed: Vec<&str> = holds(&source, Target::Two(Level::B))
        .failures()
        .map(|failed| failed.id)
        .collect();
    assert!(
        failed.contains(&ROW) && failed.contains(&TAGS),
        "the witness fails both rows: {failed:?}"
    );
    let (report, output) = to_part_two(&source);
    assert!(
        matches!(
            decision(&report, TAGS),
            Decision::Stated {
                rewrite: Rewrite::ProfileAlternateWritten,
                ..
            }
        ),
        "{:?}",
        decision(&report, TAGS)
    );
    let Decision::Refused(Because::NotBuiltYet(sentence)) = decision(&report, ROW) else {
        panic!("refused: {:?}", decision(&report, ROW));
    };
    assert!(sentence.contains("iccMAX"), "{sentence}");
    assert!(output.is_none());
}
