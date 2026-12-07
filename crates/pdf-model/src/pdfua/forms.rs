//! What each part says of interactive forms beyond the annotation rules: part 1 section 7.15's
//! dynamic XFA, and part 2 section 8.10.1's XFA and its one widget per `Form` element (ADR 4862).
//!
//! Part 1 section 7.15 admits static XFA and refuses dynamic, and gives the reader its test:
//! "locate the dynamicRender element and compare its value to “required”; if they are equal, then
//! the form shall be considered dynamic" — read by [`crate::xfa::Config::dynamic_render_required`]
//! from the resource's `config` packet alone. Part 2 section 8.10.1 refuses both halves: "XFA forms
//! (see ISO 32000-2:2020, Annex K) shall not be present", read as Annex K's resource present in the
//! interactive form dictionary ([`crate::xfa::stated`]).
//!
//! Part 2 section 8.10.1 also says "A Form structure element shall enclose at most one widget
//! annotation". A `Form` element encloses an annotation by §14.7.5.3's object reference among its
//! children; the widgets counted are the annotations so referenced whose `/Subtype` is `Widget`.

use pdf_syntax::{Document, Object};

use super::Unmet;
use crate::structure::{Child, StandardType, Tree};

/// Part 1 section 7.15 and part 2 section 8.10.1's XFA sentence.
pub(super) fn xfa(document: &Document, part: u32, unmet: &mut Vec<Unmet>) {
    if part == 1 {
        if crate::xfa::config(document).is_some_and(|config| config.dynamic_render_required()) {
            unmet.push(Unmet::DynamicXfa);
        }
    } else if crate::xfa::stated(document).is_some_and(|stated| stated.resource) {
        unmet.push(Unmet::XfaPresent);
    }
}

/// Part 2 section 8.10.1's one widget per `Form` element, read after the role map.
pub(super) fn widgets_per_form(document: &Document, unmet: &mut Vec<Unmet>) {
    let Some(tree) = Tree::of(document) else {
        return;
    };
    for (_, child) in tree.walk(document).items {
        let Child::Element(element) = child else {
            continue;
        };
        if tree.standard_role(document, &element) != Some(StandardType::Form) {
            continue;
        }
        let widgets = tree
            .children(document, Some(&element))
            .into_iter()
            .filter(|child| match child {
                Child::Object { object, .. } => {
                    document.get(*object).as_dict().is_some_and(|annotation| {
                        matches!(
                            document.get_key(annotation, "Subtype"),
                            Object::Name(subtype) if subtype.as_bytes() == b"Widget"
                        )
                    })
                }
                _ => false,
            })
            .count();
        if widgets > 1 {
            let breach = Unmet::FormWidgets(widgets);
            if !unmet.contains(&breach) {
                unmet.push(breach);
            }
        }
    }
}
