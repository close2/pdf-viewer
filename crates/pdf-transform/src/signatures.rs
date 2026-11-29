//! What every whole-file verb does with a document's signatures (ISO 32000-2 §12.8, ADR 3969).
//!
//! §12.8.1 states what a signature covers and what a difference means:
//!
//! > The digest shall be recomputed and compared with the one stored in the document.
//! > Differences between the two indicates that modifications have been made since the document
//! > was signed and thus the signature shall be considered invalid.
//!
//! A file [`pdf_syntax::serialize()`] or [`pdf_syntax::linearize`] wrote is never the file a
//! signature was computed over: its objects are renumbered and its offsets moved, so a
//! signature dictionary's `/ByteRange` names unrelated bytes in it. So **every verb that writes a
//! whole file removes every signature field's `/V`** — `split`, `merge`, `pages`, `optimize` and
//! `redact` alike (ADR 4036) — and names each field in a warning: the field crosses, the signature dictionary it
//! named does not, and the output states no signature rather than one every validating reader
//! reports broken.
//!
//! `optimize` takes the same answer rather than a refusal, and ADR 3969 says why: the source is
//! not touched, the output is a new file beside it, and the warning names every signature the
//! output no longer states — the reader who wanted them still has them, in the file they came
//! from, and a refusal would only make them ask twice for the same thing.
//!
//! Two entries follow from the removal:
//!
//! - **§12.8.2.2's certification and §12.8.2.3's usage rights are signatures too**, named from
//!   the catalog's `/Perms`. A whole-file verb carries no `/Perms`: `split` and `merge` name it
//!   among the catalog entries they leave behind, and `optimize` removes it with the fields.
//! - **Table 225's bit 2 is a claim about signatures.** "If set, the document contains signatures
//!   that may be invalidated if the PDF file is saved (written) in a way that alters its previous
//!   contents" — false of a document that has none left, and an interactive processor that honours
//!   it would ask its reader to confirm a full save that invalidates nothing. So it is cleared
//!   wherever every signature went ([`Unsigning::every_signature_removed`]); bit 1, "the document
//!   contains at least one signature field", stays, because the fields cross.

use std::collections::BTreeSet;

use pdf_syntax::Document;
use pdf_syntax::object::ObjectId;

use crate::Warning;
use crate::merge::{MAX_FIELD_DEPTH, fields_of, printable};

/// Table 225's bit 2, `AppendOnly`.
const APPEND_ONLY: i64 = 1 << 1;

/// One document's signatures, as a whole-file verb removes them.
pub(crate) struct Unsigning {
    /// The field objects whose own dictionary states a signature's `/V`.
    pub(crate) fields: BTreeSet<ObjectId>,
    /// Every signed field's fully qualified name (§12.7.4.2), and whether it is one of
    /// [`Unsigning::fields`] — a direct field is not, since no object number names it.
    names: Vec<(Vec<u8>, bool)>,
    /// The fully qualified names whose children lie past [`MAX_FIELD_DEPTH`] links, below which
    /// a signature was not looked for (ADR 2154).
    cut: BTreeSet<Vec<u8>>,
    /// Whether a signed field states its signature directly rather than as an indirect field,
    /// which no object number can name.
    unnamed: bool,
}

impl Unsigning {
    /// Every signed field of a document's interactive form.
    pub(crate) fn of(document: &Document) -> Self {
        let walked = fields_of(document);
        let mut unsigning = Self {
            fields: BTreeSet::new(),
            names: Vec::new(),
            cut: walked.cut,
            unnamed: false,
        };
        for field in walked.entries.into_iter().filter(|field| field.signed) {
            match field.id {
                Some(id) => {
                    unsigning.fields.insert(id);
                }
                None => unsigning.unnamed = true,
            }
            unsigning.names.push((field.name, field.id.is_some()));
        }
        unsigning
    }

    /// Whether the output states no signature at all once these are removed: at least one was
    /// removed, none was out of the walk's reach, and none was a direct object the removal
    /// could not name.
    pub(crate) fn every_signature_removed(&self) -> bool {
        !self.fields.is_empty() && self.cut.is_empty() && !self.unnamed
    }

    /// Table 225's flags as the output states them: bit 2 cleared where no signature is left.
    pub(crate) fn flags(&self, stated: i64) -> i64 {
        if self.every_signature_removed() {
            stated & !APPEND_ONLY
        } else {
            stated
        }
    }

    /// One warning per removed signature, and one per subtree the walk did not reach, worded
    /// for `output` — "the merged file", "the rewritten file", a piece's name.
    pub(crate) fn warnings(&self, source: usize, output: &str) -> Vec<Warning> {
        let cut = self.cut.iter().map(|name| Warning {
            source,
            page: None,
            detail: format!(
                "§12.7.4.1: the field hierarchy under {} runs past {MAX_FIELD_DEPTH} links, so the \
                 fields below it were not tested for a §12.7.4.2 name collision and a signature \
                 among them crosses with its /V",
                printable(name)
            ),
        });
        let signed = self.names.iter().map(|(name, removed)| Warning {
            source,
            page: None,
            detail: if *removed {
                signature_removed(name, output)
            } else {
                format!(
                    "§12.7.4.1: the signature field {} is a direct object where the clause makes                      a field \"an indirect object\", so no object number names it and it crosses                      with a /V that {output} invalidates",
                    printable(name)
                )
            },
        });
        cut.chain(signed).collect()
    }
}

/// The one sentence a removed signature gets, whichever verb removed it.
pub(crate) fn signature_removed(name: &[u8], output: &str) -> String {
    format!(
        "§12.8.1: the signature on field {} was computed over this source's bytes, which {output} \
         is not, so the field crosses without its /V and the output states no signature",
        printable(name)
    )
}
