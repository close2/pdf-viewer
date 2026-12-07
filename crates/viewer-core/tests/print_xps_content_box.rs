//! Which box a print job's page states (ADR 4839): ECMA-388 section 10.3's `Width` and `Height`
//! are §12.2's `/PrintArea` boundary and section 10.3.2's `ContentBox` is its `/PrintClip`
//! boundary, never `/ViewArea` and `/ViewClip`, because a granted print operation puts every page
//! onto Table 147's print pair before it is interpreted (ADR 1227).
//!
//! The fixture's boundaries are distinct: media `[0 0 400 400]`, crop `[20 20 380 380]`, trim
//! `[100 100 300 300]`, so each expected number follows from Table 147, §14.11.2 and section 10.3's
//! 1/96 inch with the origin at the page's top left.

#![expect(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::panic,
    reason = "test fixture arithmetic over one hand-built 400 by 400 PDF"
)]

use std::fmt::Write as _;
use std::io::Read as _;

use viewer_core::{Answer, Command, DocumentId, Printing, Query, Sheet, Viewer};

/// ECMA-388 section 10.3's unit, 1/96 inch, per PDF point.
const UNITS_PER_POINT: f64 = 96.0 / 72.0;

/// A complete PDF 2.0 page with three distinct boundaries and `viewer_preferences` in its catalog.
fn pdf(viewer_preferences: &str) -> Vec<u8> {
    let content = "0 g 30 30 40 40 re f\n0 g 150 150 40 40 re f";
    let objects = [
        format!("<< /Type /Catalog /Pages 2 0 R {viewer_preferences} >>"),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 400 400] /CropBox [20 20 380 380] \
         /TrimBox [100 100 300 300] /Resources << >> /Contents 4 0 R >>"
            .to_owned(),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
    ];
    let mut bytes = String::from("%PDF-2.0\n");
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        let _ = write!(bytes, "{} 0 obj\n{body}\nendobj\n", index + 1);
    }
    let xref_at = bytes.len();
    let _ = write!(
        bytes,
        "xref\n0 {}\n0000000000 65535 f \n",
        objects.len() + 1
    );
    for offset in offsets {
        let _ = writeln!(bytes, "{offset:010} 00000 n ");
    }
    let _ = write!(
        bytes,
        "trailer\n<< /Size {} /Root 1 0 R \
         /ID [<0123456789abcdef0123456789abcdef> <0123456789abcdef0123456789abcdef>] >>\n\
         startxref\n{xref_at}\n%%EOF\n",
        objects.len() + 1
    );
    bytes.into_bytes()
}

/// The first page's `FixedPage` markup of the package a granted print operation writes.
fn printed_page(viewer_preferences: &str) -> String {
    let mut viewer = Viewer::new(500, 500, 1.0);
    let _ = viewer
        .handle(Command::Open {
            id: DocumentId(1),
            bytes: pdf(viewer_preferences).into(),
            password: None,
            fragment: None,
        })
        .count();
    let _ = viewer
        .handle(Command::Print(Printing::Start(Sheet {
            media: None,
            scale: 150.0 / 72.0,
            page_scale: 1.0,
        })))
        .count();
    let Answer::PrintPage(page) = viewer.query(Query::PrintPage(0)) else {
        panic!("the granted print operation returns page one");
    };
    let written = print_job::xps::write(
        &[print_job::xps::PageToWrite {
            list: &page.list,
            target: page.target.expect("a small page has a target"),
            glyphs: &page.glyphs,
            tiled_fills: &page.tiled_fills,
            images: &page.images,
            colours: &page.colours,
        }],
        &print_job::ticket::Ticket::default(),
        &print_job::xps::Options::default(),
    )
    .expect("the job writes");
    fixed_page(&written.package)
}

