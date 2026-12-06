//! Part 1's role map and tag suspects (ISO 14289-1 section 7.1; ADR 4755).
//!
//! ISO 14289-1 section 7.1 states three requirements a structure tree root decides alone:
//!
//! - "Non-standard structure types are permitted. However, they shall be mapped to the nearest
//!   functionally equivalent standard type, as defined in ISO 32000-1:2008, 14.8.4, in the role map
//!   dictionary of the structure tree root. This mapping may be indirect; within the role map a
//!   non-standard type can map directly to another non-standard type, but eventually the mapping
//!   shall terminate at a standard type." Which standard type is "nearest" is a judgement of
//!   meaning; whether the chain ends at one is not, and that is what is read. A chain that comes back
//!   on itself terminates nowhere, so a circle of non-standard types breaches it; a circle through a
//!   standard type remaps that type, which the next sentence refuses.
//! - "Standard tags defined in ISO 32000-1:2008, 14.8.4, shall not be remapped": a `/RoleMap` key
//!   that is one of those types, mapped to another name. A key mapped to itself names no other type,
//!   which is ADR 4734's reading of "other" in part 2's section 8.2.4.
//! - "Files claiming conformance with this International Standard shall have a Suspects value of
//!   false (ISO 32000-1:2008, Table 321)": a `/MarkInfo /Suspects` of `true`. Table 321's default is
//!   `false`, so an absent entry meets it.
//!
//! ISO 32000-1:2008's standard types are §14.8.4's, which ISO 32000-2 §14.8.6.1 names the standard
//! structure namespace for PDF 1.7; [`StandardType::read_in`] reads a name in that vocabulary.

use crate::structure::{
    Child, DEFAULT_STANDARD_NAMESPACE, Nonstandard, RoleStep, StandardNamespace, StandardType, Tree,
};
use pdf_syntax::{Dictionary, Document, Object};

use super::Unmet;

/// What section 7.1's mapping sentence finds unmet.
pub(super) const UNMAPPED: &str =
    "is not mapped, directly or through other types, to a standard type of ISO 32000-1 14.8.4";
/// What section 7.1's remapping sentence finds unmet.
pub(super) const REMAPPED: &str = "is a standard type of ISO 32000-1 14.8.4 the role map remaps";

/// Every breach of section 7.1's role-map sentences and its `Suspects` sentence, each kind once.
pub(super) fn role_map(document: &Document, catalog: &Dictionary, unmet: &mut Vec<Unmet>) {
    let info = document.get_key(catalog, "MarkInfo");
    if info
        .as_dict()
        .is_some_and(|info| matches!(document.get_key(info, "Suspects"), Object::Boolean(true)))
    {
        unmet.push(Unmet::Suspects);
    }
    let Some(tree) = Tree::of(document) else {
        return;
    };
    let root = document.get_key(catalog, "StructTreeRoot");
    let map = root.as_dict().map(|root| document.get_key(root, "RoleMap"));
    if let Some(map) = map.as_ref().and_then(Object::as_dict) {
        let remapped = map.iter().find(|(key, value)| {
            let key = String::from_utf8_lossy(key.as_bytes());
            let target = document.resolve(value);
            let other = target
                .as_name()
                .is_none_or(|target| target.as_bytes() != key.as_bytes());
            standard(&key) && other
        });
        if let Some((key, _)) = remapped {
            unmet.push(Unmet::RoleMap {
                element: String::from_utf8_lossy(key.as_bytes()).into_owned(),
                breach: REMAPPED,
            });
        }
    }
    for (_, child) in tree.walk(document).items {
        let Child::Element(element) = child else {
            continue;
        };
        let steps = tree.role_steps(document, &element);
        let circular = matches!(
            tree.mapped_role(document, &element).standard,
            Err(Nonstandard::Circular)
        );
        if circular || !ends_standard(&steps) {
            unmet.push(Unmet::RoleMap {
                element: steps
                    .first()
                    .map_or_else(String::new, |step| step.name.clone()),
                breach: UNMAPPED,
            });
            return;
        }
    }
}

/// Whether `name` is one of ISO 32000-1:2008 14.8.4's standard types.
fn standard(name: &str) -> bool {
    StandardType::read_in(name, StandardNamespace::Pdf1_7).is_some()
}

/// Whether the chain ends at a standard type of PDF 1.7's namespace. An element with no `/S` has no
/// chain, and Table 323 (ISO 32000-1) makes the entry required: that is a breach of ISO 32000-1, not
/// of this sentence.
fn ends_standard(steps: &[RoleStep]) -> bool {
    let Some(last) = steps.last() else {
        return true;
    };
    last.namespace
        .as_deref()
        .is_none_or(|space| space == DEFAULT_STANDARD_NAMESPACE)
        && standard(&last.name)
}
