//! What a print interpretation records of a glyph filled with a tiling pattern (ISO 32000-2
//! §8.7.3, ADR 4981): the tiles' commands, the clip of the glyph's interior they are cut to, the
//! cell as it was drawn once, and the lattice `Interpreter::lattice` placed — and that a page drawn
//! for the screen records none of it.
//!
//! Expected values follow from the clauses: §9.3.6's mode 0 fills each glyph with the current
//! colour; Table 74's `/XStep`, `/YStep` and `/BBox` are the lattice and the box, and `TilingType` 2
//! takes the file's matrix as it stands ("The pattern cell shall not be distorted"); §8.7.3.3's
//! uncoloured cell is painted in the colour `scn` gave, here `DeviceRGB` 0.1 0.5 0.3.
#![expect(
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly, and the \
              offsets and indices below are the small ones this file wrote"
)]

use std::fmt::Write as _;

use pdf_model::optional_content::Purpose;
use pdf_model::view::ViewState;
use pdf_render::{Command, Paint};
use pdf_syntax::Document;

const LINE: &str = "Tiled";

/// One page showing [`LINE`] in the pattern `/P`, a `TilingType` 2 cell of `paint_type`, selected
/// by `select`.
fn document(paint_type: u8, cell: &str, select: &str) -> Vec<u8> {
    let content = format!("{select} BT /F1 48 Tf 40 120 Td ({LINE}) Tj ET");
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 300] \
         /Resources << /Font << /F1 6 0 R >> /Pattern << /P 5 0 R >> \
         /ColorSpace << /U [/Pattern /DeviceRGB] >> >> /Contents 4 0 R >>"
            .to_owned(),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len() + 1
        ),
        format!(
            "<< /Type /Pattern /PatternType 1 /PaintType {paint_type} /TilingType 2 \
             /BBox [0 0 10 5] /XStep 5 /YStep 5 /Matrix [1 0 0 1 0.5 0.25] /Resources << >> \
             /Length {} >>\nstream\n{cell}\nendstream",
            cell.len() + 1
        ),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
    ];
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        writeln!(out, "{} 0 obj\n{object}\nendobj", index + 1).expect("write object");
    }
    let xref = out.len();
    writeln!(out, "xref\n0 {}\n0000000000 65535 f ", objects.len() + 1).expect("xref");
    for offset in offsets {
        writeln!(out, "{offset:010} 00000 n ").expect("offset");
    }
    write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    )
    .expect("trailer");
    out.into_bytes()
}

fn interpret(bytes: Vec<u8>, purpose: Purpose) -> pdf_model::content::Interpretation {
    let document = Document::open(bytes).expect("the fixture parses");
    assert!(!document.was_recovered(), "the fixture's offsets are exact");
    let page = pdf_model::Pages::new(&document).get(0).expect("one page");
    let mut view = ViewState::of(&document);
    view.set_purpose(purpose);
    pdf_model::content::interpret_with(&document, &page, &view)
}

/// Whether `command` is drawn inside `clip`.
fn inside(
    list: &pdf_render::DisplayList,
    command: &Command,
    clip: Option<pdf_render::ClipId>,
) -> bool {
    let mut at = command.clip();
    while let Some(id) = at {
        if Some(id) == clip {
            return true;
        }
        at = list.clip(id).and_then(|link| link.parent);
    }
    false
}

#[test]
fn a_printed_glyph_in_a_tiling_records_its_tiles_its_cell_and_its_lattice() {
    let printed = interpret(
        document(1, "0.8 0.1 0.1 rg 1 1.5 1.5 1.5 re f", "/Pattern cs /P scn"),
        Purpose::Print,
    );
    let list = &printed.display_list;
    assert_eq!(printed.glyph_marks.len(), LINE.len());
    let mut next = 0;
    for mark in &printed.glyph_marks {
        let tiling = mark
            .tiling
            .as_ref()
            .expect("a tiled glyph records its tiling");
        assert_eq!(
            tiling.step,
            (5.0, 5.0),
            "Table 74's steps, code 2 unsnapped"
        );
        assert_eq!(tiling.bbox, Some([0.0, 0.0, 10.0, 5.0]));
        assert_eq!(
            (tiling.matrix.a, tiling.matrix.d),
            (1.0, 1.0),
            "code 2 keeps the file's matrix"
        );
        let region = list
            .clip(tiling.region_clip.expect("a fill's region is a clip"))
            .expect("the region is a clip of the list");
        assert_eq!(
            region.path, *mark.outline,
            "the region is the glyph's outline"
        );
        assert_eq!(region.transform, mark.transform);
        assert!(
            tiling.commands.start >= next,
            "each glyph's tiles follow the last's"
        );
        next = tiling.commands.end;
        let tiles = &list.commands()[tiling.commands.clone()];
        assert_ne!(tiles.len(), 0, "the glyph's tiles are in the list");
        assert!(
            tiles
                .iter()
                .all(|tile| inside(list, tile, tiling.region_clip)),
            "every tile is cut to the glyph"
        );
        assert_ne!(tiling.cell.len(), 0, "the cell drew its square");
        assert!(
            tiling
                .cell
                .iter()
                .all(|command| inside(list, command, tiling.region_clip)),
            "the cell is drawn inside the glyph's clip"
        );
    }
}

#[test]
fn an_uncoloured_cell_is_recorded_in_the_colour_scn_gave() {
    let printed = interpret(
        document(2, "1 1.5 1.5 1.5 re f", "/U cs 0.1 0.5 0.3 /P scn"),
        Purpose::Print,
    );
    let tiling = printed.glyph_marks[0]
        .tiling
        .as_ref()
        .expect("a tiled glyph records its tiling");
    let colours: Vec<_> = tiling
        .cell
        .iter()
        .map(|command| match command {
            Command::Fill {
                paint: Paint::Solid(colour),
                ..
            } => (colour.r, colour.g, colour.b),
            other => panic!("the cell is one fill, not {other:?}"),
        })
        .collect();
    assert_eq!(colours.len(), 1);
    let (r, g, b) = colours[0];
    assert!(
        (r - 0.1).abs() < 1e-3 && (g - 0.5).abs() < 1e-3 && (b - 0.3).abs() < 1e-3,
        "{colours:?}"
    );
}

#[test]
fn a_page_drawn_for_the_screen_records_no_tiling() {
    let viewed = interpret(
        document(1, "0.8 0.1 0.1 rg 1 1.5 1.5 1.5 re f", "/Pattern cs /P scn"),
        Purpose::View,
    );
    assert!(
        viewed.glyph_marks.is_empty(),
        "nothing is marked for the screen"
    );
    let printed = interpret(
        document(1, "0.8 0.1 0.1 rg 1 1.5 1.5 1.5 re f", "/Pattern cs /P scn"),
        Purpose::Print,
    );
    assert_eq!(
        viewed.display_list.commands(),
        printed.display_list.commands(),
        "the record changes nothing the list draws"
    );
}
