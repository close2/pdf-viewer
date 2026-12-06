//! Review 2496's B01 at the C ABI: the chain of 4096 fields whose `/T` is each one 64 KiB string,
//! flattened for a C caller (ADRs 4693, 4741).
//!
//! Run alone in a child under a processor-time and a memory bound (review 2498's harness C8),
//! because the defect this guards against asks for about 512 GiB of names and must fail this test,
//! not the machine.

#![expect(
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    reason = "test code: a fixture's numbers are small sums, and a fixture that cannot be built is \
              a test fault to say loudly"
)]

#[path = "../../../tools/conformance/test-support/counting_allocator.rs"]
mod counting_allocator;
#[path = "../../../tools/conformance/test-support/hostile_shapes.rs"]
mod hostile_shapes;

use std::sync::Arc;
use std::time::Duration;

use pdf_model::form::Control;
use pdf_model::view::{FieldName, QualifiedName};
use pdf_syntax::ObjectId;
use viewer_core::{FormField, FormWidget};
use viewer_ffi::{Form, TextKind};

/// The chain's depth, as `pdf-model`'s `tests/hostile_forms.rs` builds it.
const LEVELS: usize = 4096;
/// Each level's partial name's length: one 64 KiB `/T`, the same string at every level.
const PARTIAL: usize = 64 << 10;

/// One field a level, each the child of the one above and each with one widget: what
/// `Query::Fields` answers for the chain's page, names linked as the field tree links them.
fn chain() -> Vec<FormField> {
    let partial: Arc<str> = Arc::from("a".repeat(PARTIAL));
    let mut name = QualifiedName::root(Arc::clone(&partial));
    let mut fields = Vec::with_capacity(LEVELS);
    for level in 0..LEVELS {
        if level > 0 {
            name = name.child(Arc::clone(&partial));
        }
        let number = u32::try_from(level + 10).expect("a small object number");
        fields.push(FormField {
            name: FieldName {
                qualified: name.clone(),
                alternative: None,
            },
            control: Control::Unstated,
            value: None,
            displayed: None,
            read_only: false,
            required: false,
            no_export: false,
            widgets: vec![FormWidget {
                annotation: ObjectId::new(number, 0),
                quad: [0.0; 8],
                on_state: None,
                export: None,
                on: false,
            }],
        });
    }
    fields
}

/// The page's fields flatten with one link a field and the shared partial name once, and a
/// caller asking one field's qualified name is handed its text, made for that field.
#[test]
fn a_deep_chains_fields_reach_a_c_caller_one_link_each() {
    let bounds = hostile_shapes::Bounds::new(Duration::from_secs(1), 64 << 20).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    );
    let outcome = hostile_shapes::in_a_child(bounds, || {
        let form = Form::of(&chain());
        assert_eq!(form.len(), LEVELS, "one field a level");
        assert_eq!(form.links_len(), LEVELS, "one link a level");
        let bottom = form.name_link(LEVELS - 1).expect("the bottom field");
        let (parent, partial) = form.link(bottom).expect("its link");
        assert_eq!(parent, form.name_link(LEVELS - 2).ok(), "its parent's link");
        assert_eq!(
            form.partial(partial).expect("its partial name").len(),
            PARTIAL,
            "the partial name is `/T` whole"
        );
        // The hundredth level's, 6.5 MB: the bottom's text alone is 268 MB, past any bound a
        // test of the rest could hold, and is the caller's to ask for.
        assert_eq!(
            form.name(99, TextKind::Qualified)
                .expect("the hundredth field's name")
                .len(),
            100 * (PARTIAL + 1) - 1,
            "the qualified text a caller asks for joins every level's above it"
        );
    });
    println!(
        "B01 at the C ABI: peak {:?} bytes, {:?}",
        outcome.peak, outcome.processor
    );
    outcome.assert_within_bounds();
}
