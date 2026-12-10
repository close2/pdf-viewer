//! The structure an annotation the conversion removes takes with it (review 2505's P10, ADR 4371).
//!
//! ISO 19005-2 and ISO 19005-4 section 6.3 have the archive take a forbidden annotation, or one
//! whose flags they forbid, off its page's `/Annots` (`super::rewrite`'s annotation removals). In a
//! tagged document the annotation is also a content item of the structure tree: ISO 32000-2
//! §14.7.5.3 names it from an element by an object reference, whose Table 358 `/Obj` is "\[t]he
//! referenced object", and §14.7.5.4's parent tree leads the annotation's `/StructParent` back to
//! that element. Left alone, both go on naming an annotation no page shows, and the walk that
//! copies what the output reaches would carry the annotation in through them. So the removal takes:
//!
//! - **every object reference naming a removed annotation**, out of the `/K` that holds it;
//! - **every element that held nothing else**, out of its parent's `/K`, and so on upward while a
//!   parent is left holding nothing — the tree's root excepted, which is not an element. An element
//!   stating an `/ID` stays, with no `/K`, because the `/IDTree` names it and would carry it into
//!   the output without a parent that lists it;
//! - **the parent tree's entry under each removed annotation's `/StructParent`**, with every
//!   `/Limits` on the way to it stated again from the keys that remain (§7.9.7, Table 36).
//!
//! The walk reads the tree's elements once each, with a set of those visited, so a cycle in a
//! malformed file ends the walk rather than looping; it counts the elements it reads against
//! [`MAX_ELEMENTS`] and stops at [`MAX_DEPTH`] levels, refusing the conversion by name past either.

use std::collections::{BTreeMap, BTreeSet};

use pdf_syntax::Document;
use pdf_syntax::object::{Dictionary, Name, Object, ObjectId};

/// How many structure elements one conversion reads: the bound the photographed page's walk uses
/// (`super::fonts::untagged`), well above the tree of a tagged book.
const MAX_ELEMENTS: usize = 1 << 20;

/// How deep the walk follows elements and the parent tree's nodes.
const MAX_DEPTH: usize = 256;

/// Why the structure of a removed annotation could not be taken out with it.
pub(super) const TOO_LARGE: &str = "the structure tree holds more elements than this conversion \
     reads, or nests deeper than it follows, so the elements naming an annotation it removes \
     could not be found";

/// What the structure tree loses with the annotations removed.
#[derive(Debug, Default)]
pub(super) struct RemovedStructure {
    /// The annotations removed, whose object references go.
    annotations: BTreeSet<ObjectId>,
    /// The indirect items that go from the `/K` naming them: object references to a removed
    /// annotation, and elements that held nothing else.
    elements: BTreeSet<ObjectId>,
    /// The indirect dictionaries whose `/K` loses an item: elements, and the tree's root.
    holders: BTreeSet<ObjectId>,
    /// The parent tree's indirect nodes, as they are written.
    nodes: BTreeMap<ObjectId, Dictionary>,
    /// The parent tree as it is written where the root states it directly.
    direct_parent_tree: Option<Dictionary>,
    /// The root's object, or `None` where the catalog states the root directly.
    root: Option<ObjectId>,
    /// Whether a root the catalog states directly loses anything.
    direct_root_changes: bool,
}

/// What one element's walk found.
enum Outcome {
    /// Nothing under it names a removed annotation.
    Untouched,
    /// Something under it goes, and it keeps something.
    Changed,
    /// Everything under it goes, so it goes too.
    Emptied,
}

