# 6853 — The file header's refusals grouped by cause, and what no PDF/A-2 file holds left to its own row

Session 2831. Status: **accepted**. Context: ADRs 4718 (whose fourth decision this reads for the
constructs the census found), 4773, 4774, 4815, 6743; round 2817's census; `doc/questions/Q2332`.
Clauses: ISO 19005-2 sections 5.1, 6.1.2, 6.1.3 and 6.3.1 (paraphrased, ADR 0187); ISO 32000-2
§7.5.2, Table 171 and the "(PDF 2.0)" markings the Arlington model carries. Code:
`crates/pdf-archive/src/version_survey.rs` (`VersionSurvey::of_what_part_two_admits`),
`crates/pdf-archive-convert/src/lowering.rs`. Tests: `crates/pdf-archive/tests/version_survey.rs`,
`tests/archive.rs` and `tests/archive/recovered.rs` in `pdf-archive-convert`.

## Context

At 2b, `file-structure/file-header` refused 59 sources in round 2817's census, more than any other
row. The converter always writes its own header, so none of them is about the header's bytes.
Section 6.1.2 asks for a `%PDF-1.n` first line and a binary comment, and section 5.1 asks for a file
that meets ISO 32000-1. §7.5.2 makes the header the file's version, and Annex I lets a later one
mean constructs ISO 32000-1 does not have. The reports' reasons fall into three groups.

## The groups

1. **A 2.0 source holding constructs ISO 32000-1 does not define (50 sources).** All of them are
   veraPDF PDF/A-4 or PDF/UA-2 fixtures, except two `pdf20examples`. Read construct by construct:
   - **Not in any PDF/A-2 file (10 sources): built.** Six annotations of a type ISO 32000-1 does not
     define (`RichMedia` ×4, `Projection` ×2), three `/ColorSpace` keys in a 3D stream under a `3D`
     annotation, and one `/AESV3` crypt filter. Section 6.3.1 admits none of these annotations, and
     section 6.1.3 forbids `/Encrypt`. So a written file holds none of them, whatever else the
     conversion does. The survey now reads what a PDF/A-2 file may hold. It skips the trailer's
     `/Encrypt`, and of an annotation a page names that section 6.3.1 keeps out it reads only `/AP`,
     since the normal appearance may stay on a page of its own. An annotation a structure element or
     field also names is still read. Each of the ten now stops on its own row
     (`annotations/subtype-defined-in-iso-32000-1`, `file-structure/no-encryption`). With
     `forbidden-annotation` and `encryption` authorised, five are written and pass veraPDF 1.30.3 at
     2b. Of the other five, three stop on `embedded-file-is-itself-pdfa` and two on
     `flags-entry-present`.
   - **Associated files (22 sources): Q2332.** These are `/AF` in the catalog or a structure
     element, and `/AFRelationship` and `/Thumb` in a file specification. ISO 32000-1 does not
     forbid a key it does not define, and a PDF 1.7 reader draws every page the same. What it does
     not read is the relationship, and the attachment's thumbnail. Whether that is "read alike",
     kept as a stated loss, or refused is the owner's call. ADR 4815 made the nearest case, a type a
     PDF 1.7 reader cannot read, a stated loss. Nothing is built.
   - **Page output intents (8), `/DestOutputProfileRef` (1): refused, still.** Seven of the eight
     state an intent on the page and none in the catalog, so a PDF 1.7 reader would read the page's
     device colours as the conversion's own default. Lifting the page's intent into the catalog,
     where every page states the same one, is a restatement §14.11.5 allows. It is not built here.
   - **Structure destinations (`/SD` ×2, a destination naming a structure element ×2), annotation
     `/BM` (2), `/UseBlackPtComp` and `/HTO` (1 each), a `Navigation` requirement (1): refused,
     still.** A PDF 1.7 reader goes to `/D` and not the element, draws the annotation unblended, and
     ignores black-point compensation and the halftone origin. One `/BM` is `/Normal`, Table 166's
     default, and dropping that one is a restatement. It is not built.
2. **A version later than 2.0 (9 sources): refused, rightly.** These are the PDF Association's
   `UnknownFilter` files (`%PDF-3.8`). Nothing here reads a standard later than ISO 32000-2, so
   nothing says what such a file holds. Seven also stop on `stream-filters-are-standard`. Two do
   not. In `xrefstm` only the cross-reference stream names `/XXXDecode`, and the output never
   carries that stream. In `PageContentStream` the page's own content names it, yet the census
   report lists no `stream-filters-are-standard` place, only four under
   `adheres-to-the-base-standard`. That row is the one to read next, not this one.
3. **A 2.0 structure type no mapping reaches (3 sources): correct as it is.** This is ADR 4815's
   loss `unmapped-structure-type`, refused until it is authorised.

## Consequences

Ten sources leave this row and move to the row whose subject they are. No source moves to
"written" by default. The order left: Q2332's answer; lifting a page output intent every page
states into the catalog; dropping a `/BM` that is `/Normal`; reading why `PageContentStream`'s
filter is reported where it is.