/// The first `.fpage` part of `package`, inflated: APPNOTE section 4.3.7's local headers in order.
fn fixed_page(package: &[u8]) -> String {
    let word = |at: usize| usize::from(u16::from_le_bytes([package[at], package[at + 1]]));
    let long = |at: usize| {
        u32::from_le_bytes(package[at..at + 4].try_into().expect("four bytes")) as usize
    };
    let mut at = 0;
    while long(at) == 0x0403_4b50 {
        let (method, compressed, name) = (word(at + 8), long(at + 18), word(at + 26));
        let start = at + 30 + name + word(at + 28);
        let body = &package[start..start + compressed];
        if package[at + 30..at + 30 + name].ends_with(b".fpage") {
            let mut markup = String::new();
            if method == 8 {
                flate2::read::DeflateDecoder::new(body)
                    .read_to_string(&mut markup)
                    .expect("the writer's deflate inflates");
            } else {
                markup = String::from_utf8_lossy(body).into_owned();
            }
            return markup;
        }
        at = start + compressed;
    }
    panic!("the package holds a fixed page");
}

fn numbers(markup: &str, name: &str) -> Vec<f64> {
    let opening = &markup[markup.find("<FixedPage").expect("a FixedPage element")..];
    let opening = &opening[..opening.find('>').expect("the element closes")];
    let key = format!(" {name}=\"");
    let from = opening.find(&key).expect("the attribute") + key.len();
    opening[from..from + opening[from..].find('"').expect("the value closes")]
        .split(',')
        .map(|n| n.parse().expect("a number"))
        .collect()
}

fn assert_near(stated: &[f64], expected: &[f64]) {
    assert_eq!(stated.len(), expected.len(), "{stated:?}");
    for (s, e) in stated.iter().zip(expected) {
        assert!((s - e).abs() < 1e-3, "{stated:?} against {expected:?}");
    }
}

/// `/PrintArea /MediaBox` makes the page 400 points square; `/PrintClip /TrimBox` makes its
/// content box the trim box, 100 points in from the left and from the top and 200 across, while
/// `/ViewClip /MediaBox` — the screen's clip, which would be the whole page — is not what is said.
#[test]
fn a_print_jobs_content_box_is_the_print_clip_boundary() {
    let markup = printed_page(
        "/ViewerPreferences << /ViewArea /MediaBox /ViewClip /MediaBox \
         /PrintArea /MediaBox /PrintClip /TrimBox >>",
    );
    let side = 400.0 * UNITS_PER_POINT;
    assert_near(&numbers(&markup, "Width"), &[side]);
    assert_near(&numbers(&markup, "Height"), &[side]);
    let inset = 100.0 * UNITS_PER_POINT;
    let across = 200.0 * UNITS_PER_POINT;
    assert_near(
        &numbers(&markup, "ContentBox"),
        &[inset, inset, across, across],
    );
}

/// The other way round: the screen's `/ViewClip /TrimBox` does not narrow the printed page's
/// content box, which is `/PrintClip /MediaBox`'s whole page, written as section 10.3.2's default.
#[test]
fn a_view_clip_does_not_reach_the_print_jobs_content_box() {
    let markup = printed_page(
        "/ViewerPreferences << /ViewArea /TrimBox /ViewClip /TrimBox \
         /PrintArea /MediaBox /PrintClip /MediaBox >>",
    );
    let side = 400.0 * UNITS_PER_POINT;
    assert_near(&numbers(&markup, "ContentBox"), &[0.0, 0.0, side, side]);
}

/// No preferences: Table 147's defaults are `CropBox` for both, so the page is the crop box, 360
/// points square, and the content box its default, the whole page.
#[test]
fn with_no_preferences_the_printed_page_is_the_crop_box() {
    let markup = printed_page("");
    let side = 360.0 * UNITS_PER_POINT;
    assert_near(&numbers(&markup, "Width"), &[side]);
    assert_near(&numbers(&markup, "ContentBox"), &[0.0, 0.0, side, side]);
}
