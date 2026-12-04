//! ISO 32000-2 §7.9.6's name trees and §7.9.7's number trees.
//!
//! Both are the same shape — a balanced tree of dictionaries whose leaves hold sorted
//! key-value pairs, with intermediate nodes carrying a `/Limits` pair so that a lookup can
//! descend without reading the whole structure. §7.9.6 states why they exist rather than
//! dictionaries:
//!
//! > The data structure can represent an arbitrarily large collection of key-value pairs,
//! > which can be looked up efficiently without requiring the entire data structure to be
//! > read from the PDF file.
//!
//! That sentence is `CLAUDE.md` principle 2 written by ISO, and it is the reason this module
//! *descends* rather than flattening: a document with ten thousand named destinations should
//! cost one path from root to leaf, not ten thousand dictionary reads.
//!
//! # One structure, four clauses waiting on it
//!
//! The conformance ledger found this before any document did. §12.3.2.4's named destinations,
//! §12.4.2's page labels, §12.7.7's named pages and §14.7.5.4's `/ParentTree` all need a name
//! or number tree and nothing else in this tree read one, so four families in two clauses were
//! blocked on one small piece of clause 7.
//!
//! # What Errata Collection 3 changes here
//!
//! Two issues reach these clauses and neither moves a line of this module. `doc/md/` carries
//! neither, because the sponsored copy records EC3 as review markup and the conversion dropped
//! every annotation (ADR 0252).
//!
//! **Issue #214** (`/State` `Review` `Completed`, published on pdf-issues.pdfa.org) strikes the
//! word *lexically* out of the sentence that says the leaf keys are sorted by key, which now
//! reads *shall be sorted in ascending order by key*, and the phrase *in lexical order* out of
//! Table 36's `/Names` row. What is left is the ordering §7.9.6 already defined in the two
//! sentences after it, and nothing else:
//!
//! > Shorter keys shall appear before longer ones beginning with the same byte sequence. Any
//! > encoding of the keys may be used as long as it is self-consistent; keys shall be compared
//! > for equality on a simple byte-by-byte basis.
//!
//! That is `<[u8] as Ord>` exactly, which is what `TreeKey::compare` has always used. The
//! erratum withdraws a word that *named* an order and leaves the words that *define* one, so
//! the code is unchanged and its reason is now the clause's rather than the word's.
//!
//! **Issue #307** (`/State` `Review` `Completed`) is two `Caret`s with nothing struck beneath
//! them, adding one sentence to Table 36's `/Names` row and the same sentence to §7.9.7's Table
//! 37 `/Nums` row: *Keys shall not be the null object.* Nothing is retired, so `spec-errata
//! check` — which compares this tree's quotations against text an erratum struck — cannot see
//! it at all. It is a requirement on whoever writes the file; what a reader owes is to meet one
//! that breaks it without losing the pairs around it, which
//! `a_null_key_yields_nothing_and_leaves_its_neighbours_paired` is.
//!
//! **The writer's half is one function's signature**, and the two halves meet there:
//! `pdf_model::attachment::filing::tree_root` is the only place this tree writes a §7.9.6
//! `/Names` node, its keys are `Vec<u8>`, and every key that reaches it came out of this reader —
//! which drops a null one. So a null key cannot cross a document this program writes, by
//! construction rather than by a check (ADR 1211).

use crate::object::{Dictionary, Object};

/// How deep a tree will be followed.
///
/// A resource bound, and not a test of validity: §7.9.6's node forms admit an intermediate node
/// with a single kid, so a valid tree can be as deep as it has entries, though a balanced tree
/// over any collection a PDF can hold is far shallower than this. The visited set below catches
/// a cycle directly, so for a cycle this is the second line of defence — the same arrangement
/// `xref.rs` uses for the `/Prev` chain — and for a valid tree deeper than this it is a cut:
/// [`lookup`] answers what lies below it as absent and the pair collectors return the entries
/// above it, which no caller can tell from a tree that holds no more (ADR 2981, Annex C's
/// informative limits being the standard's only word on any such bound).
const MAX_DEPTH: usize = 64;

