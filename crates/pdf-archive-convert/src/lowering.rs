//! A source stating PDF 2.0, written at PDF/A-2: what it holds past ISO 32000-1, and whether each
//! of those is restated in ISO 32000-1's terms (ADR 4718, ADR 4774, ADR 4775, ADR 4814, ADR 4815).
//!
//! ISO 19005-2 section 6.1.2 admits a `%PDF-1.n` header and section 5.1 asks the file to meet
//! ISO 32000-1, while the same section says the version number decides nothing about conformance.
//! So a source whose header or catalog states PDF 2.0 is written at part 2 exactly where nothing
//! in it is PDF 2.0's but what a PDF 1.7 reader reads alike. `pdf_archive::version_survey` says
//! what in the file is past ISO 32000-1; this module decides, of each, whether it is a
//! restatement:
//!
//! - **The header and the catalog's `/Version`** are the version number itself. Written `1.7`,
//!   the source's first line kept in `xmpMM:History` and the report as ADR 3748 keeps a 1.8 one
//!   ([`super::header::history`]).
//! - **The structure namespaces** (`/Namespaces` in the structure tree root, `/NS` on an element)
//!   are kept, because ISO 32000-1 does not forbid a key it does not define. What changes is how
//!   `/S` is read: §14.8.6.1 has an element stating no namespace read in the default namespace,
//!   which is the PDF 1.7 one, through `/RoleMap`, and a PDF 1.7 reader reads every element so.
//!   Where that reading ends at the same standard type the element's own namespace and its role
//!   maps end at, and the type is one the PDF 1.7 namespace defines, a PDF 1.7 reader reads the
//!   element as its producer stated it: ISO/TS 32005 clause 5.3's types common to both namespaces
//!   are such types, and so is a PDF 2.0 type the document's own `/RoleMapNS` maps to a PDF 1.7
//!   one that `/RoleMap` states too. Where only the namespace states that mapping, `/RoleMap`
//!   gains it where the entry changes no other element's reading (ADR 4814). An element a PDF 1.7
//!   reader still reads as no standard type is kept at the loss `unmapped-structure-type` at 2b
//!   and 2u and refused at 2a (ADR 4815); one it reads as another standard type is refused.
//! - **What no PDF/A-2 file holds** — the encryption dictionary, and an annotation ISO 19005-2
//!   section 6.3.1 keeps out — is not read at all: its own requirement refuses it or writes the
//!   file without it, so the header has nothing of it to answer for (ADR 6853).
//! - **Anything else** is named and refused, the construct rather than the version (ADR 4718's
//!   fourth decision).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

use pdf_archive::version_survey::{Construct, VersionSurvey};
use pdf_archive::{Examination, Level, Target};
use pdf_model::structure::{Child, StandardNamespace, StandardType, Tree};
use pdf_syntax::object::{Object, ObjectId};
use pdf_syntax::{Document, Version};

/// Why a source stating PDF 2.0 is not written at PDF/A-2 where the survey stopped at its bound.
pub(super) const SURVEY_STOPPED: &str = "this document states PDF 2.0, and the survey of what it \
     holds past ISO 32000-1 stopped at its bound before it had read the whole file, so nothing says \
     the file is ISO 32000-1's; PDF/A-2 requires a %PDF-1.n header (ISO 19005-2 section 6.1.2) over \
     a file that meets ISO 32000-1 (section 5.1), and PDF/A-4 admits this one";

/// Why a source stating PDF 2.0 is not written at PDF/A-2 where it holds a construct no
/// restatement reaches.
pub(super) const PAST_ISO_32000_1: &str = "this document states PDF 2.0 and holds constructs ISO \
     32000-1 does not define, each named in the report's past_iso_32000_1; PDF/A-2 requires a \
     %PDF-1.n header (ISO 19005-2 section 6.1.2) over a file that meets ISO 32000-1 (section 5.1), \
     and this converter restates only the version, and structure namespaces a PDF 1.7 reader reads \
     alike or as no standard type (doc/adr/4718, doc/adr/4815); PDF/A-4 admits its header";

/// Why a source stating PDF 2.0 is not written at PDF/A-2a where an element's type reaches no
/// type ISO 32000-1 defines.
pub(super) const UNMAPPED_AT_LEVEL_A: &str = "this document states PDF 2.0 and holds structure \
     elements whose namespace's type no mapping in the file brings to a standard type ISO 32000-1 \
     defines, each named in the report's past_iso_32000_1; PDF/A-2a requires every non-standard \
     structure type to be mapped to the nearest functionally equivalent standard type in the role \
     map (ISO 19005-2 section 6.7.3.4), which nothing in the file states and this converter does \
     not choose (doc/adr/4718); PDF/A-2b and 2u admit the file at the loss \
     unmapped-structure-type, and PDF/A-4 admits its header";

