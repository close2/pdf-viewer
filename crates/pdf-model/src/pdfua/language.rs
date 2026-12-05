//! What each part of ISO 14289 asks of the natural language a document declares, as far as the
//! document's own dictionaries decide it.
//!
//! Part 1 section 7.2 asks that natural language be declared as ISO 32000-1 sections 14.9.2 and
//! 7.9.2 describe, and that a change of language inside a text string be declared with that
//! standard's language identifier. Part 2 section 8.4.4 asks that the language of all content and
//! text strings be specified, that the catalog's `/Lang` state the default with a non-empty value,
//! and that a `/Lang` entry resolve to a specific language. Three readings follow, each of a
//! dictionary:
//!
//! - every `/Lang` this reading reaches — the catalog's, a structure element's, a property list a
//!   page names in its `/Properties` resources — is a language identifier as §14.9.2.2 defines one,
//!   the empty string or a BCP 47 `Language-Tag` ([`crate::structure::well_formed_language_tag`]);
//!   part 2 refuses the empty one, which names an unknown language rather than a specific one;
//! - part 2's catalog states a non-empty `/Lang`;
//! - where the catalog states no default, each text string this reading reaches declares its own
//!   language: an outline item's `/Title`, an annotation's `/Contents`, a field's `/TU`, a structure
//!   element's `/Alt`, `/ActualText` and `/E` — by §7.9.2.2.2's escape sequence at its start, or for
//!   an element's entries by a `/Lang` on the element or an ancestor, for an annotation's and a
//!   widget's by its own `/Lang` or its element's — and `dc:title` by an
//!   alternative in a named language beside `x-default`.
//!
//! Text in a content stream, and a property list written inline in a `BDC` operator, are content
//! this module does not read (the module documentation of [`super`] says why).

use std::collections::BTreeSet;

use pdf_syntax::{Dictionary, Document, Object, ObjectId};

use super::Unmet;
use crate::structure::{Child, Tree, well_formed_language_tag};
use crate::xmp::{DC, Value, Xmp};

/// More outline items or fields than this is a document built to make the walk the cost; the
/// reading stops there rather than spending without bound (`CLAUDE.md` principle 3).
const MAX_ITEMS: usize = 1 << 20;

/// The three readings of the module documentation, in that order.
pub(super) fn language(
    document: &Document,
    catalog: &Dictionary,
    part: u32,
    unmet: &mut Vec<Unmet>,
) {
    let stated = document.get_key(catalog, "Lang");
    identifier(&stated, "the catalog", part, unmet);
    // A `/Lang` that is no language identifier names no language for the strings to inherit.
    let default = stated
        .as_string()
        .map(pdf_syntax::text_string)
        .is_some_and(|lang| !lang.is_empty() && language_tag(&lang, part));
    if part == 2 && !default {
        unmet.push(Unmet::NoLanguage);
    }
    for page in crate::Pages::new(document).every().into_iter().flatten() {
        let properties = document.get_key(&page.resources, "Properties");
        let Some(properties) = properties.as_dict() else {
            continue;
        };
        for (_, list) in properties.iter() {
            let list = document.resolve(list);
            if let Some(list) = list.as_dict() {
                identifier(
                    &document.get_key(list, "Lang"),
                    "a property list",
                    part,
                    unmet,
                );
            }
        }
    }
    elements(document, part, default, unmet);
    if default {
        return;
    }
    if !title_declared(document) {
        unmet.push(Unmet::LanguageUndetermined { of: "dc:title" });
    }
    if !outline_declared(document, catalog) {
        unmet.push(Unmet::LanguageUndetermined {
            of: "an outline item's /Title",
        });
    }
    if !annotations_declared(document) {
        unmet.push(Unmet::LanguageUndetermined {
            of: "an annotation's /Contents",
        });
    }
    if !fields_declared(document, catalog) {
        unmet.push(Unmet::LanguageUndetermined {
            of: "a field's /TU",
        });
    }
}

