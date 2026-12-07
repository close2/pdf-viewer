//! The package's parts where ECMA-388 recommends what a producer writes beside the pages: the
//! empty `PrintTicket` (section 17.1, ADR 4806), the page's `ContentBox` (section 10.3.2, ADR
//! 4807) and where a resource part is named (section 9.1.11, ADR 4811).
#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test fixtures of a known shape, and offsets inside the package this test wrote"
)]

use std::io::Read as _;
use std::sync::Arc;

use pdf_render::paint::{BlendMode, Color, Paint};
use pdf_render::{
    Command, DisplayList, FillRule, Image, ImageSource, Path, PathCommand, Point, Rect,
    SampleAlpha, Size, TargetSpec, Transform,
};
use print_job::ticket::Ticket;
use print_job::xps::{self, Limits, PageToWrite, Written};

/// A 200 × 100 point page clipped to `clip`, holding one filled square.
fn page(clip: Rect) -> DisplayList {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    list.set_content_clip(clip);
    let mut square = Path::new();
    square.push(PathCommand::MoveTo(Point::new(40.0, 30.0)));
    square.push(PathCommand::LineTo(Point::new(80.0, 30.0)));
    square.push(PathCommand::LineTo(Point::new(80.0, 70.0)));
    square.push(PathCommand::LineTo(Point::new(40.0, 70.0)));
    square.push(PathCommand::Close);
    list.push(Command::Fill {
        path: Arc::new(square),
        transform: Transform::IDENTITY,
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
    list
}

fn whole() -> Rect {
    Rect::from_corners(Point::new(0.0, 0.0), Point::new(200.0, 100.0))
}

fn write(lists: &[&DisplayList]) -> Written {
    let pages: Vec<PageToWrite<'_>> = lists
        .iter()
        .map(|list| PageToWrite {
            list,
            target: TargetSpec::for_page(list, 150.0 / 72.0, 1 << 26)
                .expect("a small page has a target"),
            glyphs: &[],
            images: &[],
            colours: &[],
        })
        .collect();
    let written =
        xps::write(&pages, &Ticket::default(), &xps::Options::default()).expect("the job writes");
    xps::read(&written.package, &Limits::default()).expect("the package reads");
    written
}

/// Every item of the package, in the order written, with its data as text, inflated where the
/// writer deflated it: APPNOTE section 4.3.7's local headers in order.
fn items(written: &Written) -> Vec<(String, String)> {
    let bytes = &written.package;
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

fn item<'a>(items: &'a [(String, String)], name: &str) -> (usize, &'a str) {
    let found = items.iter().position(|(item, _)| item == name);
    let names: Vec<&String> = items.iter().map(|(item, _)| item).collect();
    assert!(found.is_some(), "{name} in {names:?}");
    let at = found.expect("asserted just above");
    (at, items[at].1.as_str())
}

/// The value of attribute `name` in `text`'s first element that has one.
fn attribute<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let opening = format!(" {name}=\"");
    let from = text.find(&opening)? + opening.len();
    text[from..].split('"').next()
}

const EMPTY: &str = "Documents/1/Metadata/Empty_PT.xml";

/// Section 17.1: "If no `PrintTicket` settings are specified for a `FixedDocumentSequence`,
/// `FixedDocument`, or `FixedPage` part, an empty `PrintTicket` part SHOULD be attached to the
/// part", its relationship before the part or close to it \[S10.4], and section 17.1.1: "one empty
/// `PrintTicket` be shared for all parts that attach an empty `PrintTicket`" \[S10.6].
#[test]
fn the_document_and_each_page_without_settings_relate_one_shared_empty_ticket() {
    let (first, second) = (page(whole()), page(whole()));
    let written = write(&[&first, &second]);
    let items = items(&written);
    let (ticket_at, ticket) = item(&items, EMPTY);
    assert!(
        ticket.contains("<psf:PrintTicket ") && !ticket.contains("<psf:Feature"),
        "a ticket stating no setting: {ticket}"
    );
    assert!(!ticket.contains("ParameterInit"), "{ticket}");
    let relates = |text: &str, target: &str| {
        text.contains(&format!(
            "Type=\"http://schemas.openxps.org/oxps/v1.0/printticket\" Target=\"{target}\""
        ))
    };
    let (relationships_at, relationships) =
        item(&items, "Documents/1/_rels/FixedDocument.fdoc.rels");
    assert!(
        relates(relationships, &format!("/{EMPTY}")),
        "{relationships}"
    );
    let (document_at, _) = item(&items, "Documents/1/FixedDocument.fdoc");
    assert!(
        ticket_at < document_at && relationships_at < document_at,
        "written before the document it is attached to"
    );
    for number in [1, 2] {
        let (_, relationships) = item(
            &items,
            &format!("Documents/1/Pages/_rels/{number}.fpage.rels"),
        );
        assert!(
            relates(relationships, &format!("/{EMPTY}")),
            "{relationships}"
        );
    }
    assert_eq!(
        items
            .iter()
            .filter(|(name, _)| name.ends_with("_PT.xml"))
            .count(),
        2,
        "the job's ticket and the one empty ticket"
    );
    let (_, types) = item(&items, "[Content_Types].xml");
    assert!(
        types.contains(&format!(
            "<Override PartName=\"/{EMPTY}\" \
             ContentType=\"application/vnd.ms-printing.printticket+xml\"/>"
        )),
        "{types}"
    );
}

/// Section 10.3.2: "Specifying this attribute is RECOMMENDED" \[S3.1], within the page \[M3.11] to
/// \[M3.14]. A page its boundary covers states the default, `0,0,Width,Height`, in the page's own
/// numbers; a page whose boundary (§14.11.2.1) is inside it states the boundary, in 1/96 inch from
/// the top left.
#[test]
fn a_page_states_its_content_box_as_its_boundary_within_the_page() {
    let covered = page(whole());
    let inside = page(Rect::from_corners(
        Point::new(10.0, 20.0),
        Point::new(150.0, 90.0),
    ));
    let past = page(Rect::from_corners(
        Point::new(-30.0, -5.0),
        Point::new(120.0, 300.0),
    ));
    let written = write(&[&covered, &inside, &past]);
    let items = items(&written);
    let content_box = |number: usize| -> ([f64; 4], (f64, f64), String) {
        let (_, markup) = item(&items, &format!("Documents/1/Pages/{number}.fpage"));
        let stated = attribute(markup, "ContentBox").expect("a ContentBox");
        let numbers: Vec<f64> = stated
            .split(',')
            .map(|n| n.parse().expect("a number"))
            .collect();
        let size = |name| -> f64 {
            attribute(markup, name)
                .expect("the page's size")
                .parse()
                .expect("a number")
        };
        (
            numbers.try_into().expect("four numbers"),
            (size("Width"), size("Height")),
            stated.to_owned(),
        )
    };
    let (_, _, stated) = content_box(1);
    let (_, markup) = item(&items, "Documents/1/Pages/1.fpage");
    assert_eq!(
        stated,
        format!(
            "0,0,{},{}",
            attribute(markup, "Width").expect("a width"),
            attribute(markup, "Height").expect("a height")
        )
    );
    let unit = 96.0 / 72.0;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    for (number, want) in [
        (2, [10.0, 10.0, 140.0, 70.0]),
        (3, [0.0, 0.0, 120.0, 100.0]),
    ] {
        let ([x, y, width, height], (page_width, page_height), stated) = content_box(number);
        assert!(
            [x, y, width, height]
                .iter()
                .zip(want)
                .all(|(got, want)| near(*got, want * unit)),
            "page {number}: {stated}"
        );
        assert!((0.0..page_width).contains(&x), "[M3.11] {stated}");
        assert!((0.0..page_height).contains(&y), "[M3.12] {stated}");
        assert!(width <= page_width - x, "[M3.13] {stated}");
        assert!(height <= page_height - y, "[M3.14] {stated}");
    }
}

/// Section 9.1.11: "A resource that is specific to a particular document SHOULD have a part name
/// that begins with the three segments `/Documents/n/Resources/`" \[S2.27]; a job is one document,
/// so every image is its.
#[test]
fn an_image_is_named_under_its_documents_resources() {
    let mut list = page(whole());
    let (width, height) = (8_u32, 6_u32);
    let data: Vec<u8> = (0..width * height)
        .flat_map(|at| [u8::try_from(at * 5).unwrap_or(255), 40, 200, 255])
        .collect();
    list.push(Command::Image {
        image: ImageSource::Decoded(Image {
            width,
            height,
            data: data.into(),
            interpolate: true,
            sample_alpha: SampleAlpha::Opacity,
        }),
        transform: Transform::new(60.0, 0.0, 0.0, 45.0, 100.0, 20.0),
        alpha: 1.0,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    let written = write(&[&list]);
    let images: Vec<String> = items(&written)
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| name.contains("Images/"))
        .collect();
    assert!(!images.is_empty(), "the image is a part");
    assert!(
        images
            .iter()
            .all(|name| name.starts_with("Documents/1/Resources/Images/")),
        "{images:?}"
    );
}
