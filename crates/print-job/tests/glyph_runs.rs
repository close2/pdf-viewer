//! ADR 4422's text: glyph fills the side table names, written as `<Glyphs>` runs over a font
//! rebuilt from their outlines, read back as the same fills and the same text.
//!
//! Each expected value follows from the construction `print_job::xps::runs` states and from
//! ECMA-388 section 12.1: the read-back draws within check 3's one level (ADR 4448), its fills are
//! the list's outlines and transforms, and its text is the side table's readback, cluster by
//! cluster.
#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that does not write must fail loudly"
)]

use std::sync::Arc;

use pdf_render::paint::{BlendMode, Color, Paint};
use pdf_render::{
    Command, DisplayList, FillRule, GlyphMark, Path, PathCommand, Point, Size, TargetSpec,
    Transform,
};
use print_job::check::{self, FieldText};
use print_job::ticket::Ticket;
use print_job::xps::{self, GlyphAsPath, Limits, PageToWrite, ReadPage, Written};

/// A glyph-like outline in ems: an outer square and a hole, each closed.
fn outline(width: f32) -> Path {
    let mut path = Path::new();
    for (x0, y0, x1, y1) in [(0.05, 0.0, width, 0.7), (0.15, 0.1, width - 0.1, 0.6)] {
        path.push(PathCommand::MoveTo(Point::new(x0, y0)));
        path.push(PathCommand::LineTo(Point::new(x1, y0)));
        path.push(PathCommand::CurveTo(
            Point::new(x1, y0 + 0.2),
            Point::new(x1 - 0.05, y1),
            Point::new(x1, y1),
        ));
        path.push(PathCommand::LineTo(Point::new(x0, y1)));
        path.push(PathCommand::Close);
    }
    path
}

/// Glyphs of one font along a baseline at `origin` under the linear part `linear`, each a
/// `(outline, advance in ems, text)`; their fills and their side table.
fn line(
    list: &mut DisplayList,
    marks: &mut Vec<GlyphMark>,
    glyphs: &[(&Arc<Path>, f32, &str)],
    linear: [f32; 4],
    origin: (f32, f32),
) {
    let [a, b, c, d] = linear;
    let mut along = 0.0_f32;
    for (code, (glyph, advance, text)) in (0_u32..).zip(glyphs) {
        let transform = Transform::new(
            a,
            b,
            c,
            d,
            a.mul_add(along, origin.0),
            b.mul_add(along, origin.1),
        );
        list.push(Command::Fill {
            path: Arc::clone(glyph),
            transform,
            fill_rule: FillRule::NonZero,
            paint: Paint::Solid(Color {
                r: 0.1,
                g: 0.2,
                b: 0.6,
                a: 1.0,
            }),
            clip: None,
            mask: None,
            blend: BlendMode::Normal,
        });
        marks.push(GlyphMark {
            outline: Arc::clone(glyph),
            transform,
            font: 7,
            code,
            advance: *advance,
            text: (*text).to_owned(),
            tiling: None,
            stroke: None,
            filled: true,
        });
        along += advance;
    }
}

fn target(list: &DisplayList) -> TargetSpec {
    TargetSpec::for_page(list, 300.0 / 72.0, 1 << 26).expect("a small page has a target")
}

