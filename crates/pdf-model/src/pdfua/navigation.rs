//! Optional content's configurations (ISO 14289-1 section 7.10, ISO 14289-2 section 8.7) and part
//! 2's intra-document destinations (ISO 14289-2 section 8.8), as dictionaries (ADR 4767).
//!
//! Sections 7.10 and 8.7 say the same thing in each part's words. Part 2's: "All optional content
//! configuration dictionaries in the file, including the default optional content configuration
//! dictionary, shall contain a Name entry (see ISO 32000-2:2020, Table 96) whose value is a
//! non-empty text string when: a) a file contains a Configs entry in the OCProperties entry of the
//! document catalog dictionary … and b) the Configs entry contains at least one optional content
//! configuration dictionary. The AS key shall not appear in any optional content configuration
//! dictionary."
//!
//! Section 8.8: "All destinations (see ISO 32000-2:2020, 12.3.2) whose target lies within the same
//! document shall be structure destinations (see ISO 32000-2:2020, 12.3.2.3)." §12.3.2.3 gives a
//! structure destination the syntax of a destination "except that the first entry in the array
//! shall be an indirect reference to a structure element dictionary", and Table 202 carries one in
//! a go-to action's `/SD`. So a destination of this document is one a link annotation's or an
//! outline item's `/Dest` (Tables 176 and 151) or the catalog's `/OpenAction` (Table 29) states,
//! and a go-to action's `/D` — where the action states no `/SD`, `/D` is the destination it goes
//! to. A remote or embedded go-to targets another document and is not read. The section's second
//! paragraph is about content that "actionably points to other content", which is the author's
//! intent, and is not read.
#![expect(
    clippy::doc_markdown,
    reason = "verbatim quotations: ISO 14289-2 sections 8.7 and 8.8 spells structure types, keys and attributes without \
              backticks"
)]

use std::collections::BTreeSet;

use pdf_syntax::tree::{self, TreeKey};
use pdf_syntax::{Dictionary, Document, Object, ObjectId};

use super::Unmet;

/// More outline items, or go-to actions in one `/Next` chain, than this is a file built to make
/// the walk the cost (`CLAUDE.md` principle 3); the walk stops there.
const MAX_VISITED: usize = 1 << 16;

/// Sections 7.10 and 8.7 of the catalog's `/OCProperties`.
pub(super) fn optional_content(
    document: &Document,
    catalog: &Dictionary,
    part: u32,
    unmet: &mut Vec<Unmet>,
) {
    let properties = document.get_key(catalog, "OCProperties");
    let Some(properties) = properties.as_dict() else {
        return;
    };
    let configs = document.get_key(properties, "Configs");
    let alternatives: Vec<Dictionary> = configs.as_array().map_or_default(|entries| {
        entries
            .iter()
            .filter_map(|entry| document.resolve(entry).as_dict().cloned())
            .collect()
    });
    let default = document.get_key(properties, "D").as_dict().cloned();
    let every: Vec<&Dictionary> = default.iter().chain(&alternatives).collect();
    let unnamed = !alternatives.is_empty()
        && every.iter().any(|config| {
            document
                .get_key(config, "Name")
                .as_string()
                .is_none_or(<[u8]>::is_empty)
        });
    if unnamed {
        unmet.push(Unmet::OptionalContent {
            part,
            breach: "states no non-empty /Name beside a /Configs entry",
        });
    }
    if every.iter().any(|config| config.get("AS").is_some()) {
        unmet.push(Unmet::OptionalContent {
            part,
            breach: "states /AS",
        });
    }
}

/// Section 8.8's first sentence, each kind of destination once.
pub(super) fn destinations(document: &Document, catalog: &Dictionary, unmet: &mut Vec<Unmet>) {
    let mut found: BTreeSet<&'static str> = BTreeSet::new();
    let mut breach = |breached: bool, place: &'static str| {
        if breached && found.insert(place) {
            unmet.push(Unmet::Destination { place });
        }
    };
    let opening = document.get_key(catalog, "OpenAction");
    match &opening {
        Object::Dictionary(action) => breach(goes_to_a_page(document, action), "the open action"),
        Object::Array(_) => breach(
            !structure_destination(document, &opening),
            "the open action",
        ),
        _ => {}
    }
    for page in crate::Pages::new(document).every().into_iter().flatten() {
        let annots = document.get_key(&page.dict, "Annots");
        for entry in annots.as_array().map_or_default(<[Object]>::to_vec) {
            let annot = document.resolve(&entry);
            let Some(annot) = annot.as_dict() else {
                continue;
            };
            let link = document
                .get_key(annot, "Subtype")
                .as_name()
                .is_some_and(|subtype| subtype.as_bytes() == b"Link");
            if link {
                breach(page_destination(document, annot), "a link annotation");
            }
        }
    }
    let outlines = document.get_key(catalog, "Outlines");
    if let Some(outlines) = outlines.as_dict() {
        let mut seen: BTreeSet<ObjectId> = BTreeSet::new();
        let mut next = outlines.get("First").and_then(Object::as_reference);
        let mut stack: Vec<ObjectId> = Vec::new();
        while let Some(id) = next.or_else(|| stack.pop()) {
            next = None;
            if seen.len() >= MAX_VISITED || !seen.insert(id) {
                continue;
            }
            let item = document.get(id);
            let Some(item) = item.as_dict() else {
                continue;
            };
            breach(page_destination(document, item), "an outline item");
            if let Some(sibling) = item.get("Next").and_then(Object::as_reference) {
                stack.push(sibling);
            }
            next = item.get("First").and_then(Object::as_reference);
        }
    }
}

