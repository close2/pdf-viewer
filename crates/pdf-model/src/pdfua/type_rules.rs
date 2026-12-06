//! Part 2's rules for specific structure types (ISO 14289-2 section 8.2.5), and part 1's notes
//! (ISO 14289-1 section 7.9), as far as each is the structure tree's dictionaries (ADR 4766).
//!
//! Section 8.2.5 states many sentences whose subject is the author's intent — what is a
//! paragraph, a title, a quotation, a bibliography, code meant to be read as text — and those no
//! reading of the dictionaries can decide; they are not read. The sentences read are each a fact
//! about types, children, attributes or `/Ref`:
//!
//! - section 8.2.5.8: "Each TOCI in the table of contents shall identify the target of the
//!   reference using the Ref entry, either directly on the TOCI structure element itself or on a
//!   child structure element contained within";
//! - section 8.2.5.12: "Conforming files shall use the explicitly numbered heading structure types
//!   (H1-Hn) and shall not use the H structure type";
//! - section 8.2.5.14.1: "The Note standard structure type shall not be present in conforming
//!   files", read after role mapping, which is how its NOTE 1 lets a `Note` of another namespace
//!   stand; and of the `Ref` an `FENote` and its citations state, "The corresponding FENote shall
//!   also use the Ref entry to identify all citations that reference it", read both ways: an element
//!   whose `/Ref` names an `FENote` is a citation the `FENote` names, and an element the `FENote`
//!   names is a citation, which the section's previous sentence asks to name the `FENote`;
//! - section 8.2.5.14.2's Table 3: a `NoteType` of the `FENote` owner "shall be one of" `Footnote`,
//!   `Endnote` and `None`;
//! - section 8.2.5.20: "Link annotations that target different locations shall be in separate Link
//!   or Reference structure elements";
//! - section 8.2.5.23: "The Ruby structure element shall contain a single RB structure element
//!   enclosing the annotated base text, and a single RT structure element enclosing the annotating
//!   ruby text", and where it holds `RP` elements, the "four-element subsequence: RB, RP, RT, RP";
//! - section 8.2.5.24: warichu "shall be tagged in a three-element sequence consisting of the
//!   structure elements WP, WT and WP, grouped inside a Warichu structure element";
//! - section 8.2.5.25: "If Lbl structure elements are present, the ListNumbering attribute … shall
//!   be present on the respective L structure element … in such cases the value
//!   None shall not be used", and "Any real content within an LI structure element that is not
//!   enclosed in a Lbl structure element shall be enclosed in an LBody structure element" — real
//!   content directly among an `LI`'s kids is in neither;
//! - section 8.2.5.27: the caption "shall be the first child, but when it is intended to follow the
//!   content, it shall be the last child" — so first or last among its parent's kids;
//! - section 8.2.5.29.1: "The math structure type … shall occur only as a child of a Formula
//!   structure element", and an associated file giving a formula in presentation MathML "shall
//!   include an AFRelationship entry with the value of Supplement".
//!
//! Part 1 section 7.9: "Footnotes and endnotes shall be tagged with a Note tag. Each note tag shall
//! have a unique entry in the ID key".
//!
//! Each breach is reported once per section and sentence, named by the first element's own type.
#![expect(
    clippy::doc_markdown,
    reason = "verbatim quotations: ISO 14289-2 section 8.2.5 spells structure types, keys and attributes without \
              backticks"
)]

use std::collections::BTreeSet;

use pdf_syntax::{Dictionary, Document, Object};

use crate::structure::{Child, MATHML_NAMESPACE, StandardType, Tree};

use super::Unmet;

/// The media type §14.13.6 names for an associated file in presentation `MathML`.
const MATHML_MEDIA_TYPE: &[u8] = b"application/mathml+xml";

/// What one walk found, each section's sentence once.
struct Found<'a> {
    part: u32,
    unmet: &'a mut Vec<Unmet>,
    seen: BTreeSet<(&'static str, &'static str)>,
}

impl Found<'_> {
    fn breach(
        &mut self,
        section: &'static str,
        element: &Dictionary,
        document: &Document,
        breach: &'static str,
    ) {
        if self.seen.insert((section, breach)) {
            let element = document
                .get_key(element, "S")
                .as_name()
                .map_or_default(|name| String::from_utf8_lossy(name.as_bytes()).into_owned());
            self.unmet.push(Unmet::TypeRule {
                part: self.part,
                section,
                element,
                breach,
            });
        }
    }
}

