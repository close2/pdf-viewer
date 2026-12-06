//! Part 1's table headers: a `Scope` on every `TH` where `Headers` and `ID` do not determine the
//! table (ISO 14289-1 section 7.5; ADR 4756).
//!
//! ISO 14289-1 section 7.5: "Structure elements of type TH should have a Scope attribute. If the
//! table's structure is not determinable via Headers and IDs, then structure elements of type TH
//! shall have a Scope attribute." The first sentence is a "should" and is not read (ADR 4642). The
//! second is read as ISO 32000-1:2008 Table 349 describes `Headers`: an array of element
//! identifiers, each the identifier of a `TH` element used as a header of the cell. So a table's structure is determinable via `Headers` and IDs
//! where every one of its `TD` cells states `Headers`, and each identifier it lists is the `ID` of
//! one of that table's `TH` cells; a cell stating an empty array has said it has no headers, which
//! determines it too. Where any `TD` is not so determined, each of the table's `TH` states `Scope`.
//!
//! A cell belongs to the innermost `Table` it stands in, so a table inside a cell is read on its
//! own.

use std::collections::BTreeSet;

use crate::structure::{Child, StandardType, Tree};
use pdf_syntax::Document;

use super::Unmet;

/// What one open table has shown.
struct Open {
    /// The walk depth of the `Table` element.
    depth: usize,
    /// Each `TH`'s `ID`, where it states one.
    header_ids: BTreeSet<Vec<u8>>,
    /// Whether a `TH` states no `Scope`.
    unscoped: bool,
    /// Each `TD`'s `Headers`, `None` where it states none.
    data: Vec<Option<Vec<Vec<u8>>>>,
}

impl Open {
    fn breached(&self) -> bool {
        let determinable = self.data.iter().all(|headers| {
            headers
                .as_ref()
                .is_some_and(|ids| ids.iter().all(|id| self.header_ids.contains(id)))
        });
        self.unscoped && !determinable
    }
}

/// Section 7.5's `Scope` sentence over part 1's structure tree, reported once.
pub(super) fn headers(document: &Document, unmet: &mut Vec<Unmet>) {
    let Some(tree) = Tree::of(document) else {
        return;
    };
    let mut open: Vec<Open> = Vec::new();
    let mut breached = false;
    for (depth, child) in tree.walk(document).items {
        let Child::Element(element) = child else {
            continue;
        };
        while open.last().is_some_and(|table| table.depth >= depth) {
            if let Some(done) = open.pop() {
                breached |= done.breached();
            }
        }
        match tree.standard_role(document, &element) {
            Some(StandardType::Table) => open.push(Open {
                depth,
                header_ids: BTreeSet::new(),
                unscoped: false,
                data: Vec::new(),
            }),
            Some(StandardType::TableHeader) => {
                if let Some(table) = open.last_mut() {
                    if let Some(id) = document.get_key(&element, "ID").as_string() {
                        table.header_ids.insert(id.to_vec());
                    }
                    table.unscoped |= tree.header_scope(document, &element).is_none();
                }
            }
            Some(StandardType::TableData) => {
                if let Some(table) = open.last_mut() {
                    table.data.push(tree.cell_headers(document, &element));
                }
            }
            _ => {}
        }
    }
    while let Some(done) = open.pop() {
        breached |= done.breached();
    }
    if breached {
        unmet.push(Unmet::HeaderScope);
    }
}