/// The role map entries the document's own namespaces state and its `/RoleMap` does not, and
/// the object they are written into (ADR 4814).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct NamespaceRoles {
    /// The object whose dictionary holds the role map: the structure tree root where the map is
    /// written inside it or is absent, or the map itself where the root names it by reference.
    pub(super) at: ObjectId,
    /// Whether `at` is the root, whose `/RoleMap` entry is the dictionary to extend.
    pub(super) in_the_root: bool,
    /// Each element type and the PDF 1.7 standard type its namespace maps it to.
    pub(super) entries: BTreeMap<String, String>,
}

/// What the survey and the structure reading found, for one document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Lowering {
    /// Whether the survey read the whole file and the structure walk every element.
    complete: bool,
    /// Constructs past ISO 32000-1 a PDF 1.7 reader reads alike, kept: the namespace keys.
    kept: Vec<(String, usize)>,
    /// What a namespace's `/RoleMapNS` states and `/RoleMap` gains, with how many elements each
    /// entry reaches (ADR 4814).
    roles: Option<NamespaceRoles>,
    /// How many elements each entry of [`Self::roles`] reaches, for the report.
    mapped: BTreeMap<String, usize>,
    /// Element types a PDF 1.7 reader reads as no standard type and no mapping in the file can
    /// bring to one: the loss `unmapped-structure-type` at 2b and 2u, refused at 2a (ADR 4718's
    /// third decision, ADR 4815).
    unmapped: Vec<(String, usize)>,
    /// Constructs past ISO 32000-1 no restatement here reaches.
    refused: Vec<(String, usize)>,
}

impl Lowering {
    /// Why the document cannot be written with a `%PDF-1.7` header at `level`; `None` where it
    /// can, at no loss or at [`Self::loses_structure_types`]'s.
    pub(super) fn refusal(&self, level: Level) -> Option<&'static str> {
        if !self.complete {
            Some(SURVEY_STOPPED)
        } else if !self.refused.is_empty() {
            Some(PAST_ISO_32000_1)
        } else if !self.unmapped.is_empty() && level == Level::A {
            Some(UNMAPPED_AT_LEVEL_A)
        } else {
            None
        }
    }

    /// Whether the lowering keeps an element a PDF 1.7 reader reads as no standard type: the
    /// loss `unmapped-structure-type`.
    pub(super) fn loses_structure_types(&self) -> bool {
        self.complete && self.refused.is_empty() && !self.unmapped.is_empty()
    }

    /// Each type a PDF 1.7 reader reads as no standard type, with how many elements are of it:
    /// what the loss `unmapped-structure-type` keeps, for the appended page (ADR 4942).
    pub(super) fn unmapped(&self) -> &[(String, usize)] {
        &self.unmapped
    }

    /// The role map entries the document's namespaces state, where any are written.
    pub(super) fn namespace_roles(&self) -> Option<&NamespaceRoles> {
        self.roles.as_ref()
    }

    /// The report's lines: every construct, how many places hold it, and what was done.
    pub(super) fn lines(&self) -> Vec<String> {
        let refused = self.refused.iter().map(|(construct, places)| {
            format!("{construct} ({places}): no restatement reaches it")
        });
        let unmapped = self.unmapped.iter().map(|(element, places)| {
            format!(
                "a structure element of type {element} ({places}): kept with its namespace, and a \
                 PDF 1.7 reader reads it as no standard type, since no mapping in the file brings \
                 it to one ISO 32000-1 defines; what it means is read only by a PDF 2.0 reader \
                 (the loss unmapped-structure-type)"
            )
        });
        let mapped = self
            .roles
            .iter()
            .flat_map(|roles| roles.entries.iter())
            .map(|(from, to)| {
                let places = self.mapped.get(from).copied().unwrap_or(0);
                format!(
                    "a structure element of type {from} ({places}): /RoleMap states /{from} /{to}, \
                     the mapping its namespace's /RoleMapNS states, so a PDF 1.7 reader reads it \
                     as the {to} its producer mapped it to"
                )
            });
        let reading = if self.unmapped.is_empty() {
            "a PDF 1.7 reader reads every element's type alike"
        } else {
            "a PDF 1.7 reader reads every other element's type alike"
        };
        let kept = self.kept.iter().map(move |(construct, places)| {
            format!(
                "{construct} ({places}): kept, since ISO 32000-1 does not forbid a key it does not \
                 define and {reading}"
            )
        });
        refused.chain(unmapped).chain(mapped).chain(kept).collect()
    }
}