/// One `/Lang`, where it is present: §14.9.2.2's language identifier, and for part 2 a specific
/// language. Each failing entry is named once by its value.
fn identifier(stated: &Object, at: &'static str, part: u32, unmet: &mut Vec<Unmet>) {
    if stated.is_null() {
        return;
    }
    let value = stated.as_string().map(pdf_syntax::text_string);
    let met = value.as_deref().is_some_and(|text| {
        if text.is_empty() {
            part == 1
        } else {
            language_tag(text, part)
        }
    });
    if !met {
        let unmet_here = Unmet::LanguageIdentifier {
            at,
            // not a repair: what the finding names where the entry is no string, not a value read.
            value: value.unwrap_or_else(|| stated.type_name().to_owned()),
        };
        if !unmet.contains(&unmet_here) {
            unmet.push(unmet_here);
        }
    }
}

/// Whether `text` is a `Language-Tag` of the grammar the part's base standard names. /// Part 1
/// reads ISO 32000-1 section 14.9.2, whose language identifier is a `Language-Tag` as RFC 3066
/// defines one: a primary subtag of one to eight letters, then any number of subtags of one to
/// eight letters or digits, each after a hyphen (RFC 3066 section 2.1). Part 2 reads ISO 32000-2
/// §14.9.2.2, which names BCP 47 ([`well_formed_language_tag`]), whose grammar is narrower: `p` is
/// an RFC 3066 tag and no BCP 47 one (ADR 4609).
fn language_tag(text: &str, part: u32) -> bool {
    if part != 1 {
        return well_formed_language_tag(text);
    }
    let mut subtags = text.split('-');
    let subtag = |subtag: &str, letters_only: bool| {
        (1..=8).contains(&subtag.len())
            && subtag
                .bytes()
                .all(|byte| byte.is_ascii_alphabetic() || (!letters_only && byte.is_ascii_digit()))
    };
    subtags.next().is_some_and(|primary| subtag(primary, true))
        && subtags.all(|rest| subtag(rest, false))
}

/// Whether a text string declares its own language by §7.9.2.2.2's escape sequence at its start,
/// so that no text in it is left to the default the catalog does not state.
fn escaped(bytes: &[u8]) -> bool {
    bytes.is_empty()
        || pdf_syntax::text_string_languages(bytes)
            .first()
            .is_some_and(|(offset, _)| *offset == 0)
}

/// Each structure element's `/Lang`, and — where the catalog states no default — whether each of
/// its `/Alt`, `/ActualText` and `/E` has a language from the element, an ancestor or an escape.
///
/// The walk is depth first with each item's depth ([`Tree::walk`]), so the languages in force are
/// a stack cut back to an item's depth before the item is read.
fn elements(document: &Document, part: u32, default: bool, unmet: &mut Vec<Unmet>) {
    let Some(tree) = Tree::of(document) else {
        return;
    };
    let mut declared: Vec<bool> = Vec::new();
    let mut undetermined = false;
    for (depth, child) in tree.walk(document).items {
        let Child::Element(element) = child else {
            continue;
        };
        let lang = document.get_key(&element, "Lang");
        identifier(&lang, "a structure element", part, unmet);
        declared.truncate(depth);
        // not a repair: the structure tree root states no language, so a child of it inherits none.
        let inherited = declared.last().copied().unwrap_or(false);
        let here = inherited || lang.as_string().is_some_and(|lang| !lang.is_empty());
        declared.resize(depth, inherited);
        declared.push(here);
        if default || here {
            continue;
        }
        undetermined |= ["Alt", "ActualText", "E"].iter().any(|key| {
            document
                .get_key(&element, key)
                .as_string()
                .is_some_and(|text| !escaped(text))
        });
    }
    if undetermined {
        unmet.push(Unmet::LanguageUndetermined {
            of: "a structure element's /Alt, /ActualText or /E",
        });
    }
}

/// Whether `dc:title`, where the packet states one, has an alternative in a named language: an
/// `x-default` alone is the text in no stated language.
fn title_declared(document: &Document) -> bool {
    let Some(Ok(packet)) = Xmp::document(document) else {
        return true;
    };
    match packet.value(DC, "title") {
        Some(Value::Alt(alternatives)) => alternatives.iter().any(|(lang, _)| {
            lang.as_deref()
                .is_some_and(|lang| !lang.is_empty() && !lang.eq_ignore_ascii_case("x-default"))
        }),
        Some(_) => false,
        None => true,
    }
}

