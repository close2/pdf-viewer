//! What review 2496's B01 chain makes a host's typing into one of its fields hold, run alone in a
//! child process under a counted memory bound and a processor-time bound (review 2498's harness
//! C8, ADR 4325).
//!
//! A host names the field it fills, commits, abandons or drops down by §12.7.4.2's fully qualified
//! name — its parent's name, a PERIOD and its own partial name — and on B01's chain (4096 fields,
//! each `/T` one shared 64 KiB string) a field sixty-four levels down is 4 MiB of text. Every
//! keystroke is one command and one entry of the edit log, so a name carried as text is held once
//! a keystroke; the commands carry the field tree's link instead (ADR 4933).
//!
//! **What is measured is memory, which no load moves.** The bytes the keystrokes leave held are
//! counted twice, after the first half of them and after the second, and the second half may add
//! less than one name: a name held a keystroke adds twelve. The processor bound is only a guard
//! against a body that never ends, since processor time read on a machine eight lanes deep doubled
//! past a bound the body met alone (ADR 4990).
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
use pdf_model::view::Entered;
use viewer_core::{Answer, Command, Committing, DocumentId, Edit, Query, Viewer};

/// The number of fields in 2496-B01's chain, and the bytes of the one partial name they share.
const LEVELS: usize = 4096;
const PARTIAL: usize = 64 << 10;
/// The level of the field typed into: sixty-four partial names deep, so that its name is 4 MiB.
const TYPED: usize = 63;
/// How many characters are typed into it: with its name held as text once a keystroke, a little
/// more than the bound.
const KEYSTROKES: usize = 24;
/// The keystroke after which the bytes held are first counted, half of [`KEYSTROKES`].
const HALFWAY: usize = KEYSTROKES / 2;
/// The bytes of the typed field's fully qualified name: its partial names and the PERIODs between.
const NAME: usize = (TYPED + 1) * (PARTIAL + 1) - 1;
const DOCUMENT: DocumentId = DocumentId(1);

/// 2496-B01's chain on one page, as `pdf-model`'s `tests/hostile_forms.rs` builds it: object 3 a
/// string of [`PARTIAL`] bytes, and from object 4 [`LEVELS`] text fields each `/T 3 0 R`, each
/// followed by its widget; each field's `/Kids` its widget and the next field. The last object is
/// the page listing every widget.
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
        objects.push(format!("<< /FT /Tx /T 3 0 R {parent} /Kids {kids} >>").into_bytes());
        let x = level * 2;
        objects.push(
            format!(
                "<< /Type /Annot /Subtype /Widget /Rect [{x} 0 {} 1] /F 4 /Parent {field} 0 R >>",
                x + 1
            )
            .into_bytes(),
        );
    }
    let widgets: Vec<String> = (0..LEVELS)
        .map(|level| format!("{} 0 R", first + 2 * level + 1))
        .collect();
    objects.push(
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} 10] /Annots [{}] >>",
            2 * LEVELS,
            widgets.join(" ")
        )
        .into_bytes(),
    );
    hostile_shapes::file(&objects, 1, "")
}

/// The field at [`TYPED`] is typed into a character at a time, committed, abandoned, and its list
/// asked for and reported shown, each command naming it by the name `Query::Fields` answered: the
/// edit log keeps a link a keystroke and no name's text. The second [`HALFWAY`] keystrokes leave
/// held less than one [`NAME`] more than the first did, and the whole holds under 64 MiB, counted;
/// thirty seconds of processor time is the guard against a body that never ends.
#[test]
fn typing_into_a_deep_chains_field_holds_its_name_once() {
    let bytes = long_partial_chain();
    let bounds = Bounds::new(Duration::from_secs(30), 64 << 20).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    );
    let outcome = hostile_shapes::in_a_child(bounds, move || {
        let mut viewer = Viewer::new(400, 300, 1.0);
        viewer
            .handle(Command::Open {
                id: DOCUMENT,
                bytes: bytes.into(),
                password: None,
                fragment: None,
            })
            .for_each(drop);
        let Answer::Fields(fields) = viewer.query(Query::Fields) else {
            panic!("the page's fields are answered");
        };
        assert_eq!(
            fields.len(),
            LEVELS,
            "every field of the chain is on the page"
        );
        let name = fields
            .iter()
            .find(|field| field.name.qualified.len() == NAME)
            .expect("the field sixty-four levels down")
            .name
            .qualified
            .clone();
        drop(fields);
        let mut typed = String::new();
        let mut held_halfway = 0;
        for keystroke in 1..=KEYSTROKES {
            typed.push('w');
            viewer
                .handle(Command::Edit(Edit::SetField {
                    field: name.clone(),
                    value: Entered::Text(typed.clone()),
                }))
                .for_each(drop);
            if keystroke == HALFWAY {
                held_halfway = counting_allocator::live().expect("the child counts");
            }
        }
        let held = counting_allocator::live().expect("the child counts");
        let grown = held.saturating_sub(held_halfway);
        eprintln!("B01 second half: {grown} bytes more held, after {held_halfway}");
        assert!(
            grown < NAME,
            "the second {HALFWAY} keystrokes left {grown} bytes more held, a name or more"
        );
        viewer
            .handle(Command::CommitField {
                field: name.clone(),
                by: Committing::Enter,
            })
            .for_each(drop);
        viewer
            .handle(Command::CancelField {
                field: name.clone(),
            })
            .for_each(drop);
        viewer
            .handle(Command::OpeningList {
                field: name.clone(),
            })
            .for_each(drop);
        viewer
            .handle(Command::OpenedList {
                field: name.clone(),
            })
            .for_each(drop);
        let Answer::Fields(fields) = viewer.query(Query::Fields) else {
            panic!("the page's fields are answered");
        };
        let value = fields
            .iter()
            .find(|field| field.name.qualified == name)
            .and_then(|field| field.value.as_ref())
            .map(|shown| shown.text.clone());
        assert_eq!(
            value.as_deref(),
            Some(typed.as_str()),
            "every keystroke reached the field, and the commit kept them"
        );
    });
    println!(
        "B01 typed into: peak {:?} bytes, {:?}; {}",
        outcome.peak,
        outcome.processor,
        outcome
            .stderr
            .lines()
            .find(|line| line.starts_with("B01 second half"))
            .unwrap_or("no count")
    );
    outcome.assert_within_bounds();
}