/// Section 8.2.5's sentences over part 2's structure tree, and section 7.9's over part 1's.
pub(super) fn type_rules(document: &Document, part: u32, unmet: &mut Vec<Unmet>) {
    let Some(tree) = Tree::of(document) else {
        return;
    };
    let mut found = Found {
        part,
        unmet,
        seen: BTreeSet::new(),
    };
    let mut note_ids: BTreeSet<Vec<u8>> = BTreeSet::new();
    for (_, child) in tree.walk(document).items {
        let Child::Element(element) = child else {
            continue;
        };
        let role = tree.standard_role(document, &element);
        if part == 1 {
            if role == Some(StandardType::Note) {
                note(document, &element, &mut note_ids, &mut found);
            }
            continue;
        }
        part_2_element(document, &tree, &element, role.as_ref(), &mut found);
    }
}

/// Section 8.2.5's sentences of one element of a part 2 structure tree.
fn part_2_element(
    document: &Document,
    tree: &Tree,
    element: &Dictionary,
    role: Option<&StandardType>,
    found: &mut Found<'_>,
) {
    citation(document, tree, element, found);
    let kids = tree.children(document, Some(element));
    let kid_roles: Vec<Option<StandardType>> = kids
        .iter()
        .map(|kid| match kid {
            Child::Element(kid) => tree.standard_role(document, kid),
            _ => None,
        })
        .collect();
    captions(document, element, &kid_roles, found);
    match role {
        Some(StandardType::UnnumberedHeading) => found.breach(
            "8.2.5.12",
            element,
            document,
            "is the H structure type, where the numbered H1-Hn are required",
        ),
        Some(StandardType::Note) => found.breach(
            "8.2.5.14.1",
            element,
            document,
            "is the Note structure type, which FENote replaces",
        ),
        Some(StandardType::FootnoteOrEndnote) => {
            footnote(document, tree, element, found);
        }
        Some(StandardType::TableOfContentsItem) => {
            let referred = stated_ref(document, element)
                || kids
                    .iter()
                    .any(|kid| matches!(kid, Child::Element(kid) if stated_ref(document, kid)));
            if !referred {
                found.breach(
                    "8.2.5.8",
                    element,
                    document,
                    "identifies its target by no /Ref on itself or a child element",
                );
            }
        }
        Some(StandardType::Ruby) => ruby(document, element, &kid_roles, found),
        Some(StandardType::Warichu) => {
            let sequence: Vec<Option<StandardType>> = kid_roles
                .iter()
                .filter(|role| role.is_some())
                .cloned()
                .collect();
            if sequence
                != [
                    Some(StandardType::WarichuPunctuation),
                    Some(StandardType::WarichuText),
                    Some(StandardType::WarichuPunctuation),
                ]
            {
                found.breach(
                    "8.2.5.24",
                    element,
                    document,
                    "is not the three-element sequence WP, WT, WP",
                );
            }
        }
        Some(StandardType::List) => list(document, tree, element, &kids, found),
        Some(StandardType::ListItem) => {
            if kids.iter().any(|kid| !matches!(kid, Child::Element(_))) {
                found.breach(
                    "8.2.5.25",
                    element,
                    document,
                    "holds real content enclosed in neither Lbl nor LBody",
                );
            }
        }
        Some(StandardType::Link | StandardType::Reference) => {
            if targets(document, &kids) > 1 {
                found.breach(
                    "8.2.5.20",
                    element,
                    document,
                    "holds link annotations that target different locations",
                );
            }
        }
        Some(StandardType::Formula) => mathml_files(document, element, found),
        _ => {}
    }
    if is_math(tree, document, element) && !parent_is_formula(document, tree, element) {
        found.breach(
            "8.2.5.29.1",
            element,
            document,
            "is MathML's math, standing other than as a child of a Formula",
        );
    }
}

/// Part 1 section 7.9: each `Note` states an `ID`, and no two the same.
fn note(
    document: &Document,
    element: &Dictionary,
    ids: &mut BTreeSet<Vec<u8>>,
    found: &mut Found<'_>,
) {
    match document.get_key(element, "ID").as_string() {
        Some(id) if !id.is_empty() => {
            if !ids.insert(id.to_vec()) {
                found.breach("7.9", element, document, "states an ID another Note states");
            }
        }
        _ => found.breach("7.9", element, document, "states no ID"),
    }
}