/// Whether every outline item's `/Title` declares its own language (§12.3.3's tree, `/First` and
/// `/Next`, each item read once).
fn outline_declared(document: &Document, catalog: &Dictionary) -> bool {
    let outlines = document.get_key(catalog, "Outlines");
    let Some(outlines) = outlines.as_dict() else {
        return true;
    };
    let mut seen: BTreeSet<ObjectId> = BTreeSet::new();
    let mut pending: Vec<Object> = outlines.get("First").cloned().into_iter().collect();
    while let Some(entry) = pending.pop() {
        if let Some(id) = entry.as_reference()
            && !seen.insert(id)
        {
            continue;
        }
        if seen.len() > MAX_ITEMS {
            break;
        }
        let item = document.resolve(&entry);
        let Some(item) = item.as_dict() else {
            continue;
        };
        if document
            .get_key(item, "Title")
            .as_string()
            .is_some_and(|title| !escaped(title))
        {
            return false;
        }
        pending.extend(
            ["Next", "First"]
                .iter()
                .filter_map(|key| item.get(key).cloned()),
        );
    }
    true
}

/// Whether a structure element or the nearest ancestor stating one has a non-empty `/Lang`,
/// §14.9.2.3's inheritance as [`crate::structure::language`] walks it; the empty identifier is
/// the unknown language, which declares none.
fn element_declares(document: &Document, element: &Dictionary) -> bool {
    crate::structure::language(document, element).is_some_and(|lang| !lang.is_empty())
}

/// Whether an annotation's text has a language of its own: a `/Lang` on the annotation, or one
/// on the structure element its `/StructParent` files it under or an ancestor of that element.
fn annotation_declares(document: &Document, entry: &Object, annot: &Dictionary) -> bool {
    if document
        .get_key(annot, "Lang")
        .as_string()
        .is_some_and(|lang| !lang.is_empty())
    {
        return true;
    }
    let (Some(key), Some(id)) = (
        document.get_key(annot, "StructParent").as_integer(),
        entry.as_reference(),
    ) else {
        return false;
    };
    super::filed_element(document, key, id)
        .is_some_and(|element| element_declares(document, &element))
}

/// Whether every annotation's `/Contents` declares its language, by an escape at its start or
/// through [`annotation_declares`].
fn annotations_declared(document: &Document) -> bool {
    crate::Pages::new(document)
        .every()
        .into_iter()
        .flatten()
        .all(|page| {
            let annots = document.get_key(&page.dict, "Annots");
            annots.as_array().is_none_or(|annots| {
                annots.iter().all(|entry| {
                    let annot = document.resolve(entry);
                    annot.as_dict().is_none_or(|annot| {
                        document
                            .get_key(annot, "Contents")
                            .as_string()
                            .is_none_or(escaped)
                            || annotation_declares(document, entry, annot)
                    })
                })
            })
        })
}

/// Whether every field's `/TU` declares its own language (§12.7.4.1's tree, `/Fields` and
/// `/Kids`, each field read once).
fn fields_declared(document: &Document, catalog: &Dictionary) -> bool {
    let form = document.get_key(catalog, "AcroForm");
    let Some(form) = form.as_dict() else {
        return true;
    };
    let fields = document.get_key(form, "Fields");
    let mut pending: Vec<Object> = fields.as_array().map_or_else(Vec::new, <[Object]>::to_vec);
    let mut seen: BTreeSet<ObjectId> = BTreeSet::new();
    let mut read = 0_usize;
    while let Some(entry) = pending.pop() {
        if let Some(id) = entry.as_reference()
            && !seen.insert(id)
        {
            continue;
        }
        read = read.saturating_add(1);
        if read > MAX_ITEMS {
            break;
        }
        let field = document.resolve(&entry);
        let Some(field) = field.as_dict() else {
            continue;
        };
        let kids = document.get_key(field, "Kids");
        let kids = kids.as_array().map_or_else(Vec::new, <[Object]>::to_vec);
        // A field's widget is the field itself where the two are merged, and otherwise among its
        // kids (§12.7.4.1); the language of the element a widget is filed under is the field's.
        let undeclared = document
            .get_key(field, "TU")
            .as_string()
            .is_some_and(|name| !escaped(name))
            && !std::iter::once(&entry).chain(kids.iter()).any(|widget| {
                document
                    .resolve(widget)
                    .as_dict()
                    .is_some_and(|annot| annotation_declares(document, widget, annot))
            });
        if undeclared {
            return false;
        }
        pending.extend(kids);
    }
    true
}
