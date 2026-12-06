//! A source stating PDF 2.0, written at PDF/A-2: what it holds past ISO 32000-1, and whether each
//! of those is restated in ISO 32000-1's terms (ADR 4718, ADR 4774, ADR 4775).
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
//!   one that `/RoleMap` states too. Where it does not, the element is named and the lowering is
//!   refused.
//! - **Anything else** is named and refused, the construct rather than the version (ADR 4718's
//!   fourth decision).

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use pdf_archive::version_survey::{Construct, VersionSurvey};
use pdf_archive::{Examination, Level, Target};
use pdf_model::structure::{Child, StandardNamespace, Tree};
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
     alike (doc/adr/4718); PDF/A-4 admits its header";

/// What the survey and the structure reading found, for one document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Lowering {
    /// Whether the survey read the whole file and the structure walk every element.
    complete: bool,
    /// Constructs past ISO 32000-1 a PDF 1.7 reader reads alike, kept: the namespace keys.
    kept: Vec<(String, usize)>,
    /// Constructs past ISO 32000-1 no restatement here reaches.
    refused: Vec<(String, usize)>,
}

impl Lowering {
    /// Why the document cannot be written with a `%PDF-1.7` header and nothing it holds lost;
    /// `None` where it can.
    pub(super) fn refusal(&self) -> Option<&'static str> {
        if !self.complete {
            Some(SURVEY_STOPPED)
        } else if self.refused.is_empty() {
            None
        } else {
            Some(PAST_ISO_32000_1)
        }
    }

    /// The report's lines: every construct, how many places hold it, and what was done.
    pub(super) fn lines(&self) -> Vec<String> {
        let refused = self.refused.iter().map(|(construct, places)| {
            format!("{construct} ({places}): no restatement reaches it")
        });
        let kept = self.kept.iter().map(|(construct, places)| {
            format!(
                "{construct} ({places}): kept, since ISO 32000-1 does not forbid a key it does not \
                 define and a PDF 1.7 reader reads every element's type alike"
            )
        });
        refused.chain(kept).collect()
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
    // The target decides nothing the survey reads; the examination only carries it.
    let exam = Examination::new(document, Target::Two(Level::B));
    let survey = VersionSurvey::of(&exam);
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
    match read_otherwise(document) {
        None => {
            lowering.complete = false;
        }
        Some(otherwise) if otherwise.is_empty() => lowering.kept = namespaces,
        Some(otherwise) => {
            lowering.refused.extend(namespaces);
            lowering
                .refused
                .extend(otherwise.into_iter().map(|(element, places)| {
                    (
                        format!(
                            "a structure element of type {element}, which a PDF 1.7 reader reads \
                             as another type or none"
                        ),
                        places,
                    )
                }));
        }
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

/// Every element a PDF 1.7 reader reads as a type other than the one its namespace states, by
/// that type, with how many; `None` where the tree is past the walk's bound.
///
/// The PDF 1.7 reading is the element's `/S` in the default namespace through `/RoleMap`, which
/// is the element read with its `/NS` taken away (§14.8.6.1); the stated reading is
/// [`Tree::mapped_role`] of the element as written. The two agree where both end at one standard
/// type and the PDF 1.7 namespace defines it.
fn read_otherwise(document: &Document) -> Option<BTreeMap<String, usize>> {
    let mut otherwise = BTreeMap::new();
    let Some(tree) = Tree::of(document) else {
        return Some(otherwise);
    };
    let walk = tree.walk(document);
    if walk.truncated {
        return None;
    }
    for (_, child) in &walk.items {
        let Child::Element(element) = child else {
            continue;
        };
        if element.get("NS").is_none() {
            continue;
        }
        let stated = tree.mapped_role(document, element);
        let mut without = element.clone();
        without.remove("NS");
        let read = tree.mapped_role(document, &without);
        let alike = matches!(
            (&stated.standard, &read.standard),
            (Ok(stated), Ok(read)) if stated == read && read.defined_in(StandardNamespace::Pdf1_7)
        );
        if !alike {
            let name = if stated.name.is_empty() {
                "(none)".to_owned()
            } else {
                stated.name
            };
            let count = otherwise.entry(name).or_insert(0usize);
            *count = count.saturating_add(1);
        }
    }
    Some(otherwise)
}
