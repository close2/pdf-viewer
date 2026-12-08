//! What review 2496's B01 chain makes a print job's read-back hold, run alone in a child process
//! under a counted memory bound and a processor-time bound (review 2498's harness C8, ADR 4325).
//!
//! The read-back (ADR 4428 point 1) asks of every printed text field whether the package's glyphs
//! inside its widget read as the print display list's did. It names each field it asks of, and a
//! field's §12.7.4.2 name is its parent's, a PERIOD and its own partial name: on B01's chain
//! (4096 fields, each `/T` one shared 64 KiB string) the names written out are about 512 GiB. The
//! check holds each name as the field tree's link and writes out only the name of a field whose
//! text was lost (ADR 4925).
#![expect(
    clippy::arithmetic_side_effects,
    reason = "test code: a fixture's object numbers and lengths are small sums"
)]

#[path = "../../../tools/conformance/test-support/counting_allocator.rs"]
mod counting_allocator;
#[path = "../../../tools/conformance/test-support/hostile_shapes.rs"]
mod hostile_shapes;

use std::time::Duration;

use hostile_shapes::Bounds;

/// The number of fields in 2496-B01's chain, and the bytes of the one partial name they share.
const LEVELS: usize = 4096;
const PARTIAL: usize = 64 << 10;
/// The level of the one field whose text the package loses: sixteen partial names deep, so that
/// its name, written out into the loss, is a mebibyte.
const LOST: usize = 15;

/// 2496-B01's chain on one page, as `pdf-model`'s `tests/hostile_forms.rs` builds it: object 3 a
/// string of [`PARTIAL`] bytes, and from object 4 [`LEVELS`] fields each `/T 3 0 R` holding the
/// value `v`, each followed by its printed widget, which states no `/T`; each field's `/Kids` its
/// widget and the next field. The last object is the page listing every widget.
fn long_partial_chain() -> Vec<u8> {
    let first = 4;
    let page_number = first + 2 * LEVELS;
    let mut objects = vec![
        format!("<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [{first} 0 R] >> >>")
            .into_bytes(),
        format!("<< /Type /Pages /Kids [{page_number} 0 R] /Count 1 >>").into_bytes(),
        format!("({})", "a".repeat(PARTIAL)).into_bytes(),
    ];
    for level in 0..LEVELS {
        let field = first + 2 * level;
        let parent = if level == 0 {
            String::new()
        } else {
            format!("/Parent {} 0 R", field - 2)
        };
        let kids = if level + 1 == LEVELS {
            format!("[{} 0 R]", field + 1)
        } else {
            format!("[{} 0 R {} 0 R]", field + 2, field + 1)
        };
        objects.push(format!("<< /FT /Tx /T 3 0 R /V (v) {parent} /Kids {kids} >>").into_bytes());
        objects.push(
            format!("<< /Type /Annot /Subtype /Widget /Rect [0 0 1 1] /F 4 /Parent {field} 0 R >>")
                .into_bytes(),
        );
    }
    let widgets: Vec<String> = (0..LEVELS)
        .map(|level| format!("{} 0 R", first + 2 * level + 1))
        .collect();
    objects.push(
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] /Annots [{}] >>",
            widgets.join(" ")
        )
        .into_bytes(),
    );
    hostile_shapes::file(&objects, 1, "")
}

/// Every field of the chain is asked of, as `print-windows`'s `job::steps::text_lost` asks: the
/// glyphs read back hold every field's printed text but the one at [`LOST`], so one field is lost.
/// Its name is written out once, into the loss; every other field is named by its link and none
/// of their names is made. 64 MiB, counted, is the claim; thirty seconds of processor time is the
/// guard against a body that never ends (ADR 5021).
#[test]
fn the_read_back_names_each_field_of_the_deep_chain_by_one_link() {
    let bytes = long_partial_chain();
    let bounds = Bounds::new(Duration::from_secs(30), 64 << 20).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    );
    let outcome = hostile_shapes::in_a_child(bounds, move || {
        let document = pdf_syntax::Document::open(bytes).expect("the table is exact");
        let page = pdf_model::Pages::new(&document).get(0).expect("page one");
        let mut view = pdf_model::view::ViewState::of(&document);
        view.set_purpose(pdf_model::optional_content::Purpose::Print);
        let interpretation = pdf_model::content::interpret_with(&document, &page, &view);
        let fields = pdf_model::printed::check(&document, &page, &view, &interpretation);
        assert_eq!(fields.len(), LEVELS, "every printed field is checked");
        // The chain's widgets state no appearance, so the list printed nothing for them; each is
        // asked of as a field whose list printed its value `v`. Each field's own box holds a
        // glyph reading `v`, but the box of the field at `LOST`, which the package left empty.
        let texts: Vec<print_job::check::FieldText<'_>> = fields
            .iter()
            .enumerate()
            .map(|(level, field)| print_job::check::FieldText {
                name: &field.field,
                printed: "v",
                area: Some(box_of(level)),
            })
            .collect();
        let glyphs: Vec<print_job::xps::ReadGlyph> = fields
            .iter()
            .enumerate()
            .filter(|(level, _)| *level != LOST)
            .map(|(level, _)| {
                let [x0, y0, x1, y1] = box_of(level);
                print_job::xps::ReadGlyph {
                    text: "v".to_owned(),
                    centre: pdf_render::Point::new(f32::midpoint(x0, x1), f32::midpoint(y0, y1)),
                }
            })
            .collect();
        let lost = print_job::check::text_kept(&glyphs, &texts);
        assert_eq!(lost.len(), 1, "only one field's text is lost");
        assert_eq!(
            lost[0].field.len(),
            (LOST + 1) * (PARTIAL + 1) - 1,
            "the lost field is named in full, every level above it joined"
        );
    });
    println!(
        "B01 read back: peak {:?} bytes, {:?}",
        outcome.peak, outcome.processor
    );
    outcome.assert_within_bounds();
}

/// A box of its own for the field at `level`, one unit square on a row, so that no glyph stands
/// inside two fields' boxes.
#[expect(
    clippy::cast_precision_loss,
    reason = "`level` is below 4096, which an `f32` holds exactly"
)]
fn box_of(level: usize) -> [f32; 4] {
    let x = (level * 2) as f32;
    [x, 0.0, x + 1.0, 1.0]
}
