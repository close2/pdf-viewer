//! An `event` that submits the form or calls a web service instead of running a script: two of
//! XFA 3.3 page 703's one-of properties, `submit` and `execute`, read from the template and carried
//! out as far as this reader's own structures reach (ADR 2738).
//!
//! **A `submit` is §12.7.6.2's submission stated in the template.** Page 858 describes the element
//! as the instructions for submitting the form's data to a host by an HTTP POST, and three of the
//! six packagings page 859 lists for its `format` are bodies [`crate::submission::compose`] already
//! writes for a submit-form action: `pdf`, the data packaged as PDF, is Table 240 bit 9's whole
//! document; `xfd`, the data packaged as XFDF, is bit 6's; and `urlencoded`, the data URL-encoded
//! as RFC 1738 has it, is bit 3's HTML Form format. So [`action`] states the `submit` as
//! the submit-form action whose flags ask for the same body, and the composition, the reader's
//! submit level (`doc/questions/A98`) and page 446's pre- and post-submit steps are the ones a
//! submit-form action already has. In a conforming hybrid file the field's widget carries no `A`
//! of its own where the XFA resource gives the field actions (Annex K), so the template's
//! `submit` is the only statement of the submit the file makes.
//!
//! **The other two are XML of the form's own**, and [`super::package`] writes them: `xdp`, which
//! page 597's convention makes the default, chapter 23's packaging of the form's packets, and
//! `xml`, chapter 4's unloading of its data (page 149). Neither is a body Table 240 has a bit for,
//! so [`action`] states those as a [`super::Packaged`] and the host's submit level decides
//! them through the same path (ADR 2771).
//!
//! What is not composed is named where the event fires, and nothing is sent:
//!
//! - `formdata`: page 859 says only that it emulates the URL-encoding of certain legacy software
//!   and names neither the software nor the encoding, so no body can be derived from it.
//! - A `submit` holding `signData`, `encrypt` or `encryptData`: page 453's client steps 3 and 4
//!   sign and encrypt the content before it is posted, and this reader makes no XML digital
//!   signature and performs no XML encryption, so sending the content would send what the form
//!   did not ask to have sent.
//! - A `submit` with no `target`: page 860 leaves the URI to a technique of the product's own, and
//!   this reader has none.
//!
//! **An `execute` calls a WSDL web service** (pages 722–723) through a connection the
//! `connectionSet` packet defines, and this reader calls none: one whose `runAt` is `server` is
//! one page 722 tells a client to ignore, and runs nothing, which is the whole of what the client
//! owes it; any other is named.

use super::package::{Packaged, Packaging};
use crate::action::{SubmitFlags, SubmitForm};
use xfa_form::template::Submit;

/// Table 240 bit 2, `IncludeNoValueFields`.
const INCLUDE_NO_VALUE_FIELDS: u32 = 1 << 1;
/// Table 240 bit 3, `ExportFormat`: HTML Form format.
const EXPORT_FORMAT: u32 = 1 << 2;
/// Table 240 bit 6, `XFDF`.
const XFDF: u32 = 1 << 5;
/// Table 240 bit 9, `SubmitPDF`.
const SUBMIT_PDF: u32 = 1 << 8;

/// What an event's `submit` sends: the submit-form action composing a body Table 240 names, or one
/// of the two XML packagings that are the form's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormBody {
    /// `pdf`, `xfd` or `urlencoded`: the submit-form action asking for that body.
    Action(SubmitForm),
    /// `xdp` or `xml`.
    Packaged(Packaged),
}

impl FormBody {
    /// Where the body is posted: the `submit`'s `target` (page 860).
    #[must_use]
    pub fn url(&self) -> &str {
        match self {
            Self::Action(action) => &action.url,
            Self::Packaged(packaged) => &packaged.url,
        }
    }
}

/// What a [`Submit`] comes to: the submit-form action that composes the body it asks for, and
/// what of it that composition does not do, or the sentence saying why nothing is sent.
pub(crate) type Composed = Result<(FormBody, Vec<String>), String>;

/// What this `submit` sends — the submit-form action that composes the body it asks for, or
/// the packaging [`super::package`] writes — with what that leaves undone, or why nothing is
/// sent (the module's list).
///
/// The flags: bit 9, 6 or 3 for the format, as the module says; bit 4 clear, since page 858
/// submits by an HTTP POST; and bit 2, `IncludeNoValueFields`, because page 445 makes a
/// submission carry the form's variable data, of which a field holding nothing is a part, where
/// a submit-form action without the bit leaves such a field out. `/Fields` is empty, so every
/// field the form holds goes, but those Table 227's `NoExport` keeps back.
pub(crate) fn action(submit: &Submit) -> Composed {
    if submit.signs {
        return Err(
            "holds a signData, which page 453 performs before the content is sent, and this \
             reader makes no XML digital signature, so nothing is sent"
                .to_owned(),
        );
    }
    if submit.encrypts {
        return Err(
            "holds an encrypt or an encryptData, which page 453 performs before the content \
             is sent, and this reader performs no XML encryption, so nothing is sent"
                .to_owned(),
        );
    }
    let flags = match submit.format.as_str() {
        "pdf" => SUBMIT_PDF,
        "xfd" => XFDF,
        "urlencoded" => EXPORT_FORMAT,
        "xdp" | "xml" => 0,
        "formdata" => {
            return Err(
                "asks for the formdata packaging, which page 859 describes only as emulating \
                 legacy software it does not name, so nothing is sent"
                    .to_owned(),
            );
        }
        other => {
            return Err(format!(
                "asks for a format {other} that page 858 does not list, so nothing is sent"
            ));
        }
    };
    let Some(url) = submit.target.clone() else {
        return Err(
            "states no target, which page 860 leaves to a technique of the product's own, and \
             this reader has none, so nothing is sent"
                .to_owned(),
        );
    };
    let mut owed = Vec::new();
    // Page 860: the encoding a body's text is in. A PDF states its own; the others are
    // written in UTF-8, so another encoding the template asks for is said rather than applied.
    if flags != SUBMIT_PDF
        && let Some(encoding) = &submit.text_encoding
        && !encoding.eq_ignore_ascii_case("UTF-8")
    {
        owed.push(format!(
            "the submit's textEncoding {encoding} (page 860) is not applied; its text is \
             written in UTF-8"
        ));
    }
    let body = match submit.format.as_str() {
        "xdp" => FormBody::Packaged(Packaged {
            url,
            packaging: Packaging::Xdp {
                content: submit.xdp_content.clone(),
                embed_pdf: submit.embed_pdf,
            },
        }),
        "xml" => FormBody::Packaged(Packaged {
            url,
            packaging: Packaging::Xml,
        }),
        _ => FormBody::Action(SubmitForm {
            url,
            fields: None,
            flags: SubmitFlags(flags | INCLUDE_NO_VALUE_FIELDS),
            charset: None,
        }),
    };
    Ok((body, owed))
}
