//! What a mesh shading's stated sizes can make this crate reserve, each case run alone in a child
//! process under a memory bound (review 2498's harness C8, ADR 4325).
//!
//! The finding is review 2495's L09: ISO 32000-2 §8.7.4.5.6's Type 5 lattice states its width in
//! Table 83's `/VerticesPerRow`, "the number of vertices in each row of the lattice", and the
//! reader reserved a row of that many vertices before reading one. A width of 2^60 overflowed the
//! reservation's byte count, a panic, and 2^40 asked for terabytes, an abort, from a shading of a
//! few bytes. A row holds no more vertices than its stream carries, so that is what is reserved.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that does not open is a test fault, and saying so loudly is the \
              only answer"
)]

#[path = "../../../tools/conformance/test-support/counting_allocator.rs"]
mod counting_allocator;
#[path = "../../../tools/conformance/test-support/hostile_shapes.rs"]
mod hostile_shapes;

use std::time::Duration;

use hostile_shapes::Bounds;
use pdf_render::Transform;
use pdf_syntax::{Dictionary, Document, ObjectId};

/// A file whose object 3 is a Type 5 lattice of `per_row` vertices a row over `data`, in
/// `DeviceGray` with eight bits a coordinate and a component: one vertex is three bytes.
fn lattice(per_row: u64, data: &[u8]) -> Vec<u8> {
    let shading = hostile_shapes::declared_without_data(
        "/ShadingType 5 /ColorSpace /DeviceGray /BitsPerCoordinate 8 /BitsPerComponent 8 \
         /Decode [0 1 0 1 0 1]",
        "VerticesPerRow",
        per_row,
        data,
    );
    hostile_shapes::file(
        &[
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"<< /Type /Pages /Kids [] /Count 0 >>".to_vec(),
            shading,
        ],
        1,
        "",
    )
}

/// The lattice built, and whether it built: the answer is `Err` for a mesh of no triangles.
fn built(bytes: Vec<u8>) -> bool {
    let document = Document::open(bytes).expect("the table is exact");
    let shading = document.get(ObjectId::new(3, 0));
    pdf_colour::shading::build(
        &document,
        &shading,
        &Dictionary::default(),
        Transform::IDENTITY,
    )
    .is_ok()
}

/// A gibibyte, counted, and ten seconds of processor time.
fn bounds() -> Bounds {
    Bounds::new(Duration::from_secs(10), 1 << 30).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    )
}

/// `/VerticesPerRow` 2^60 over six bytes: refused as a mesh of no triangles, without a panic.
#[test]
fn a_row_wider_than_any_reservation_is_refused_without_a_panic() {
    let outcome = hostile_shapes::in_a_child(bounds(), || {
        assert!(
            !built(lattice(1 << 60, &[0; 6])),
            "two vertices make no row"
        );
    });
    outcome.assert_within_bounds();
}

/// `/VerticesPerRow` 2^40 over six bytes: refused without asking for terabytes.
#[test]
fn a_row_wider_than_memory_is_refused_without_an_abort() {
    let outcome = hostile_shapes::in_a_child(bounds(), || {
        assert!(
            !built(lattice(1 << 40, &[0; 6])),
            "two vertices make no row"
        );
    });
    outcome.assert_within_bounds();
}

/// The control: two rows of two vertices, which the stream carries, are a lattice of two
/// triangles.
#[test]
fn a_row_the_stream_carries_is_read() {
    let outcome = hostile_shapes::in_a_child(bounds(), || {
        let data = [0, 0, 0, 255, 0, 128, 0, 255, 128, 255, 255, 255];
        assert!(
            built(lattice(2, &data)),
            "a 2 by 2 lattice is two triangles"
        );
    });
    outcome.assert_within_bounds();
}
