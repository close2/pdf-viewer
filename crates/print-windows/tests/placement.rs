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
use print_windows::job::{Output, PagesPerSheet, Prepared, PrintJob, Scaling, Tray, TrayAsked};

/// A4 in points.
const A4: (f64, f64) = (595.275_590_6, 841.889_763_8);

/// Points to page units.
const UNITS: f64 = 4.0 / 3.0;

/// Every part of the package with its bytes, inflated where the writer deflated them: APPNOTE
/// section 4.3.7's local headers in order.
fn parts(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let word = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let long = |at: usize| {
        u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize
    };
    let mut parts = Vec::new();
    let mut at = 0;
    while long(at) == 0x0403_4b50 {
        let (method, compressed, name) = (word(at + 8), long(at + 18), usize::from(word(at + 26)));
        let start = at + 30 + name + usize::from(word(at + 28));
        let body = &bytes[start..start + compressed];
        let data = if method == 8 {
            let mut inflated = Vec::new();
            flate2::read::DeflateDecoder::new(body)
                .read_to_end(&mut inflated)
                .expect("the writer's deflate inflates");
            inflated
        } else {
            body.to_vec()
        };
        parts.push((
            String::from_utf8_lossy(&bytes[at + 30..at + 30 + name]).into_owned(),
            data,
        ));
        at = start + compressed;
    }
    parts
}