/// The memo [`Document::derived`] keeps, so that the deciding and the writing ask once.
#[derive(Default)]
struct Memo(OnceLock<Arc<Lowering>>);

/// The lowering of one document, read once.
pub(super) fn of(document: &Document) -> Arc<Lowering> {
    let memo = document.derived::<Memo>();
    Arc::clone(memo.0.get_or_init(|| Arc::new(read(document))))
}

/// Whether a version is one this module answers for at part 2: a 2.n, which states what PDF 2.0
/// added and nothing a later standard did.
pub(super) fn answers(stated: Version) -> bool {
    stated.major == 2
}

/// Reads the survey and the structure.
fn read(document: &Document) -> Lowering {
    // The level decides nothing the survey reads; the examination only carries it. The part
    // does: what no PDF/A-2 file holds is left to the requirement whose subject it is.
    let exam = Examination::new(document, Target::Two(Level::B));
    let survey = VersionSurvey::of_what_part_two_admits(&exam);
    let mut lowering = Lowering {
        complete: survey.is_complete(),
        ..Lowering::default()
    };
    let mut namespaces = Vec::new();
    for (construct, places) in survey.constructs() {
        if is_namespace_key(construct) {
            namespaces.push((construct.to_string(), places));
        } else {
            lowering.refused.push((construct.to_string(), places));
        }
    }
    if namespaces.is_empty() {
        return lowering;
    }
    let Some(readings) = Readings::of(document) else {
        lowering.complete = false;
        return lowering;
    };
    if readings.otherwise.is_empty() {
        lowering.kept = namespaces;
        lowering.unmapped = readings.unmapped.into_iter().collect();
        lowering.mapped = readings.mapped_places;
        lowering.roles = readings.roles;
    } else {
        lowering.refused.extend(namespaces);
        lowering
            .refused
            .extend(readings.otherwise.into_iter().map(|(element, places)| {
                (
                    format!(
                        "a structure element of type {element}, which a PDF 1.7 reader reads as \
                         another standard type"
                    ),
                    places,
                )
            }));
    }
    lowering
}

/// Whether a construct is one of the two keys §14.8.6 adds for structure namespaces.
fn is_namespace_key(construct: &Construct) -> bool {
    matches!(
        construct,
        Construct::Key { object: "StructTreeRoot", key } if key == "Namespaces"
    ) || matches!(
        construct,
        Construct::Key { object: "StructElem", key } if key == "NS"
    )
}

/// How a PDF 1.7 reader reads every element stating a namespace, sorted by what the lowering
/// does about it.
///
/// The PDF 1.7 reading is the element's `/S` in the default namespace through `/RoleMap`, which
/// is the element read with its `/NS` taken away (§14.8.6.1); the stated reading is
/// [`Tree::mapped_role`] of the element as written, which follows its namespace's `/RoleMapNS`
/// (§14.8.6.2). The two agree where both end at one standard type and the PDF 1.7 namespace
/// defines it. Where they do not, there are three cases (ADR 4814, ADR 4815):
///
/// - the stated reading ends at a PDF 1.7 type and the PDF 1.7 reading at none: `/RoleMap` can
///   carry the producer's own mapping, and does where writing it changes no other element's
///   reading — no element stating no namespace has the same `/S`, no role map entry already names
///   it as a key or a target, and every namespaced element of that `/S` maps to the same type;
/// - the PDF 1.7 reading ends at no standard type and no such entry can be written: unmapped;
/// - the PDF 1.7 reading ends at another standard type: read otherwise, and refused, since a PDF
///   1.7 reader would then read the element as a type its producer did not state.
#[derive(Default)]
struct Readings {
    /// The role map entries to write, and where.
    roles: Option<NamespaceRoles>,
    /// How many elements each written entry reaches.
    mapped_places: BTreeMap<String, usize>,
    /// Types a PDF 1.7 reader reads as no standard type, by the name stated, with how many.
    unmapped: BTreeMap<String, usize>,
    /// Types a PDF 1.7 reader reads as another standard type, with how many.
    otherwise: BTreeMap<String, usize>,
}

