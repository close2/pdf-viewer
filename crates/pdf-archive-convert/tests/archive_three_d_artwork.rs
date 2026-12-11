//! `archive_three_d_artwork`: the converter's answers where a 3D annotation's artwork is the one
//! use of a colour space on its page.
//!
//! ISO 32000-2 Table 311 gives a 3D stream a `ColorSpace` entry, and ISO 19005-4's Annex B.2.3 has
//! the artwork specified in the space it names, so the PDF/A-4e rows judge that space as a use on
//! the page the annotation is on (ADRs 6486 and 6525). Each fixture below is a conforming PDF/A-4e
//! document whose page draws nothing of its own and carries one 3D annotation, beside the file's
//! own output intent over the press profile this tree ships: the one question it asks is whether
//! the converter answers the artwork's space as it answers a space the page's content selects.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test code: a fixture that cannot be converted, and a requirement the converter was \
              expected to decide about and did not, must both fail loudly"
)]

#[path = "archive/shared.rs"]
#[expect(
    dead_code,
    reason = "the archive suite's fixture builder, of which these tests use the document and the \
              verdict alone"
)]
mod shared;
use shared::{Conforming, PRESS, holds, plan_from, stream};

use pdf_archive::{Flavour, Target, Verdict};
use pdf_archive_convert::{Converted, Decision, Rewrite};
use pdf_syntax::{Document, Limits};
use pdf_transform::{Budget, MemorySinks, Policy, Source};

/// The PDF/A-4e target every fixture here is converted to: Annex B.2 admits the 3D annotation.
const TARGET: Target = Target::Four(Flavour::E);

/// A PDF/A-4e document whose page carries one 3D annotation, object 6, whose 3D stream, object 7,
/// names `space`; object 8 is the file's PDF/A output intent, object 9 the annotation's normal
/// appearance and object 10 the shipped press profile the intent states.
fn artwork_naming(space: &str) -> Vec<u8> {
    Conforming {
        target: TARGET,
        catalog: "/OutputIntents [8 0 R]".to_owned(),
        page: "/Annots [6 0 R]".to_owned(),
        objects: vec![
            "<< /Type /Annot /Subtype /3D /Rect [20 30 60 70] /F 4 /3DD 7 0 R \
             /AP << /N 9 0 R >> >>"
                .to_owned(),
            format!(
                "<< /Type /3D /Subtype /U3D /ColorSpace {space} /Length 1 >> stream\nx\nendstream"
            ),
            "<< /Type /OutputIntent /S /GTS_PDFA1 /OutputConditionIdentifier (Custom) \
             /DestOutputProfile 10 0 R >>"
                .to_owned(),
        ],
        binary_objects: vec![
            stream(
                "/Type /XObject /Subtype /Form /BBox [0 0 40 40] /Length 15",
                b"0 0 40 40 re f\n",
            ),
            stream(
                &format!("/N 4 /Alternate /DeviceCMYK /Length {}", PRESS.len()),
                PRESS,
            ),
        ],
        ..Conforming::default()
    }
    .build()
}

/// Converts `bytes` to [`TARGET`] with nothing configured, answering the report and the output.
fn convert(bytes: &[u8]) -> (Converted, Vec<u8>) {
    let sinks = MemorySinks::new();
    let report = pdf_archive_convert::convert(
        &plan_from("", TARGET),
        &[&Source::new(bytes.to_vec())],
        &sinks,
        &Policy::default(),
        &Budget::default(),
    )
    .expect("the conversion applies");
    let output = sinks.into_outputs().pop().map(|(_, bytes)| bytes);
    let output = output.unwrap_or_else(|| panic!("{}", report.conversion.render()));
    (report, output)
}

/// The rewrite the conversion stated for `requirement`, which must have failed in the source.
fn stated(report: &Converted, requirement: &str) -> Rewrite {
    let decided = report
        .conversion
        .decided
        .iter()
        .find(|decided| decided.requirement == requirement)
        .unwrap_or_else(|| panic!("{requirement} did not fail in the source"))
        .decision
        .clone();
    let Decision::Stated { rewrite, .. } = decided else {
        panic!("{requirement} is answered by a stated rewrite: {decided:?}");
    };
    rewrite
}

#[test]
fn a_page_whose_only_rgb_is_three_d_artwork_takes_a_default_rgb_beside_a_cmyk_intent() {
    // ISO 19005-4 section 6.2.4.3 licenses DeviceRGB through an RGB destination profile or a
    // device independent DefaultRGB, and the file's one intent is a CMYK press's — so the
    // converter writes the second, and ISO 32000-2's erratum #18 to Table 311 has the page's
    // DefaultRGB stand in for the artwork's DeviceRGB (ADR 6486). The page draws nothing else.
    let source = artwork_naming("/DeviceRGB");
    assert_ne!(holds(&source, TARGET).verdict(), Verdict::Conforms);
    let (report, output) = convert(&source);
    assert_eq!(
        stated(
            &report,
            "graphics/device-rgb-needs-a-default-a-blending-space-or-an-rgb-output-intent"
        ),
        Rewrite::DefaultRgb
    );
    let held = holds(&output, TARGET);
    assert_eq!(held.verdict(), Verdict::Conforms, "{}", held.render());
    let document = Document::open_with_limits(output, Limits::DEFAULT).expect("it opens");
    let page = pdf_model::Pages::new(&document).get(0).expect("one page");
    let resources = document.get_key(&page.dict, "Resources");
    let spaces = document.get_key(
        resources.as_dict().expect("its own resources"),
        "ColorSpace",
    );
    let default = document.get_key(spaces.as_dict().expect("a ColorSpace entry"), "DefaultRGB");
    let default = default.as_array().expect("a DefaultRGB array");
    assert_eq!(
        default
            .first()
            .and_then(|first| first.as_name())
            .map(|n| n.as_bytes().to_vec()),
        Some(b"ICCBased".to_vec())
    );
}

#[test]
fn three_d_artwork_over_the_intents_profile_is_named_device_cmyk_as_a_page_space_is() {
    // ISO 19005-4 section 6.2.4.2 forbids using an ICCBased space whose CMYK profile is the one
    // in the current output intent, and the artwork uses the space its stream names (ADR 6525).
    // The converter's answer is the page's: every array naming the profile becomes DeviceCMYK,
    // which the intent's own profile renders (ADR 2098). Table 311 admits neither a CMYK profile
    // nor DeviceCMYK there, so the file breaks that table before and after alike.
    let source = artwork_naming("[/ICCBased 10 0 R]");
    let row = "graphics/no-icc-space-duplicating-the-output-intent-profile";
    assert_ne!(holds(&source, TARGET).verdict(), Verdict::Conforms);
    let (report, output) = convert(&source);
    assert_eq!(
        stated(&report, row),
        Rewrite::DuplicateProfileWrittenDeviceCmyk
    );
    let held = holds(&output, TARGET);
    assert_eq!(held.verdict(), Verdict::Conforms, "{}", held.render());
    let text = String::from_utf8_lossy(&output);
    assert!(
        !text.contains("/ICCBased"),
        "the artwork's array is rewritten"
    );
    assert!(
        text.contains("/DestOutputProfile"),
        "the intent keeps its profile"
    );
}