impl RemovedStructure {
    /// What `document`'s structure tree loses with `annotations`.
    ///
    /// # Errors
    ///
    /// [`TOO_LARGE`], where the tree is past [`MAX_ELEMENTS`] or [`MAX_DEPTH`].
    pub(super) fn of(
        document: &Document,
        annotations: BTreeSet<ObjectId>,
    ) -> Result<Self, &'static str> {
        let mut removed = Self {
            annotations,
            ..Self::default()
        };
        if removed.annotations.is_empty() {
            return Ok(removed);
        }
        // not a repair: a document with no catalog or no tree has no structure to take out.
        let catalog = document.catalog().unwrap_or_default();
        let (root, at) = match catalog.get("StructTreeRoot") {
            Some(Object::Reference(at)) => match document.get(*at) {
                Object::Dictionary(root) => (root, Some(*at)),
                _ => return Ok(removed),
            },
            Some(Object::Dictionary(root)) => (root.clone(), None),
            _ => return Ok(removed),
        };
        removed.root = at;
        let mut walk = Walk {
            document,
            removed: &mut removed,
            seen: BTreeSet::new(),
            read: 0,
        };
        let kids_change = match root.get("K") {
            Some(kids) => walk.kids(kids, 0)?.0,
            None => false,
        };
        let keys: BTreeSet<i64> = walk
            .removed
            .annotations
            .iter()
            .filter_map(|annotation| match document.get(*annotation) {
                Object::Dictionary(dict) => document.get_key(&dict, "StructParent").as_integer(),
                _ => None,
            })
            .collect();
        let tree_changes = match root.get("ParentTree") {
            Some(Object::Reference(node_at)) => {
                if let Object::Dictionary(node) = document.get(*node_at)
                    && let Some(pruned) = walk.prune(&node, &keys, 0)?
                {
                    walk.removed.nodes.insert(*node_at, pruned);
                }
                false
            }
            Some(Object::Dictionary(node)) => {
                walk.removed.direct_parent_tree = walk.prune(node, &keys, 0)?;
                walk.removed.direct_parent_tree.is_some()
            }
            _ => false,
        };
        match at {
            Some(at) if kids_change || tree_changes => {
                removed.holders.insert(at);
            }
            None => removed.direct_root_changes = kids_change || tree_changes,
            Some(_) => {}
        }
        Ok(removed)
    }

    /// Writes into `out`, the dictionary at `id`, what it loses; `true` where it lost anything.
    pub(super) fn edit(
        &self,
        document: &Document,
        id: ObjectId,
        out: &mut Dictionary,
        catalog: bool,
    ) -> bool {
        if self.annotations.is_empty() {
            return false;
        }
        let mut changed = false;
        if let Some(node) = self.nodes.get(&id) {
            for key in ["Nums", "Kids", "Limits"] {
                match node.get(key) {
                    Some(value) => out.insert(Name::new(key.as_bytes()), value.clone()),
                    None => out.remove(key),
                };
            }
            changed = true;
        }
        if self.holders.contains(&id) {
            changed |= self.edit_holder(document, out);
        }
        if catalog
            && self.root.is_none()
            && self.direct_root_changes
            && let Some(Object::Dictionary(root)) = out.get("StructTreeRoot")
        {
            let mut root = root.clone();
            self.edit_holder(document, &mut root);
            out.insert(Name::new(&b"StructTreeRoot"[..]), Object::Dictionary(root));
            changed = true;
        }
        changed
    }

    /// An element's or the root's `/K` without what goes, and a root's direct parent tree as it is
    /// written.
    fn edit_holder(&self, document: &Document, out: &mut Dictionary) -> bool {
        let mut changed = false;
        if let Some(kids) = out.get("K").cloned()
            && let Some(kept) = self.kept(document, &kids)
        {
            if kept.is_empty() {
                out.remove("K");
            } else {
                out.insert(Name::new(&b"K"[..]), Object::Array(kept.into()));
            }
            changed = true;
        }
        if let Some(tree) = &self.direct_parent_tree
            && matches!(out.get("ParentTree"), Some(Object::Dictionary(_)))
        {
            out.insert(
                Name::new(&b"ParentTree"[..]),
                Object::Dictionary(tree.clone()),
            );
            changed = true;
        }
        changed
    }

    /// The items of a `/K` that stay, or `None` where every one stays as it is.
    ///
    /// A `/K` written as an array object of its own is read through, and what stays is written
    /// into the holder in its place.
    fn kept(&self, document: &Document, kids: &Object) -> Option<Vec<Object>> {
        let resolved = match kids {
            Object::Reference(at) => match document.get(*at) {
                Object::Array(items) => Object::Array(items),
                _ => kids.clone(),
            },
            _ => kids.clone(),
        };
        let items = match &resolved {
            Object::Array(items) => &items[..],
            single => std::slice::from_ref(single),
        };
        let mut kept = Vec::with_capacity(items.len());
        let mut changed = false;
        for item in items {
            match item {
                Object::Reference(at) if self.elements.contains(at) => changed = true,
                Object::Dictionary(dict) if self.names_a_removed_annotation(dict) => {
                    changed = true;
                }
                Object::Dictionary(dict) if is_element(dict) => {
                    match dict.get("K").and_then(|inner| self.kept(document, inner)) {
                        Some(inner) if inner.is_empty() && dict.get("ID").is_none() => {
                            changed = true;
                        }
                        Some(inner) => {
                            let mut element = dict.clone();
                            if inner.is_empty() {
                                element.remove("K");
                            } else {
                                element.insert(Name::new(&b"K"[..]), Object::Array(inner.into()));
                            }
                            kept.push(Object::Dictionary(element));
                            changed = true;
                        }
                        None => kept.push(item.clone()),
                    }
                }
                _ => kept.push(item.clone()),
            }
        }
        changed.then_some(kept)
    }

    /// Whether `dict` is an object reference (Table 358) to a removed annotation.
    fn names_a_removed_annotation(&self, dict: &Dictionary) -> bool {
        is_object_reference(dict)
            && matches!(dict.get("Obj"), Some(Object::Reference(at)) if self.annotations.contains(at))
    }
}

