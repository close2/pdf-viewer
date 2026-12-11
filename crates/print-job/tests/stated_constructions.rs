//! Three of RFC 0017 §3.5's constructions that were the oracle's region and are now markup: the
//! thinnest line (ADR 4893), a stroke whose mitres the limit keeps at some joins and bevels at
//! others (ADR 4894), and a non-isolated group under `Normal` (ADR 4895).
//!
//! Check 3 renders the read-back with the oracle, and a read-back that shares the writer's
//! convention cannot see the writer's error (record 2579), so each test also reads the markup's
//! own numbers and measures the drawing of the page read back, cell by cell of the job's pixels,
//! against a value worked out here from ISO 32000-2 rather than from either side's code.
#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "test fixtures of a known shape, and pixel offsets inside the raster this test drew"
)]

use std::sync::Arc;

use pdf_render::paint::{BlendMode, Color, Paint};
use pdf_render::{
    Command, DisplayList, FillRule, LineCap, LineJoin, Path, PathCommand, Point, Raster,
    Rasterizer as _, Rect, Size, Stroke, TargetSpec, Transform,
};
use print_job::check;
use print_job::ticket::Ticket;
use print_job::xps::{self, Limits, PageToWrite, Written};

fn page() -> DisplayList {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    list.set_content_clip(Rect::from_corners(
        Point::new(0.0, 0.0),
        Point::new(200.0, 100.0),
    ));
    list
}

/// 150 pixels to the inch: one job pixel is 72/150 = 0.48 of a page unit.
fn target(list: &DisplayList) -> TargetSpec {
    TargetSpec::for_page(list, 150.0 / 72.0, 1 << 26).expect("a small page has a target")
}

const ONE_PIXEL: f32 = 72.0 / 150.0;

fn path(commands: &[PathCommand]) -> Path {
    let mut path = Path::new();
    for command in commands {
        path.push(*command);
    }
    path
}

fn at(x: f32, y: f32) -> Point {
    Point::new(x, y)
}

fn solid(r: f32, g: f32, b: f32, a: f32) -> Paint {
    Paint::Solid(Color { r, g, b, a })
}

fn stroke(path: Path, transform: Transform, width: f32, paint: Paint) -> Command {
    Command::Stroke {
        path: Arc::new(path),
        transform,
        stroke: Stroke {
            width,
            adjust: false,
            cap: LineCap::Butt,
            join: LineJoin::Miter,
            miter_limit: 10.0,
            dash_array: vec![],
            dash_phase: 0.0,
        },
        paint,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    }
}

fn fill(x0: f32, y0: f32, x1: f32, y1: f32, paint: Paint) -> Command {
    Command::Fill {
        path: Arc::new(path(&[
            PathCommand::MoveTo(at(x0, y0)),
            PathCommand::LineTo(at(x1, y0)),
            PathCommand::LineTo(at(x1, y1)),
            PathCommand::LineTo(at(x0, y1)),
            PathCommand::Close,
        ])),
        transform: Transform::IDENTITY,
        fill_rule: FillRule::NonZero,
        paint,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    }
}

