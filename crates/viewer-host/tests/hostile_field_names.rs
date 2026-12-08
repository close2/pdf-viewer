//! Review 2496's B01 in the commands every window sends about a field: the chain of 4096 fields
//! whose `/T` is each one 64 KiB string (ADRs 4693, 4933).
//!
//! GTK's controls, Qt's and the C ABI's window each hand a person's change to [`TypedPaths`],
//! which turns it into the command the core is sent. A field's §12.7.4.2 name joins every
//! ancestor's partial name, so the bottom field's is 256 MiB as text; a window that wrote it out
//! for each keystroke made that much a keystroke. The commands carry the field tree's link.
//!
//! Run alone in a child under a processor-time and a counted memory bound (review 2498's harness
//! C8, ADR 4325).

#[path = "../../../tools/conformance/test-support/counting_allocator.rs"]
mod counting_allocator;
#[path = "../../../tools/conformance/test-support/hostile_shapes.rs"]
mod hostile_shapes;

use std::sync::Arc;
use std::time::Duration;

use pdf_model::view::{Entered, QualifiedName};
use viewer_core::{Command, Committing, Edit};
use viewer_host::{ControlKind, TypedPaths};

/// The chain's depth, as `pdf-model`'s `tests/hostile_forms.rs` builds it.
const LEVELS: usize = 4096;
/// Each level's partial name's length: one 64 KiB `/T`, the same string at every level.
const PARTIAL: usize = 64 << 10;
/// How many characters a person types into the bottom field.
const KEYSTROKES: usize = 32;

/// The bottom field's name, each level's partial name the one shared text, as the field tree
/// links it.
fn bottom() -> QualifiedName {
    let partial: Arc<str> = Arc::from("a".repeat(PARTIAL));
    let mut name = QualifiedName::root(Arc::clone(&partial));
    for _ in 1..LEVELS {
        name = name.child(Arc::clone(&partial));
    }
    name
}

/// What a command names, where it names a field.
fn named(command: &Command) -> Option<&QualifiedName> {
    match command {
        Command::Edit(Edit::SetField { field, .. } | Edit::ChooseFile { field, .. })
        | Command::CommitField { field, .. }
        | Command::CancelField { field } => Some(field),
        _ => None,
    }
}

/// A person types into the bottom field, commits it and abandons it, and every command a window
/// sends for it names the field by the link it was handed: 64 MiB, counted, is the claim, and
/// thirty seconds of processor time the guard against a body that never ends (ADR 5021).
#[test]
fn a_windows_commands_name_a_deep_field_by_its_link() {
    let bounds = hostile_shapes::Bounds::new(Duration::from_secs(30), 64 << 20).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    );
    let outcome = hostile_shapes::in_a_child(bounds, || {
        let name = bottom();
        let control = ControlKind::Entry {
            multiline: false,
            password: false,
            max_len: None,
            file_select: false,
        };
        let mut paths = TypedPaths::default();
        let mut sent = Vec::new();
        let mut typed = String::new();
        for _ in 0..KEYSTROKES {
            typed.push('w');
            sent.push(Command::Edit(paths.typed(
                Some(&control),
                &name,
                Entered::Text(typed.clone()),
            )));
        }
        sent.extend(
            paths
                .commit(Some(&control), &name, Committing::Enter)
                .commands,
        );
        paths.cancel(&name);
        sent.push(Command::CancelField {
            field: name.clone(),
        });
        assert_eq!(
            sent.len(),
            KEYSTROKES + 2,
            "a command a keystroke, a commit, an Escape"
        );
        for command in &sent {
            let field = named(command).expect("every command names the field");
            // The same link: equal at once, with no text compared.
            assert!(*field == name, "the command names the bottom field");
            assert_eq!(
                field.len(),
                LEVELS * (PARTIAL + 1) - 1,
                "every level joined"
            );
        }
    });
    println!(
        "B01 in a window's commands: peak {:?} bytes, {:?}",
        outcome.peak, outcome.processor
    );
    outcome.assert_within_bounds();
}