/// Whether `element` states a `/Ref` naming at least one element.
fn stated_ref(document: &Document, element: &Dictionary) -> bool {
    !referenced(document, element).is_empty()
}

/// The elements `element`'s Table 355 `/Ref` names.
fn referenced(document: &Document, element: &Dictionary) -> Vec<Dictionary> {
    let named = document.get_key(element, "Ref");
    named.as_array().map_or_default(|entries| {
        entries
            .iter()
            .filter_map(|entry| document.resolve(entry).as_dict().cloned())
            .collect()
    })
}

/// Section 8.2.5.14.1: each `FENote` an element's `/Ref` names names the element back.
fn citation(document: &Document, tree: &Tree, element: &Dictionary, found: &mut Found<'_>) {
    for cited in referenced(document, element) {
        if tree.standard_role(document, &cited) == Some(StandardType::FootnoteOrEndnote)
            && !referenced(document, &cited).contains(element)
        {
            found.breach(
                "8.2.5.14.1",
                element,
                document,
                "names in /Ref an FENote whose /Ref does not name it",
            );
        }
    }
}

/// Section 8.2.5.14: the `FENote`'s `/Ref` and its citations' agree, and Table 3's `NoteType`.
fn footnote(document: &Document, tree: &Tree, element: &Dictionary, found: &mut Found<'_>) {
    for citation in referenced(document, element) {
        if !referenced(document, &citation).contains(element) {
            found.breach(
                "8.2.5.14.1",
                element,
                document,
                "names in /Ref a citation whose /Ref does not name it",
            );
        }
    }
    for attribute in tree.attributes(document, element) {
        if attribute.owner != "FENote" {
            continue;
        }
        let Some(kind) = attribute.get(document, "NoteType") else {
            continue;
        };
        let allowed = kind
            .as_name()
            .is_some_and(|name| matches!(name.as_bytes(), b"Footnote" | b"Endnote" | b"None"));
        if !allowed {
            found.breach(
                "8.2.5.14.2",
                element,
                document,
                "states a NoteType other than Footnote, Endnote and None",
            );
        }
    }
}

/// Section 8.2.5.27: a `Caption` is its parent's first or last kid.
fn captions(
    document: &Document,
    element: &Dictionary,
    kid_roles: &[Option<StandardType>],
    found: &mut Found<'_>,
) {
    let last = kid_roles.len().saturating_sub(1);
    let inside = kid_roles
        .iter()
        .enumerate()
        .any(|(at, role)| *role == Some(StandardType::Caption) && at != 0 && at != last);
    if inside {
        found.breach(
            "8.2.5.27",
            element,
            document,
            "holds a Caption that is neither its first nor its last child",
        );
    }
}

/// Section 8.2.5.23: one `RB` and one `RT`, and where there are `RP` elements, `RB RP RT RP`.
fn ruby(
    document: &Document,
    element: &Dictionary,
    kid_roles: &[Option<StandardType>],
    found: &mut Found<'_>,
) {
    let elements: Vec<StandardType> = kid_roles.iter().flatten().cloned().collect();
    let count = |wanted: StandardType| elements.iter().filter(|role| **role == wanted).count();
    let paired = count(StandardType::RubyBase) == 1 && count(StandardType::RubyText) == 1;
    let punctuated = count(StandardType::RubyPunctuation) > 0;
    let parenthesised = elements.windows(4).any(|window| {
        window
            == [
                StandardType::RubyBase,
                StandardType::RubyPunctuation,
                StandardType::RubyText,
                StandardType::RubyPunctuation,
            ]
    }) && count(StandardType::RubyPunctuation) == 2;
    if !paired || (punctuated && !parenthesised) {
        found.breach(
            "8.2.5.23",
            element,
            document,
            "holds other than a single RB and a single RT, or RB, RP, RT, RP",
        );
    }
}