/// A key in either kind of tree.
///
/// The two clauses differ in exactly this: §7.9.6's keys are strings and §7.9.7's are
/// integers. Everything else — `/Kids`, `/Limits`, the ordering, the descent — is shared,
/// which is why one module answers both rather than two answering one each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeKey<'a> {
    /// §7.9.6: a name tree's key, compared as bytes.
    ///
    /// Bytes rather than text because the clause makes them *strings*, which §7.9.2 says may
    /// be any of three encodings — and the ordering a producer sorted them by is over the
    /// bytes it wrote, whatever they mean.
    Name(&'a [u8]),
    /// §7.9.7: a number tree's key.
    Number(i64),
}

impl TreeKey<'_> {
    /// The entry naming this kind of tree's key-value pairs: `/Names` or `/Nums`.
    fn entries(&self) -> &'static str {
        match self {
            Self::Name(_) => "Names",
            Self::Number(_) => "Nums",
        }
    }

    /// Orders this key against a value from a `/Limits` array or a pairs list.
    ///
    /// Returns `None` when the object is not a key of this tree's kind, which a malformed
    /// file can produce and which the caller treats as "this node cannot answer".
    fn compare(&self, other: &Object) -> Option<std::cmp::Ordering> {
        match (self, other) {
            (Self::Name(key), Object::String(bytes)) => Some(key.cmp(&bytes.as_ref())),
            (Self::Number(key), Object::Integer(value)) => Some(key.cmp(value)),
            _ => None,
        }
    }
}

/// Looks a key up in a name or number tree, descending from `root`.
///
/// `resolve` is how an indirect reference is followed; in practice it is
/// `|object| document.resolve(object)`, and it is a parameter rather than a `&Document`
/// because this module is pure structure and has no business knowing what a document is.
///
/// Returns the value the tree associates with the key, already resolved, or `None` when no
/// leaf holds it.
///
/// # The `/Limits` are a hint, not a gate
///
/// The clause requires an intermediate or leaf node to carry `/Limits` and requires the keys
/// to be sorted, and a file that gets either wrong is common enough that trusting them blindly
/// loses entries that are present. So a node whose `/Limits` exclude the key is skipped and a
/// node with *no* `/Limits` is searched — which costs a wrong-but-not-fatal file a wider walk
/// and never costs a well-formed one anything, since a well-formed file's limits exclude at
/// most one subtree per level.
pub fn lookup(
    root: &Dictionary,
    key: &TreeKey<'_>,
    resolve: &dyn Fn(&Object) -> Object,
) -> Option<Object> {
    lookup_unresolved(root, key, resolve).map(|found| resolve(&found))
}

/// [`lookup`], with the value left **as the tree states it**: a reference stays a reference.
///
/// Almost every consumer of a name or number tree wants the value itself, which is why
/// [`lookup`] resolves before it answers. ISO 32000-2 §14.7.5.4's structural parent tree is the
/// exception, and it is the reason this exists: its values *are* references — "the value shall be
/// an indirect reference to the parent structure element" — so a caller asking which structure
/// element a content item belongs to is asking for an identity, and resolving throws exactly that
/// away. Two elements of one document can be equal dictionaries; they are never the same object.
///
/// `resolve` is still needed, because descending the tree follows references whatever the value
/// turns out to be.
pub fn lookup_unresolved(
    root: &Dictionary,
    key: &TreeKey<'_>,
    resolve: &dyn Fn(&Object) -> Object,
) -> Option<Object> {
    let mut visited = std::collections::BTreeSet::new();
    descend(root, key, resolve, 0, &mut visited)
}

/// One level of the walk; see [`lookup`]. Answers the value unresolved.
fn descend(
    node: &Dictionary,
    key: &TreeKey<'_>,
    resolve: &dyn Fn(&Object) -> Object,
    depth: usize,
    visited: &mut std::collections::BTreeSet<u32>,
) -> Option<Object> {
    if depth > MAX_DEPTH {
        return None;
    }

    // A leaf's or the root's own pairs. The clause says a node has `/Kids` or the pairs entry
    // "but not both"; a file writing both is answered by whichever holds the key, which is
    // more than the clause promises and costs nothing.
    // not a repair: an absent entry reads as Null so that the `let` below sees no array; the entry
    // is optional by node kind, not a value the file states.
    if let Object::Array(pairs) = resolve(node.get(key.entries()).unwrap_or(&Object::Null)) {
        // `[key1 value1 key2 value2 …]`, so the keys are the even positions.
        for pair in pairs.as_chunks::<2>().0 {
            let (Some(candidate), Some(value)) = (pair.first(), pair.get(1)) else {
                continue;
            };
            if key.compare(&resolve(candidate)) == Some(std::cmp::Ordering::Equal) {
                return Some(value.clone());
            }
        }
    }

    // not a repair: an absent entry reads as Null so that the `let` below sees no array; the entry
    // is optional by node kind, not a value the file states.
    let Object::Array(kids) = resolve(node.get("Kids").unwrap_or(&Object::Null)) else {
        return None;
    };
    for kid in kids.iter() {
        // A `/Kids` entry "shall be an array of indirect references", so a cycle is possible
        // and is bounded here by object number rather than by depth alone.
        if let Object::Reference(id) = kid
            && !visited.insert(id.number)
        {
            continue;
        }
        let child = resolve(kid);
        let Some(child) = child.as_dict() else {
            continue;
        };
        if !admits(child, key, resolve) {
            continue;
        }
        if let Some(found) = descend(child, key, resolve, depth.saturating_add(1), visited) {
            return Some(found);
        }
    }
    None
}

