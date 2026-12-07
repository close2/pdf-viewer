//! Part 1 section 7.20's form `XObject`s, read from what the content survey saw painted (ADR 4863).
//!
//! Part 1 section 7.20 says that reference `XObject`s, as ISO 32000-1:2008 8.10.4 describes them,
//! shall not be used, and that the content of form `XObject`s shall be incorporated into structure
//! elements according to ISO 32000-1:2008 14.7.2. The incorporation it points to is
//! the subclause on marked-content sequences as content items (ISO 32000-1:2008 14.7.4.2, ISO
//! 32000-2 §14.7.5.2), which gives a form's content two ways into the structure — a `Do` inside a
//! sequence an element claims, or sequences of the form's own — and binds each:
//!
//! > However, any Do operator that paints the form XObject shall not be part of a logical
//! > structure content item.
//!
//! > A form XObject that is painted with multiple invocations of the Do operator shall be
//! > incorporated into the document's logical structure only by the first method, with each
//! > invocation of Do individually associated with a structure element.
//!
//! Part 2 prints no section of its own on forms, and its section 6.2 makes "a file shall adhere to
//! all requirements of ISO 32000-2" a condition of conformity, so the two sentences are read for
//! both parts; reference `XObject`s are a part 1 rule alone, ISO 32000-2 §8.10.4 permitting them.
//!
//! A form uses the second way where it states `/StructParents`, which Table 359 makes "Required
//! for all content streams containing marked-content sequences that are structural content items".
//! "Used" is read as painted: a form the content never paints is not used, and the survey's
//! routes are the page's own content and the forms it draws, as its marks are.

use std::collections::BTreeMap;

use pdf_syntax::{Document, ObjectId};

use super::Unmet;
use crate::content::survey::Painted;

/// Every breach of section 7.20, and of §14.7.5.2's two sentences, among the forms `painted`.
pub(super) fn forms(
    document: &Document,
    part: u32,
    painted: &BTreeMap<ObjectId, Painted>,
    unmet: &mut Vec<Unmet>,
) {
    for (&form, painted) in painted {
        let object = document.get(form);
        let Some(stream) = object.as_stream() else {
            continue;
        };
        let reference = format!("{} {} R", form.number, form.generation);
        if part == 1 && stream.dict.get("Ref").is_some() {
            unmet.push(Unmet::ReferenceXObject {
                form: reference.clone(),
            });
        }
        if stream.dict.get("StructParents").is_none() {
            continue;
        }
        if painted.times > 1 {
            unmet.push(Unmet::FormIncorporation {
                part,
                form: reference.clone(),
                breach: FormBreach::PaintedMoreThanOnce(painted.times),
            });
        }
        if painted.within_content_item {
            unmet.push(Unmet::FormIncorporation {
                part,
                form: reference,
                breach: FormBreach::DoInContentItem,
            });
        }
    }
}

/// How a form holding content items of its own breaks §14.7.5.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormBreach {
    /// It is painted by this many `Do`s, where only the first way admits more than one.
    PaintedMoreThanOnce(usize),
    /// A `Do` painting it is inside a sequence the parent tree claims.
    DoInContentItem,
}

impl std::fmt::Display for FormBreach {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PaintedMoreThanOnce(times) => write!(
                formatter,
                "holds content items of its own and is painted by {times} Do operators"
            ),
            Self::DoInContentItem => formatter.write_str(
                "holds content items of its own and is painted by a Do inside a content item",
            ),
        }
    }
}
