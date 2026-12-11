//! A page read ahead of the reader (`pdf_model::progress::Speculation`, ADRs 4227 and 4228): what it
//! may do to the open document's memo, and what its cancel does to the run.
//!
//! The expected values follow from two rules and no other implementation. `FontCache`'s rule that
//! a cache changes what an interpretation costs and never what it computes, so a read ahead that
//! nobody cancels draws exactly what the same read draws on the reader's own turn. And A1203's
//! condition, as ADR 3999's first consequence states it: a speculative page may not evict what a
//! turn back to the page before would hit — which the memo's least-recently-used order would
//! otherwise make it do, both by keeping and by marking what it finds as used.

#![expect(
    clippy::expect_used,
    reason = "test code: an explanatory panic is the intended failure"
)]

use std::fmt::Write as _;
use std::sync::Arc;

use pdf_model::content::{FontCache, interpret_with_fonts};
use pdf_model::progress::Speculation;
use pdf_model::view::ViewState;
use pdf_render::{Command, DisplayList, ImageSource};
use pdf_syntax::Document;

/// The side of each page's image, in samples.
const SIDE: usize = 16;

/// `data` as §7.4.2's `ASCIIHexDecode` writes it, so a fixture's binary samples stay text.
fn hex(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().saturating_mul(2).saturating_add(1));
    for byte in data {
        let _ = write!(out, "{byte:02x}");
    }
    out.push('>');
    out
}

/// A stream object of `entries` holding `data` under `ASCIIHexDecode`.
fn stream(entries: &str, data: &[u8]) -> String {
    let body = hex(data);
    format!(
        "<< {entries} /Filter /ASCIIHexDecode /Length {} >>\nstream\n{body}\nendstream",
        body.len()
    )
}

/// A document of `objects`, numbered from 1, the first the catalog.
fn assembled(objects: &[String]) -> Document {
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index.saturating_add(1));
    }
    let xref_at = out.len();
    let size = objects.len().saturating_add(1);
    let _ = write!(out, "xref\n0 {size}\n0000000000 65535 f \n");
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    Document::open(out.into_bytes()).expect("the fixture opens")
}

/// Three pages, each drawing an image of its own — the same size, so each costs the memo the same
/// — in `DeviceRGB`, followed by `fills` rectangle fills.
fn three_images(fills: usize) -> Document {
    let image = |shade: u8| {
        let samples: Vec<u8> = (0..SIDE.saturating_mul(SIDE).saturating_mul(3))
            .map(|at| shade.wrapping_add(u8::try_from(at % 7).expect("under seven")))
            .collect();
        stream(
            &format!(
                "/Type /XObject /Subtype /Image /Width {SIDE} /Height {SIDE} \
                 /BitsPerComponent 8 /ColorSpace /DeviceRGB"
            ),
            &samples,
        )
    };
    let mut content = String::from("q 100 0 0 100 50 50 cm /Im Do Q");
    for at in 0..fills {
        let _ = write!(content, " {} 10 1 1 re f", at % 190);
    }
    let page = |resources: usize| {
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources \
             << /XObject << /Im {resources} 0 R >> >> /Contents 9 0 R >>"
        )
    };
    assembled(&[
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [6 0 R 7 0 R 8 0 R] /Count 3 >>".to_owned(),
        image(20),
        image(90),
        image(160),
        page(3),
        page(4),
        page(5),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
    ])
}

/// Page `index` of `document` interpreted against `fonts`.
fn page(document: &Document, index: usize, fonts: &FontCache) -> DisplayList {
    let state = ViewState::of(document);
    let pages = pdf_model::Pages::new(document);
    let page = pages.get(index).expect("the page exists");
    interpret_with_fonts(document, &page, &state, fonts).display_list
}

/// The samples of the list's one decoded image.
fn samples(list: &DisplayList) -> Arc<Vec<u8>> {
    list.commands()
        .iter()
        .find_map(|command| match command {
            Command::Image {
                image: ImageSource::Decoded(image),
                ..
            } => Some(Arc::clone(&image.data)),
            _ => None,
        })
        .expect("the page draws its image")
}

