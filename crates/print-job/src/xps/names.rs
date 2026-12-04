//! The package's part names, namespaces and relationship types, written once for both halves.
//!
//! The namespaces and types are ECMA-388 Annex D's (Tables D–4 and D–6); the part names follow
//! section 9.1's recommendations ("/Documents/1/FixedDocument.fdoc", a job's `PrintTicket` under
//! "/Metadata/", section 9.1.9's [S2.32]).

/// ECMA-388 Annex D's `OpenXPS` Document markup namespace.
pub(crate) const NAMESPACE: &str = "http://schemas.openxps.org/oxps/v1.0";
/// The namespace of a resource's `x:Key` (section 14.2).
pub(crate) const KEY_NAMESPACE: &str =
    "http://schemas.openxps.org/oxps/v1.0/resourcedictionary-key";
/// Table D–6's `StartPart` relationship.
pub(crate) const START_PART: &str = "http://schemas.openxps.org/oxps/v1.0/fixedrepresentation";
/// Table D–6's `PrintTicket` relationship.
pub(crate) const PRINT_TICKET: &str = "http://schemas.openxps.org/oxps/v1.0/printticket";
/// Table D–6's Required Resource relationship.
pub(crate) const REQUIRED_RESOURCE: &str = "http://schemas.openxps.org/oxps/v1.0/required-resource";

pub(crate) const CONTENT_TYPES: &str = "/[Content_Types].xml";
pub(crate) const ROOT_RELATIONSHIPS: &str = "/_rels/.rels";
pub(crate) const SEQUENCE: &str = "/FixedDocumentSequence.fdseq";
pub(crate) const SEQUENCE_RELATIONSHIPS: &str = "/_rels/FixedDocumentSequence.fdseq.rels";
pub(crate) const TICKET: &str = "/Metadata/Job_PT.xml";
pub(crate) const DOCUMENT: &str = "/Documents/1/FixedDocument.fdoc";

/// Section 10.3's page unit is 1/96 inch, and a point is 1/72 inch.
pub(crate) const UNITS_PER_POINT: f64 = 96.0 / 72.0;

/// The part name of page `number`, counted from one.
pub(crate) fn page(number: usize) -> String {
    format!("/Documents/1/Pages/{number}.fpage")
}

/// The ZIP item name of page `number`'s relationships part (OPC: `_rels/` beside the part).
pub(crate) fn page_relationships(number: usize) -> String {
    format!("Documents/1/Pages/_rels/{number}.fpage.rels")
}

/// The ZIP item name of the job's image `index`.
pub(crate) fn image(index: usize) -> String {
    format!("Resources/Images/{index}.png")
}

/// The ending of every JPEG part's name: the extension section 9.1.5.1 recommends [S2.6], spelt
/// exactly as the writer spells it, since the reader reads only the names the writer makes.
pub(crate) const JPEG_ENDING: &str = ".jpg";

/// The ZIP item name of the job's image `index` where it is a passed-through JPEG.
pub(crate) fn jpeg_image(index: usize) -> String {
    format!("Resources/Images/{index}{JPEG_ENDING}")
}

/// Table D–6's Restricted Font relationship, from the fixed document to each font whose `OS/2`
/// `fsType` is "Preview & Print" (section 9.1.7.4, [M2.12]).
pub(crate) const RESTRICTED_FONT: &str = "http://schemas.openxps.org/oxps/v1.0/restricted-font";

/// Table D–4's content type of an obfuscated font part (section 9.1.7.3 step 3).
pub(crate) const OBFUSCATED_FONT: &str = "application/vnd.ms-package.obfuscated-opentype";

/// The extension section 9.1.7.3 step 2 recommends for an obfuscated font, by which the content
/// types part gives every font part [`OBFUSCATED_FONT`].
pub(crate) const FONT_EXTENSION: &str = "odttf";

/// The ZIP item name of the fixed document's relationships part.
pub(crate) const DOCUMENT_RELATIONSHIPS: &str = "Documents/1/_rels/FixedDocument.fdoc.rels";

/// The part name of a font whose last segment is `segment` (`font::part_segment`).
pub(crate) fn font(segment: &str) -> String {
    format!("/Resources/Fonts/{segment}")
}