/// Section 8.2.5.25's `ListNumbering`, owed where the list's items hold an `Lbl`.
fn list(
    document: &Document,
    tree: &Tree,
    element: &Dictionary,
    kids: &[Child],
    found: &mut Found<'_>,
) {
    let labelled = kids.iter().any(|kid| {
        let Child::Element(item) = kid else {
            return false;
        };
        tree.standard_role(document, item) == Some(StandardType::ListItem)
            && tree
                .children(document, Some(item))
                .iter()
                .any(|grandchild| {
                    matches!(grandchild, Child::Element(label)
                    if tree.standard_role(document, label) == Some(StandardType::Label))
                })
    });
    if !labelled {
        return;
    }
    // ISO 32000-2 Table 382 gives `ListNumbering` the default `None`, so an absent attribute is
    // the value the sentence forbids.
    let numbering = tree.attribute(document, element, "ListNumbering");
    let none = numbering
        .as_ref()
        .and_then(Object::as_name)
        .is_none_or(|name| name.as_bytes() == b"None");
    if none {
        found.breach(
            "8.2.5.25",
            element,
            document,
            "holds labelled items and states no ListNumbering other than None",
        );
    }
}

/// How many different targets the link annotations among `kids` name: each annotation's `/Dest`,
/// or the destination, structure destination, URI or file its `/A` action states (Table 176).
fn targets(document: &Document, kids: &[Child]) -> usize {
    let mut seen: Vec<Vec<Object>> = Vec::new();
    for kid in kids {
        let Child::Object { object, .. } = kid else {
            continue;
        };
        let annotation = document.get(*object);
        let Some(annotation) = annotation.as_dict() else {
            continue;
        };
        let link = document
            .get_key(annotation, "Subtype")
            .as_name()
            .is_some_and(|subtype| subtype.as_bytes() == b"Link");
        if !link {
            continue;
        }
        let action = document.get_key(annotation, "A");
        let action = action.as_dict();
        let mut target = vec![document.get_key(annotation, "Dest")];
        for key in ["S", "D", "SD", "URI", "F"] {
            target.push(action.map_or(Object::Null, |action| document.get_key(action, key)));
        }
        if !seen.contains(&target) {
            seen.push(target);
        }
    }
    seen.len()
}

/// Whether `element` is presentation `MathML`'s `math`, in the `MathML` namespace, after its role
/// map: a type of another namespace mapped to `math` is of the `math` structure type.
fn is_math(tree: &Tree, document: &Document, element: &Dictionary) -> bool {
    tree.role_steps(document, element)
        .last()
        .is_some_and(|step| {
            step.name == "math" && step.namespace.as_deref() == Some(MATHML_NAMESPACE)
        })
}

/// Whether `element`'s parent (Table 355's `/P`) is a `Formula` after role mapping.
fn parent_is_formula(document: &Document, tree: &Tree, element: &Dictionary) -> bool {
    let parent = document.get_key(element, "P");
    parent
        .as_dict()
        .is_some_and(|parent| tree.standard_role(document, parent) == Some(StandardType::Formula))
}

/// Section 8.2.5.29.1: each associated file of a `Formula` that is presentation `MathML` states
/// `/AFRelationship /Supplement`. A file is `MathML` by its embedded file stream's Table 44
/// `/Subtype`.
fn mathml_files(document: &Document, element: &Dictionary, found: &mut Found<'_>) {
    let files = document.get_key(element, "AF");
    let files: Vec<Object> = match &files {
        Object::Array(entries) => entries
            .iter()
            .map(|entry| document.resolve(entry))
            .collect(),
        Object::Dictionary(_) => vec![files.clone()],
        _ => Vec::new(),
    };
    for file in files {
        let Some(specification) = file.as_dict() else {
            continue;
        };
        let embedded = document.get_key(specification, "EF");
        let mathml = embedded.as_dict().is_some_and(|embedded| {
            ["UF", "F"].iter().any(|key| {
                document
                    .get_key(embedded, key)
                    .as_stream()
                    .is_some_and(|stream| {
                        document
                            .get_key(&stream.dict, "Subtype")
                            .as_name()
                            .is_some_and(|subtype| subtype.as_bytes() == MATHML_MEDIA_TYPE)
                    })
            })
        });
        let supplement = document
            .get_key(specification, "AFRelationship")
            .as_name()
            .is_some_and(|relationship| relationship.as_bytes() == b"Supplement");
        if mathml && !supplement {
            found.breach(
                "8.2.5.29.1",
                element,
                document,
                "associates a MathML file whose /AFRelationship is not Supplement",
            );
        }
    }
}