/// The walk of one tree.
struct Walk<'a> {
    document: &'a Document,
    removed: &'a mut RemovedStructure,
    seen: BTreeSet<ObjectId>,
    read: usize,
}

impl Walk<'_> {
    /// One `/K`: whether anything in it goes, and whether everything in it goes.
    fn kids(&mut self, kids: &Object, depth: usize) -> Result<(bool, bool), &'static str> {
        let items = match kids {
            Object::Array(items) => items.to_vec(),
            Object::Reference(at) => match self.document.get(*at) {
                // A `/K` written as its own array object, which the holder's edit writes in place.
                Object::Array(items) => items.to_vec(),
                _ => vec![kids.clone()],
            },
            single => vec![single.clone()],
        };
        let mut changed = false;
        let mut every_item_goes = !items.is_empty();
        for item in &items {
            let goes = match item {
                Object::Reference(at) => match self.document.get(*at) {
                    Object::Dictionary(dict) if self.removed.names_a_removed_annotation(&dict) => {
                        self.removed.elements.insert(*at);
                        true
                    }
                    Object::Dictionary(dict) if is_element(&dict) => {
                        // An element met again is answered as it was the first time.
                        if self.seen.insert(*at) {
                            match self.element(&dict, depth)? {
                                Outcome::Untouched => false,
                                Outcome::Changed => {
                                    self.removed.holders.insert(*at);
                                    false
                                }
                                Outcome::Emptied => {
                                    self.removed.elements.insert(*at);
                                    true
                                }
                            }
                        } else {
                            self.removed.elements.contains(at)
                        }
                    }
                    _ => false,
                },
                Object::Dictionary(dict) if self.removed.names_a_removed_annotation(dict) => true,
                Object::Dictionary(dict) if is_element(dict) => match self.element(dict, depth)? {
                    Outcome::Untouched => false,
                    Outcome::Changed => {
                        changed = true;
                        false
                    }
                    Outcome::Emptied => true,
                },
                _ => false,
            };
            changed |= goes;
            every_item_goes &= goes;
        }
        Ok((changed, changed && every_item_goes))
    }

    /// One element.
    fn element(&mut self, element: &Dictionary, depth: usize) -> Result<Outcome, &'static str> {
        self.read = self.read.saturating_add(1);
        if self.read > MAX_ELEMENTS || depth >= MAX_DEPTH {
            return Err(TOO_LARGE);
        }
        let Some(kids) = element.get("K") else {
            return Ok(Outcome::Untouched);
        };
        let (changed, emptied) = self.kids(kids, depth.saturating_add(1))?;
        Ok(match (changed, emptied) {
            (false, _) => Outcome::Untouched,
            (true, true) if element.get("ID").is_none() => Outcome::Emptied,
            (true, _) => Outcome::Changed,
        })
    }

    /// One node of the parent tree without the entries under `keys`, or `None` where it keeps
    /// them all. Its indirect kids that change are written into the removal's nodes.
    fn prune(
        &mut self,
        node: &Dictionary,
        keys: &BTreeSet<i64>,
        depth: usize,
    ) -> Result<Option<Dictionary>, &'static str> {
        if depth >= MAX_DEPTH {
            return Err(TOO_LARGE);
        }
        let mut out = node.clone();
        let mut changed = false;
        let mut least_and_greatest: Vec<i64> = Vec::new();
        if let Object::Array(numbers) = self.document.get_key(node, "Nums") {
            let mut kept = Vec::with_capacity(numbers.len());
            for pair in numbers.chunks(2) {
                let key = pair.first().and_then(Object::as_integer);
                if key.is_some_and(|key| keys.contains(&key)) {
                    changed = true;
                    continue;
                }
                least_and_greatest.extend(key);
                kept.extend(pair.iter().cloned());
            }
            if changed {
                out.insert(Name::new(&b"Nums"[..]), Object::Array(kept.into()));
            }
        }
        if let Object::Array(kids) = self.document.get_key(node, "Kids") {
            for kid in kids.iter() {
                let Object::Reference(at) = kid else {
                    continue;
                };
                let Object::Dictionary(child) = self.document.get(*at) else {
                    continue;
                };
                let written = match self.prune(&child, keys, depth.saturating_add(1))? {
                    Some(pruned) => {
                        changed = true;
                        self.removed.nodes.insert(*at, pruned.clone());
                        pruned
                    }
                    None => child,
                };
                if let Object::Array(limits) = self.document.get_key(&written, "Limits") {
                    least_and_greatest.extend(limits.iter().filter_map(Object::as_integer));
                }
            }
        }
        if !changed {
            return Ok(None);
        }
        // §7.9.7, Table 36: an intermediate or leaf node's `/Limits` is the least and greatest key
        // under it, so a node that lost its least or greatest says so. A node left with no key
        // has no least and no greatest, and keeps the entry it had.
        if out.get("Limits").is_some()
            && let (Some(least), Some(greatest)) = (
                least_and_greatest.iter().min(),
                least_and_greatest.iter().max(),
            )
        {
            out.insert(
                Name::new(&b"Limits"[..]),
                Object::Array(vec![Object::Integer(*least), Object::Integer(*greatest)].into()),
            );
        }
        Ok(Some(out))
    }
}

/// Whether a dictionary in a `/K` is a structure element: ISO 32000-2 §14.7.2, Table 355's `/K`,
/// "If the value of K is a dictionary containing no Type entry, it shall be assumed to be a
/// structure element dictionary".
fn is_element(dict: &Dictionary) -> bool {
    !matches!(
        dict.get("Type")
            .and_then(Object::as_name)
            .map(Name::as_bytes),
        Some(b"MCR" | b"OBJR")
    )
}

/// Whether a dictionary is an object reference, Table 358's `/Type /OBJR`.
fn is_object_reference(dict: &Dictionary) -> bool {
    matches!(
        dict.get("Type")
            .and_then(Object::as_name)
            .map(Name::as_bytes),
        Some(b"OBJR")
    )
}