/// Writes, reads back, and holds the drawing to check 3's bound.
fn round_trip(list: &DisplayList, marks: &[GlyphMark]) -> (Written, ReadPage) {
    let target = target(list);
    let written = xps::write(
        &[PageToWrite {
            list,
            target,
            glyphs: marks,
            tiled_fills: &[],
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options::default(),
    )
    .expect("the page writes");
    let mut read =
        xps::read_pages(&written.package, &Limits::default()).expect("the package reads back");
    assert_eq!(read.len(), 1);
    let page = read.remove(0);
    let compared = check::read_back(list, &page.list, target).expect("both draw");
    assert!(compared.within_bound(), "{compared:?}");
    assert!(compared.keeps_every_mark(), "{compared:?}");
    assert!(compared.inked > 0);
    (written, page)
}

fn text(page: &ReadPage) -> String {
    page.glyphs
        .iter()
        .map(|glyph| glyph.text.as_str())
        .collect()
}

fn package_text(written: &Written) -> String {
    String::from_utf8_lossy(&written.package).into_owned()
}

/// Section 12.1: one run of a font's glyphs carries their text, and reads back as the same fills.
#[test]
fn a_line_of_glyphs_is_one_run_that_keeps_its_text_and_its_fills() {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    let mut marks = Vec::new();
    let wide = Arc::new(outline(0.6));
    let narrow = Arc::new(outline(0.4));
    line(
        &mut list,
        &mut marks,
        &[
            (&wide, 0.65, "H"),
            (&narrow, 0.45, "e"),
            (&narrow, 0.45, "l"),
            (&wide, 0.61, "fi"),
            (&narrow, 0.3, ""),
            (&wide, 0.65, "\u{1D400}"),
        ],
        [12.0, 0.0, 0.0, 12.0],
        (20.0, 50.0),
    );
    let (written, page) = round_trip(&list, &marks);
    assert_eq!(written.fallbacks, []);
    assert_eq!(written.glyphs.in_runs, 6);
    assert_eq!(written.glyphs.as_paths, []);
    assert_eq!(
        package_text(&written).matches("<Glyphs").count(),
        0,
        "the page part is deflated"
    );
    assert_eq!(text(&page), "Helfi\u{1D400}");
    // The ligature is a cluster of two code units, the glyph that read nothing joins it, and the
    // character past the BMP is two code units of one glyph: section 12.1.3's clusters.
    let fills: Vec<(&Arc<Path>, Transform)> = page
        .list
        .commands()
        .iter()
        .filter_map(|command| match command {
            Command::Fill {
                path, transform, ..
            } => Some((path, *transform)),
            _ => None,
        })
        .collect();
    assert_eq!(fills.len(), 6);
    for ((path, transform), mark) in fills.iter().zip(&marks) {
        assert_eq!(
            path.commands(),
            mark.outline.commands(),
            "the outline crosses bit for bit"
        );
        assert_eq!(
            *transform, mark.transform,
            "the placement crosses bit for bit"
        );
    }
}

/// Check 1 on the read-back: a field's text inside its box is what the list held, and a field
/// whose text the package does not hold is named.
#[test]
fn check_one_reads_a_fields_text_out_of_the_runs_and_names_a_loss() {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    let mut marks = Vec::new();
    let glyph = Arc::new(outline(0.5));
    line(
        &mut list,
        &mut marks,
        &[(&glyph, 0.55, "4"), (&glyph, 0.55, "2")],
        [10.0, 0.0, 0.0, 10.0],
        (30.0, 40.0),
    );
    line(
        &mut list,
        &mut marks,
        &[(&glyph, 0.55, "x")],
        [10.0, 0.0, 0.0, 10.0],
        (150.0, 40.0),
    );
    let (_, page) = round_trip(&list, &marks);
    let field = |name: &'static &'static str, printed| FieldText {
        name,
        printed,
        area: Some([25.0, 35.0, 60.0, 55.0]),
    };
    assert_eq!(
        check::text_kept(&page.glyphs, &[field(&"amount", "4 2")]),
        []
    );
    let named = check::text_kept(&page.glyphs, &[field(&"amount", "43")]);
    assert_eq!(named.len(), 1);
    assert_eq!(named[0].field, "amount");
    assert_eq!(named[0].read, "42");
}

/// A rotated baseline is one run under a rotated `RenderTransform`; a glyph that steps back
/// starts another, since section 12.1.3's "The advance MUST be 0 or greater" [M5.26]; and text
/// XML reserves crosses escaped.
#[test]
fn a_rotated_line_and_a_step_back_read_back_with_their_text() {
    let mut list = DisplayList::new(Size::new(200.0, 200.0));
    let mut marks = Vec::new();
    let glyph = Arc::new(outline(0.5));
    let (sin, cos) = 0.5_f32.sin_cos();
    line(
        &mut list,
        &mut marks,
        &[
            (&glyph, 0.55, "{"),
            (&glyph, 0.55, "&"),
            (&glyph, 0.55, "\"<"),
        ],
        [9.0 * cos, 9.0 * sin, -9.0 * sin, 9.0 * cos],
        (40.0, 60.0),
    );
    line(
        &mut list,
        &mut marks,
        &[(&glyph, 0.55, "a")],
        [9.0 * cos, 9.0 * sin, -9.0 * sin, 9.0 * cos],
        (30.0, 55.0),
    );
    let (written, page) = round_trip(&list, &marks);
    assert_eq!(written.glyphs.in_runs, 4);
    assert_eq!(text(&page), "{&\"<a");
}

/// ADR 4480: an outline Type 2 would close behind it stays a path, and is counted by its reason.
#[test]
fn an_open_outline_stays_a_path_and_is_named() {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    let mut marks = Vec::new();
    let mut open = Path::new();
    open.push(PathCommand::MoveTo(Point::new(0.0, 0.0)));
    open.push(PathCommand::LineTo(Point::new(0.5, 0.0)));
    open.push(PathCommand::LineTo(Point::new(0.5, 0.5)));
    let open = Arc::new(open);
    let closed = Arc::new(outline(0.5));
    line(
        &mut list,
        &mut marks,
        &[
            (&closed, 0.55, "o"),
            (&open, 0.55, "v"),
            (&closed, 0.55, "o"),
        ],
        [10.0, 0.0, 0.0, 10.0],
        (30.0, 40.0),
    );
    let (written, page) = round_trip(&list, &marks);
    assert_eq!(written.glyphs.in_runs, 2);
    assert_eq!(
        written.glyphs.as_paths,
        [(0, GlyphAsPath::OutlineNotCarried, 1)]
    );
    assert_eq!(text(&page), "oo");
}

/// ADR 4510: `GlyphMark::font` is a grouping key the interpretation takes from an address, so it
/// differs from run to run; the package must not. The same marks under another key write the same
/// bytes.
#[test]
fn a_fonts_key_does_not_reach_the_package() {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    let mut marks = Vec::new();
    let wide = Arc::new(outline(0.6));
    line(
        &mut list,
        &mut marks,
        &[(&wide, 0.65, "H"), (&wide, 0.65, "H")],
        [12.0, 0.0, 0.0, 12.0],
        (20.0, 50.0),
    );
    let (first, _) = round_trip(&list, &marks);
    for mark in &mut marks {
        mark.font = 0x7fff_1234_5678;
    }
    let (second, _) = round_trip(&list, &marks);
    assert!(
        first.package == second.package,
        "the font's key reached the bytes"
    );
}

/// ADR 4570: a Type 3 glyph's mark names its description's own path, in glyph space a thousand
/// units an em under the usual `FontMatrix`, with the fill's transform — a linear part a thousandth
/// of an ordinary glyph's. The run's `FontRenderingEmSize` is then a power of two below one and the
/// font's units per em is small, and the outline and its placement still cross bit for bit.
#[test]
fn a_type_3_glyph_in_thousandths_crosses_as_a_run() {
    let thousandths = |width: f32| {
        let mut path = Path::new();
        for command in outline(width).commands() {
            let scaled = |p: &Point| Point::new(p.x * 1000.0, p.y * 1000.0);
            path.push(match command {
                PathCommand::MoveTo(p) => PathCommand::MoveTo(scaled(p)),
                PathCommand::LineTo(p) => PathCommand::LineTo(scaled(p)),
                PathCommand::CurveTo(a, b, c) => {
                    PathCommand::CurveTo(scaled(a), scaled(b), scaled(c))
                }
                PathCommand::Close => PathCommand::Close,
            });
        }
        Arc::new(path)
    };
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    let mut marks = Vec::new();
    let (a, b) = (thousandths(0.6), thousandths(0.55));
    line(
        &mut list,
        &mut marks,
        &[(&a, 600.0, "a"), (&a, 600.0, "a"), (&b, 600.0, "b")],
        [0.03, 0.0, 0.0, 0.03],
        (20.0, 50.0),
    );
    let (written, page) = round_trip(&list, &marks);
    assert_eq!(written.glyphs.in_runs, 3);
    assert_eq!(written.glyphs.as_paths, []);
    assert_eq!(text(&page), "aab");
    let fills: Vec<(&Arc<Path>, Transform)> = page
        .list
        .commands()
        .iter()
        .filter_map(|command| match command {
            Command::Fill {
                path, transform, ..
            } => Some((path, *transform)),
            _ => None,
        })
        .collect();
    assert_eq!(fills.len(), 3);
    for ((path, transform), mark) in fills.iter().zip(&marks) {
        assert_eq!(path.commands(), mark.outline.commands());
        assert_eq!(*transform, mark.transform);
    }
}
