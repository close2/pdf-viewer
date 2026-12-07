//! Where a job puts each page on paper, read from the package's own parts (ADRs 4869 and 4870):
//! each sheet's `FixedPage` size, each page's root canvas `RenderTransform`, and the Print Schema
//! keywords of the job's and each sheet's `PrintTicket` — never through `print_job`'s reader, which
//! shares the writer's convention and so could not see an error in it.
//!
//! The expected numbers are worked by hand from the paper's size and the clause, and each test
//! says how: ISO 216's A4 is 210 by 297 mm, 595.276 by 841.890 points at 72 to the inch; Letter is
//! 612 by 792 points; ECMA-388 section 10.3's page unit is 1/96 inch, 4/3 of a point.
#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test fixtures of a known shape, and offsets inside the package the job wrote"
)]

#[path = "support/fixtures.rs"]
#[expect(dead_code, reason = "these tests use one of the shared fixtures")]
mod fixtures;

use std::io::Read as _;

use print_windows::Paper;
use print_windows::job::{Output, PagesPerSheet, Prepared, PrintJob, Scaling, Tray};

/// A4 in points.
const A4: (f64, f64) = (595.275_590_6, 841.889_763_8);

/// Points to page units.
const UNITS: f64 = 4.0 / 3.0;

/// Every item of the package, its data as text, inflated where the writer deflated it: APPNOTE
/// section 4.3.7's local headers in order.
fn items(bytes: &[u8]) -> Vec<(String, String)> {
    let word = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let long = |at: usize| {
        u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize
    };
    let mut items = Vec::new();
    let mut at = 0;
    while long(at) == 0x0403_4b50 {
        let (method, compressed, name) = (word(at + 8), long(at + 18), usize::from(word(at + 26)));
        let start = at + 30 + name + usize::from(word(at + 28));
        let body = &bytes[start..start + compressed];
        let text = if method == 8 {
            let mut inflated = Vec::new();
            flate2::read::DeflateDecoder::new(body)
                .read_to_end(&mut inflated)
                .expect("the writer's deflate inflates");
            String::from_utf8_lossy(&inflated).into_owned()
        } else {
            String::from_utf8_lossy(body).into_owned()
        };
        items.push((
            String::from_utf8_lossy(&bytes[at + 30..at + 30 + name]).into_owned(),
            text,
        ));
        at = start + compressed;
    }
    items
}

fn item<'a>(items: &'a [(String, String)], name: &str) -> &'a str {
    let names: Vec<&String> = items.iter().map(|(item, _)| item).collect();
    let found = items.iter().find(|(item, _)| item == name);
    assert!(found.is_some(), "{name} in {names:?}");
    found
        .map(|(_, text)| text.as_str())
        .expect("asserted just above")
}

/// The numbers of attribute `name` in `text`'s first element that has one.
fn numbers(text: &str, name: &str) -> Vec<f64> {
    let opening = format!(" {name}=\"");
    let from = text.find(&opening).expect("the attribute") + opening.len();
    text[from..]
        .split('"')
        .next()
        .expect("a value")
        .split(',')
        .map(|number| number.parse().expect("a number"))
        .collect()
}

/// Each page's root canvas transform on a sheet: the canvases directly inside the `FixedPage`
/// whose transform is a flip, `a,0,0,-a,left,top`.
fn roots(markup: &str) -> Vec<Vec<f64>> {
    markup
        .match_indices("<Canvas RenderTransform=\"")
        .map(|(at, _)| numbers(&markup[at..], "RenderTransform"))
        .filter(|matrix| matrix[1] == 0.0 && matrix[2] == 0.0 && matrix[3] < 0.0)
        .collect()
}

fn near(got: &[f64], want: &[f64]) -> bool {
    got.len() == want.len()
        && got
            .iter()
            .zip(want)
            .all(|(got, want)| (got - want).abs() < 1e-2)
}

/// `bytes` prepared as a job whose package the caller takes, after `set`; its package's items.
fn package(
    bytes: Vec<u8>,
    set: impl FnOnce(&mut PrintJob),
) -> (Vec<(String, String)>, Vec<String>) {
    let mut job = PrintJob::open("fixture.pdf", bytes, None);
    job.set_output(Output::Package);
    set(&mut job);
    assert_eq!(job.prepare(), Ok(Prepared::Ready), "{:?}", job.report());
    let package = job.package().expect("the package is the caller's");
    (items(package), job.report().to_vec())
}

