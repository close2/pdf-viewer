//! Writes `xps_read`'s glyph-run seed: a package whose page is one `<Glyphs>` run over a font
//! `print_job::xps::write` rebuilt from the run's outlines and obfuscated (ADR 4422), which the
//! fuzzer could not assemble from markup alone.
//!
//! ```text
//! cargo run -p print-job --example xps_seeds -- <directory>
//! ```
#![expect(
    clippy::expect_used,
    reason = "a seed writer: a package that does not write stops it loudly"
)]

use std::sync::Arc;

use pdf_render::paint::{BlendMode, Color, Paint};
use pdf_render::{
    Command, DisplayList, FillRule, GlyphMark, Path, PathCommand, Point, Size, TargetSpec,
    Transform,
};
use print_job::ticket::Ticket;
use print_job::xps::{self, PageToWrite};

fn main() {
    let directory = std::env::args()
        .nth(1)
        .expect("usage: xps_seeds <directory>");
    let mut outline = Path::new();
    outline.push(PathCommand::MoveTo(Point::new(0.05, 0.0)));
    outline.push(PathCommand::LineTo(Point::new(0.5, 0.0)));
    outline.push(PathCommand::CurveTo(
        Point::new(0.55, 0.3),
        Point::new(0.4, 0.7),
        Point::new(0.25, 0.7),
    ));
    outline.push(PathCommand::Close);
    let outline = Arc::new(outline);
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    let mut marks = Vec::new();
    for (code, text) in (0_u32..).zip(["a", "fi", "", "&"]) {
        let transform = Transform::new(
            12.0,
            0.0,
            0.0,
            12.0,
            20.0 + 7.5 * f32::from(u8::try_from(code).unwrap_or(0)),
            40.0,
        );
        list.push(Command::Fill {
            path: Arc::clone(&outline),
            transform,
            fill_rule: FillRule::NonZero,
            paint: Paint::Solid(Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            }),
            clip: None,
            mask: None,
            blend: BlendMode::Normal,
        });
        marks.push(GlyphMark {
            outline: Arc::clone(&outline),
            transform,
            font: 1,
            code,
            advance: 0.625,
            text: text.to_owned(),
        });
    }
    let target = TargetSpec::for_page(&list, 1.0, 1 << 20).expect("a small page has a target");
    let written = xps::write(
        &[PageToWrite {
            list: &list,
            target,
            glyphs: &marks,
        }],
        &Ticket::default(),
    )
    .expect("the page writes");
    std::fs::write(format!("{directory}/glyph-run"), written.package).expect("the seed writes");
}