/// Whether a node's `/Limits` allow the key to be inside it.
///
/// §7.9.7's Table 37 makes it two keys, the least and the greatest held by this node or by any
/// leaf below it — so a node whose limits exclude the key holds nothing worth descending into.
///
/// A node with no `/Limits`, or with limits this key cannot be compared against, is admitted:
/// see [`lookup`] for why a missing hint widens the search rather than ending it.
fn admits(node: &Dictionary, key: &TreeKey<'_>, resolve: &dyn Fn(&Object) -> Object) -> bool {
    // not a repair: an absent entry reads as Null so that the `let` below sees no array; the entry
    // is optional by node kind, not a value the file states.
    let Object::Array(limits) = resolve(node.get("Limits").unwrap_or(&Object::Null)) else {
        return true;
    };
    let (Some(low), Some(high)) = (limits.first(), limits.get(1)) else {
        return true;
    };
    let below = key.compare(&resolve(low)) == Some(std::cmp::Ordering::Less);
    let above = key.compare(&resolve(high)) == Some(std::cmp::Ordering::Greater);
    !below && !above
}

/// Every key-value pair in a number tree, in ascending key order.
///
/// §12.4.2's page labels need this rather than a lookup: a labelling range covers every page
/// from its own key up to the next one, so the *neighbouring* keys are the answer and no single
/// lookup produces them. Walking the whole tree is right here for the reason the clause's own
/// efficiency argument is not: a document has as many labelling ranges as it has numbering
/// styles, which is a handful, and never as many as it has pages.
///
/// Returns pairs in the order the tree holds them, which the clause requires to be ascending;
/// a file that sorted them wrongly gets them back in its own order rather than corrected,
/// because correcting it would hide the defect from anything that checks.
#[must_use]
pub fn number_pairs(root: &Dictionary, resolve: &dyn Fn(&Object) -> Object) -> Vec<(i64, Object)> {
    let mut out = Vec::new();
    let mut visited = std::collections::BTreeSet::new();
    collect(
        root,
        "Nums",
        resolve,
        0,
        &mut visited,
        &mut |key, value, out: &mut Vec<(i64, Object)>| {
            if let Some(key) = key.as_integer() {
                out.push((key, resolve(&value)));
            }
        },
        &mut out,
    );
    out
}

/// Every key-value pair in a *name* tree, in the order the tree holds them.
///
/// The same walk as [`number_pairs`] over §7.9.6's `/Names` array rather than §7.9.7's `/Nums`,
/// because the two clauses define one structure twice — "\[a] name tree serves a similar purpose
/// to a dictionary … but by different means", and §7.9.7 opens by saying a number tree "shall
/// serve a similar purpose to a name tree … except that its keys shall be integers".
///
/// A whole-tree walk rather than a lookup for the reason §7.11.4's attachments need: a caller
/// listing a document's embedded files has no key to look up. Keys come back as the bytes the
/// file wrote, because §7.9.6 settles them as bytes rather than as text — "\[a]ny encoding of the
/// keys may be used as long as it is self-consistent" — and what they *mean* is §7.9.2's
/// question.
///
/// **That clause is cited here without a quotation, because the words a paraphrase would put
/// in its mouth are printed nowhere**: `spec-errata check` compares a quotation against text an
/// erratum *struck*, and the conformance gate reads rustdoc blockquotes rather than a quotation
/// inside a sentence of prose, so neither would catch an invented one.
#[must_use]
pub fn name_pairs(
    root: &Dictionary,
    resolve: &dyn Fn(&Object) -> Object,
) -> Vec<(Vec<u8>, Object)> {
    let mut out = Vec::new();
    let mut visited = std::collections::BTreeSet::new();
    collect(
        root,
        "Names",
        resolve,
        0,
        &mut visited,
        &mut |key, value, out: &mut Vec<(Vec<u8>, Object)>| {
            if let Object::String(bytes) = key {
                out.push((bytes.to_vec(), resolve(&value)));
            }
        },
        &mut out,
    );
    out
}