/// `--paper A4 --scale fit --n-up 2 --collate --tray cassette`, a Letter page and a turned one.
///
/// Two to a sheet split A4's longer axis, so each cell is 595.276 by 420.945 points, the upper one
/// first (RFC 0004 §6's grid, ADR 1204). The Letter page fits it at 420.945 / 792 = 0.531496 — its
/// height decides — drawn 325.276 wide, centred 135.000 points from the left; its lower-left
/// corner is at (135.000, 420.945). The turned page fits at 420.945 / 612 = 0.687819, drawn
/// 544.753 wide and 25.261 from the left, corner (25.261, 0). In units each root is
/// `a,0,0,-a,left,top` with a = scale × 4/3 and top = (841.890 − corner y) × 4/3.
#[test]
fn two_pages_on_a4_are_one_sheet_each_scaled_into_its_cell_under_the_tickets_keywords() {
    let (items, report) = package(fixtures::two_sizes(""), |job| {
        job.set_paper(Some(Paper::A4));
        job.set_scaling(Some(Scaling::FitToPage));
        job.set_pages_per_sheet(PagesPerSheet::Two);
        job.set_collate(Some(true));
        job.set_tray(Some(Tray::Cassette));
    });
    assert!(
        !items
            .iter()
            .any(|(name, _)| name.ends_with("Pages/2.fpage")),
        "two pages, one sheet: {report:?}"
    );
    let sheet = item(&items, "Documents/1/Pages/1.fpage");
    assert!(near(&numbers(sheet, "Width"), &[A4.0 * UNITS]), "{sheet}");
    assert!(near(&numbers(sheet, "Height"), &[A4.1 * UNITS]), "{sheet}");
    let placed = roots(sheet);
    assert_eq!(placed.len(), 2, "{sheet}");
    let letter = 420.944_881_9 / 792.0 * UNITS;
    let turned = 420.944_881_9 / 612.0 * UNITS;
    assert!(
        near(
            &placed[0],
            &[
                letter,
                0.0,
                0.0,
                -letter,
                135.0 * UNITS,
                (A4.1 - 420.944_881_9) * UNITS
            ]
        ),
        "{:?}",
        placed[0]
    );
    assert!(
        near(
            &placed[1],
            &[turned, 0.0, 0.0, -turned, 25.261_32 * UNITS, A4.1 * UNITS]
        ),
        "{:?}",
        placed[1]
    );
    let job = item(&items, "Metadata/Job_PT.xml");
    for keyword in [
        "<psf:Feature name=\"psk:PageMediaSize\"><psf:Option name=\"psk:ISOA4\"/>",
        "<psf:Feature name=\"psk:JobCollateAllDocuments\"><psf:Option name=\"psk:Collated\"/>",
        "<psf:Feature name=\"psk:JobInputBin\"><psf:Option name=\"psk:Cassette\"/>",
    ] {
        assert!(job.contains(keyword), "{keyword} in {job}");
    }
}

/// §12.2, Table 147's `/PickTrayByPDFSize` true, and a silent job that names no paper and no tray:
/// each page is a sheet of its own size asking for that paper in its own ticket — Letter by name,
/// the turned page as 279 400 by 215 900 microns (11 by 8.5 inches at 25 400 to the inch) — under
/// the job's `JobInputBin` `AutoSelect`. A named paper is a selection over the document's default.
#[test]
fn a_documents_pick_tray_by_size_gives_each_page_its_own_paper_unless_the_reader_names_one() {
    let (items, _) = package(fixtures::two_sizes("/PickTrayByPDFSize true"), |_| {});
    let first = item(&items, "Documents/1/Pages/1.fpage");
    let second = item(&items, "Documents/1/Pages/2.fpage");
    assert!(near(&numbers(first, "Width"), &[612.0 * UNITS]), "{first}");
    assert!(
        near(&numbers(second, "Width"), &[792.0 * UNITS]),
        "{second}"
    );
    assert!(
        near(&numbers(second, "Height"), &[612.0 * UNITS]),
        "{second}"
    );
    assert!(item(&items, "Documents/1/Metadata/Page1_PT.xml").contains("psk:NorthAmericaLetter"));
    let turned = item(&items, "Documents/1/Metadata/Page2_PT.xml");
    assert!(
        turned.contains("psk:CustomMediaSize")
            && turned.contains(">279400</psf:Value>")
            && turned.contains(">215900</psf:Value>"),
        "{turned}"
    );
    assert!(item(&items, "Metadata/Job_PT.xml").contains("psk:AutoSelect"));

    let (named, _) = package(fixtures::two_sizes("/PickTrayByPDFSize true"), |job| {
        job.set_paper(Some(Paper::Letter));
    });
    let job = item(&named, "Metadata/Job_PT.xml");
    assert!(
        job.contains("psk:NorthAmericaLetter") && !job.contains("psk:AutoSelect"),
        "{job}"
    );
    assert!(!named.iter().any(|(name, _)| name.ends_with("Page1_PT.xml")));
}

/// §12.2, Table 147's `/PrintScaling`: "If the print dialogue is suppressed and its parameters are
/// provided from some other source, this entry nevertheless shall be honoured." `/None` on A4: the
/// Letter page at its own size, centred, so its corner is at ((595.276 − 612) / 2, (841.890 − 792)
/// / 2) = (−8.362, 24.945) and a is 4/3. `--scale fit` over it: 595.276 / 612 = 0.972673.
#[test]
fn a_silent_job_honours_the_documents_print_scaling_and_the_readers_scale_over_it() {
    let (items, report) = package(fixtures::two_sizes("/PrintScaling /None"), |job| {
        job.set_paper(Some(Paper::A4));
    });
    let placed = roots(item(&items, "Documents/1/Pages/1.fpage"));
    let corner = ((A4.0 - 612.0) / 2.0, (A4.1 - 792.0) / 2.0);
    assert!(
        near(
            &placed[0],
            &[
                UNITS,
                0.0,
                0.0,
                -UNITS,
                corner.0 * UNITS,
                (A4.1 - corner.1) * UNITS
            ]
        ),
        "{:?} {report:?}",
        placed[0]
    );
    assert!(
        report
            .iter()
            .any(|line| line.contains("actual") && line.contains("Table 147"))
    );

    let (items, _) = package(fixtures::two_sizes("/PrintScaling /None"), |job| {
        job.set_paper(Some(Paper::A4));
        job.set_scaling(Some(Scaling::FitToPage));
    });
    let placed = roots(item(&items, "Documents/1/Pages/1.fpage"));
    let fit = A4.0 / 612.0 * UNITS;
    assert!((placed[0][0] - fit).abs() < 1e-4, "{:?}", placed[0]);
}