/// Writes the page with no region, reads it back, checks it within the level and keeping every
/// mark, and returns the package, its page markup and the oracle's drawing of the page read back.
fn written_and_drawn(list: &DisplayList) -> (Written, String, Raster) {
    let target = target(list);
    let written = xps::write(
        &[PageToWrite {
            list,
            target,
            glyphs: &[],
            tiled_fills: &[],
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options::default(),
    )
    .expect("the page writes");
    assert_eq!(written.fallbacks, []);
    let mut read = xps::read(&written.package, &Limits::default()).expect("the package reads");
    let page = read.pop().expect("one page");
    let compared = check::read_back(list, &page, target).expect("both draw");
    assert!(
        compared.within_bound() && compared.keeps_every_mark(),
        "{compared:?}"
    );
    let drawn = render_cpu::CpuRasterizer::new()
        .rasterize(&page, target)
        .expect("the page read back draws");
    let markup = page_markup(&written.package);
    (written, markup, drawn)
}

/// The job pixel a page point falls in.
fn cell(list: &DisplayList, point: Point) -> (u32, u32) {
    let device = target(list).transform.apply(point);
    (device.x.floor() as u32, device.y.floor() as u32)
}

/// The pixel's red, green and blue bytes.
fn rgb(raster: &Raster, (x, y): (u32, u32)) -> [u8; 3] {
    let at = ((y * raster.width + x) * 4) as usize;
    [raster.data[at], raster.data[at + 1], raster.data[at + 2]]
}

/// How much of a black ink on white paper the pixel holds: 0 for paper, 1 for solid ink.
fn ink(raster: &Raster, cell: (u32, u32)) -> f32 {
    1.0 - f32::from(rgb(raster, cell)[0]) / 255.0
}

/// Every number following `attribute="` in `markup`.
fn values(markup: &str, attribute: &str) -> Vec<String> {
    let key = format!("{attribute}=\"");
    markup
        .match_indices(&key)
        .map(|(at, _)| {
            let rest = &markup[at + key.len()..];
            rest[..rest.find('"').expect("an attribute closes")].to_owned()
        })
        .collect()
}

/// ISO 32000-2 §8.4.3.2: "A line width of 0 shall denote the thinnest line that can be rendered
/// at device resolution: 1 device pixel wide." A horizontal line and a vertical one, `0 w`, each
/// read across: every column the horizontal line crosses holds one pixel's worth of ink, and every
/// row the vertical one crosses does too, whatever the anti-aliasing spreads it over.
fn one_pixel_of_ink_across(list: &DisplayList, drawn: &Raster) {
    let (left, row) = cell(list, at(40.0, 30.3));
    let (right, _) = cell(list, at(160.0, 30.3));
    for column in left..right {
        let total: f32 = (row - 3..=row + 3).map(|y| ink(drawn, (column, y))).sum();
        assert!((total - 1.0).abs() < 0.1, "column {column}: {total}");
    }
    let (column, top) = cell(list, at(100.3, 90.0));
    let (_, bottom) = cell(list, at(100.3, 50.0));
    for row in top..bottom {
        let total: f32 = (column - 3..=column + 3)
            .map(|x| ink(drawn, (x, row)))
            .sum();
        assert!((total - 1.0).abs() < 0.1, "row {row}: {total}");
    }
}

const BLACK: Paint = Paint::Solid(Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
});

/// ADR 4893: the thinnest line under a similarity is a pen one job pixel thick in its own space,
/// its mitre a bevel (§8.4.3.5: "When the line width is zero, the miter length is zero").
#[test]
fn the_thinnest_line_is_a_pen_one_job_pixel_thick() {
    let mut list = page();
    list.push(stroke(
        path(&[
            PathCommand::MoveTo(at(20.0, 30.3)),
            PathCommand::LineTo(at(180.0, 30.3)),
            PathCommand::MoveTo(at(100.3, 40.0)),
            PathCommand::LineTo(at(100.3, 95.0)),
        ]),
        Transform::IDENTITY,
        0.0,
        BLACK,
    ));
    let (_, markup, drawn) = written_and_drawn(&list);
    let thickness: Vec<f32> = values(&markup, "StrokeThickness")
        .iter()
        .map(|value| value.parse().expect("a number"))
        .collect();
    assert_eq!(thickness.len(), 1, "{markup}");
    assert!((thickness[0] - ONE_PIXEL).abs() < 1e-5, "{thickness:?}");
    assert_eq!(values(&markup, "StrokeLineJoin"), ["Bevel"]);
    one_pixel_of_ink_across(&list, &drawn);
}

/// ADR 4893: under a transform that stretches x four times as far as y, no width in the path's
/// own space is one pixel both ways (ADR 3333), so the pen is one job pixel in the device's space:
/// the vertical line is not a quarter of a pixel wide.
#[test]
fn the_thinnest_line_under_an_unequal_stretch_is_one_pixel_both_ways() {
    let mut list = page();
    list.push(stroke(
        path(&[
            PathCommand::MoveTo(at(5.0, 30.3)),
            PathCommand::LineTo(at(45.0, 30.3)),
            PathCommand::MoveTo(at(25.075, 40.0)),
            PathCommand::LineTo(at(25.075, 95.0)),
        ]),
        Transform::new(4.0, 0.0, 0.0, 1.0, 0.0, 0.0),
        0.0,
        BLACK,
    ));
    let (_, markup, drawn) = written_and_drawn(&list);
    assert_eq!(values(&markup, "StrokeThickness"), ["1"], "{markup}");
    one_pixel_of_ink_across(&list, &drawn);
}

/// A stroke 8 wide under a limit of 10 along `20 20 m 80 20 l 80 80 l 90 20 l`: the right angle
/// at (80, 20) has a ratio of 1/sin(45°) = 1.414, which §8.4.3.5 keeps as a mitre, and the join at
/// (80, 80) turns through all but 9.46°, a ratio of 1/sin(4.73°) = 12.1, which it converts to a
/// bevel ("When the limit is exceeded, the join is converted from a miter to a bevel").
fn mixed_mitres(alpha: f32) -> DisplayList {
    let mut list = page();
    list.push(stroke(
        path(&[
            PathCommand::MoveTo(at(20.0, 20.0)),
            PathCommand::LineTo(at(80.0, 20.0)),
            PathCommand::LineTo(at(80.0, 80.0)),
            PathCommand::LineTo(at(90.0, 20.0)),
        ]),
        Transform::IDENTITY,
        8.0,
        solid(0.0, 0.0, 0.0, alpha),
    ));
    list
}

/// ADR 4894: a stroke with mixed mitres is its outline, filled under the non-zero rule. The kept
/// mitre's corner, (83, 17) — beyond the bevel's edge `x − y = 64` and inside the mitre's
/// square up to (84, 16) — is ink; the point ten units up the bevelled join's bisector, inside the
/// mitre the limit refused and which section 18.6.7.3's clipped mitre would still reach (it clips
/// at 10 × 4 = 40 units), is paper.
#[test]
fn mixed_mitres_are_the_strokes_outline_filled() {
    let list = mixed_mitres(1.0);
    let (_, markup, drawn) = written_and_drawn(&list);
    assert!(values(&markup, "StrokeThickness").is_empty(), "{markup}");
    let data = values(&markup, "Data");
    assert_eq!(data.len(), 1, "{markup}");
    assert!(data[0].starts_with("F1 "), "{markup}");
    assert!(ink(&drawn, cell(&list, at(83.0, 17.0))) > 0.95);
    assert!(ink(&drawn, cell(&list, at(79.2, 90.0))) < 0.05);
    assert!(ink(&drawn, cell(&list, at(79.2, 86.0))) < 0.05);
}

/// ADR 4894 under an alpha of one half: the outline is one element, as the stroke is one object
/// (§11.4's elementary object), so the bevel's notch, which the bevelled outline and the mitre's
/// triangle both cover, holds the same half of ink as the mitre's corner and the segment's body,
/// never three quarters.
#[test]
fn mixed_mitres_under_an_alpha_composite_once() {
    let list = mixed_mitres(0.5);
    let (_, _, drawn) = written_and_drawn(&list);
    for point in [at(81.5, 18.5), at(83.0, 17.0), at(50.0, 20.0)] {
        let held = ink(&drawn, cell(&list, point));
        assert!((held - 0.5).abs() < 0.02, "{point:?}: {held}");
    }
}

/// `mixed_mitres`'s stroke along `commands`, under `dash_array` from phase 0.
fn mixed_mitres_along(commands: &[PathCommand], dash_array: Vec<f32>) -> DisplayList {
    let mut list = page();
    let mut command = stroke(
        path(commands),
        Transform::IDENTITY,
        8.0,
        solid(0.0, 0.0, 0.0, 1.0),
    );
    if let Command::Stroke { stroke, .. } = &mut command {
        stroke.dash_array = dash_array;
    }
    list.push(command);
    list
}

/// The outline is one filled figure and no pen.
fn one_filled_outline(markup: &str) {
    assert!(values(markup, "StrokeThickness").is_empty(), "{markup}");
    let data = values(markup, "Data");
    assert_eq!(data.len(), 1, "{markup}");
    assert!(data[0].starts_with("F1 "), "{markup}");
}

/// ADR 4966: `mixed_mitres`'s path under the pattern `[45 10] 0 d`. §8.4.3.6 measures it along
/// the path, so the dashes are on over 0–45, 55–100 and 110–155 units: the join at (80, 20), 60
/// units along, lies inside the second dash and keeps its mitre; the join at (80, 80), 120 units
/// along, lies inside the third and is bevelled by the limit; and the gap from 45 to 55 is the
/// first segment from x = 65 to 75. So (83, 17) is ink, (70, 20) and the refused mitre's bisector
/// paper, and (60, 20), inside the first dash, ink.
#[test]
fn dashed_mixed_mitres_are_the_dashes_outline_filled() {
    let list = mixed_mitres_along(
        &[
            PathCommand::MoveTo(at(20.0, 20.0)),
            PathCommand::LineTo(at(80.0, 20.0)),
            PathCommand::LineTo(at(80.0, 80.0)),
            PathCommand::LineTo(at(90.0, 20.0)),
        ],
        vec![45.0, 10.0],
    );
    let (_, markup, drawn) = written_and_drawn(&list);
    one_filled_outline(&markup);
    assert!(ink(&drawn, cell(&list, at(83.0, 17.0))) > 0.95);
    assert!(ink(&drawn, cell(&list, at(60.0, 20.0))) > 0.95);
    assert!(ink(&drawn, cell(&list, at(70.0, 20.0))) < 0.05);
    assert!(ink(&drawn, cell(&list, at(79.2, 90.0))) < 0.05);
}

/// ISO 32000-2 §8.4.3.6, "corners within dashes shall be treated with the current line join
/// style", at a mitre sharper than the oracle's stroker draws. Width 1 under `200 M` along
/// `195 50.05 m 110 50.5 l 195 50.95 l 110 51.25 l` and `[100 10] 0 d`: the join at (110, 50.5),
/// 85 units along and inside the first dash, turns through φ = 2·atan(0.45/85) = 0.6067°, a ratio
/// of 1/sin(φ/2) = 188.9 that the limit keeps, so its tip lies 94.4 units to the left; the join at
/// (195, 50.95), 170 units along and inside the second dash, has a ratio of 226.7 and is bevelled,
/// which makes the stroke's mitres mixed. Ten units short of the vertex the spike is
/// `84.4 × tan(φ/2)` either side of y = 50.5, 0.89 units wide, which holds the job pixel there.
/// `tiny-skia`'s stroker bevels every ratio past 90.51, which left that pixel paper.
#[test]
fn a_kept_mitre_inside_a_dash_is_drawn_past_the_stroker_s_own_ratio() {
    let mut list = page();
    let mut command = stroke(
        path(&[
            PathCommand::MoveTo(at(195.0, 50.05)),
            PathCommand::LineTo(at(110.0, 50.5)),
            PathCommand::LineTo(at(195.0, 50.95)),
            PathCommand::LineTo(at(110.0, 51.25)),
        ]),
        Transform::IDENTITY,
        1.0,
        solid(0.0, 0.0, 0.0, 1.0),
    );
    if let Command::Stroke { stroke, .. } = &mut command {
        stroke.miter_limit = 200.0;
        stroke.dash_array = vec![100.0, 10.0];
    }
    list.push(command);
    let (_, markup, drawn) = written_and_drawn(&list);
    one_filled_outline(&markup);
    let held = ink(&drawn, cell(&list, at(100.0, 50.5)));
    assert!(held > 0.9, "{held}");
}

/// ADR 4966: a curve between the two joins. From (80, 20) the Bézier through the controls (80,
/// 40) and (85, 60) to (80, 80) leaves vertically, so the right angle at (80, 20) keeps its mitre
/// as before; it arrives along (−5, 20), and the line on to (90, 20) leaves along (10, −60), so the
/// join at (80, 80) turns through all but φ = 4.6° — the angle between (5, −20) and (10, −60) —
/// a ratio of 1/sin(φ/2) ≈ 24.9, past the limit of 10, and bevelled. Its outward bisector is the
/// unit (−0.2035, 0.9783), so ten units along it, near (78, 89.8), is paper, where section
/// 18.6.7.3's mitre clipped at 40 units would ink.
#[test]
fn curved_mixed_mitres_are_the_strokes_outline_filled() {
    let list = mixed_mitres_along(
        &[
            PathCommand::MoveTo(at(20.0, 20.0)),
            PathCommand::LineTo(at(80.0, 20.0)),
            PathCommand::CurveTo(at(80.0, 40.0), at(85.0, 60.0), at(80.0, 80.0)),
            PathCommand::LineTo(at(90.0, 20.0)),
        ],
        Vec::new(),
    );
    let (_, markup, drawn) = written_and_drawn(&list);
    one_filled_outline(&markup);
    assert!(values(&markup, "Data")[0].contains(" C"), "{markup}");
    assert!(ink(&drawn, cell(&list, at(83.0, 17.0))) > 0.95);
    assert!(ink(&drawn, cell(&list, at(78.0, 89.8))) < 0.05);
    assert!(ink(&drawn, cell(&list, at(78.6, 87.0))) < 0.05);
}

/// ADR 4966: a curve that turns within the half-width — here a loop of about 2 units under a
/// width of 8 — is not offset by the oracle but filled as `folding_stroke_outline`'s pieces, and
/// is written as them: one filled figure, no region, and check 3 within the level. The loop
/// arrives back at (80, 80) along (3, −3) and the line leaves for (70, 91) along (−10, 11), a join
/// of φ ≈ 2.7° and a ratio past 40, bevelled, while (80, 20) keeps its mitre. The loop's stroke,
/// §8.4.3.2's points within 4 of the path, is ink just above the loop.
#[test]
fn a_folding_curve_with_mixed_mitres_is_the_pieces_filled() {
    let list = mixed_mitres_along(
        &[
            PathCommand::MoveTo(at(20.0, 20.0)),
            PathCommand::LineTo(at(80.0, 20.0)),
            PathCommand::LineTo(at(80.0, 80.0)),
            PathCommand::CurveTo(at(83.0, 83.0), at(77.0, 83.0), at(80.0, 80.0)),
            PathCommand::LineTo(at(70.0, 91.0)),
        ],
        Vec::new(),
    );
    let (_, markup, drawn) = written_and_drawn(&list);
    one_filled_outline(&markup);
    assert!(ink(&drawn, cell(&list, at(83.0, 17.0))) > 0.95);
    assert!(ink(&drawn, cell(&list, at(80.0, 81.5))) > 0.95);
}

/// `list`'s commands every one painted under the transfer `table`, the channel `pdf-model` builds
/// for a page whose first operator sets it (ISO 32000-2 §10.5, §11.7.5.2).
fn under_one_transfer(mut list: DisplayList, table: [u8; 256]) -> DisplayList {
    let map = Arc::new(pdf_render::TransferMap::uniform(table));
    let mut channel = pdf_render::TransferBuilder::default();
    push_elementary(&mut channel, &map, list.commands());
    list.set_transfers(channel.finish().expect("a map that is not the identity"));
    list
}

/// Each elementary mark of `commands` into `channel` under `map`, a group's by its elements, as
/// `pdf-model` records each mark it draws inside a group (§11.7.5.2 reads elementary objects).
fn push_elementary(
    channel: &mut pdf_render::TransferBuilder,
    map: &Arc<pdf_render::TransferMap>,
    commands: &[Command],
) {
    for command in commands {
        match command {
            Command::Group { commands, .. } => push_elementary(channel, map, commands),
            _ => channel.push(Some(Arc::clone(map)), command),
        }
    }
}

/// The negative transfer `{1 exch sub}`, the one the corpus census found on all but one of its
/// affine pages (ADR 4965).
fn negative() -> [u8; 256] {
    std::array::from_fn(|i| 255 - i as u8)
}

/// A whole-pixel page whose first mark is an opaque white fill of it, then `marks`, every one
/// under [`negative`]: ADR 4965's page, its marks now any ADR 5094 takes through the map.
fn inverted_page_of(marks: Vec<Command>) -> DisplayList {
    let mut list = whole_pixel_page();
    list.push(fill(0.0, 0.0, 144.0, 72.0, solid(1.0, 1.0, 1.0, 1.0)));
    for mark in marks {
        list.push(mark);
    }
    under_one_transfer(list, negative())
}

/// A two-by-two image of red, green, blue and white samples, every one opaque.
fn four_samples(sample_alpha: u8) -> pdf_render::Image {
    let data: Vec<u8> = [
        [255, 0, 0, sample_alpha],
        [0, 255, 0, 255],
        [0, 0, 255, 255],
        [255, 255, 255, 255],
    ]
    .concat();
    pdf_render::Image {
        width: 2,
        height: 2,
        data: data.into(),
        interpolate: false,
        sample_alpha: pdf_render::SampleAlpha::Shape,
        layout: pdf_render::SampleLayout::Rgba,
    }
}

/// `image` drawn into the rectangle from (20, 10) to (60, 50).
fn image_mark(image: pdf_render::Image) -> Command {
    Command::Image {
        image: pdf_render::ImageSource::Decoded(image),
        transform: Transform::new(40.0, 0.0, 0.0, 40.0, 20.0, 10.0),
        alpha: 1.0,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    }
}

/// ADR 5094: an opaque image on ADR 4965's inverted page. The oracle composites the image over
/// the white fill and maps each finished pixel by T(x) = 1 − x (§11.7.5.2); every pixel is a
/// convex combination of samples and the fill, so writing each sample through T and the fill as
/// black is the same page. The image's upper left sample, red (§8.9.5.1: the image's first
/// sample is its top row's), reads back cyan, and the lower right, white, black.
#[test]
fn an_affine_transfer_over_an_opaque_image_maps_its_samples() {
    let list = inverted_page_of(vec![image_mark(four_samples(255))]);
    let (written, markup, drawn) = written_and_drawn(&list);
    assert!(markup.contains("<ImageBrush"), "{markup}");
    assert_eq!(written.fallbacks, []);
    assert_eq!(rgb(&drawn, cell(&list, at(30.0, 40.0))), [0, 255, 255]);
    assert_eq!(rgb(&drawn, cell(&list, at(50.0, 20.0))), [0, 0, 0]);
    assert_eq!(rgb(&drawn, cell(&list, at(100.0, 60.0))), [0, 0, 0]);
}

/// ADR 5094: an image one of whose samples is not opaque leaves a pixel that is no longer the
/// topmost object's alone, and the page stays the oracle's raster (ADR 4965).
#[test]
fn an_affine_transfer_over_an_image_with_alpha_stays_the_page() {
    let list = inverted_page_of(vec![image_mark(four_samples(128))]);
    assert_eq!(whole_page_regions(&list), 1);
}

/// ADR 5094: an axial shading from red to blue on the inverted page. ECMA-388's gradient brush
/// interpolates its stops linearly as the oracle's ramp does (section 13.2), and an affine T
/// commutes with every convex combination, so the ramp's stops through T are the oracle's page
/// within the level: the left end reads back cyan, the right yellow.
#[test]
fn an_affine_transfer_over_an_axial_shading_maps_its_stops() {
    let shading = pdf_render::Shading {
        kind: Arc::new(pdf_render::ShadingKind::Axial {
            start: at(20.0, 0.0),
            end: at(120.0, 0.0),
            ramp: pdf_render::Ramp {
                stops: [
                    pdf_render::Stop {
                        at: 0.0,
                        colour: Color::rgba(1.0, 0.0, 0.0, 1.0),
                    },
                    pdf_render::Stop {
                        at: 1.0,
                        colour: Color::rgba(0.0, 0.0, 1.0, 1.0),
                    },
                ]
                .into(),
            },
            extend: (true, true),
        }),
        transform: Transform::IDENTITY,
        background: None,
        anti_alias: false,
    };
    let list = inverted_page_of(vec![fill(
        10.0,
        10.0,
        130.0,
        60.0,
        Paint::Shading(Arc::new(shading)),
    )]);
    let (written, markup, drawn) = written_and_drawn(&list);
    assert!(markup.contains("<LinearGradientBrush"), "{markup}");
    assert_eq!(written.fallbacks, []);
    let left = rgb(&drawn, cell(&list, at(12.0, 30.0)));
    let right = rgb(&drawn, cell(&list, at(128.0, 30.0)));
    assert!(left[0] <= 1 && left[1] >= 254 && left[2] >= 254, "{left:?}");
    assert!(
        right[0] >= 254 && right[1] >= 254 && right[2] <= 1,
        "{right:?}"
    );
}

/// ADR 5094: a group of alpha one under `Normal` holding two opaque fills, on the inverted page.
/// §11.4's group composites its elements and the result over the backdrop by `Normal`'s convex
/// combination, so every pixel is still a convex combination of the colours the writer maps: the
/// group is a canvas of mapped colours, red cyan and green magenta.
#[test]
fn an_affine_transfer_over_a_group_maps_its_elements() {
    let group = Command::Group {
        commands: vec![
            fill(20.0, 20.0, 60.0, 50.0, solid(1.0, 0.0, 0.0, 1.0)),
            fill(50.0, 20.0, 100.0, 50.0, solid(0.0, 1.0, 0.0, 1.0)),
        ],
        alpha: 1.0,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
        isolated: true,
        knockout: false,
        alpha_is_shape: false,
        blending: None,
    };
    let list = inverted_page_of(vec![group]);
    let (written, _, drawn) = written_and_drawn(&list);
    assert_eq!(written.fallbacks, []);
    assert_eq!(rgb(&drawn, cell(&list, at(30.0, 35.0))), [0, 255, 255]);
    assert_eq!(rgb(&drawn, cell(&list, at(80.0, 35.0))), [255, 0, 255]);
}

/// A page of 144 by 72 units, which the job's 150 pixels to the inch make 300 by 150 whole pixels.
fn whole_pixel_page() -> DisplayList {
    let mut list = DisplayList::new(Size::new(144.0, 72.0));
    list.set_content_clip(Rect::from_corners(at(0.0, 0.0), at(144.0, 72.0)));
    list
}

/// ADR 4965: a page whose every mark is painted under the negative transfer `{1 exch sub}` and
/// whose first mark is an opaque white fill of the whole page, the shape of GHOSTSCRIPT-696008-0's
/// page, the one page of the corpus census whose transfer this states. The page fills whole job
/// pixels, so no pixel holds paper beside the fill. §11.7.5.2 maps each finished pixel by
/// T(x) = 1 − x; every pixel is a convex combination of marks and no paper, and T is affine, so
/// T of the combination is the combination of T of each colour: the page is written as markup
/// with each colour taken through T. The white fill is black, the red rectangle cyan, the black
/// stroke white, and check 3 reads the page back within the level.
#[test]
fn an_affine_transfer_over_every_mark_is_each_colour_mapped() {
    let mut list = whole_pixel_page();
    list.push(fill(0.0, 0.0, 144.0, 72.0, solid(1.0, 1.0, 1.0, 1.0)));
    list.push(fill(30.0, 20.0, 70.0, 50.0, solid(1.0, 0.0, 0.0, 1.0)));
    list.push(stroke(
        path(&[
            PathCommand::MoveTo(at(90.0, 20.0)),
            PathCommand::LineTo(at(130.0, 50.0)),
        ]),
        Transform::IDENTITY,
        3.0,
        solid(0.0, 0.0, 0.0, 1.0),
    ));
    let table: [u8; 256] = std::array::from_fn(|i| 255 - i as u8);
    let list = under_one_transfer(list, table);
    let (_, markup, drawn) = written_and_drawn(&list);
    assert_eq!(
        values(&markup, "Fill")
            .into_iter()
            .chain(values(&markup, "Stroke"))
            .collect::<Vec<_>>(),
        ["#FF000000", "#FF00FFFF", "#FFFFFFFF"],
        "{markup}"
    );
    assert_eq!(rgb(&drawn, cell(&list, at(10.0, 10.0))), [0, 0, 0]);
    assert_eq!(rgb(&drawn, cell(&list, at(143.8, 71.8))), [0, 0, 0]);
    assert_eq!(rgb(&drawn, cell(&list, at(50.0, 35.0))), [0, 255, 255]);
}

/// ADR 4965: the same marks on a page of 200 by 100 units, whose last job column and row the
/// page covers only in part. There the oracle maps `a·white + (1 − a)·paper`, white, to black,
/// and a rewritten white fill would draw `a·black + (1 − a)·paper`: the page stays the raster.
#[test]
fn an_affine_transfer_on_a_page_ending_inside_a_pixel_stays_the_page() {
    let mut list = page();
    list.push(fill(0.0, 0.0, 200.0, 100.0, solid(1.0, 1.0, 1.0, 1.0)));
    let table: [u8; 256] = std::array::from_fn(|i| 255 - i as u8);
    let list = under_one_transfer(list, table);
    assert_eq!(whole_page_regions(&list), 1);
}

/// How many whole-page regions writing `list` takes.
fn whole_page_regions(list: &DisplayList) -> usize {
    let written = xps::write(
        &[PageToWrite {
            list,
            target: target(list),
            glyphs: &[],
            tiled_fills: &[],
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options::default(),
    )
    .expect("the page writes");
    written
        .fallbacks
        .iter()
        .filter(|region| region.whole_page)
        .count()
}

/// ADR 4965: the same marks with no fill under the paper. Where a red rectangle's anti-aliased edge
/// meets the paper the oracle maps `a·red + (1 − a)·white` and a package of mapped colours would
/// draw `a·T(red) + (1 − a)·white`, apart by `(1 − a)` of the whole range, so the page stays the
/// oracle's raster.
#[test]
fn an_affine_transfer_over_paper_stays_the_page() {
    let mut list = page();
    list.push(fill(30.0, 20.0, 90.0, 70.0, solid(1.0, 0.0, 0.0, 1.0)));
    let table: [u8; 256] = std::array::from_fn(|i| 255 - i as u8);
    let list = under_one_transfer(list, table);
    assert_eq!(whole_page_regions(&list), 1);
}

/// ADR 4895: a non-isolated group whose elements are all `Normal` is the same canvas as an
/// isolated one. Over a green backdrop, a group of alpha one half holds an opaque red rectangle
/// and an opaque blue one above it; §11.4.4's compositing under B(cb, cs) = cs is source-over
/// throughout, so where blue covers green the page is ½·blue + ½·green = (0, 63.75, 127.5), where
/// red alone covers it ½·red + ½·green = (127.5, 63.75, 0), and where red covers paper
/// ½·red + ½·white = (255, 127.5, 127.5).
#[test]
fn a_non_isolated_normal_group_is_a_canvas() {
    let mut list = page();
    list.push(fill(20.0, 20.0, 120.0, 80.0, solid(0.0, 0.5, 0.0, 1.0)));
    list.push(Command::Group {
        commands: vec![
            fill(60.0, 30.0, 160.0, 70.0, solid(1.0, 0.0, 0.0, 1.0)),
            fill(100.0, 40.0, 180.0, 60.0, solid(0.0, 0.0, 1.0, 1.0)),
        ],
        alpha: 0.5,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
        isolated: false,
        knockout: false,
        alpha_is_shape: false,
        blending: None,
    });
    let (_, markup, drawn) = written_and_drawn(&list);
    assert!(markup.contains("<Canvas Opacity=\"0.5\">"), "{markup}");
    for (point, expected) in [
        (at(110.0, 50.0), [0.0, 63.75, 127.5]),
        (at(70.0, 50.0), [127.5, 63.75, 0.0]),
        (at(140.0, 35.0), [255.0, 127.5, 127.5]),
    ] {
        let got = rgb(&drawn, cell(&list, point));
        for (channel, want) in got.iter().zip(expected) {
            assert!(
                (f32::from(*channel) - want).abs() <= 2.0,
                "{point:?}: {got:?}"
            );
        }
    }
}

/// The markup of every fixed page in `package`, inflated: the local headers APPNOTE section 4.3.7
/// lays out, each followed by its name and its deflated (method 8) or stored body.
fn page_markup(package: &[u8]) -> String {
    use std::io::Read as _;
    let word = |at: usize| u16::from_le_bytes([package[at], package[at + 1]]);
    let long = |at: usize| u32::from_le_bytes(package[at..at + 4].try_into().expect("four bytes"));
    let mut out = String::new();
    let mut at = 0;
    while at + 30 <= package.len() && long(at) == 0x0403_4b50 {
        let method = word(at + 8);
        let compressed = long(at + 18) as usize;
        let name_length = usize::from(word(at + 26));
        let name = String::from_utf8_lossy(&package[at + 30..at + 30 + name_length]).into_owned();
        let body = &package[at + 30 + name_length..at + 30 + name_length + compressed];
        if std::path::Path::new(&name)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("fpage"))
        {
            if method == 8 {
                flate2::read::DeflateDecoder::new(body)
                    .read_to_string(&mut out)
                    .expect("a page part inflates");
            } else {
                out.push_str(&String::from_utf8_lossy(body));
            }
        }
        at += 30 + name_length + compressed;
    }
    out
}
