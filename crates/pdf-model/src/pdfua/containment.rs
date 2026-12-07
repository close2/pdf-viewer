//! Part 2's containment: what a structure element may hold, by ISO 32000-2 Annex L and ISO/TS
//! 32005 clause 7 (ISO 14289-2 section 8.2.4's last paragraph; ADR 4754).
//!
//! ISO 14289-2 section 8.2.4: "If custom structure types are role mapped, either directly or
//! transitively, to standard structure types, they shall conform to the requirements for the
//! standard structure types to which they are role mapped, including the containment rules
//! specified in ISO/TS 32005:2023, Clause 7." ISO/TS 32005 clause 7.2 states the rule those words
//! reach: "PDF 1.7 elements and PDF 2.0 elements shall not have child or parent PDF 1.7 elements or
//! PDF 2.0 elements that are not explicitly listed in Table 5", and "\[t]hese containment
//! requirements shall also apply to structure elements that are role mapped into the PDF 2.0
//! namespace or PDF 1.7 namespace (except as exempted by Clause 5.2)". Table 5 extends ISO 32000-2
//! Annex L's Table L.2, which binds the PDF 2.0 elements of every file, to the unique PDF 1.7
//! elements beside them; so one table is read for every element, standard or mapped.
//!
//! What is read, of each element and its parent element, both after role mapping into the PDF 1.7
//! or PDF 2.0 namespace:
//!
//! - the child's type is listed among the parent's children ([`table::CHILDREN`]); a numbered
//!   heading is the table's `Hn`;
//! - a child listed `0..1` stands under its parent once at most.
//!
//! Not read, each for its reason: a child listed `‡`, which refers to the type's own description
//! (section 8.2.5's rules, where they are read), and one listed `ø*`, which the table permits where
//! "the parent element is used as a grouping level element" — a reading of what the parent is used
//! for; the structure tree root's one `Document`, which is section 8.2.5.2's (`Unmet::DocumentRoot`);
//! and the table's `content item`, which the sentence does not reach: it binds the PDF 1.7 and PDF
//! 2.0 elements a type holds, and a content item is neither. An element in the `MathML` namespace,
//! or in one mapped to neither of the two, is neither a child nor a parent here.
//!
//! **Clause 5.2's exemption**: "If all structure elements used in a given document are PDF 1.7
//! elements, either explicitly, through the default standard structure namespace or role mapped to
//! an element in the default standard structure namespace, then the requirements of ISO 32000-1
//! shall be used for their inclusion." A tree whose role maps name no namespace but PDF 1.7's is
//! that document, and is not read here; a part 2 file is not one, since section 8.2.5.2 puts its
//! `Document` in the PDF 2.0 namespace.

pub(super) mod table;

use std::collections::BTreeMap;

use crate::structure::{Child, DEFAULT_STANDARD_NAMESPACE, MATHML_NAMESPACE, StandardType, Tree};
use pdf_syntax::Document;

use super::Unmet;

/// Table 4's legend for one entry of Table 5.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Occ {
    /// `ø*`: shall not occur unless the parent is used as a grouping level element.
    NeverUnlessGrouping,
    /// `0..n`.
    Any,
    /// `0..1`: may occur, but not more than once.
    AtMostOne,
    /// `1`.
    One,
    /// `‡`: refer to the type's own description.
    Described,
}

/// What a child that is not listed among its parent's children breaches.
pub(super) const NOT_LISTED: &str = "is not listed among its children";
/// What a child listed `0..1` that stands twice breaches.
pub(super) const MORE_THAN_ONCE: &str =
    "is listed among its children at most once, and stands more";

/// The most breaches reported for one tree: each pair of types once, and this many pairs.
const MAX_REPORTED: usize = 16;

/// One open element: its type in Table 5's spelling, and how often each child type stood under it.
struct Open {
    depth: usize,
    name: Option<String>,
    counts: BTreeMap<String, usize>,
}

/// Every breach of ISO/TS 32005 Table 5 in part 2's structure tree, each pair of types once.
pub(super) fn containment(document: &Document, unmet: &mut Vec<Unmet>) {
    let Some(tree) = Tree::of(document) else {
        return;
    };
    let items = tree.walk(document).items;
    let elements: Vec<_> = items
        .into_iter()
        .filter_map(|(depth, child)| match child {
            Child::Element(element) => Some((depth, element)),
            _ => None,
        })
        .collect();
    let beyond_pdf_1_7 = elements.iter().any(|(_, element)| {
        tree.role_steps(document, element).iter().any(|step| {
            step.namespace
                .as_deref()
                .is_some_and(|space| space != DEFAULT_STANDARD_NAMESPACE)
        })
    });
    if !beyond_pdf_1_7 {
        return;
    }
    let mut open: Vec<Open> = Vec::new();
    let mut found: Vec<(String, String, &'static str)> = Vec::new();
    for (depth, element) in elements {
        while open.last().is_some_and(|parent| parent.depth >= depth) {
            open.pop();
        }
        let name = table_name(document, &tree, &element);
        if let (Some(parent), Some(child)) = (open.last_mut(), name.as_ref())
            && let Some(of) = parent.name.as_ref()
        {
            let count = parent.counts.entry(child.clone()).or_insert(0);
            *count = count.saturating_add(1);
            let breach = match listed(of, child) {
                None => Some(NOT_LISTED),
                Some(Occ::AtMostOne | Occ::One) if *count > 1 => Some(MORE_THAN_ONCE),
                Some(_) => None,
            };
            if let Some(breach) = breach {
                let pair = (of.clone(), child.clone(), breach);
                if !found.contains(&pair) && found.len() < MAX_REPORTED {
                    found.push(pair);
                }
            }
        }
        open.push(Open {
            depth,
            name,
            counts: BTreeMap::new(),
        });
    }
    unmet.extend(
        found
            .into_iter()
            .map(|(parent, child, breach)| Unmet::Containment {
                parent,
                child,
                breach,
            }),
    );
}

/// The element's type as Table 5 spells it, after role mapping into the PDF 1.7 or PDF 2.0
/// namespace; `None` for one that ends in neither.
fn table_name(
    document: &Document,
    tree: &Tree,
    element: &pdf_syntax::Dictionary,
) -> Option<String> {
    let steps = tree.role_steps(document, element);
    if steps
        .last()
        .is_some_and(|step| step.namespace.as_deref() == Some(MATHML_NAMESPACE))
    {
        return None;
    }
    let mapped = tree.mapped_role(document, element);
    // not a repair: a type that ends at no standard one is outside Table 5, and section 8.2.4's
    //   namespace rules (`namespaces`) are what read it.
    match mapped.standard.ok()? {
        StandardType::Heading(_) => Some("Hn".to_owned()),
        _ => Some(mapped.name),
    }
}

/// How Table 5 lists `child` among `parent`'s children; `None` where it does not, and for a
/// parent the table has no row for. A child listed `ø*` or `‡` is answered as permitted, for the
/// module documentation's reasons.
fn listed(parent: &str, child: &str) -> Option<Occ> {
    let Some((_, children)) = table::CHILDREN.iter().find(|(name, _)| *name == parent) else {
        return Some(Occ::Described);
    };
    children
        .iter()
        .find(|(name, _)| *name == child)
        .map(|(_, occ)| match occ {
            Occ::NeverUnlessGrouping => Occ::Described,
            other => *other,
        })
}