impl Readings {
    /// The readings of one document; `None` where the tree is past the walk's bound.
    fn of(document: &Document) -> Option<Self> {
        let mut readings = Self::default();
        let Some(tree) = Tree::of(document) else {
            return Some(readings);
        };
        let walk = tree.walk(document);
        if walk.truncated {
            return None;
        }
        // Each `/S` a namespaced element would have `/RoleMap` carry, with every type its
        // namespaces map it to and how many elements state it.
        let mut wanted: BTreeMap<String, (BTreeSet<String>, usize)> = BTreeMap::new();
        // Each `/S` an element stating no namespace states, whose reading an entry would change.
        let mut unnamespaced = BTreeSet::new();
        for (_, child) in &walk.items {
            let Child::Element(element) = child else {
                continue;
            };
            let stated_name = document
                .get_key(element, "S")
                .as_name()
                .map_or_default(|name| String::from_utf8_lossy(&name.0).into_owned());
            if element.get("NS").is_none() {
                unnamespaced.insert(stated_name);
                continue;
            }
            let stated = tree.mapped_role(document, element);
            let mut without = element.clone();
            without.remove("NS");
            let read = tree.mapped_role(document, &without);
            // A PDF 1.7 reader knows only the PDF 1.7 namespace's types: a name the PDF 2.0
            // namespace alone defines is no standard type to it.
            let in_pdf_1_7 =
                |standard: &StandardType| standard.defined_in(StandardNamespace::Pdf1_7);
            let ends = stated
                .standard
                .as_ref()
                .ok()
                .filter(|ends| in_pdf_1_7(ends));
            match (
                ends,
                read.standard.as_ref().ok().filter(|read| in_pdf_1_7(read)),
            ) {
                (Some(ends), Some(read)) if ends == read => {}
                (Some(_), None) => {
                    let entry = wanted.entry(stated_name).or_default();
                    entry.0.insert(stated.name.clone());
                    entry.1 = entry.1.saturating_add(1);
                }
                (None, None) => tally(&mut readings.unmapped, shown(&stated_name)),
                (_, Some(_)) => tally(&mut readings.otherwise, shown(&stated.name)),
            }
        }
        if wanted.is_empty() {
            return Some(readings);
        }
        let place = role_map_place(document);
        let held = place.as_ref().map(|(_, _, held)| held);
        let mut entries = BTreeMap::new();
        for (from, (targets, places)) in wanted {
            let writable = held.is_some_and(|held| !held.names(&from))
                && !unnamespaced.contains(&from)
                && targets.len() == 1;
            match targets.into_iter().next() {
                Some(to) if writable => {
                    readings.mapped_places.insert(from.clone(), places);
                    entries.insert(from, to);
                }
                _ => {
                    let count = readings.unmapped.entry(shown(&from)).or_insert(0);
                    *count = count.saturating_add(places);
                }
            }
        }
        if let Some((at, in_the_root, _)) = place
            && !entries.is_empty()
        {
            readings.roles = Some(NamespaceRoles {
                at,
                in_the_root,
                entries,
            });
        }
        Some(readings)
    }
}

/// One more element of a type.
fn tally(counts: &mut BTreeMap<String, usize>, name: String) {
    let count = counts.entry(name).or_insert(0);
    *count = count.saturating_add(1);
}

/// A type's name as a report prints it.
fn shown(name: &str) -> String {
    if name.is_empty() {
        "(none)".to_owned()
    } else {
        name.to_owned()
    }
}

/// The names the structure tree root's `/RoleMap` already uses, as keys or as targets.
struct HeldRoles(BTreeSet<Vec<u8>>);

impl HeldRoles {
    /// Whether the map already names `name`: an entry for it would replace the producer's, or
    /// change the reading of a type the producer mapped to it.
    fn names(&self, name: &str) -> bool {
        self.0.contains(name.as_bytes())
    }
}

/// Where the role map is written — the structure tree root, or the map it names by reference —
/// whether that is the root, and the names the map already uses; `None` where the root is not an
/// object of its own or its `/RoleMap` is neither a dictionary nor a reference to one, which
/// leaves no place this conversion writes an entry into (`super::roles`'s rule).
fn role_map_place(document: &Document) -> Option<(ObjectId, bool, HeldRoles)> {
    let catalog = document.catalog().ok()?;
    let root = catalog.get("StructTreeRoot")?.as_reference()?;
    let root_dict = document.get(root);
    let root_dict = root_dict.as_dict()?;
    let (at, in_the_root) = match root_dict.get("RoleMap") {
        None | Some(Object::Dictionary(_)) => (root, true),
        Some(Object::Reference(map)) => (*map, false),
        Some(_) => return None,
    };
    let mut held = BTreeSet::new();
    match document.get_key(root_dict, "RoleMap") {
        Object::Dictionary(map) => {
            for (key, value) in map.iter() {
                held.insert(key.0.to_vec());
                if let Some(target) = value.as_name() {
                    held.insert(target.0.to_vec());
                }
            }
        }
        Object::Null => {}
        _ => return None,
    }
    Some((at, in_the_root, HeldRoles(held)))
}