/// Whether a link annotation or outline item goes to a destination of this document that is not a
/// structure destination: its `/Dest`, or a go-to action of its `/A`.
fn page_destination(document: &Document, item: &Dictionary) -> bool {
    if item.get("Dest").is_some() {
        return !structure_destination(document, &document.get_key(item, "Dest"));
    }
    document
        .get_key(item, "A")
        .as_dict()
        .is_some_and(|action| goes_to_a_page(document, action))
}

/// Whether `action`, or an action its `/Next` chain runs (§12.6.2), is a go-to action (Table 202)
/// whose destination is not a structure destination.
fn goes_to_a_page(document: &Document, action: &Dictionary) -> bool {
    let mut pending: Vec<Object> = vec![Object::Dictionary(action.clone())];
    let mut visited = 0_usize;
    while let Some(object) = pending.pop() {
        visited = visited.saturating_add(1);
        if visited > MAX_VISITED {
            break;
        }
        let object = document.resolve(&object);
        let Some(action) = object.as_dict() else {
            continue;
        };
        let go_to = document
            .get_key(action, "S")
            .as_name()
            .is_some_and(|kind| kind.as_bytes() == b"GoTo");
        if go_to {
            let structured = match action.get("SD") {
                Some(_) => structure_destination(document, &document.get_key(action, "SD")),
                None => structure_destination(document, &document.get_key(action, "D")),
            };
            if !structured {
                return true;
            }
        }
        match document.get_key(action, "Next") {
            Object::Array(next) => pending.extend(next.iter().cloned()),
            next @ Object::Dictionary(_) => pending.push(next),
            _ => {}
        }
    }
    false
}

/// Whether `destination` is §12.3.2.3's structure destination: an array whose first entry is a
/// structure element dictionary. A named destination (§12.3.2.4) is read as what the catalog's
/// `/Dests` or its name tree's `/Dests` maps it to, and one it maps to nothing is not read.
fn structure_destination(document: &Document, destination: &Object) -> bool {
    let explicit = match destination {
        Object::Name(name) => named(document, name.as_bytes(), false),
        Object::String(name) => named(document, name, true),
        other => Some(other.clone()),
    };
    let Some(explicit) = explicit else {
        return true;
    };
    // §12.3.2.4: a named destination's value may be a dictionary whose `/D` is the array.
    let explicit = match &explicit {
        Object::Dictionary(entry) => document.get_key(entry, "D"),
        other => other.clone(),
    };
    explicit
        .as_array()
        .and_then(<[Object]>::first)
        .is_some_and(|first| {
            document.resolve(first).as_dict().is_some_and(|element| {
                document
                    .get_key(element, "Type")
                    .as_name()
                    .is_some_and(|kind| kind.as_bytes() == b"StructElem")
                    || (element.get("S").is_some() && element.get("P").is_some())
            })
        })
}

/// The destination §12.3.2.4 files under `name`: in the catalog's `/Dests` dictionary for a name
/// object, in the name dictionary's `/Dests` tree for a string.
fn named(document: &Document, name: &[u8], string: bool) -> Option<Object> {
    // not a repair: a catalog that cannot be read files no destination under any name.
    let catalog = document.catalog().ok()?;
    if !string {
        let dests = document.get_key(&catalog, "Dests");
        return dests
            .as_dict()?
            .iter()
            .find(|(key, _)| key.as_bytes() == name)
            .map(|(_, value)| document.resolve(value));
    }
    let names = document.get_key(&catalog, "Names");
    let root = document.get_key(names.as_dict()?, "Dests");
    tree::lookup(root.as_dict()?, &TreeKey::Name(name), &|object| {
        document.resolve(object)
    })
}