/// Every item of the package, its data as text.
fn items(bytes: &[u8]) -> Vec<(String, String)> {
    parts(bytes)
        .into_iter()
        .map(|(name, data)| (name, String::from_utf8_lossy(&data).into_owned()))
        .collect()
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
        job.set_tray(Some(TrayAsked::Keyword(Tray::Cassette)));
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

/// The lower-left corner and the width of the only mark on a one-page sheet, in points from the
/// sheet's lower-left corner: the page's root canvas `a,0,0,-a,left,top` composed with the mark's
/// own `RenderTransform` `m,0,0,m,x,y` over its 10-unit square, read back from page units.
fn mark_on_sheet(sheet: &str, sheet_height: f64) -> (f64, f64, f64) {
    let root = &roots(sheet)[0];
    let at = sheet.find("<Path ").expect("the watermark's path");
    let mark = numbers(&sheet[at..], "RenderTransform");
    let left = (root[4] + root[0] * mark[4]) / UNITS;
    let top = (root[5] + root[3] * mark[5]) / UNITS;
    (left, sheet_height - top, root[0] * mark[0] * 10.0 / UNITS)
}

/// §12.5.6.22: a fixed print watermark is drawn against "the dimensions of the target media", and
/// "\[w]hen n -up printing is selected, the annotations shall be positioned as if the dimensions of
/// the printed page were limited to a single portion of the page" — "at the specified size".
/// `fixed_print_watermark`'s mark is 20 points square at 40 % across and 45 % up its media.
///
/// On A4 at actual size the media is the sheet: the corner lands at (0.4 × 595.276, 0.45 ×
/// 841.890) = (238.110, 378.850) points. Two to a sheet at `fit`, the page goes into the upper cell,
/// 595.276 by 420.945 points from (0, 420.945): the corner lands at (238.110, 420.945 + 0.45 ×
/// 420.945) = (238.110, 610.370), and the mark is still 20 points although the page is drawn at
/// 420.945 / 200 = 2.105 times its size. Against the page's own `MediaBox` instead, the first would
/// be at (197.638 + 80, 320.945 + 90).
#[test]
fn a_fixed_print_watermark_is_placed_in_its_pages_cell_at_its_own_size() {
    let (items, report) = package(fixtures::fixed_print_watermark(), |job| {
        job.set_paper(Some(Paper::A4));
        job.set_scaling(Some(Scaling::ActualSize));
    });
    let (left, bottom, width) = mark_on_sheet(item(&items, "Documents/1/Pages/1.fpage"), A4.1);
    assert!(
        near(&[left, bottom, width], &[0.4 * A4.0, 0.45 * A4.1, 20.0]),
        "{left} {bottom} {width} {report:?}"
    );

    let (items, report) = package(fixtures::fixed_print_watermark(), |job| {
        job.set_paper(Some(Paper::A4));
        job.set_scaling(Some(Scaling::FitToPage));
        job.set_pages_per_sheet(PagesPerSheet::Two);
    });
    let (left, bottom, width) = mark_on_sheet(item(&items, "Documents/1/Pages/1.fpage"), A4.1);
    let cell = A4.1 / 2.0;
    assert!(
        near(
            &[left, bottom, width],
            &[0.4 * A4.0, cell + 0.45 * cell, 20.0]
        ),
        "{left} {bottom} {width} {report:?}"
    );
}

/// The width of every PNG part, in pixels: a part that opens with the PNG specification's
/// eight-byte signature, whose first chunk is `IHDR` with the width the four bytes at offset 16.
fn png_widths(parts: &[(String, Vec<u8>)]) -> Vec<u32> {
    parts
        .iter()
        .filter(|(_, data)| data.starts_with(b"\x89PNG\r\n\x1a\n"))
        .map(|(_, data)| u32::from_be_bytes([data[16], data[17], data[18], data[19]]))
        .collect()
}

/// A fallback region is the page's raster at the printer's resolution *on the paper*: the job's
/// 300 dpi times what the page is scaled by on its sheet (ADR 4902). `multiplied_page`'s region
/// (RFC 0017 section 3.5's blend-mode row) at actual size, then two to an A4 sheet at `fit`, where
/// the Letter page is drawn at 420.945 / 792 = 0.531496 of its size: the region's PNG is that
/// fraction as wide. The writer widens a region by a pixel each side and rounds it outward to whole
/// pixels, so at either resolution the PNG is the marks' width plus at least 2 and under 4 pixels;
/// the marks' width at actual size is therefore between the PNG's less 4 and its less 2.
#[test]
fn a_fallback_region_of_a_shrunk_page_is_drawn_at_the_resolution_it_lands_at() {
    let run = |set: &dyn Fn(&mut PrintJob)| {
        let mut job = PrintJob::open("fixture.pdf", fixtures::multiplied_page(), None);
        job.set_output(Output::Package);
        job.set_paper(Some(Paper::A4));
        set(&mut job);
        assert_eq!(job.prepare(), Ok(Prepared::Ready), "{:?}", job.report());
        png_widths(&parts(job.package().expect("the package is the caller's")))
    };
    let whole = run(&|job| job.set_scaling(Some(Scaling::ActualSize)));
    let shrunk = run(&|job| {
        job.set_scaling(Some(Scaling::FitToPage));
        job.set_pages_per_sheet(PagesPerSheet::Two);
    });
    assert_eq!((whole.len(), shrunk.len()), (1, 1), "{whole:?} {shrunk:?}");
    let scale = (A4.1 / 2.0) / 792.0;
    let marks = (f64::from(whole[0]) - 4.0, f64::from(whole[0]) - 2.0);
    let within = (marks.0 * scale + 2.0, marks.1 * scale + 4.0);
    let got = f64::from(shrunk[0]);
    assert!(
        within.0 < got && got < within.1,
        "{got} pixels wide, against {within:?} from {} at actual size",
        whole[0]
    );
}

/// `--raster` (ADR 4975): every page goes as the oracle's raster of it, placed where its cell is —
/// two pages to a sheet are two image brushes on one sheet and no glyph run — each named in the
/// report as asked for, and check 3's text half says it read nothing; asked with `--no-fallback`,
/// which refuses every such region, the job is a usage error before anything is drawn.
#[test]
fn raster_sends_every_page_as_the_oracles_raster_in_its_cell() {
    let (items, report) = package(fixtures::two_sizes(""), |job| {
        job.set_paper(Some(Paper::A4));
        job.set_pages_per_sheet(PagesPerSheet::Two);
        job.set_raster(true);
        assert_eq!(job.set_dpi(Some(150.0)), Ok(()));
    });
    let sheet = item(&items, "Documents/1/Pages/1.fpage");
    assert_eq!(sheet.matches("<ImageBrush").count(), 2, "{sheet}");
    assert!(!sheet.contains("<Glyphs"), "{sheet}");
    assert_eq!(roots(sheet).len(), 2, "{sheet}");
    let asked = report
        .iter()
        .filter(|line| {
            line.starts_with("fallback: page ")
                && line.ends_with("the whole page as a raster, as the reader asked (--raster)")
        })
        .count();
    assert_eq!(asked, 2, "{report:?}");
    for said in [
        "raster: every page as the oracle's raster",
        "check 3's text half: not read",
    ] {
        assert!(
            report.iter().any(|line| line.starts_with(said)),
            "{said:?} in {report:?}"
        );
    }

    let mut both = PrintJob::open("fixture.pdf", fixtures::two_sizes(""), None);
    both.set_output(Output::Package);
    both.set_raster(true);
    both.set_no_fallback(true);
    let stopped = both.prepare().expect_err("the two contradict each other");
    assert_eq!(stopped.status, print_windows::job::Status::Usage);
    assert_eq!(stopped.why, print_windows::job::RASTER_REFUSES_NOTHING);
}

/// A page whose whole raster at the job's resolution is past `viewer_core::MAX_PIXELS`, 2^28, is
/// written as any page is, its fallback regions drawn in bands within that budget (RFC 0017 section
/// 3.8, ADR 4999), and the report says so in place of the core's "will not print". `two_sizes`'
/// Letter page made 999 points square — the same thirteen bytes, so the cross-reference table still
/// holds — at 1200 dpi is ceil(999 × 1200 / 72) = 16 650 pixels a side, 277 222 500 pixels; the
/// turned Letter page beside it is 13 200 by 10 200, within the budget, and says nothing.
#[test]
fn a_page_past_the_whole_page_raster_budget_prints() {
    let letter = b"/MediaBox [0 0 612 792]";
    let poster = b"/MediaBox [0 0 999 999]";
    let mut bytes = fixtures::two_sizes("");
    let at = bytes
        .windows(letter.len())
        .position(|window| window == letter)
        .expect("the first page is Letter");
    bytes[at..at + poster.len()].copy_from_slice(poster);
    let (items, report) = package(bytes, |job| {
        assert_eq!(job.set_dpi(Some(1200.0)), Ok(()));
    });
    let sheet = item(&items, "Documents/1/Pages/1.fpage");
    assert!(sheet.contains("<Path"), "{sheet}");
    assert!(
        !sheet.contains("<ImageBrush"),
        "a vector page draws no raster: {sheet}"
    );
    assert!(
        report.iter().any(|line| line.starts_with(
            "page 1: page 1 is 16650 by 16650 pixels at this resolution, past the 268435456 one \
             raster may hold"
        )),
        "{report:?}"
    );
    assert!(
        !report
            .iter()
            .any(|line| line.contains("will not print") || line.starts_with("page 2: page 2 is")),
        "{report:?}"
    );
}
