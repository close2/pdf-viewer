//! ADRs 4618 and 4619: a job that asks for native colour writes a marked `ICCBased` colour as
//! ECMA-388 section 15.2's `ContextColor` under the document's own profile part, and the read-back
//! converts it as the oracle did.
//!
//! The expectations: the `ContextColor` syntax of section 15.2 (alpha first, then one float per
//! channel, decimal [M8.14]); the profile part related to the page as a Required Resource [M2.10]
//! and typed `application/vnd.ms-color.iccprofile`; the profile restrictions of section 15.1.8
//! ([M8.13], [M8.58]) and section 15.5's composition, each a reason the colour stays sRGB; and
//! `check`'s derived bound, which a colour converted by the same profile under the same transform
//! meets exactly.
#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test fixtures of a known shape, and offsets inside the package this test wrote"
)]

use std::sync::Arc;

use pdf_render::paint::{BlendMode, Color, Paint};
use pdf_render::{
    ColourMark, Command, DisplayList, FillRule, Path, PathCommand, Point, Rect, Size, Stroke,
    TargetSpec, Transform,
};
use print_job::check;
use print_job::ticket::Ticket;
use print_job::xps::{self, ColourAsSrgb, Limits, PageToWrite, Written};

const SRGB2014: &[u8] = include_bytes!("../../../data/icc/sRGB2014.icc");

fn page() -> DisplayList {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    list.set_content_clip(Rect::from_corners(
        Point::new(0.0, 0.0),
        Point::new(200.0, 100.0),
    ));
    list
}

fn target(list: &DisplayList) -> TargetSpec {
    TargetSpec::for_page(list, 150.0 / 72.0, 1 << 26).expect("a small page has a target")
}

fn rectangle(x0: f32, y0: f32, x1: f32, y1: f32) -> Arc<Path> {
    let mut path = Path::new();
    path.push(PathCommand::MoveTo(Point::new(x0, y0)));
    path.push(PathCommand::LineTo(Point::new(x1, y0)));
    path.push(PathCommand::LineTo(Point::new(x1, y1)));
    path.push(PathCommand::LineTo(Point::new(x0, y1)));
    path.push(PathCommand::Close);
    Arc::new(path)
}

/// The oracle's colour for `components` under `profile`: what the interpreter paints an
/// `ICCBased` colour as on the page's own components under Table 51's initial intent.
fn oracle(profile: &[u8], components: &[f32]) -> Color {
    let profile = Arc::new(pdf_colour::icc::Profile::parse(profile).expect("the profile parses"));
    pdf_colour::colour::Conversion::new(
        pdf_colour::colour::Compositing::Device,
        pdf_colour::icc::Rendering::compensating(),
    )
    .paint(
        &pdf_colour::colour::ColourSpace::Icc { profile },
        components,
    )
}

fn fill(path: &Arc<Path>, colour: Color) -> Command {
    Command::Fill {
        path: Arc::clone(path),
        transform: Transform::IDENTITY,
        fill_rule: FillRule::NonZero,
        paint: Paint::Solid(colour),
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    }
}

fn mark(path: &Arc<Path>, stroke: bool, profile: &Arc<[u8]>, components: &[f32]) -> ColourMark {
    ColourMark {
        path: Arc::clone(path),
        transform: Transform::IDENTITY,
        stroke,
        painted: oracle(profile, components),
        components: components.to_vec(),
        profile: Arc::clone(profile),
        output_intent: false,
    }
}

fn write(list: &DisplayList, colours: &[ColourMark], native_colour: bool) -> Written {
    xps::write(
        &[PageToWrite {
            list,
            target: target(list),
            glyphs: &[],
            tiled_fills: &[],
            images: &[],
            colours,
        }],
        &Ticket::default(),
        &xps::Options {
            jpeg_passthrough: false,
            native_colour,
            context_colour_in_runs: false,
            tiled_brush_in_runs: false,
            tiled_paths_as_brushes: false,
            raster: false,
            band_pixels: None,
        },
    )
    .expect("the page writes")
}