/// A memo whose budget holds exactly `rasters` of the fixture's images, measured off the memo
/// rather than assumed, with page 1's image already in it.
fn holding(document: &Document, rasters: usize) -> (FontCache, Arc<Vec<u8>>) {
    let fonts = FontCache::new();
    let first = samples(&page(document, 0, &fonts));
    let one = fonts.memo_report().expect("page 1 made the memo").bytes;
    assert!(one > 0, "page 1's image was kept");
    fonts.set_memo_budget(one.saturating_mul(rasters));
    (fonts, first)
}

/// A read ahead keeps nothing at the expense of the page the reader is on: under a memo with room
/// for one image, page 2 read ahead leaves page 1's image where it was, and page 1 read again is
/// answered with the very allocation it decoded. The same page 2 read on the reader's own turn
/// evicts it — the control that shows the memo was full, so the first half saw the rule and not
/// a memo with room to spare.
#[test]
fn a_read_ahead_evicts_nothing_the_reader_s_page_kept() {
    let document = three_images(0);
    let (fonts, first) = holding(&document, 1);
    drop(Speculation::new().during(|| page(&document, 1, &fonts)));
    let after = fonts.memo_report().expect("made");
    assert_eq!((after.rasters, after.evicted), (1, 0), "{after:?}");
    assert!(
        Arc::ptr_eq(&first, &samples(&page(&document, 0, &fonts))),
        "page 1's image was decoded again after a read ahead"
    );

    drop(page(&document, 1, &fonts));
    let turned = fonts.memo_report().expect("made");
    assert!(turned.evicted > 0, "{turned:?}");
    assert!(!Arc::ptr_eq(&first, &samples(&page(&document, 0, &fonts))));
}

/// A read ahead keeps what fits into the room the memo has, so the page it read is answered from
/// the memo when the reader does turn to it.
#[test]
fn a_read_ahead_keeps_what_fits_without_evicting() {
    let document = three_images(0);
    let (fonts, _) = holding(&document, 2);
    let ahead = samples(&Speculation::new().during(|| page(&document, 1, &fonts)));
    let report = fonts.memo_report().expect("made");
    assert_eq!((report.rasters, report.evicted), (2, 0), "{report:?}");
    assert!(Arc::ptr_eq(&ahead, &samples(&page(&document, 1, &fonts))));
}

/// What a read ahead finds is not marked as used, and what it keeps is marked oldest, so the
/// order eviction reads stays the reader's. Pages 1 and 2 read in turn fill a memo of two; page 1
/// read ahead finds its image; page 3 read on the reader's turn must then evict page 1's — the
/// least recently used by the reader — and leave page 2's, which a turn back from page 3 hits.
#[test]
fn a_read_ahead_reorders_nothing_it_finds() {
    let document = three_images(0);
    let (fonts, _) = holding(&document, 2);
    let second = samples(&page(&document, 1, &fonts));
    drop(Speculation::new().during(|| page(&document, 0, &fonts)));
    drop(page(&document, 2, &fonts));
    assert!(
        Arc::ptr_eq(&second, &samples(&page(&document, 1, &fonts))),
        "page 2's image was evicted for one only a read ahead had used"
    );
}

/// A cancelled read stops at the loop's next check and leaves a fragment, which is its caller's
/// to drop; one nobody cancels draws exactly what the reader's own read draws.
#[test]
fn a_cancelled_read_ahead_stops_and_an_uncancelled_one_draws_the_page() {
    let fills = 20_000;
    let document = three_images(fills);
    let alone = page(&document, 1, &FontCache::new());
    assert!(alone.command_count() > fills, "the page draws every fill");

    let fonts = FontCache::new();
    let speculation = Speculation::new();
    let whole = speculation.during(|| page(&document, 1, &fonts));
    assert_eq!(format!("{whole:?}"), format!("{alone:?}"));

    let cancelled = Speculation::new();
    cancelled.cancel();
    assert!(
        cancelled.clone().is_cancelled(),
        "a clone shares the cancel"
    );
    let fragment = cancelled.during(|| page(&document, 1, &FontCache::new()));
    assert!(
        fragment.command_count() < fills / 10,
        "a cancelled read ran on: {} commands",
        fragment.command_count()
    );
}
