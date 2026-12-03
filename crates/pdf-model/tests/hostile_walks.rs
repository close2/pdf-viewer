//! What a k-wide DAG of references makes this crate's reference walks do, each case run alone in a
//! child process under a processor-time bound (review 2498's harness C8, ADR 4325; the walk is
//! its construction C2, ADR 4395).
//!
//! Every fixture is [`hostile_shapes::wide_dag`]: `levels` levels of `width` objects, each naming
//! every object of the level below. A walk that remembers nothing takes `width^levels` paths
//! through `width × levels` objects, and each finding below was one such walk. Every fixture is a
//! few kilobytes.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that does not open is a broken test, and saying so is its failure"
)]

use std::time::Duration;

use pdf_model::destination::Destination;
use pdf_model::optional_content::{self, OptionalContent, Presented, Visibility};
use pdf_model::page::Pages;
use pdf_syntax::{Document, Object, ObjectId};

use crate::hostile_shapes::{self, Bounds};

/// Five seconds of processor time: each walk below is a few hundred entries once ported.
fn bounds() -> Bounds {
    Bounds::new(Duration::from_secs(5), usize::MAX)
}

/// `n 0 R` for each of `numbers`, space-separated.
fn references(numbers: &[u32]) -> String {
    numbers
        .iter()
        .map(|number| format!("{number} 0 R"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A file: catalog 1 holding `catalog`, page tree 2 with one page 3 holding `page`, the optional
/// content group 4, and `rest` from object 5.
fn document(catalog: &str, page: &str, rest: Vec<Vec<u8>>) -> Document {
    let mut objects = vec![
        format!("<< /Type /Catalog /Pages 2 0 R {catalog} >>").into_bytes(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 1 1] {page} >>").into_bytes(),
        b"<< /Type /OCG /Name (A) >>".to_vec(),
    ];
    objects.extend(rest);
    Document::open(hostile_shapes::file(&objects, 1, "")).expect("the file opens")
}

/// The optional content properties every fixture here states: group 4, on.
const PROPERTIES: &str = "/OCProperties << /OCGs [4 0 R] /D << /Order [5 0 R] >> >>";

/// How many entries a presentation shows, nested ones included.
fn count(items: &[Presented]) -> usize {
    items
        .iter()
        .map(|item| match item {
            Presented::Group(_) => 1,
            Presented::Collection { children, .. } => count(children).saturating_add(1),
        })
        .sum()
}

/// Review 2491's Q05: `/Order` names a DAG of nested arrays, four wide and sixteen deep, read at
/// open. Each array is presented once, so the tree is at most the 64 arrays' worth.
#[test]
fn an_order_dag_is_presented_once_per_array() {
    let outcome = hostile_shapes::in_a_child(bounds(), || {
        let dag = hostile_shapes::wide_dag(5, 16, 4, |_, next| {
            if next.is_empty() {
                b"[4 0 R]".to_vec()
            } else {
                format!("[{}]", references(next)).into_bytes()
            }
        });
        let document = document(PROPERTIES, "", dag);
        let content = OptionalContent::read(&document).expect("the properties are read");
        let nodes = count(content.presentation());
        assert!(
            nodes <= 320,
            "{nodes} nodes presented: at most 64 arrays and their groups"
        );
        assert!(nodes > 0, "the first path is presented");
    });
    outcome.assert_within_bounds();
}

/// Review 2491's Q06: a membership dictionary whose `/VE` is a DAG of `/Or` arrays, two wide and
/// thirty deep, gathered for the layer panel. Group 4 is found, once.
#[test]
fn a_visibility_expression_dag_is_gathered_once_per_array() {
    let outcome = hostile_shapes::in_a_child(bounds(), || {
        let mut rest = vec![b"[]".to_vec(), b"<< /Type /OCMD /VE 7 0 R >>".to_vec()];
        rest.extend(hostile_shapes::wide_dag(7, 30, 2, |_, next| {
            if next.is_empty() {
                b"[/Or 4 0 R]".to_vec()
            } else {
                format!("[/Or {}]", references(next)).into_bytes()
            }
        }));
        let document = document(
            PROPERTIES,
            "/Resources << /Properties << /M 6 0 R >> >>",
            rest,
        );
        let page = Pages::new(&document).get(0).expect("one page");
        let groups = optional_content::groups_referenced_by(&document, &page);
        assert!(groups.contains(&ObjectId::new(4, 0)), "{groups:?}");
    });
    outcome.assert_within_bounds();
}

/// Review 2491's Q07: the same DAG of `/And` arrays, evaluated for one `BDC /OC`. Every operand is
/// group 4, on, so the content is drawn; each array is evaluated once.
#[test]
fn a_visibility_expression_dag_is_evaluated_once_per_array() {
    let outcome = hostile_shapes::in_a_child(bounds(), || {
        let mut rest = vec![b"[]".to_vec(), b"<< /Type /OCMD /VE 7 0 R >>".to_vec()];
        rest.extend(hostile_shapes::wide_dag(7, 30, 2, |_, next| {
            if next.is_empty() {
                b"[/And 4 0 R]".to_vec()
            } else {
                format!("[/And {}]", references(next)).into_bytes()
            }
        }));
        let document = document(PROPERTIES, "", rest);
        let content = OptionalContent::read(&document).expect("the properties are read");
        let visibility = content.visibility(&document, &Object::Reference(ObjectId::new(6, 0)));
        assert_eq!(visibility, Visibility::Visible);
    });
    outcome.assert_within_bounds();
}

/// A `/VE` that names itself as its operand is malformed, said once, not walked to the depth
/// bound.
#[test]
fn a_visibility_expression_naming_itself_is_malformed() {
    let document = document(
        PROPERTIES,
        "",
        vec![
            b"[]".to_vec(),
            b"<< /Type /OCMD /VE 7 0 R >>".to_vec(),
            b"[/Or 4 0 R 7 0 R]".to_vec(),
        ],
    );
    let content = OptionalContent::read(&document).expect("the properties are read");
    let visibility = content.visibility(&document, &Object::Reference(ObjectId::new(6, 0)));
    assert!(
        matches!(visibility, Visibility::Malformed(_)),
        "{visibility:?}"
    );
    assert_eq!(document.cuts(), Vec::new());
}

/// Review 2497's D01: an `/OpenAction` naming a structure element, under a DAG of elements sixteen
/// wide and eight deep, none of them on a page. The search for its page enters each element once.
#[test]
fn a_structure_destination_dag_is_searched_once_per_element() {
    let outcome = hostile_shapes::in_a_child(bounds(), || {
        let dag = hostile_shapes::wide_dag(5, 8, 16, |_, next| {
            format!("<< /S /P /K [{}] >>", references(next)).into_bytes()
        });
        let document = document("/OpenAction [5 0 R /Fit]", "", dag);
        let pages = Pages::new(&document);
        let destination = Destination::open_action(&document).expect("an /OpenAction");
        // §12.3.2.3: no page content identified, so the first page.
        assert_eq!(destination.page_index(&document, &pages), Some(0));
    });
    outcome.assert_within_bounds();
}