/// Every part of the package as text, inflated where the writer deflated it: APPNOTE section
/// 4.3.7's local headers in order, each followed by its name and its data.
fn text_of(written: &Written) -> String {
    use std::io::Read as _;
    let bytes = &written.package;
    let word = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let long = |at: usize| {
        u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize
    };
    let mut text = String::new();
    let mut at = 0;
    while long(at) == 0x0403_4b50 {
        let (method, compressed) = (word(at + 8), long(at + 18));
        let start = at + 30 + usize::from(word(at + 26)) + usize::from(word(at + 28));
        let body = &bytes[start..start + compressed];
        if method == 8 {
            let mut inflated = Vec::new();
            flate2::read::DeflateDecoder::new(body)
                .read_to_end(&mut inflated)
                .expect("the writer's deflate inflates");
            text.push_str(&String::from_utf8_lossy(&inflated));
        } else {
            text.push_str(&String::from_utf8_lossy(body));
        }
        at = start + compressed;
    }
    text
}

/// A fill and a stroke, each marked under sRGB2014.
fn marked_page() -> (DisplayList, Vec<ColourMark>) {
    let profile: Arc<[u8]> = Arc::from(SRGB2014);
    let square = rectangle(20.0, 10.0, 90.0, 90.0);
    let line = rectangle(110.0, 20.0, 180.0, 80.0);
    let mut list = page();
    let fill_values = [0.2, 0.4, 0.6];
    let stroke_values = [0.9, 0.1, 0.0];
    list.push(fill(&square, oracle(&profile, &fill_values)));
    list.push(Command::Stroke {
        path: Arc::clone(&line),
        transform: Transform::IDENTITY,
        stroke: Stroke {
            width: 4.0,
            ..Stroke::default()
        },
        paint: Paint::Solid(oracle(&profile, &stroke_values)),
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    let marks = vec![
        mark(&square, false, &profile, &fill_values),
        mark(&line, true, &profile, &stroke_values),
    ];
    (list, marks)
}

#[test]
fn a_marked_colour_is_written_under_its_own_profile_and_reads_back_as_the_oracles() {
    let (list, marks) = marked_page();
    let written = write(&list, &marks, true);
    assert_eq!(written.colours.native, 2, "{:?}", written.colours);
    assert_eq!(written.colours.profiles, 1, "one profile, one part");
    assert!(written.colours.as_srgb.is_empty(), "{:?}", written.colours);
    let text = text_of(&written);
    assert!(
        text.contains("Fill=\"ContextColor ../Metadata/0.icc 1,0.2,0.4,0.6\""),
        "section 15.2's syntax, alpha first"
    );
    assert!(text.contains("Stroke=\"ContextColor ../Metadata/0.icc 1,0.9,0.1,0\""));
    assert!(
        text.contains("Target=\"/Documents/1/Metadata/0.icc\""),
        "[M2.10]'s Required Resource relationship"
    );
    assert!(text.contains(
        "<Default Extension=\"icc\" ContentType=\"application/vnd.ms-color.iccprofile\"/>"
    ));
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads back");
    let compared = check::read_back(&list, &read[0], target(&list)).expect("both draw");
    assert!(compared.within_bound(), "{compared:?}");
    assert!(compared.keeps_every_mark(), "{compared:?}");
    let colours: Vec<Color> = read[0]
        .commands()
        .iter()
        .filter_map(|command| match command {
            Command::Fill {
                paint: Paint::Solid(colour),
                ..
            }
            | Command::Stroke {
                paint: Paint::Solid(colour),
                ..
            } => Some(*colour),
            _ => None,
        })
        .collect();
    assert_eq!(
        colours,
        [marks[0].painted, marks[1].painted],
        "the same profile through the same transform is the oracle's colour exactly"
    );
}

#[test]
fn a_job_that_does_not_ask_writes_srgb_and_carries_no_profile() {
    let (list, marks) = marked_page();
    let written = write(&list, &marks, false);
    assert_eq!(written.colours, xps::ColoursSent::default());
    let text = text_of(&written);
    assert!(!text.contains("ContextColor"));
    assert!(!text.contains("Metadata/0.icc"));
}

#[test]
fn a_profile_section_15_1_8_refuses_keeps_the_colour_srgb_and_says_why() {
    type Change = fn(&mut Vec<u8>);
    let cases: [(Change, ColourAsSrgb); 3] = [
        (|bytes| bytes[8] = 4, ColourAsSrgb::ProfileVersion),
        (
            |bytes| bytes[12..16].copy_from_slice(b"link"),
            ColourAsSrgb::ProfileClass,
        ),
        (
            |bytes| bytes[16..20].copy_from_slice(b"CMYK"),
            ColourAsSrgb::ProfileSpace,
        ),
    ];
    for (change, reason) in cases {
        let mut bytes = SRGB2014.to_vec();
        change(&mut bytes);
        let profile: Arc<[u8]> = Arc::from(bytes);
        let square = rectangle(20.0, 10.0, 90.0, 90.0);
        let painted = oracle(SRGB2014, &[0.2, 0.4, 0.6]);
        let mut list = page();
        list.push(fill(&square, painted));
        let marks = [ColourMark {
            painted,
            ..mark(&square, false, &Arc::from(SRGB2014), &[0.2, 0.4, 0.6])
        }]
        .map(|held| ColourMark {
            profile: Arc::clone(&profile),
            ..held
        });
        let written = write(&list, &marks, true);
        assert_eq!(written.colours.native, 0, "{reason:?}");
        assert_eq!(written.colours.as_srgb, [(0, reason, 1)]);
        assert!(!text_of(&written).contains("ContextColor"), "{reason:?}");
    }
}

#[test]
fn a_colour_inside_a_translucent_group_or_not_the_marks_colour_stays_srgb() {
    let profile: Arc<[u8]> = Arc::from(SRGB2014);
    let square = rectangle(20.0, 10.0, 90.0, 90.0);
    let other = rectangle(110.0, 10.0, 180.0, 90.0);
    let values = [0.2, 0.4, 0.6];
    let mut list = page();
    list.push(Command::Group {
        commands: vec![fill(&square, oracle(&profile, &values))],
        alpha: 0.5,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
        isolated: true,
        knockout: false,
        alpha_is_shape: false,
        blending: None,
    });
    list.push(fill(&other, Color::BLACK));
    let marks = [
        mark(&square, false, &profile, &values),
        mark(&other, false, &profile, &values),
    ];
    let written = write(&list, &marks, true);
    assert_eq!(written.colours.native, 0);
    assert_eq!(
        written.colours.as_srgb,
        [
            (0, ColourAsSrgb::NotTheMarksColour, 1),
            (0, ColourAsSrgb::Composed, 1)
        ]
    );
}

/// ADR 4621: a `DeviceCMYK` colour marked under the output intent's CMYK profile — a version 2
/// output (`prtr`) profile, which section 15.1.8 admits [M8.13] — is written as four channels
/// after the alpha, under its own profile part, and reads back as the oracle's colour exactly.
#[test]
fn a_cmyk_colour_under_an_output_profile_is_written_with_four_channels_and_reads_back() {
    let profile: Arc<[u8]> =
        Arc::from(&include_bytes!("../../../data/icc/quorra-assumed-inks.icc")[..]);
    let square = rectangle(20.0, 10.0, 90.0, 90.0);
    let values = [0.6, 0.2, 0.0, 0.1];
    let mut list = page();
    list.push(fill(&square, oracle(&profile, &values)));
    let marks = [mark(&square, false, &profile, &values)];
    let written = write(&list, &marks, true);
    assert_eq!(written.colours.native, 1, "{:?}", written.colours);
    assert_eq!(written.colours.profiles, 1);
    assert!(
        text_of(&written).contains("Fill=\"ContextColor ../Metadata/0.icc 1,0.6,0.2,0,0.1\""),
        "section 15.2's syntax: alpha, then one float per channel"
    );
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads back");
    let compared = check::read_back(&list, &read[0], target(&list)).expect("both draw");
    assert!(compared.within_bound(), "{compared:?}");
}

/// ADR 4705: a page whose `DeviceCMYK` colours went under the output intent's profile names that
/// profile part in its own `PrintTicket` as ECMA-388 section 15.1.7's output-ready profile; the
/// same colour under an `ICCBased` space's own profile names nothing, since a document's own space
/// says nothing about the device.
#[test]
fn a_page_under_its_output_intent_names_the_intents_profile_in_its_ticket() {
    let profile: Arc<[u8]> =
        Arc::from(&include_bytes!("../../../data/icc/quorra-assumed-inks.icc")[..]);
    let square = rectangle(20.0, 10.0, 90.0, 90.0);
    let values = [0.6, 0.2, 0.0, 0.1];
    let mut list = page();
    list.push(fill(&square, oracle(&profile, &values)));
    let intent = [ColourMark {
        output_intent: true,
        ..mark(&square, false, &profile, &values)
    }];
    let written = write(&list, &intent, true);
    let text = text_of(&written);
    assert!(
        text.contains("Target=\"/Documents/1/Metadata/Page1_PT.xml\""),
        "the page relates its ticket"
    );
    assert!(
        text.contains(
            "<Override PartName=\"/Documents/1/Metadata/Page1_PT.xml\" \
             ContentType=\"application/vnd.ms-printing.printticket+xml\"/>"
        ),
        "the ticket has the ticket's content type"
    );
    let pages = xps::read_pages(&written.package, &Limits::default()).expect("the package reads");
    assert_eq!(
        pages[0].device_profile.as_deref(),
        Some("/Documents/1/Metadata/0.icc"),
        "the ticket names the part the page's ContextColor references"
    );
    let own = [mark(&square, false, &profile, &values)];
    let written = write(&list, &own, true);
    assert_eq!(written.colours.native, 1, "{:?}", written.colours);
    let pages = xps::read_pages(&written.package, &Limits::default()).expect("the package reads");
    assert_eq!(pages[0].device_profile, None);
    assert!(!text_of(&written).contains("PageDeviceColorSpace"));
    let srgb = write(&list, &intent, false);
    let pages = xps::read_pages(&srgb.package, &Limits::default()).expect("the package reads");
    assert_eq!(
        pages[0].device_profile, None,
        "no native colour, no profile to name"
    );
}

/// A glyph-like outline in ems: a square with a square hole, both closed.
fn glyph_outline() -> Arc<Path> {
    let mut path = Path::new();
    for (x0, y0, x1, y1) in [(0.05, 0.0, 0.6, 0.7), (0.15, 0.1, 0.5, 0.6)] {
        path.push(PathCommand::MoveTo(Point::new(x0, y0)));
        path.push(PathCommand::LineTo(Point::new(x1, y0)));
        path.push(PathCommand::LineTo(Point::new(x1, y1)));
        path.push(PathCommand::LineTo(Point::new(x0, y1)));
        path.push(PathCommand::Close);
    }
    Arc::new(path)
}

/// A marked rectangle, then a line of three glyphs of one font, each glyph's fill marked under
/// `profile` with `values` as the rectangle is: what a page sets text in an `ICCBased` or an
/// output intent's `DeviceCMYK` colour on (`print-windows`' `iccbased_colour` and
/// `devicecmyk_intent` fixtures).
fn text_page(
    profile: &Arc<[u8]>,
    values: &[f32],
    output_intent: bool,
) -> (DisplayList, Vec<pdf_render::GlyphMark>, Vec<ColourMark>) {
    let painted = oracle(profile, values);
    let square = rectangle(20.0, 10.0, 90.0, 40.0);
    let mut list = page();
    list.push(fill(&square, painted));
    let mut colours = vec![ColourMark {
        output_intent,
        ..mark(&square, false, profile, values)
    }];
    let outline = glyph_outline();
    let mut glyphs = Vec::new();
    for ((code, x), text) in (0_u32..).zip([20.0, 36.0, 52.0]).zip(["Q", "u", "o"]) {
        let transform = Transform::new(24.0, 0.0, 0.0, 24.0, x, 60.0);
        list.push(Command::Fill {
            path: Arc::clone(&outline),
            transform,
            fill_rule: FillRule::NonZero,
            paint: Paint::Solid(painted),
            clip: None,
            mask: None,
            blend: BlendMode::Normal,
        });
        glyphs.push(pdf_render::GlyphMark {
            outline: Arc::clone(&outline),
            transform,
            font: 7,
            code,
            advance: 0.66,
            text: text.to_owned(),
            tiling: None,
            stroke: None,
            filled: true,
        });
        colours.push(ColourMark {
            transform,
            output_intent,
            ..mark(&outline, false, profile, values)
        });
    }
    (list, glyphs, colours)
}

fn write_text(
    list: &DisplayList,
    glyphs: &[pdf_render::GlyphMark],
    colours: &[ColourMark],
    context_colour_in_runs: bool,
) -> Written {
    xps::write(
        &[PageToWrite {
            list,
            target: target(list),
            glyphs,
            tiled_fills: &[],
            images: &[],
            colours,
        }],
        &Ticket::default(),
        &xps::Options {
            jpeg_passthrough: false,
            native_colour: true,
            context_colour_in_runs,
            tiled_brush_in_runs: false,
            tiled_paths_as_brushes: false,
            raster: false,
            band_pixels: None,
        },
    )
    .expect("the page writes")
}

/// ADR 4725: under native colour a `<Glyphs>` run is filled with the oracle's sRGB, which [M8.1]
/// binds every consumer to, and the job says so by its own reason, while the `<Path>` filled in the
/// same marked colour beside it keeps section 15.2's `ContextColor`. Each of the two native routes
/// whose text a print sets in a marked colour: an `ICCBased` space's own profile (ADR 4619) and a
/// `DeviceCMYK` colour under the output intent's (ADR 4621), whose page still names the intent's
/// profile in its ticket for the path that uses it (ADR 4705).
#[test]
fn a_glyph_run_in_a_marked_colour_is_filled_in_srgb_and_its_path_neighbour_is_not() {
    let rgb: Arc<[u8]> = Arc::from(SRGB2014);
    let cmyk: Arc<[u8]> =
        Arc::from(&include_bytes!("../../../data/icc/quorra-assumed-inks.icc")[..]);
    for (profile, values, output_intent) in [
        (&rgb, &[0.1_f32, 0.5, 0.2][..], false),
        (&cmyk, &[0.0, 0.0, 0.0, 1.0][..], true),
    ] {
        let (list, glyphs, colours) = text_page(profile, values, output_intent);
        let written = write_text(&list, &glyphs, &colours, false);
        let text = text_of(&written);
        assert_eq!(text.matches("<Glyphs").count(), 1, "one run: {text}");
        let run = text
            .split("<Glyphs")
            .nth(1)
            .and_then(|tail| tail.split("/>").next())
            .expect("the run's attributes");
        assert!(
            run.contains("Fill=\"#FF"),
            "the run is filled in sRGB, the oracle's colour read back below: {run}"
        );
        assert!(!run.contains("ContextColor"), "{run}");
        assert_eq!(
            text.matches("Fill=\"ContextColor ../Metadata/0.icc 1,")
                .count(),
            1,
            "the path keeps its own profile: {text}"
        );
        assert_eq!(written.colours.native, 1, "{:?}", written.colours);
        assert_eq!(
            written.colours.as_srgb,
            [(0, ColourAsSrgb::GlyphRun, 3)],
            "each glyph is said, by its own reason"
        );
        assert_eq!(
            text.contains("PageDeviceColorSpaceProfileURI"),
            output_intent,
            "the intent's profile is named where a path uses it"
        );
        let read = xps::read(&written.package, &Limits::default()).expect("the package reads back");
        let compared = check::read_back(&list, &read[0], target(&list)).expect("both draw");
        assert!(compared.within_bound(), "{compared:?}");
        assert!(compared.keeps_every_mark(), "{compared:?}");
    }
}

/// ADR 4745's probe: a job that asks for `ContextColor` in runs too gets the markup ADR 4725 keeps
/// back — the run's `Fill` is byte for byte the path's, under the same profile part — and nothing is
/// counted as kept in sRGB. The package reads back within check 3's bound, so whatever a consumer
/// prints of it is the consumer's reading of section 15.2, not a different page.
#[test]
fn a_probe_asking_for_context_colour_in_runs_gets_the_paths_fill_in_the_run() {
    let rgb: Arc<[u8]> = Arc::from(SRGB2014);
    let (list, glyphs, colours) = text_page(&rgb, &[0.1, 0.5, 0.2], false);
    let written = write_text(&list, &glyphs, &colours, true);
    let text = text_of(&written);
    let run = text
        .split("<Glyphs")
        .nth(1)
        .and_then(|tail| tail.split("/>").next())
        .expect("the run's attributes");
    assert!(
        run.contains("Fill=\"ContextColor ../Metadata/0.icc 1,"),
        "the run keeps its profile: {run}"
    );
    assert_eq!(
        text.matches("Fill=\"ContextColor ../Metadata/0.icc 1,")
            .count(),
        2,
        "the run's and the path's: {text}"
    );
    assert_eq!(written.colours.native, 4, "{:?}", written.colours);
    assert!(written.colours.as_srgb.is_empty(), "{:?}", written.colours);
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads back");
    let compared = check::read_back(&list, &read[0], target(&list)).expect("both draw");
    assert!(compared.within_bound(), "{compared:?}");
    assert!(compared.keeps_every_mark(), "{compared:?}");
}