/// The same walk as [`name_pairs`], keeping each value **as the leaf states it**.
///
/// §12.7.7's two page-naming trees are why this exists: what identifies a page is its object
/// identity — it is what §12.3.2's destinations carry and what `Pages::index_of` compares — and
/// [`name_pairs`] resolves a leaf's value, which throws the identity away before a caller can
/// ask for it. A tree whose leaves are direct objects yields those objects unchanged, which is
/// a file naming a page it did not make an indirect object of.
#[must_use]
pub fn name_entries(
    root: &Dictionary,
    resolve: &dyn Fn(&Object) -> Object,
) -> Vec<(Vec<u8>, Object)> {
    let mut out = Vec::new();
    let mut visited = std::collections::BTreeSet::new();
    collect(
        root,
        "Names",
        resolve,
        0,
        &mut visited,
        &mut |key, value, out: &mut Vec<(Vec<u8>, Object)>| {
            if let Object::String(bytes) = key {
                out.push((bytes.to_vec(), value));
            }
        },
        &mut out,
    );
    out
}

/// One level of the walk [`number_pairs`] and [`name_pairs`] share.
///
/// `entry` is the leaf array's key — `/Nums` or `/Names` — and `push` is what a pair means to
/// the caller. The two trees differ in exactly those two places, which is why this is one
/// function: §7.9.7 defines a number tree as a name tree with integer keys, and a second copy
/// of the descent would be a second place for the cycle guard to be got wrong.
fn collect<T>(
    node: &Dictionary,
    entry: &str,
    resolve: &dyn Fn(&Object) -> Object,
    depth: usize,
    visited: &mut std::collections::BTreeSet<u32>,
    push: &mut dyn FnMut(Object, Object, &mut Vec<T>),
    out: &mut Vec<T>,
) {
    if depth > MAX_DEPTH {
        return;
    }
    // not a repair: an absent entry reads as Null so that the `let` below sees no array; the entry
    // is optional by node kind, not a value the file states.
    if let Object::Array(pairs) = resolve(node.get(entry).unwrap_or(&Object::Null)) {
        for pair in pairs.as_chunks::<2>().0 {
            let (Some(key), Some(value)) = (pair.first(), pair.get(1)) else {
                continue;
            };
            // The key is resolved and the value is not. A caller almost always wants the
            // object a leaf names, and resolves it — but §12.7.7's named pages want the
            // *reference*, because what identifies a page is its object identity, and a
            // resolution here would throw that away before anybody could ask for it.
            push(resolve(key), value.clone(), out);
        }
    }
    // not a repair: an absent entry reads as Null so that the `let` below sees no array; the entry
    // is optional by node kind, not a value the file states.
    let Object::Array(kids) = resolve(node.get("Kids").unwrap_or(&Object::Null)) else {
        return;
    };
    for kid in kids.iter() {
        if let Object::Reference(id) = kid
            && !visited.insert(id.number)
        {
            continue;
        }
        if let Some(child) = resolve(kid).as_dict() {
            collect(
                child,
                entry,
                resolve,
                depth.saturating_add(1),
                visited,
                push,
                out,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{TreeKey, lookup, name_pairs, number_pairs};
    use crate::object::{Dictionary, Name, Object};

    /// Builds a node dictionary from entries, keeping the test fixtures readable.
    fn node(entries: &[(&str, Object)]) -> Dictionary {
        let mut dict = Dictionary::new();
        for (key, value) in entries {
            dict.insert(Name::new(key.as_bytes().to_vec()), value.clone());
        }
        dict
    }

    fn string(text: &str) -> Object {
        Object::String(text.as_bytes().into())
    }

    /// Everything here is direct, so resolution is the identity.
    fn direct(object: &Object) -> Object {
        object.clone()
    }

    /// A three-level tree: root, two intermediate nodes, four leaves.
    ///
    /// Deliberately not one leaf: §7.9.6's whole point is that a lookup descends, and a
    /// single-node fixture would pass with the descent deleted.
    fn names() -> Dictionary {
        let leaf = |low: &str, high: &str, pairs: Vec<Object>| {
            Object::Dictionary(node(&[
                (
                    "Limits",
                    Object::Array(vec![string(low), string(high)].into()),
                ),
                ("Names", Object::Array(pairs.into())),
            ]))
        };
        let branch = |low: &str, high: &str, kids: Vec<Object>| {
            Object::Dictionary(node(&[
                (
                    "Limits",
                    Object::Array(vec![string(low), string(high)].into()),
                ),
                ("Kids", Object::Array(kids.into())),
            ]))
        };
        let pair = |key: &str, value: i64| vec![string(key), Object::Integer(value)];
        let two = |a: &str, av: i64, b: &str, bv: i64| {
            let mut out = pair(a, av);
            out.extend(pair(b, bv));
            out
        };
        node(&[(
            "Kids",
            Object::Array(
                vec![
                    branch(
                        "aa",
                        "ad",
                        vec![
                            leaf("aa", "ab", two("aa", 1, "ab", 2)),
                            leaf("ac", "ad", two("ac", 3, "ad", 4)),
                        ],
                    ),
                    branch(
                        "ba",
                        "bd",
                        vec![
                            leaf("ba", "bb", two("ba", 5, "bb", 6)),
                            leaf("bc", "bd", two("bc", 7, "bd", 8)),
                        ],
                    ),
                ]
                .into(),
            ),
        )])
    }

    /// Every key in the tree is found, and one that is not in it is not invented.
    ///
    /// Three levels and four leaves on purpose: §7.9.6's whole point is that a lookup
    /// *descends*, and every key here sits two `/Kids` below the root, so the test fails if
    /// the descent is deleted. `bd`, the last key under the second branch, is asserted
    /// alongside `aa` so that stopping after the first subtree fails too.
    #[test]
    fn a_key_is_found_through_intermediate_nodes() {
        let root = names();
        for (key, value) in [
            ("aa", 1),
            ("ab", 2),
            ("ac", 3),
            ("ad", 4),
            ("ba", 5),
            ("bb", 6),
            ("bc", 7),
            ("bd", 8),
        ] {
            assert_eq!(
                lookup(&root, &TreeKey::Name(key.as_bytes()), &direct),
                Some(Object::Integer(value)),
                "{key}"
            );
        }
        assert_eq!(lookup(&root, &TreeKey::Name(b"az"), &direct), None);
        // A number key cannot address a name tree, and asking must answer nothing rather
        // than falling through to the first pair.
        assert_eq!(lookup(&root, &TreeKey::Number(1), &direct), None);
    }

    /// A node whose `/Limits` exclude the key is skipped, and one with no `/Limits` is not.
    ///
    /// The clause requires intermediate and leaf nodes to carry `/Limits`; real files omit
    /// them, and a reader that treated a missing hint as "no keys here" would lose the
    /// entries. Both halves are asserted because they pull in opposite directions.
    #[test]
    fn limits_narrow_the_search_and_their_absence_widens_it() {
        let unlimited = node(&[(
            "Kids",
            Object::Array(
                vec![Object::Dictionary(node(&[(
                    "Names",
                    Object::Array(vec![string("only"), Object::Integer(9)].into()),
                )]))]
                .into(),
            ),
        )]);
        assert_eq!(
            lookup(&unlimited, &TreeKey::Name(b"only"), &direct),
            Some(Object::Integer(9)),
            "a leaf with no /Limits still holds its keys"
        );

        let lying = node(&[(
            "Kids",
            Object::Array(
                vec![Object::Dictionary(node(&[
                    (
                        "Limits",
                        Object::Array(vec![string("a"), string("b")].into()),
                    ),
                    (
                        "Names",
                        Object::Array(vec![string("zzz"), Object::Integer(9)].into()),
                    ),
                ]))]
                .into(),
            ),
        )]);
        assert_eq!(
            lookup(&lying, &TreeKey::Name(b"zzz"), &direct),
            None,
            "a key outside a node's stated limits is not searched for inside it"
        );
    }

    /// A number tree's pairs come back in the order the tree holds them, across nodes.
    ///
    /// §12.4.2 needs the *sequence* rather than one key, because a labelling range runs to
    /// the start of the next one — so this asserts the order and not only the membership.
    #[test]
    fn a_number_trees_pairs_come_back_in_order() {
        let leaf =
            |pairs: Vec<Object>| Object::Dictionary(node(&[("Nums", Object::Array(pairs.into()))]));
        let root = node(&[(
            "Kids",
            Object::Array(
                vec![
                    leaf(vec![
                        Object::Integer(0),
                        string("i"),
                        Object::Integer(4),
                        string("1"),
                    ]),
                    leaf(vec![Object::Integer(7), string("A-8")]),
                ]
                .into(),
            ),
        )]);

        let pairs = number_pairs(&root, &direct);
        assert_eq!(
            pairs.iter().map(|(key, _)| *key).collect::<Vec<_>>(),
            [0, 4, 7]
        );
        assert_eq!(
            pairs.first().map(|(_, value)| value.clone()),
            Some(string("i"))
        );
    }

    /// A null key holds nothing, and the pairs after it keep their own values.
    ///
    /// Errata Collection 3's Issue #307 adds *Keys shall not be the null object.* to Table 36's
    /// `/Names` row and to §7.9.7's Table 37 `/Nums` row; the module comment has the annotation
    /// and why no sweep can see it. A `shall not` addressed to a writer is a malformed file to a
    /// reader, so what is asserted here is the reader's half: the pair with the null key answers
    /// nothing, and **every pair after it still holds the value the file put beside it**.
    ///
    /// The second half is the one worth a test. Both walks chunk the array by two, so a null in
    /// a key position costs exactly its own pair — where a reader that dropped the null *element*
    /// before pairing would re-pair the whole remainder against itself and hand back the wrong
    /// value for every key past the fault. The fixture puts the null in the middle and gives
    /// every key a different value so that a shift by one cannot pass.
    ///
    /// Hand-built rather than taken from a document (trap 8): a file that states one is by this
    /// erratum's own words a file that should not exist.
    #[test]
    fn a_null_key_yields_nothing_and_leaves_its_neighbours_paired() {
        let names = node(&[(
            "Names",
            Object::Array(
                vec![
                    string("aa"),
                    Object::Integer(1),
                    Object::Null,
                    Object::Integer(2),
                    string("ac"),
                    Object::Integer(3),
                ]
                .into(),
            ),
        )]);
        assert_eq!(
            name_pairs(&names, &direct),
            vec![
                (b"aa".to_vec(), Object::Integer(1)),
                (b"ac".to_vec(), Object::Integer(3)),
            ],
            "a null key costs its own pair and no other"
        );
        assert_eq!(
            lookup(&names, &TreeKey::Name(b"ac"), &direct),
            Some(Object::Integer(3)),
            "the key after the null still finds its own value"
        );

        let nums = node(&[(
            "Nums",
            Object::Array(
                vec![
                    Object::Integer(0),
                    string("i"),
                    Object::Null,
                    string("skipped"),
                    Object::Integer(7),
                    string("A-8"),
                ]
                .into(),
            ),
        )]);
        assert_eq!(
            number_pairs(&nums, &direct),
            vec![(0, string("i")), (7, string("A-8"))],
            "the same sentence is stated twice, once per tree"
        );
    }

    /// A tree whose `/Kids` point back at an ancestor terminates.
    ///
    /// Not hypothetical: `/Kids` "shall be an array of indirect references", so a file can
    /// name any object, and a reader that followed them without a visited set would walk
    /// forever on one that names its own parent.
    #[test]
    fn a_cycle_in_the_kids_terminates() {
        use crate::object::ObjectId;

        let root = node(&[(
            "Kids",
            Object::Array(vec![Object::Reference(ObjectId::new(1, 0))].into()),
        )]);
        let cyclic = |object: &Object| match object {
            Object::Reference(_) => Object::Dictionary(node(&[(
                "Kids",
                Object::Array(vec![Object::Reference(ObjectId::new(1, 0))].into()),
            )])),
            other => other.clone(),
        };

        assert_eq!(lookup(&root, &TreeKey::Name(b"anything"), &cyclic), None);
        assert_eq!(number_pairs(&root, &cyclic), [] as [(i64, Object); 0]);
    }
}
